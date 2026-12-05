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

//! AST -> canonical `<= 70`-column `.sl3` / `.sr3` source formatter for
//! StageL 3 and StageR 3.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::super::ast::{
    AnonRoutine, BinaryOp, BlockItem, Comment, Expr, ImportTarget, Module,
    Param, RoutineDecl, StageDialect, StageLType, StructTypeRef, SymbolTarget,
    TestExpected, TopDecl, UseImport, format_dc_shorthand,
    is_enclosing_routine_token_dc,
};
use super::super::stager_strings::s_atomic_units;
use super::dc_chars_to_dcts_string;
use crate::DcChar;
use crate::syntax::{SyntaxRuleResolver, default_syntax_resolver};
use std::fmt::Write as _;

/// Strict maximum line length (in Unicode scalar columns) for `.sl3` and `.sr3`.
pub const MAX_STAGEL_LINE_COLS: usize = 70;

struct FormatCtx {
    dialect: StageDialect,
    anon_counter: usize,
    resolver: &'static dyn SyntaxRuleResolver,
}

impl FormatCtx {
    fn new(dialect: StageDialect) -> Self {
        Self {
            dialect,
            anon_counter: 0,
            resolver: default_syntax_resolver().as_ref(),
        }
    }
}

enum CallOperand<'a> {
    Expr(&'a Expr),
    Raw(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ExprEnd {
    /// Expression ended at the final token on its current line without `.` or `\n`.
    NeedsDot,
    /// Expression ended an indented block whose leaf statements already emitted `.\n`.
    EndedBlockWithNewline,
}

fn cur_line_cols(out: &str) -> usize {
    if let Some(nl_idx) = out.rfind('\n')
        && let Some(tail) = out.get(nl_idx.saturating_add(1)..)
    {
        return tail.chars().count();
    }
    out.chars().count()
}

fn active_line_indent(out: &str, fallback_indent: usize) -> usize {
    if let Some(nl_idx) = out.rfind('\n')
        && let Some(tail) = out.get(nl_idx.saturating_add(1)..)
    {
        return tail.bytes().take_while(|&b| b == b' ').count();
    }
    fallback_indent
}

fn is_atomic_expr(expr: &Expr) -> bool {
    match expr {
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::DcLit { .. }
        | Expr::ErrorTag { .. }
        | Expr::OptionNone { .. }
        | Expr::ValueRef { .. }
        | Expr::Break { .. }
        | Expr::Continue { .. }
        | Expr::Fault { .. }
        | Expr::Nop { .. } => true,
        Expr::Propagate { expr: inner, .. } => is_atomic_expr(inner),
        _ => false,
    }
}

fn opens_inline_arglist(expr: &Expr) -> bool {
    match expr {
        Expr::Bool { .. }
        | Expr::Int { .. }
        | Expr::Bytes { .. }
        | Expr::DctsString { .. }
        | Expr::DcLit { .. }
        | Expr::ErrorTag { .. }
        | Expr::OptionNone { .. }
        | Expr::ValueRef { .. }
        | Expr::Break { .. }
        | Expr::Continue { .. }
        | Expr::Fault { .. }
        | Expr::Nop { .. }
        | Expr::List { .. }
        | Expr::TupleNew { .. }
        | Expr::StructNew { .. }
        | Expr::NamedStructNew { .. }
        | Expr::Match { .. }
        | Expr::AnonRoutine(_) => false,
        Expr::Propagate { expr: inner, .. } => opens_inline_arglist(inner),
        _ => true,
    }
}

fn is_empty_or_nop(expr: &Expr) -> bool {
    match expr {
        Expr::Nop { .. } => true,
        Expr::Block { stmts, .. } => stmts.is_empty(),
        _ => false,
    }
}

fn is_control_flow_or_block(expr: &Expr) -> bool {
    match expr {
        Expr::If { .. }
        | Expr::While { .. }
        | Expr::ForEach { .. }
        | Expr::Match { .. }
        | Expr::RoutineDecl(_) => true,
        Expr::Block { stmts, .. } => !stmts.is_empty(),
        Expr::Propagate { expr: inner, .. } => is_control_flow_or_block(inner),
        _ => false,
    }
}

fn is_associative_chain_op(op: BinaryOp) -> bool {
    matches!(op, BinaryOp::And | BinaryOp::Or | BinaryOp::Concat)
}

fn collect_associative_terms<'a>(
    op: BinaryOp,
    left: &'a Expr,
    right: &'a Expr,
) -> Vec<&'a Expr> {
    let mut terms = vec![left];
    let mut cur_right = right;
    while let Expr::Binary {
        op: inner_op,
        left: inner_left,
        right: inner_right,
        ..
    } = cur_right
    {
        if *inner_op == op {
            terms.push(inner_left);
            cur_right = inner_right;
        } else {
            break;
        }
    }
    terms.push(cur_right);
    terms
}

/// Verifies that every line in `formatted` obeys the strict `.sl3` / `.sr3`
/// formatting rules (`<= 70` columns, 4-space indentation, no trailing spaces,
/// and mandatory blank line before top-level verb definitions).
pub(super) fn verify_strict_formatted_lines(formatted: &str) -> Result<()> {
    let lines: Vec<&str> = formatted.lines().collect();
    for (idx, &line) in lines.iter().enumerate() {
        let line_no = idx.saturating_add(1);
        let cols = line.chars().count();
        ensure!(
            cols <= MAX_STAGEL_LINE_COLS,
            "Formatted line {line_no} exceeds {MAX_STAGEL_LINE_COLS} characters ({cols} chars; reduce nesting depth or extract a helper): {line}"
        );
        ensure!(
            !line.ends_with(' '),
            "Formatted line {line_no} contains trailing whitespace"
        );
        if !line.is_empty() {
            let leading_spaces = line.bytes().take_while(|&b| b == b' ').count();
            ensure!(
                leading_spaces.is_multiple_of(4),
                "Formatted line {line_no} has {leading_spaces} leading spaces (expected a multiple of 4)"
            );
        }
        if is_top_level_verb_header_line(line) {
            let mut above = idx;
            while let Some(prev_idx) = above.checked_sub(1) {
                let Some(&prev_line) = lines.get(prev_idx) else {
                    break;
                };
                if prev_line.starts_with(':') {
                    above = prev_idx;
                } else {
                    break;
                }
            }
            if let Some(prev_idx) = above.checked_sub(1)
                && let Some(&prev_line) = lines.get(prev_idx)
            {
                ensure!(
                    prev_line.is_empty(),
                    "Missing mandatory blank line before top-level verb definition at line {line_no}"
                );
            }
        }
    }
    Ok(())
}

fn is_top_level_verb_header_line(line: &str) -> bool {
    if line.starts_with("v/") || line.starts_with("pub v/") {
        return true;
    }
    if let Some(rest) = line.strip_prefix("pub dc/")
        && let Some((_, after_dc)) = rest.split_once(' ')
    {
        return after_dc.starts_with("v/");
    }
    false
}

/// Renders a StageL 3 `Module` AST into canonical `.sl3` source text,
/// reconstructing comments, `: @dc <shorthand>` / `pub dc/<shorthand>`,
/// camelCase identifiers, and `test` blocks.
pub(super) fn format_module_to_sl3(module: &Module) -> Result<String> {
    ensure!(
        module.dialect == StageDialect::StageL3,
        "Expected StageL 3 module for format_module_to_sl3"
    );
    let mut ctx = FormatCtx::new(StageDialect::StageL3);
    format_module_inner(module, &mut ctx)
}

/// Renders a StageL 3 `Module` AST and enforces strict `<= 70`-column rules.
pub(super) fn format_module_to_sl3_strict(module: &Module) -> Result<String> {
    let out = format_module_to_sl3(module)?;
    verify_strict_formatted_lines(&out)?;
    Ok(out)
}

/// Renders a StageR 3 `Module` AST into canonical `.sr3` source text.
pub(super) fn format_module_to_sr3(module: &Module) -> Result<String> {
    ensure!(
        module.dialect == StageDialect::StageR3,
        "Expected StageR 3 module for format_module_to_sr3"
    );
    let mut ctx = FormatCtx::new(StageDialect::StageR3);
    format_module_inner(module, &mut ctx)
}

/// Renders a StageR 3 `Module` AST and enforces strict `<= 70`-column rules.
pub(super) fn format_module_to_sr3_strict(module: &Module) -> Result<String> {
    let out = format_module_to_sr3(module)?;
    verify_strict_formatted_lines(&out)?;
    Ok(out)
}

/// Formats a single top-level declaration (`TopDecl`) back into canonical
/// `.sl3` source text.
pub(super) fn format_top_decl_to_sl3(decl: &TopDecl) -> Result<String> {
    let mut out = String::new();
    let mut ctx = FormatCtx::new(StageDialect::StageL3);
    write_top_decl(&mut out, decl, &mut ctx)?;
    Ok(out)
}

/// Formats a single top-level StageR 3 declaration (`TopDecl`) back into
/// canonical `.sr3` source text.
pub(super) fn format_top_decl_to_sr3(decl: &TopDecl) -> Result<String> {
    let mut out = String::new();
    let mut ctx = FormatCtx::new(StageDialect::StageR3);
    write_top_decl(&mut out, decl, &mut ctx)?;
    Ok(out)
}

fn format_module_inner(module: &Module, ctx: &mut FormatCtx) -> Result<String> {
    let mut out = String::new();
    for (idx, c) in module.leading_comments.iter().enumerate() {
        write_comment_line(&mut out, 0, c)?;
        let is_license_end = c.text.ends_with("<https://www.gnu.org/licenses/>.");
        let has_more_header = idx.saturating_add(1) < module.leading_comments.len()
            || module.namespace.is_some()
            || !module.uses.is_empty();
        if is_license_end && has_more_header {
            writeln!(out)?;
        }
    }
    if let Some(ns_segs) = &module.namespace {
        writeln!(out, "ns {}.", ns_segs.join("/"))?;
    }
    for u in &module.uses {
        write_use_import(&mut out, u)?;
    }
    if !module.items.is_empty()
        && (!module.leading_comments.is_empty()
            || module.namespace.is_some()
            || !module.uses.is_empty())
    {
        writeln!(out)?;
    }

    for (idx, item) in module.items.iter().enumerate() {
        write_top_decl(&mut out, item, ctx)?;
        if idx.saturating_add(1) < module.items.len() {
            writeln!(out)?;
        }
    }
    Ok(out)
}

fn write_use_import(out: &mut String, u: &UseImport) -> Result<()> {
    for c in &u.comments_before {
        write_comment_line(out, 0, c)?;
    }
    let mut item_strs = Vec::with_capacity(u.items.len());
    for item in &u.items {
        let mut s = match &item.target {
            ImportTarget::Name(n) => n.clone(),
            ImportTarget::Dc(dc) => format!("dc/{}", format_dc_shorthand(*dc)),
        };
        if let Some(alias) = &item.alias {
            write!(s, " as {alias}")?;
        }
        item_strs.push(s);
    }
    let head = format!("use {}:", u.path.join("/"));
    let single = format!("{head} {} }}.", item_strs.join(" "));
    if single.chars().count() <= MAX_STAGEL_LINE_COLS {
        writeln!(out, "{single}")?;
        return Ok(());
    }
    writeln!(out, "{head}")?;
    let mut cur_line = String::new();
    for s in &item_strs {
        if cur_line.is_empty() {
            write_indent(&mut cur_line, 4);
            cur_line.push_str(s);
        } else if cur_line
            .chars()
            .count()
            .saturating_add(1)
            .saturating_add(s.chars().count())
            <= MAX_STAGEL_LINE_COLS
        {
            cur_line.push(' ');
            cur_line.push_str(s);
        } else {
            writeln!(out, "{cur_line}")?;
            cur_line.clear();
            write_indent(&mut cur_line, 4);
            cur_line.push_str(s);
        }
    }
    if !cur_line.is_empty() {
        writeln!(out, "{cur_line}")?;
    }
    writeln!(out, "}}.")?;
    Ok(())
}

fn write_indent(out: &mut String, indent: usize) {
    for _ in 0..indent {
        out.push(' ');
    }
}

fn write_comment_line(
    out: &mut String,
    indent: usize,
    comment: &Comment,
) -> Result<()> {
    let trimmed_end = comment.text.trim_end();
    if trimmed_end.is_empty() {
        write_indent(out, indent);
        writeln!(out, ":")?;
        return Ok(());
    }
    if trimmed_end.trim_start().starts_with("@dc") {
        write_indent(out, indent);
        writeln!(out, ": {trimmed_end}")?;
        return Ok(());
    }
    let prefix_cols = indent.saturating_add(2);
    if prefix_cols.saturating_add(trimmed_end.chars().count())
        <= MAX_STAGEL_LINE_COLS
    {
        write_indent(out, indent);
        writeln!(out, ": {trimmed_end}")?;
        return Ok(());
    }

    let max_body_cols = MAX_STAGEL_LINE_COLS.saturating_sub(prefix_cols).max(1);
    let trimmed_rule = trimmed_end.trim_start();
    if trimmed_rule.len() >= 4
        && (trimmed_rule.bytes().all(|b| b == b'-')
            || trimmed_rule.bytes().all(|b| b == b'='))
    {
        let rule_ch = if trimmed_rule.starts_with('-') {
            '-'
        } else {
            '='
        };
        let clamped: String = std::iter::repeat_n(rule_ch, max_body_cols).collect();
        write_indent(out, indent);
        writeln!(out, ": {clamped}")?;
        return Ok(());
    }
    let leading_inner_spaces =
        trimmed_end.bytes().take_while(|&b| b == b' ').count();
    let keep_inner_indent = leading_inner_spaces.min(4);
    let inner_pad: String = std::iter::repeat_n(' ', keep_inner_indent).collect();

    let mut current = inner_pad.clone();
    for word in trimmed_end.split_whitespace() {
        let word_cols = word.chars().count();
        if current.trim().is_empty() {
            current.push_str(word);
        } else if current
            .chars()
            .count()
            .saturating_add(1)
            .saturating_add(word_cols)
            <= max_body_cols
        {
            current.push(' ');
            current.push_str(word);
        } else {
            write_indent(out, indent);
            writeln!(out, ": {}", current.trim_end())?;
            current.clear();
            current.push_str(&inner_pad);
            current.push_str(word);
        }
    }
    if !current.trim().is_empty() {
        write_indent(out, indent);
        writeln!(out, ": {}", current.trim_end())?;
    }
    Ok(())
}

fn write_dc_directive_if_needed(
    out: &mut String,
    indent: usize,
    dc_id: Option<DcChar>,
    pub_dc_syntax: bool,
) -> Result<()> {
    if let Some(dc) = dc_id
        && !pub_dc_syntax
    {
        write_indent(out, indent);
        writeln!(out, ": @dc {}", format_dc_shorthand(dc))?;
    }
    Ok(())
}

fn write_decl_header_prefix(
    out: &mut String,
    indent: usize,
    comments_before: &[Comment],
    is_pub: bool,
    pub_dc_syntax: bool,
    dc_id: Option<DcChar>,
    private_kw: Option<&str>,
) -> Result<()> {
    for c in comments_before {
        write_comment_line(out, indent, c)?;
    }
    write_dc_directive_if_needed(out, indent, dc_id, pub_dc_syntax)?;
    write_indent(out, indent);
    if let Some(kw) = private_kw {
        write!(out, "{kw} ")?;
    } else if is_pub {
        write!(out, "pub ")?;
        if pub_dc_syntax && let Some(dc) = dc_id {
            write!(out, "dc/{} ", format_dc_shorthand(dc))?;
        }
    }
    Ok(())
}

fn symbol_target_str(target: &SymbolTarget) -> String {
    match target {
        SymbolTarget::Ident(n) => n.clone(),
        SymbolTarget::Dc(dc) => format!("dc/{}", format_dc_shorthand(*dc)),
    }
}

fn write_symbol_target(out: &mut String, target: &SymbolTarget) {
    out.push_str(&symbol_target_str(target));
}

fn write_top_decl(
    out: &mut String,
    item: &TopDecl,
    ctx: &mut FormatCtx,
) -> Result<()> {
    match item {
        TopDecl::Struct(s) => {
            write_decl_header_prefix(
                out,
                0,
                &s.comments_before,
                s.is_pub,
                s.pub_dc_syntax,
                s.dc_id,
                None,
            )?;
            write!(out, "struct {}", s.name)?;
            if s.inline_body {
                let mut inline_tail = String::from(" }");
                for fty in &s.fields {
                    write!(inline_tail, " {fty}")?;
                }
                inline_tail.push('.');
                if cur_line_cols(out)
                    .saturating_add(inline_tail.chars().count())
                    <= MAX_STAGEL_LINE_COLS
                {
                    writeln!(out, "{inline_tail}")?;
                    return Ok(());
                }
            }
            writeln!(out)?;
            for fty in &s.fields {
                writeln!(out, "    {fty}.")?;
            }
        }
        TopDecl::Value(v) => {
            let private_kw = if v.is_pub { None } else { Some("const") };
            write_decl_header_prefix(
                out,
                0,
                &v.comments_before,
                v.is_pub,
                v.pub_dc_syntax,
                v.dc_id,
                private_kw,
            )?;
            write!(out, "{}/{}", v.ty, v.name)?;
            if let Some(single) = try_single_line_expr(&v.value, false, ctx)?
                && cur_line_cols(out)
                    .saturating_add(1)
                    .saturating_add(single.chars().count())
                    .saturating_add(1)
                    <= MAX_STAGEL_LINE_COLS
            {
                writeln!(out, " {single}.")?;
            } else {
                writeln!(out)?;
                write_indent(out, 4);
                if write_expr_wrapped(out, &v.value, 4, 1, "", ctx)?
                    == ExprEnd::NeedsDot
                {
                    writeln!(out, ".")?;
                }
            }
        }
        TopDecl::Routine(r) => {
            write_routine(out, r, 0, false, ctx)?;
        }
        TopDecl::Comment(c) => {
            write_comment_line(out, 0, c)?;
        }
        TopDecl::BrandType(b) => {
            write_decl_header_prefix(
                out,
                0,
                &b.comments_before,
                b.is_pub,
                b.pub_dc_syntax,
                b.dc_id,
                None,
            )?;
            let kw = if b.is_opaque { "type" } else { "brand" };
            writeln!(out, "{kw} {}/{}.", b.inner_ty, b.name)?;
        }
        TopDecl::NamedStruct(s) => {
            write_decl_header_prefix(
                out,
                0,
                &s.comments_before,
                s.is_pub,
                s.pub_dc_syntax,
                s.dc_id,
                None,
            )?;
            write!(out, "struct {}", s.name)?;
            let has_field_comments =
                s.fields.iter().any(|f| !f.comments_before.is_empty());
            if s.inline_body && !has_field_comments {
                let mut inline_tail = String::from(" }");
                for f in &s.fields {
                    write!(inline_tail, " {}/{}", f.ty, f.name)?;
                }
                inline_tail.push('.');
                if cur_line_cols(out)
                    .saturating_add(inline_tail.chars().count())
                    <= MAX_STAGEL_LINE_COLS
                {
                    writeln!(out, "{inline_tail}")?;
                    return Ok(());
                }
            }
            writeln!(out)?;
            for f in &s.fields {
                for c in &f.comments_before {
                    write_comment_line(out, 4, c)?;
                }
                writeln!(out, "    {}/{}.", f.ty, f.name)?;
            }
        }
        TopDecl::Enum(e) => {
            write_decl_header_prefix(
                out,
                0,
                &e.comments_before,
                e.is_pub,
                e.pub_dc_syntax,
                e.dc_id,
                None,
            )?;
            write!(out, "enum {}", e.name)?;
            let has_var_comments =
                e.variants.iter().any(|v| !v.comments_before.is_empty());
            if e.variants.is_empty() {
                writeln!(out, " }}.")?;
                return Ok(());
            }
            if e.inline_body && !has_var_comments {
                let mut inline_tail = String::from(" }");
                for v in &e.variants {
                    match &v.payload {
                        Some(ty) => write!(inline_tail, " {ty}/{}", v.name)?,
                        None => write!(inline_tail, " {}", v.name)?,
                    }
                }
                inline_tail.push('.');
                if cur_line_cols(out)
                    .saturating_add(inline_tail.chars().count())
                    <= MAX_STAGEL_LINE_COLS
                {
                    writeln!(out, "{inline_tail}")?;
                    return Ok(());
                }
            }
            writeln!(out)?;
            for v in &e.variants {
                for c in &v.comments_before {
                    write_comment_line(out, 4, c)?;
                }
                match &v.payload {
                    Some(ty) => writeln!(out, "    {ty}/{}.", v.name)?,
                    None => writeln!(out, "    {}.", v.name)?,
                }
            }
        }
    }
    Ok(())
}

fn write_branch_as_indented_stmts(
    out: &mut String,
    branch: &Expr,
    branch_indent: usize,
    ctx: &mut FormatCtx,
) -> Result<()> {
    if let Expr::Block { stmts, .. } = branch {
        if stmts.is_empty() {
            write_indent(out, branch_indent);
            writeln!(out, "nop.")?;
        } else {
            write_block_items(out, stmts, branch_indent, ctx)?;
        }
        return Ok(());
    }
    write_indent(out, branch_indent);
    if write_expr_wrapped(out, branch, branch_indent, 1, "", ctx)?
        == ExprEnd::NeedsDot
    {
        writeln!(out, ".")?;
    }
    Ok(())
}

fn write_block_items(
    out: &mut String,
    stmts: &[BlockItem],
    inner_indent: usize,
    ctx: &mut FormatCtx,
) -> Result<()> {
    for item in stmts {
        match item {
            BlockItem::Comment(c) => {
                write_comment_line(out, inner_indent, c)?;
            }
            BlockItem::Expr(Expr::RoutineDecl(nested)) => {
                write_routine(out, nested, inner_indent, true, ctx)?;
            }
            BlockItem::Expr(Expr::Block {
                stmts: nested_stmts,
                ..
            }) => {
                if nested_stmts.is_empty() {
                    write_indent(out, inner_indent);
                    writeln!(out, "nop.")?;
                } else {
                    write_block_items(out, nested_stmts, inner_indent, ctx)?;
                }
            }
            BlockItem::Expr(Expr::InlineCall {
                routine,
                args,
                span,
            }) if ctx.dialect == StageDialect::StageL3 => {
                let desugared =
                    build_sl3_desugared_inline_call_items(routine, args, *span, ctx);
                write_block_items(out, &desugared, inner_indent, ctx)?;
            }
            BlockItem::Expr(e) => {
                write_indent(out, inner_indent);
                if write_expr_wrapped(out, e, inner_indent, 1, "", ctx)?
                    == ExprEnd::NeedsDot
                {
                    writeln!(out, ".")?;
                }
            }
        }
    }
    Ok(())
}

fn write_routine_params_wrapped(
    out: &mut String,
    params: &[Param],
    cont_indent: usize,
) -> Result<()> {
    for p in params {
        let p_str = format!("{}/{}", p.ty, p.name);
        let p_cols = p_str.chars().count();
        if cur_line_cols(out)
            .saturating_add(1)
            .saturating_add(p_cols)
            <= MAX_STAGEL_LINE_COLS
        {
            out.push(' ');
            out.push_str(&p_str);
        } else {
            out.push('\n');
            write_indent(out, cont_indent);
            out.push_str(&p_str);
        }
    }
    Ok(())
}

fn write_anon_routine(
    out: &mut String,
    r: &AnonRoutine,
    args: &[Expr],
    indent: usize,
    trailing_cols: usize,
    qmarks: &str,
    ctx: &mut FormatCtx,
) -> Result<ExprEnd> {
    let ret_str = r.return_type.to_string();
    let base_indent = active_line_indent(out, indent);
    let close_indent = base_indent.saturating_add(4);
    let body_indent = base_indent.saturating_add(8);

    if !matches!(r.body, Expr::Block { .. })
        && let Some(single_body) = try_single_line_expr(&r.body, true, ctx)?
    {
        let mut single = format!("v/{ret_str}{qmarks}");
        for p in &r.params {
            write!(single, " {}/{}", p.ty, p.name)?;
        }
        write!(single, " }} {single_body} }}")?;
        let mut args_all_single = true;
        for (idx, arg) in args.iter().enumerate() {
            let is_last = idx.saturating_add(1) == args.len();
            if let Some(sa) = try_single_line_expr(arg, !is_last, ctx)? {
                write!(single, " {sa}")?;
            } else {
                args_all_single = false;
                break;
            }
        }
        if args_all_single
            && cur_line_cols(out)
                .saturating_add(single.chars().count())
                .saturating_add(trailing_cols)
                <= MAX_STAGEL_LINE_COLS
        {
            out.push_str(&single);
            return Ok(ExprEnd::NeedsDot);
        }
    }

    write!(out, "v/{ret_str}{qmarks}")?;
    write_routine_params_wrapped(out, &r.params, close_indent)?;
    if cur_line_cols(out).saturating_add(2) <= MAX_STAGEL_LINE_COLS {
        out.push_str(" }\n");
    } else {
        out.push('\n');
        write_indent(out, close_indent);
        out.push_str("}\n");
    }

    write_branch_as_indented_stmts(out, &r.body, body_indent, ctx)?;
    write_indent(out, close_indent);
    out.push('}');

    let mut last_end = ExprEnd::NeedsDot;
    for (idx, arg) in args.iter().enumerate() {
        let is_last = idx.saturating_add(1) == args.len();
        let arg_trailing = if is_last { trailing_cols } else { 0 };
        if last_end == ExprEnd::NeedsDot
            && let Some(sa) = try_single_line_expr(arg, !is_last, ctx)?
            && cur_line_cols(out)
                .saturating_add(1)
                .saturating_add(sa.chars().count())
                .saturating_add(arg_trailing)
                <= MAX_STAGEL_LINE_COLS
        {
            out.push(' ');
            out.push_str(&sa);
            last_end = ExprEnd::NeedsDot;
        } else {
            if last_end == ExprEnd::NeedsDot {
                out.push('\n');
            }
            write_indent(out, close_indent);
            last_end =
                write_expr_wrapped(out, arg, close_indent, arg_trailing, "", ctx)?;
        }
    }
    Ok(last_end)
}

fn write_routine(
    out: &mut String,
    r: &RoutineDecl,
    indent: usize,
    is_nested: bool,
    ctx: &mut FormatCtx,
) -> Result<()> {
    let private_kw = if is_nested { Some("const") } else { None };
    write_decl_header_prefix(
        out,
        indent,
        &r.comments_before,
        r.is_pub,
        r.pub_dc_syntax,
        r.dc_id,
        private_kw,
    )?;
    write!(out, "v/{}/{}", r.return_type, r.name)?;

    if r.tests.is_empty()
        && r.inline_body
        && let Some(single_body) = try_single_line_expr(&r.body, false, ctx)?
    {
        let mut inline_attempt = String::new();
        for p in &r.params {
            write!(inline_attempt, " {}/{}", p.ty, p.name)?;
        }
        write!(inline_attempt, " }} {single_body}.")?;
        if cur_line_cols(out)
            .saturating_add(inline_attempt.chars().count())
            <= MAX_STAGEL_LINE_COLS
        {
            writeln!(out, "{inline_attempt}")?;
            return Ok(());
        }
    }

    let param_cont_indent = indent.saturating_add(8);
    write_routine_params_wrapped(out, &r.params, param_cont_indent)?;
    writeln!(out)?;

    let body_indent = indent.saturating_add(4);
    for tb in &r.tests {
        write_indent(out, body_indent);
        if let Some(label) = &tb.label {
            writeln!(out, "test {label}")?;
        } else {
            writeln!(out, "test")?;
        }
        let case_indent = body_indent.saturating_add(4);
        let cont_indent = case_indent.saturating_add(4);
        for tc in &tb.cases {
            write_indent(out, case_indent);
            write!(out, "in")?;
            if tc.inputs.is_empty() {
                writeln!(out)?;
            } else {
                let mut single_inputs = String::new();
                let mut all_single = true;
                for (idx, inp) in tc.inputs.iter().enumerate() {
                    let is_last = idx.saturating_add(1) == tc.inputs.len();
                    if let Some(si) = try_single_line_expr(inp, !is_last, ctx)? {
                        write!(single_inputs, " {si}")?;
                    } else {
                        all_single = false;
                        break;
                    }
                }
                if all_single
                    && cur_line_cols(out)
                        .saturating_add(single_inputs.chars().count())
                        <= MAX_STAGEL_LINE_COLS
                {
                    writeln!(out, "{single_inputs}")?;
                } else {
                    writeln!(out)?;
                    for inp in &tc.inputs {
                        write_indent(out, cont_indent);
                        if write_expr_wrapped(out, inp, cont_indent, 0, "", ctx)?
                            == ExprEnd::NeedsDot
                        {
                            writeln!(out)?;
                        }
                    }
                }
            }
            match &tc.expected {
                TestExpected::Expr(e) => {
                    write_indent(out, case_indent);
                    write!(out, "out")?;
                    if let Some(se) = try_single_line_expr(e, false, ctx)?
                        && cur_line_cols(out)
                            .saturating_add(1)
                            .saturating_add(se.chars().count())
                            <= MAX_STAGEL_LINE_COLS
                    {
                        writeln!(out, " {se}")?;
                    } else {
                        writeln!(out)?;
                        write_indent(out, cont_indent);
                        if write_expr_wrapped(out, e, cont_indent, 0, "", ctx)?
                            == ExprEnd::NeedsDot
                        {
                            writeln!(out)?;
                        }
                    }
                }
                TestExpected::Fault(_) => {
                    write_indent(out, case_indent);
                    writeln!(out, "out fault")?;
                }
                TestExpected::Void(_) => {
                    write_indent(out, case_indent);
                    writeln!(out, "out")?;
                }
            }
        }
    }

    match &r.body {
        Expr::Block { stmts, .. } if !stmts.is_empty() => {
            write_block_items(out, stmts, body_indent, ctx)?;
        }
        other => {
            write_indent(out, body_indent);
            if write_expr_wrapped(out, other, body_indent, 1, "", ctx)?
                == ExprEnd::NeedsDot
            {
                writeln!(out, ".")?;
            }
        }
    }
    Ok(())
}

fn write_slash_escaped_ascii_or_char(
    out: &mut String,
    ch: char,
    hex_above_7e: bool,
) -> Result<()> {
    match ch {
        '"' => out.push_str("/\""),
        '/' => out.push_str("//"),
        '\0' => out.push_str("/0"),
        '\x07' => out.push_str("/a"),
        '\x08' => out.push_str("/b"),
        '\t' => out.push_str("/t"),
        '\n' => out.push_str("/n"),
        '\x0B' => out.push_str("/v"),
        '\x0C' => out.push_str("/f"),
        '\r' => out.push_str("/r"),
        c if u32::from(c) < 0x20
            || c == '\x7F'
            || (hex_above_7e && u32::from(c) > 0x7E) =>
        {
            write!(out, "/x{:02x}", u32::from(c))?;
        }
        c => out.push(c),
    }
    Ok(())
}

fn render_byte_literal(bytes: &[u8]) -> Result<String> {
    let mut out = String::from("b\"");
    for &b in bytes {
        write_slash_escaped_ascii_or_char(&mut out, char::from(b), true)?;
    }
    out.push('"');
    Ok(out)
}

fn render_dcts_literal(value: &[DcChar]) -> Result<String> {
    let dcts = dc_chars_to_dcts_string(value);
    let mut out = String::from("\"");
    for ch in dcts.chars() {
        write_slash_escaped_ascii_or_char(&mut out, ch, false)?;
    }
    out.push('"');
    Ok(out)
}

fn split_byte_literal_chunks(
    bytes: &[u8],
    chunk_indent: usize,
    last_trailing_cols: usize,
) -> Result<Vec<String>> {
    let mut chunks = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let Some(rem_slice) = bytes.get(pos..) else {
            break;
        };
        let rem_lit = render_byte_literal(rem_slice)?;
        if !chunks.is_empty()
            && chunk_indent
                .saturating_add(rem_lit.chars().count())
                .saturating_add(last_trailing_cols)
                <= MAX_STAGEL_LINE_COLS
        {
            chunks.push(rem_lit);
            break;
        }
        let avail = MAX_STAGEL_LINE_COLS
            .saturating_sub(chunk_indent)
            .max(4);
        let max_end = if chunks.is_empty() {
            bytes.len().saturating_sub(1).max(1)
        } else {
            bytes.len()
        };
        let mut end = pos.saturating_add(1).min(bytes.len());
        while end < max_end {
            let next_end = end.saturating_add(1);
            let Some(cand_slice) = bytes.get(pos..next_end) else {
                break;
            };
            let cand_lit = render_byte_literal(cand_slice)?;
            let tr = if next_end == bytes.len() {
                last_trailing_cols
            } else {
                0
            };
            if cand_lit.chars().count().saturating_add(tr) <= avail {
                end = next_end;
            } else {
                break;
            }
        }
        let slice = bytes
            .get(pos..end)
            .context("Internal byte literal chunk slice out of bounds")?;
        chunks.push(render_byte_literal(slice)?);
        pos = end;
    }
    Ok(chunks)
}

fn split_dcts_literal_chunks(
    units: &[Vec<DcChar>],
    chunk_indent: usize,
    last_trailing_cols: usize,
) -> Result<Vec<String>> {
    let mut chunks = Vec::new();
    let mut pos = 0usize;
    while pos < units.len() {
        let Some(rem_units) = units.get(pos..) else {
            break;
        };
        let rem_chars: Vec<DcChar> =
            rem_units.iter().flat_map(|u| u.iter().copied()).collect();
        let rem_lit = render_dcts_literal(&rem_chars)?;
        if !chunks.is_empty()
            && chunk_indent
                .saturating_add(rem_lit.chars().count())
                .saturating_add(last_trailing_cols)
                <= MAX_STAGEL_LINE_COLS
        {
            chunks.push(rem_lit);
            break;
        }
        let avail = MAX_STAGEL_LINE_COLS
            .saturating_sub(chunk_indent)
            .max(3);
        let max_end = if chunks.is_empty() {
            units.len().saturating_sub(1).max(1)
        } else {
            units.len()
        };
        let Some(first_unit) = units.get(pos) else {
            break;
        };
        let mut chunk_chars = first_unit.clone();
        let mut end = pos.saturating_add(1).min(units.len());
        while end < max_end {
            let Some(next_unit) = units.get(end) else {
                break;
            };
            let prev_len = chunk_chars.len();
            chunk_chars.extend_from_slice(next_unit);
            let cand_lit = render_dcts_literal(&chunk_chars)?;
            let tr = if end.saturating_add(1) == units.len() {
                last_trailing_cols
            } else {
                0
            };
            if cand_lit.chars().count().saturating_add(tr) <= avail {
                end = end.saturating_add(1);
            } else {
                chunk_chars.truncate(prev_len);
                break;
            }
        }
        chunks.push(render_dcts_literal(&chunk_chars)?);
        pos = end;
    }
    Ok(chunks)
}

fn write_byte_literal_wrapped(
    out: &mut String,
    bytes: &[u8],
    indent: usize,
    trailing_cols: usize,
    flat_concat_indent: Option<usize>,
) -> Result<()> {
    let full = render_byte_literal(bytes)?;
    let full_cols = full.chars().count();
    let cur_col = cur_line_cols(out);
    if cur_col.saturating_add(full_cols).saturating_add(trailing_cols)
        <= MAX_STAGEL_LINE_COLS
    {
        out.push_str(&full);
        return Ok(());
    }

    let cont_indent = indent.saturating_add(4);
    if flat_concat_indent.is_none()
        && cur_col > indent
        && cont_indent
            .saturating_add(full_cols)
            .saturating_add(trailing_cols)
            <= MAX_STAGEL_LINE_COLS
    {
        out.push('\n');
        write_indent(out, cont_indent);
        out.push_str(&full);
        return Ok(());
    }

    if bytes.len() <= 1 {
        out.push_str(&full);
        return Ok(());
    }

    if let Some(chain_indent) = flat_concat_indent {
        let chunks =
            split_byte_literal_chunks(bytes, chain_indent, trailing_cols)?;
        for (idx, ch) in chunks.iter().enumerate() {
            if idx > 0 {
                out.push('\n');
                write_indent(out, chain_indent);
            }
            out.push_str(ch);
        }
        return Ok(());
    }

    let c_indent = if cur_col > indent {
        out.push('\n');
        write_indent(out, cont_indent);
        cont_indent
    } else {
        indent
    };
    let elem_indent = c_indent.saturating_add(4);
    out.push_str("concat");
    let chunks = split_byte_literal_chunks(bytes, elem_indent, trailing_cols)?;
    for ch in &chunks {
        out.push('\n');
        write_indent(out, elem_indent);
        out.push_str(ch);
    }
    Ok(())
}

fn write_dcts_literal_wrapped(
    out: &mut String,
    value: &[DcChar],
    indent: usize,
    trailing_cols: usize,
    flat_concat_indent: Option<usize>,
) -> Result<()> {
    let full = render_dcts_literal(value)?;
    let full_cols = full.chars().count();
    let cur_col = cur_line_cols(out);
    if cur_col.saturating_add(full_cols).saturating_add(trailing_cols)
        <= MAX_STAGEL_LINE_COLS
    {
        out.push_str(&full);
        return Ok(());
    }

    let cont_indent = indent.saturating_add(4);
    if flat_concat_indent.is_none()
        && cur_col > indent
        && cont_indent
            .saturating_add(full_cols)
            .saturating_add(trailing_cols)
            <= MAX_STAGEL_LINE_COLS
    {
        out.push('\n');
        write_indent(out, cont_indent);
        out.push_str(&full);
        return Ok(());
    }

    let units = s_atomic_units(value)?;
    if units.len() <= 1 {
        out.push_str(&full);
        return Ok(());
    }

    if let Some(chain_indent) = flat_concat_indent {
        let chunks =
            split_dcts_literal_chunks(&units, chain_indent, trailing_cols)?;
        for (idx, ch) in chunks.iter().enumerate() {
            if idx > 0 {
                out.push('\n');
                write_indent(out, chain_indent);
            }
            out.push_str(ch);
        }
        return Ok(());
    }

    let c_indent = if cur_col > indent {
        out.push('\n');
        write_indent(out, cont_indent);
        cont_indent
    } else {
        indent
    };
    let elem_indent = c_indent.saturating_add(4);
    out.push_str("concat");
    let chunks = split_dcts_literal_chunks(&units, elem_indent, trailing_cols)?;
    for ch in &chunks {
        out.push('\n');
        write_indent(out, elem_indent);
        out.push_str(ch);
    }
    Ok(())
}

/// Attempts to render `expr` onto a single line without newlines. When
/// `close_open_calls` is `true` (because another sibling token follows `expr`
/// on the same line), any open inline parameter lists in `expr` are closed
/// with ` }`.
fn try_single_line_expr(
    expr: &Expr,
    close_open_calls: bool,
    ctx: &FormatCtx,
) -> Result<Option<String>> {
    let mut s = String::new();
    if try_write_single_line_expr(&mut s, expr, "", close_open_calls, ctx)? {
        Ok(Some(s))
    } else {
        Ok(None)
    }
}

fn push_closer_if(out: &mut String, close_open_calls: bool) {
    if close_open_calls {
        out.push_str(" }");
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Exhaustive single-line formatter across all StageL/StageR Expr variants"
)]
fn try_write_single_line_expr(
    out: &mut String,
    expr: &Expr,
    qmarks: &str,
    close_open_calls: bool,
    ctx: &FormatCtx,
) -> Result<bool> {
    match expr {
        Expr::Bool { value, .. } => {
            out.push_str(if *value { "true" } else { "false" });
            out.push_str(qmarks);
            Ok(true)
        }
        Expr::Int { value, .. } => {
            out.push_str(&value.display_literal());
            out.push_str(qmarks);
            Ok(true)
        }
        Expr::Bytes { value, .. } => {
            let lit = render_byte_literal(value)?;
            if lit.chars().count() > MAX_STAGEL_LINE_COLS || !qmarks.is_empty() {
                return Ok(false);
            }
            out.push_str(&lit);
            Ok(true)
        }
        Expr::DctsString { value, .. } => {
            let lit = render_dcts_literal(value)?;
            if lit.chars().count() > MAX_STAGEL_LINE_COLS || !qmarks.is_empty() {
                return Ok(false);
            }
            out.push_str(&lit);
            Ok(true)
        }
        Expr::DcLit { value, .. } => {
            write!(out, "dc:{}{qmarks}", format_dc_shorthand(*value))?;
            Ok(true)
        }
        Expr::List {
            elem_ty, elements, ..
        } => {
            write!(out, "l/{elem_ty}:{qmarks}")?;
            for el in elements {
                out.push(' ');
                if !try_write_single_line_expr(out, el, "", true, ctx)? {
                    return Ok(false);
                }
            }
            out.push_str(" }");
            Ok(true)
        }
        Expr::TupleNew { elements, .. } => {
            write!(out, "tupNew:{qmarks}")?;
            for el in elements {
                out.push(' ');
                if !try_write_single_line_expr(out, el, "", true, ctx)? {
                    return Ok(false);
                }
            }
            out.push_str(" }");
            Ok(true)
        }
        Expr::StructNew { target, fields, .. } => {
            if !qmarks.is_empty() {
                return Ok(false);
            }
            out.push_str("structNew ");
            write_symbol_target(out, target);
            out.push(':');
            for f in fields {
                out.push(' ');
                if !try_write_single_line_expr(out, f, "", true, ctx)? {
                    return Ok(false);
                }
            }
            out.push_str(" }");
            Ok(true)
        }
        Expr::NamedStructNew { target, fields, .. } => {
            if !qmarks.is_empty() {
                return Ok(false);
            }
            out.push_str("structNew ");
            write_symbol_target(out, target);
            out.push(':');
            for (fname, fval, _) in fields {
                write!(out, " {fname} ")?;
                if !try_write_single_line_expr(out, fval, "", true, ctx)? {
                    return Ok(false);
                }
            }
            out.push_str(" }");
            Ok(true)
        }
        Expr::EnumVariant {
            enum_ty,
            variant,
            payload,
            ..
        } => {
            match enum_ty {
                StructTypeRef::Ident(n)
                | StructTypeRef::Canonical { name: n, .. } => {
                    write!(out, "{n}:{variant}{qmarks}")?;
                }
                StructTypeRef::Dc(dc) => {
                    write!(
                        out,
                        "dc/{}:{variant}{qmarks}",
                        format_dc_shorthand(*dc)
                    )?;
                }
            }
            if let Some(p) = payload {
                out.push(' ');
                if !try_write_single_line_expr(
                    out,
                    p,
                    "",
                    close_open_calls,
                    ctx,
                )? {
                    return Ok(false);
                }
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::OptionNone { inner_ty, .. } => {
            write!(out, "option/{inner_ty}:none{qmarks}")?;
            Ok(true)
        }
        Expr::OptionSome {
            inner_ty, value, ..
        } => {
            write!(out, "option/{inner_ty}:some{qmarks} ")?;
            if !try_write_single_line_expr(out, value, "", close_open_calls, ctx)?
            {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::ResultOk { ok_ty, value, .. } => {
            write!(out, "result/{ok_ty}:ok{qmarks} ")?;
            if !try_write_single_line_expr(out, value, "", close_open_calls, ctx)?
            {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::ResultErr { ok_ty, error, .. } => {
            write!(out, "result/{ok_ty}:err{qmarks} ")?;
            if !try_write_single_line_expr(out, error, "", close_open_calls, ctx)?
            {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::ErrorTag { tag, .. } => {
            write!(out, "error:{}{qmarks}", tag.keyword())?;
            Ok(true)
        }
        Expr::Field { base, index, .. } => {
            write!(out, "field{qmarks} ")?;
            if !try_write_single_line_expr(out, base, "", true, ctx)? {
                return Ok(false);
            }
            write!(out, " u32:{index}")?;
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::NamedField { base, field, .. } => {
            write!(out, "field{qmarks} ")?;
            if !try_write_single_line_expr(out, base, "", true, ctx)? {
                return Ok(false);
            }
            write!(out, " {field}")?;
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::With {
            base, index, value, ..
        } => {
            write!(out, "with{qmarks} ")?;
            if !try_write_single_line_expr(out, base, "", true, ctx)? {
                return Ok(false);
            }
            write!(out, " u32:{index} ")?;
            if !try_write_single_line_expr(out, value, "", close_open_calls, ctx)?
            {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::NamedWith {
            base, field, value, ..
        } => {
            write!(out, "with{qmarks} ")?;
            if !try_write_single_line_expr(out, base, "", true, ctx)? {
                return Ok(false);
            }
            write!(out, " {field} ")?;
            if !try_write_single_line_expr(out, value, "", close_open_calls, ctx)?
            {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::BufNew {
            elem_ty, capacity, ..
        } => {
            write!(out, "bufNew{qmarks} {elem_ty} ")?;
            if !try_write_single_line_expr(
                out,
                capacity,
                "",
                close_open_calls,
                ctx,
            )? {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::ValueRef { ty, target, .. } => {
            if let Some(t) = ty {
                write!(out, "{t}/")?;
            } else {
                out.push('/');
            }
            write_symbol_target(out, target);
            out.push_str(qmarks);
            Ok(true)
        }
        Expr::Let { ty, name, init, .. } => {
            if !qmarks.is_empty() {
                return Ok(false);
            }
            write!(out, "let {ty}/{name}")?;
            if let Some(e) = init {
                out.push(' ');
                if !try_write_single_line_expr(
                    out,
                    e,
                    "",
                    close_open_calls,
                    ctx,
                )? {
                    return Ok(false);
                }
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Const {
            ty, name, value, ..
        } => {
            if !qmarks.is_empty() {
                return Ok(false);
            }
            write!(out, "const {ty}/{name} ")?;
            if !try_write_single_line_expr(
                out,
                value,
                "",
                close_open_calls,
                ctx,
            )? {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Set {
            ty, name, value, ..
        } => {
            if !qmarks.is_empty() {
                return Ok(false);
            }
            match ty {
                Some(t) => write!(out, "set {t}/{name} ")?,
                None => write!(out, "set /{name} ")?,
            }
            if !try_write_single_line_expr(
                out,
                value,
                "",
                close_open_calls,
                ctx,
            )? {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::RoutineDecl(_) => Ok(false),
        Expr::AnonRoutine(r) => {
            let ret_str = r.return_type.to_string();
            if matches!(r.body, Expr::Block { .. }) {
                return Ok(false);
            }
            write!(out, "v/{ret_str}{qmarks}")?;
            for p in &r.params {
                write!(out, " {}/{}", p.ty, p.name)?;
            }
            out.push_str(" } ");
            if !try_write_single_line_expr(out, &r.body, "", true, ctx)? {
                return Ok(false);
            }
            out.push_str(" }");
            Ok(true)
        }
        Expr::InlineCall { routine, args, .. } => {
            if ctx.dialect == StageDialect::StageL3 {
                return Ok(false);
            }
            if !try_write_single_line_expr(
                out,
                &Expr::AnonRoutine(routine.clone()),
                qmarks,
                false,
                ctx,
            )? {
                return Ok(false);
            }
            for (idx, arg) in args.iter().enumerate() {
                let is_last = idx.saturating_add(1) == args.len();
                let child_close = if is_last { close_open_calls } else { true };
                out.push(' ');
                if !try_write_single_line_expr(out, arg, "", child_close, ctx)? {
                    return Ok(false);
                }
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Call { target, args, .. } => {
            if let SymbolTarget::Dc(dc) = target
                && is_enclosing_routine_token_dc(ctx.resolver, *dc)
            {
                out.push_str("rec");
            } else {
                write_symbol_target(out, target);
            }
            out.push_str(qmarks);
            for (idx, arg) in args.iter().enumerate() {
                let is_last = idx.saturating_add(1) == args.len();
                let child_close = if is_last { close_open_calls } else { true };
                out.push(' ');
                if !try_write_single_line_expr(out, arg, "", child_close, ctx)? {
                    return Ok(false);
                }
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Block { stmts, .. } => {
            if stmts.is_empty() && qmarks.is_empty() {
                out.push_str("nop");
                return Ok(true);
            }
            if stmts.len() == 1
                && qmarks.is_empty()
                && let Some(BlockItem::Expr(e)) = stmts.first()
                && !matches!(
                    e,
                    Expr::Let { .. } | Expr::Const { .. } | Expr::RoutineDecl(_)
                )
            {
                return try_write_single_line_expr(
                    out,
                    e,
                    "",
                    close_open_calls,
                    ctx,
                );
            }
            Ok(false)
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            if is_control_flow_or_block(cond)
                || is_control_flow_or_block(then_branch)
                || is_control_flow_or_block(else_branch)
            {
                return Ok(false);
            }
            write!(out, "if{qmarks} ")?;
            if !try_write_single_line_expr(out, cond, "", true, ctx)? {
                return Ok(false);
            }
            out.push(' ');
            if is_empty_or_nop(else_branch) {
                if !try_write_single_line_expr(
                    out,
                    then_branch,
                    "",
                    close_open_calls,
                    ctx,
                )? {
                    return Ok(false);
                }
            } else {
                if !try_write_single_line_expr(
                    out,
                    then_branch,
                    "",
                    true,
                    ctx,
                )? {
                    return Ok(false);
                }
                out.push(' ');
                if !try_write_single_line_expr(
                    out,
                    else_branch,
                    "",
                    close_open_calls,
                    ctx,
                )? {
                    return Ok(false);
                }
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::While { .. } | Expr::ForEach { .. } => Ok(false),
        Expr::Break { .. } => {
            write!(out, "break{qmarks}")?;
            Ok(true)
        }
        Expr::Continue { .. } => {
            write!(out, "continue{qmarks}")?;
            Ok(true)
        }
        Expr::Return { value, .. } => {
            write!(out, "return{qmarks}")?;
            if let Some(e) = value {
                out.push(' ');
                if !try_write_single_line_expr(
                    out,
                    e,
                    "",
                    close_open_calls,
                    ctx,
                )? {
                    return Ok(false);
                }
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Fault { .. } => {
            write!(out, "fault{qmarks}")?;
            Ok(true)
        }
        Expr::Nop { .. } => {
            write!(out, "nop{qmarks}")?;
            Ok(true)
        }
        Expr::Unary { op, operand, .. } => {
            write!(out, "{}{qmarks} ", op.keyword())?;
            if !try_write_single_line_expr(
                out,
                operand,
                "",
                close_open_calls,
                ctx,
            )? {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Binary {
            op, left, right, ..
        } if is_associative_chain_op(*op) => {
            let terms = collect_associative_terms(*op, left, right);
            write!(out, "{}{qmarks}", op.keyword())?;
            for (idx, term) in terms.iter().enumerate() {
                let is_last = idx.saturating_add(1) == terms.len();
                let child_close = if is_last { close_open_calls } else { true };
                out.push(' ');
                if !try_write_single_line_expr(out, term, "", child_close, ctx)? {
                    return Ok(false);
                }
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Binary {
            op, left, right, ..
        } => {
            write!(out, "{}{qmarks} ", op.keyword())?;
            if !try_write_single_line_expr(out, left, "", true, ctx)? {
                return Ok(false);
            }
            out.push(' ');
            if !try_write_single_line_expr(
                out,
                right,
                "",
                close_open_calls,
                ctx,
            )? {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Ternary {
            op,
            first,
            second,
            third,
            ..
        } => {
            write!(out, "{}{qmarks} ", op.keyword())?;
            if !try_write_single_line_expr(out, first, "", true, ctx)? {
                return Ok(false);
            }
            out.push(' ');
            if !try_write_single_line_expr(out, second, "", true, ctx)? {
                return Ok(false);
            }
            out.push(' ');
            if !try_write_single_line_expr(
                out,
                third,
                "",
                close_open_calls,
                ctx,
            )? {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Conv {
            expr, target_ty, ..
        } => {
            write!(out, "conv{qmarks} ")?;
            if !try_write_single_line_expr(out, expr, "", true, ctx)? {
                return Ok(false);
            }
            write!(out, " {target_ty}")?;
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Bitcast {
            expr, target_ty, ..
        } => {
            write!(out, "bitcast{qmarks} ")?;
            if !try_write_single_line_expr(out, expr, "", true, ctx)? {
                return Ok(false);
            }
            write!(out, " {target_ty}")?;
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::WrapNominal {
            expr, target_ty, ..
        } => {
            write!(out, "wrap{qmarks} ")?;
            if !try_write_single_line_expr(out, expr, "", true, ctx)? {
                return Ok(false);
            }
            write!(out, " {target_ty}")?;
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::UnwrapNominal { expr, .. } => {
            write!(out, "unwrap{qmarks} ")?;
            if !try_write_single_line_expr(
                out,
                expr,
                "",
                close_open_calls,
                ctx,
            )? {
                return Ok(false);
            }
            push_closer_if(out, close_open_calls);
            Ok(true)
        }
        Expr::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            if !arms.is_empty() || fallback.is_some() {
                return Ok(false);
            }
            write!(out, "match{qmarks} ")?;
            if !try_write_single_line_expr(out, scrutinee, "", true, ctx)? {
                return Ok(false);
            }
            out.push_str(" }");
            Ok(true)
        }
        Expr::Propagate { expr: inner, .. } => {
            let mut combined = String::from("?");
            combined.push_str(qmarks);
            try_write_single_line_expr(
                out,
                inner,
                &combined,
                close_open_calls,
                ctx,
            )
        }
    }
}

fn build_sl3_desugared_inline_call_items(
    routine: &AnonRoutine,
    args: &[Expr],
    span: super::super::ast::Span,
    ctx: &mut FormatCtx,
) -> Vec<BlockItem> {
    let idx = ctx.anon_counter;
    ctx.anon_counter = ctx.anon_counter.saturating_add(1);
    let synth_name = format!("__sl3_anon_{idx}");
    let synth_decl = RoutineDecl {
        is_pub: false,
        pub_dc_syntax: false,
        dc_id: None,
        return_type: routine.return_type.clone(),
        name: synth_name.clone(),
        params: routine.params.clone(),
        tests: Vec::new(),
        inline_body: !matches!(routine.body, Expr::Block { .. }),
        body: routine.body.clone(),
        comments_before: Vec::new(),
        span,
    };
    let synth_call = Expr::Call {
        target: SymbolTarget::Ident(synth_name),
        args: args.to_vec(),
        span,
    };
    vec![
        BlockItem::Expr(Expr::RoutineDecl(Box::new(synth_decl))),
        BlockItem::Expr(synth_call),
    ]
}

fn write_prefix_call_wrapped(
    out: &mut String,
    head: &str,
    operands: &[CallOperand<'_>],
    indent: usize,
    trailing_cols: usize,
    ctx: &mut FormatCtx,
) -> Result<ExprEnd> {
    let call_indent = if cur_line_cols(out) > indent {
        let next = indent.saturating_add(4);
        out.push('\n');
        write_indent(out, next);
        next
    } else {
        indent
    };
    let cont_indent = call_indent.saturating_add(4);
    out.push_str(head);

    if operands.is_empty() {
        return Ok(ExprEnd::NeedsDot);
    }

    let mut on_head_line = true;
    let mut prev_end = ExprEnd::NeedsDot;

    for (idx, op) in operands.iter().enumerate() {
        let is_last = idx.saturating_add(1) == operands.len();
        let next_raw_reserve = if !is_last
            && let Some(CallOperand::Raw(r)) = operands.get(idx.saturating_add(1))
        {
            let tail_tr = if idx.saturating_add(2) == operands.len() {
                trailing_cols
            } else {
                0
            };
            1usize.saturating_add(r.chars().count()).saturating_add(tail_tr)
        } else {
            0
        };
        let op_trailing = if is_last {
            trailing_cols
        } else {
            next_raw_reserve
        };

        match op {
            CallOperand::Raw(raw_tok) => {
                let raw_cols = raw_tok.chars().count();
                let tr = if is_last { trailing_cols } else { 0 };
                if prev_end == ExprEnd::NeedsDot
                    && cur_line_cols(out)
                        .saturating_add(1)
                        .saturating_add(raw_cols)
                        .saturating_add(tr)
                        <= MAX_STAGEL_LINE_COLS
                {
                    out.push(' ');
                    out.push_str(raw_tok);
                } else {
                    if prev_end == ExprEnd::NeedsDot {
                        out.push('\n');
                    }
                    write_indent(out, cont_indent);
                    out.push_str(raw_tok);
                    on_head_line = false;
                }
                prev_end = ExprEnd::NeedsDot;
            }
            CallOperand::Expr(arg) => {
                if on_head_line
                    && idx == 0
                    && is_atomic_expr(arg)
                    && let Some(sa) = try_single_line_expr(arg, false, ctx)?
                    && cur_line_cols(out)
                        .saturating_add(1)
                        .saturating_add(sa.chars().count())
                        .saturating_add(op_trailing)
                        <= MAX_STAGEL_LINE_COLS
                {
                    out.push(' ');
                    out.push_str(&sa);
                    prev_end = ExprEnd::NeedsDot;
                    continue;
                }
                if prev_end == ExprEnd::NeedsDot {
                    out.push('\n');
                }
                write_indent(out, cont_indent);
                on_head_line = false;
                prev_end = write_expr_wrapped(
                    out,
                    arg,
                    cont_indent,
                    op_trailing,
                    "",
                    ctx,
                )?;
            }
        }
    }
    Ok(prev_end)
}

fn write_associative_chain_wrapped(
    out: &mut String,
    op: BinaryOp,
    left: &Expr,
    right: &Expr,
    indent: usize,
    trailing_cols: usize,
    qmarks: &str,
    ctx: &mut FormatCtx,
) -> Result<ExprEnd> {
    let terms = collect_associative_terms(op, left, right);
    let head = format!("{}{qmarks}", op.keyword());
    let op_indent = if cur_line_cols(out) > indent {
        let next = indent.saturating_add(4);
        out.push('\n');
        write_indent(out, next);
        next
    } else {
        indent
    };
    let chain_indent = op_indent.saturating_add(4);
    out.push_str(&head);

    let mut prev_end = ExprEnd::NeedsDot;
    for (idx, &term) in terms.iter().enumerate() {
        let is_last = idx.saturating_add(1) == terms.len();
        let tr = if is_last { trailing_cols } else { 0 };
        if prev_end == ExprEnd::NeedsDot {
            out.push('\n');
        }
        write_indent(out, chain_indent);
        if op == BinaryOp::Concat
            && let Expr::Bytes { value, .. } = term
        {
            write_byte_literal_wrapped(
                out,
                value,
                chain_indent,
                tr,
                Some(chain_indent),
            )?;
            prev_end = ExprEnd::NeedsDot;
        } else if op == BinaryOp::Concat
            && let Expr::DctsString { value, .. } = term
        {
            write_dcts_literal_wrapped(
                out,
                value,
                chain_indent,
                tr,
                Some(chain_indent),
            )?;
            prev_end = ExprEnd::NeedsDot;
        } else {
            prev_end =
                write_expr_wrapped(out, term, chain_indent, tr, "", ctx)?;
        }
    }
    Ok(prev_end)
}

fn write_delimited_seq_wrapped(
    out: &mut String,
    opener: &str,
    elements: &[Expr],
    indent: usize,
    ctx: &mut FormatCtx,
) -> Result<()> {
    let box_indent = if cur_line_cols(out) > indent
        && cur_line_cols(out).saturating_add(opener.chars().count())
            > MAX_STAGEL_LINE_COLS
    {
        let next = indent.saturating_add(4);
        out.push('\n');
        write_indent(out, next);
        next
    } else {
        indent
    };
    out.push_str(opener);
    if elements.is_empty() {
        if cur_line_cols(out).saturating_add(2) <= MAX_STAGEL_LINE_COLS {
            out.push_str(" }");
        } else {
            out.push('\n');
            write_indent(out, box_indent);
            out.push('}');
        }
        return Ok(());
    }

    let elem_indent = box_indent.saturating_add(4);
    let mut on_elem_line = false;
    let mut prev_end = ExprEnd::NeedsDot;
    for el in elements {
        let can_pack_same_line =
            on_elem_line && !opens_inline_arglist(el) && prev_end == ExprEnd::NeedsDot;
        if let Some(se) = try_single_line_expr(el, false, ctx)? {
            let se_cols = se.chars().count();
            if can_pack_same_line
                && cur_line_cols(out)
                    .saturating_add(1)
                    .saturating_add(se_cols)
                    <= MAX_STAGEL_LINE_COLS
            {
                out.push(' ');
                out.push_str(&se);
                on_elem_line = !opens_inline_arglist(el);
                prev_end = ExprEnd::NeedsDot;
                continue;
            }
            if elem_indent.saturating_add(se_cols) <= MAX_STAGEL_LINE_COLS {
                if prev_end == ExprEnd::NeedsDot {
                    out.push('\n');
                }
                write_indent(out, elem_indent);
                out.push_str(&se);
                on_elem_line = !opens_inline_arglist(el);
                prev_end = ExprEnd::NeedsDot;
                continue;
            }
        }
        if prev_end == ExprEnd::NeedsDot {
            out.push('\n');
        }
        write_indent(out, elem_indent);
        prev_end = write_expr_wrapped(out, el, elem_indent, 0, "", ctx)?;
        on_elem_line = false;
    }
    if prev_end == ExprEnd::NeedsDot {
        out.push('\n');
    }
    write_indent(out, box_indent);
    out.push('}');
    Ok(())
}

fn write_header_expr_wrapped(
    out: &mut String,
    expr: &Expr,
    header_indent: usize,
    ctx: &mut FormatCtx,
) -> Result<()> {
    if let Some(sc) = try_single_line_expr(expr, false, ctx)?
        && cur_line_cols(out)
            .saturating_add(1)
            .saturating_add(sc.chars().count())
            <= MAX_STAGEL_LINE_COLS
    {
        out.push(' ');
        out.push_str(&sc);
        out.push('\n');
        return Ok(());
    }

    let cont_indent = header_indent.saturating_add(8);
    if let Expr::Binary {
        op, left, right, ..
    } = expr
        && matches!(op, BinaryOp::And | BinaryOp::Or)
    {
        let kw = op.keyword();
        if cur_line_cols(out)
            .saturating_add(1)
            .saturating_add(kw.chars().count())
            <= MAX_STAGEL_LINE_COLS
        {
            out.push(' ');
            out.push_str(kw);
            let terms = collect_associative_terms(*op, left, right);
            let mut prev_end = ExprEnd::NeedsDot;
            for term in terms {
                if prev_end == ExprEnd::NeedsDot {
                    out.push('\n');
                }
                write_indent(out, cont_indent);
                prev_end =
                    write_expr_wrapped(out, term, cont_indent, 0, "", ctx)?;
            }
            if prev_end == ExprEnd::NeedsDot {
                out.push('\n');
            }
            return Ok(());
        }
    }

    out.push('\n');
    write_indent(out, cont_indent);
    if write_expr_wrapped(out, expr, cont_indent, 0, "", ctx)?
        == ExprEnd::NeedsDot
    {
        out.push('\n');
    }
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Exhaustive AST pretty-printer across all StageL 3 and StageR 3 expression forms"
)]
fn write_expr_wrapped(
    out: &mut String,
    expr: &Expr,
    indent: usize,
    trailing_cols: usize,
    qmarks: &str,
    ctx: &mut FormatCtx,
) -> Result<ExprEnd> {
    let mut single_try = String::new();
    if try_write_single_line_expr(&mut single_try, expr, qmarks, false, ctx)? {
        let single_cols = single_try.chars().count();
        let cur_col = cur_line_cols(out);
        if cur_col
            .saturating_add(single_cols)
            .saturating_add(trailing_cols)
            <= MAX_STAGEL_LINE_COLS
        {
            out.push_str(&single_try);
            return Ok(ExprEnd::NeedsDot);
        }
        if cur_col > indent && is_atomic_expr(expr) {
            let cont = indent.saturating_add(4);
            out.push('\n');
            write_indent(out, cont);
            out.push_str(&single_try);
            return Ok(ExprEnd::NeedsDot);
        }
    }

    match expr {
        Expr::Propagate { expr: inner, .. } => {
            let mut combined = String::from("?");
            combined.push_str(qmarks);
            write_expr_wrapped(
                out,
                inner,
                indent,
                trailing_cols,
                &combined,
                ctx,
            )
        }
        Expr::Bool { value, .. } => {
            out.push_str(if *value { "true" } else { "false" });
            out.push_str(qmarks);
            Ok(ExprEnd::NeedsDot)
        }
        Expr::Int { value, .. } => {
            out.push_str(&value.display_literal());
            out.push_str(qmarks);
            Ok(ExprEnd::NeedsDot)
        }
        Expr::Bytes { value, .. } => {
            write_byte_literal_wrapped(out, value, indent, trailing_cols, None)?;
            out.push_str(qmarks);
            Ok(ExprEnd::NeedsDot)
        }
        Expr::DctsString { value, .. } => {
            write_dcts_literal_wrapped(out, value, indent, trailing_cols, None)?;
            out.push_str(qmarks);
            Ok(ExprEnd::NeedsDot)
        }
        Expr::DcLit { value, .. } => {
            write!(out, "dc:{}{qmarks}", format_dc_shorthand(*value))?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::ErrorTag { tag, .. } => {
            write!(out, "error:{}{qmarks}", tag.keyword())?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::OptionNone { inner_ty, .. } => {
            write!(out, "option/{inner_ty}:none{qmarks}")?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::ValueRef { ty, target, .. } => {
            if let Some(t) = ty {
                write!(out, "{t}/")?;
            } else {
                out.push('/');
            }
            write_symbol_target(out, target);
            out.push_str(qmarks);
            Ok(ExprEnd::NeedsDot)
        }
        Expr::Break { .. } => {
            write!(out, "break{qmarks}")?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::Continue { .. } => {
            write!(out, "continue{qmarks}")?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::Fault { .. } => {
            write!(out, "fault{qmarks}")?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::Nop { .. } => {
            write!(out, "nop{qmarks}")?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::RoutineDecl(r) => {
            write_routine(out, r, indent, true, ctx)?;
            Ok(ExprEnd::EndedBlockWithNewline)
        }
        Expr::AnonRoutine(r) => {
            write_anon_routine(out, r, &[], indent, trailing_cols, qmarks, ctx)
        }
        Expr::InlineCall {
            routine,
            args,
            span,
        } => {
            if ctx.dialect == StageDialect::StageL3 {
                let items =
                    build_sl3_desugared_inline_call_items(routine, args, *span, ctx);
                let block_indent = if cur_line_cols(out) > indent {
                    let next = indent.saturating_add(4);
                    out.push('\n');
                    next
                } else {
                    indent
                };
                for (idx, item) in items.iter().enumerate() {
                    if idx > 0 || cur_line_cols(out) == 0 {
                        // write_block_items handles indent per line
                    }
                    let _ = item;
                }
                if cur_line_cols(out) == block_indent {
                    // Trim pre-written indent on current line so write_block_items indents cleanly.
                    out.truncate(out.len().saturating_sub(block_indent));
                }
                write_block_items(out, &items, block_indent, ctx)?;
                Ok(ExprEnd::EndedBlockWithNewline)
            } else {
                write_anon_routine(
                    out,
                    routine,
                    args,
                    indent,
                    trailing_cols,
                    qmarks,
                    ctx,
                )
            }
        }
        Expr::List {
            elem_ty, elements, ..
        } => {
            let opener = format!("l/{elem_ty}:{qmarks}");
            write_delimited_seq_wrapped(out, &opener, elements, indent, ctx)?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::TupleNew { elements, .. } => {
            let opener = format!("tupNew:{qmarks}");
            write_delimited_seq_wrapped(out, &opener, elements, indent, ctx)?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::StructNew { target, fields, .. } => {
            let opener =
                format!("structNew {}:{qmarks}", symbol_target_str(target));
            write_delimited_seq_wrapped(out, &opener, fields, indent, ctx)?;
            Ok(ExprEnd::NeedsDot)
        }
        Expr::NamedStructNew { target, fields, .. } => {
            let opener =
                format!("structNew {}:{qmarks}", symbol_target_str(target));
            let box_indent = if cur_line_cols(out) > indent
                && cur_line_cols(out).saturating_add(opener.chars().count())
                    > MAX_STAGEL_LINE_COLS
            {
                let next = indent.saturating_add(4);
                out.push('\n');
                write_indent(out, next);
                next
            } else {
                indent
            };
            out.push_str(&opener);
            let field_indent = box_indent.saturating_add(4);
            let mut prev_end = ExprEnd::NeedsDot;
            for (fname, fval, _) in fields {
                if prev_end == ExprEnd::NeedsDot {
                    out.push('\n');
                }
                write_indent(out, field_indent);
                out.push_str(fname);
                if let Some(sv) = try_single_line_expr(fval, false, ctx)?
                    && cur_line_cols(out)
                        .saturating_add(1)
                        .saturating_add(sv.chars().count())
                        <= MAX_STAGEL_LINE_COLS
                {
                    out.push(' ');
                    out.push_str(&sv);
                    prev_end = ExprEnd::NeedsDot;
                } else {
                    let val_indent = field_indent.saturating_add(4);
                    out.push('\n');
                    write_indent(out, val_indent);
                    prev_end =
                        write_expr_wrapped(out, fval, val_indent, 0, "", ctx)?;
                }
            }
            if prev_end == ExprEnd::NeedsDot {
                out.push('\n');
            }
            write_indent(out, box_indent);
            out.push('}');
            Ok(ExprEnd::NeedsDot)
        }
        Expr::Let { ty, name, init, .. } => {
            write!(out, "let {ty}/{name}")?;
            let Some(e) = init else {
                return Ok(ExprEnd::NeedsDot);
            };
            let val_indent = indent.saturating_add(4);
            if let Expr::Block { stmts, .. } = e.as_ref()
                && !stmts.is_empty()
            {
                out.push('\n');
                write_block_items(out, stmts, val_indent, ctx)?;
                return Ok(ExprEnd::EndedBlockWithNewline);
            }
            out.push('\n');
            write_indent(out, val_indent);
            write_expr_wrapped(out, e, val_indent, trailing_cols, "", ctx)
        }
        Expr::Const {
            ty, name, value, ..
        } => {
            write!(out, "const {ty}/{name}")?;
            let val_indent = indent.saturating_add(4);
            if let Expr::Block { stmts, .. } = value.as_ref()
                && !stmts.is_empty()
            {
                out.push('\n');
                write_block_items(out, stmts, val_indent, ctx)?;
                return Ok(ExprEnd::EndedBlockWithNewline);
            }
            out.push('\n');
            write_indent(out, val_indent);
            write_expr_wrapped(out, value, val_indent, trailing_cols, "", ctx)
        }
        Expr::Set {
            ty, name, value, ..
        } => {
            match ty {
                Some(t) => write!(out, "set {t}/{name}")?,
                None => write!(out, "set /{name}")?,
            }
            let val_indent = indent.saturating_add(4);
            if let Expr::Block { stmts, .. } = value.as_ref()
                && !stmts.is_empty()
            {
                out.push('\n');
                write_block_items(out, stmts, val_indent, ctx)?;
                return Ok(ExprEnd::EndedBlockWithNewline);
            }
            out.push('\n');
            write_indent(out, val_indent);
            write_expr_wrapped(out, value, val_indent, trailing_cols, "", ctx)
        }
        Expr::Block { stmts, span } => {
            if stmts.is_empty() {
                out.push_str("nop");
                out.push_str(qmarks);
                return Ok(ExprEnd::NeedsDot);
            }
            if !qmarks.is_empty() && ctx.dialect == StageDialect::StageR3 {
                // Propagated multi-statement value block in StageR 3 lowers cleanly
                // to a 0-arg inline routine call `v/*? } ... }` without `do`.
                let synth_anon = AnonRoutine {
                    return_type: StageLType::Void,
                    params: Vec::new(),
                    body: Expr::Block {
                        stmts: stmts.clone(),
                        span: *span,
                    },
                    span: *span,
                };
                return write_anon_routine(
                    out,
                    &synth_anon,
                    &[],
                    indent,
                    trailing_cols,
                    qmarks,
                    ctx,
                );
            }
            let block_indent = if cur_line_cols(out) > indent {
                let next = indent.saturating_add(4);
                out.push('\n');
                next
            } else {
                if cur_line_cols(out) == indent {
                    out.truncate(out.len().saturating_sub(indent));
                }
                indent
            };
            write_block_items(out, stmts, block_indent, ctx)?;
            Ok(ExprEnd::EndedBlockWithNewline)
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        } => {
            let head = format!("if{qmarks}");
            let if_indent = if cur_line_cols(out) > indent {
                let next = indent.saturating_add(4);
                out.push('\n');
                write_indent(out, next);
                next
            } else {
                indent
            };
            out.push_str(&head);
            let branch_indent = if_indent.saturating_add(4);
            write_header_expr_wrapped(out, cond, if_indent, ctx)?;
            write_branch_as_indented_stmts(out, then_branch, branch_indent, ctx)?;

            let mut cur_else = else_branch.as_ref();
            while let Expr::If {
                cond: ec,
                then_branch: et,
                else_branch: ee,
                ..
            } = cur_else
            {
                write_indent(out, if_indent);
                out.push_str("elif");
                write_header_expr_wrapped(out, ec, if_indent, ctx)?;
                write_branch_as_indented_stmts(out, et, branch_indent, ctx)?;
                cur_else = ee.as_ref();
            }

            if !is_empty_or_nop(cur_else) {
                write_indent(out, if_indent);
                writeln!(out, "else")?;
                write_branch_as_indented_stmts(
                    out,
                    cur_else,
                    branch_indent,
                    ctx,
                )?;
            }
            Ok(ExprEnd::EndedBlockWithNewline)
        }
        Expr::While { cond, body, .. } => {
            let head = format!("while{qmarks}");
            let w_indent = if cur_line_cols(out) > indent {
                let next = indent.saturating_add(4);
                out.push('\n');
                write_indent(out, next);
                next
            } else {
                indent
            };
            out.push_str(&head);
            write_header_expr_wrapped(out, cond, w_indent, ctx)?;
            write_branch_as_indented_stmts(
                out,
                body,
                w_indent.saturating_add(4),
                ctx,
            )?;
            Ok(ExprEnd::EndedBlockWithNewline)
        }
        Expr::ForEach {
            elem_ty,
            elem_name,
            list,
            body,
            ..
        } => {
            let w_indent = if cur_line_cols(out) > indent {
                let next = indent.saturating_add(4);
                out.push('\n');
                write_indent(out, next);
                next
            } else {
                indent
            };
            write!(out, "foreach{qmarks}")?;
            let bind_tok = format!("{elem_ty}/{elem_name}:");
            if cur_line_cols(out)
                .saturating_add(1)
                .saturating_add(bind_tok.chars().count())
                <= MAX_STAGEL_LINE_COLS
            {
                out.push(' ');
                out.push_str(&bind_tok);
            } else {
                out.push('\n');
                write_indent(out, w_indent.saturating_add(8));
                out.push_str(&bind_tok);
            }
            write_header_expr_wrapped(out, list, w_indent, ctx)?;
            write_branch_as_indented_stmts(
                out,
                body,
                w_indent.saturating_add(4),
                ctx,
            )?;
            Ok(ExprEnd::EndedBlockWithNewline)
        }
        Expr::Match {
            scrutinee,
            arms,
            fallback,
            ..
        } => {
            let head = format!("match{qmarks}");
            let m_indent = if cur_line_cols(out) > indent {
                let next = indent.saturating_add(4);
                out.push('\n');
                write_indent(out, next);
                next
            } else {
                indent
            };
            out.push_str(&head);
            if arms.is_empty() && fallback.is_none() {
                let cont_indent = m_indent.saturating_add(4);
                out.push('\n');
                write_indent(out, cont_indent);
                if write_expr_wrapped(out, scrutinee, cont_indent, 0, "", ctx)?
                    == ExprEnd::NeedsDot
                {
                    out.push('\n');
                }
                write_indent(out, m_indent);
                out.push('}');
                return Ok(ExprEnd::NeedsDot);
            }

            write_header_expr_wrapped(out, scrutinee, m_indent, ctx)?;
            let arm_indent = m_indent.saturating_add(4);
            for arm in arms {
                for c in &arm.comments_before {
                    write_comment_line(out, arm_indent, c)?;
                }
                write_indent(out, arm_indent);
                write!(out, "case {}", arm.variant)?;
                if let Some((ty, bname, _)) = &arm.binding {
                    let b_str = format!("{ty}/{bname}");
                    if cur_line_cols(out)
                        .saturating_add(1)
                        .saturating_add(b_str.chars().count())
                        <= MAX_STAGEL_LINE_COLS
                    {
                        out.push(' ');
                        out.push_str(&b_str);
                    } else {
                        out.push('\n');
                        write_indent(out, arm_indent.saturating_add(8));
                        out.push_str(&b_str);
                    }
                }
                if !matches!(arm.body, Expr::Block { .. })
                    && let Some(sb) =
                        try_single_line_expr(&arm.body, false, ctx)?
                    && cur_line_cols(out)
                        .saturating_add(1)
                        .saturating_add(sb.chars().count())
                        .saturating_add(1)
                        <= MAX_STAGEL_LINE_COLS
                {
                    writeln!(out, " {sb}.")?;
                } else {
                    writeln!(out)?;
                    write_branch_as_indented_stmts(
                        out,
                        &arm.body,
                        arm_indent.saturating_add(4),
                        ctx,
                    )?;
                }
            }
            if let Some(fb) = fallback {
                write_indent(out, arm_indent);
                out.push_str("else");
                if !matches!(fb.as_ref(), Expr::Block { .. })
                    && let Some(sfb) = try_single_line_expr(fb, false, ctx)?
                    && cur_line_cols(out)
                        .saturating_add(1)
                        .saturating_add(sfb.chars().count())
                        .saturating_add(1)
                        <= MAX_STAGEL_LINE_COLS
                {
                    writeln!(out, " {sfb}.")?;
                } else {
                    writeln!(out)?;
                    write_branch_as_indented_stmts(
                        out,
                        fb,
                        arm_indent.saturating_add(4),
                        ctx,
                    )?;
                }
            }
            Ok(ExprEnd::EndedBlockWithNewline)
        }
        Expr::Binary {
            op, left, right, ..
        } if is_associative_chain_op(*op) => write_associative_chain_wrapped(
            out,
            *op,
            left,
            right,
            indent,
            trailing_cols,
            qmarks,
            ctx,
        ),
        Expr::Binary {
            op, left, right, ..
        } => {
            let head = format!("{}{qmarks}", op.keyword());
            write_prefix_call_wrapped(
                out,
                &head,
                &[CallOperand::Expr(left), CallOperand::Expr(right)],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::Unary { op, operand, .. } => {
            let head = format!("{}{qmarks}", op.keyword());
            write_prefix_call_wrapped(
                out,
                &head,
                &[CallOperand::Expr(operand)],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::Ternary {
            op,
            first,
            second,
            third,
            ..
        } => {
            let head = format!("{}{qmarks}", op.keyword());
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Expr(first),
                    CallOperand::Expr(second),
                    CallOperand::Expr(third),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::Call { target, args, .. } => {
            let base = if let SymbolTarget::Dc(dc) = target
                && is_enclosing_routine_token_dc(ctx.resolver, *dc)
            {
                String::from("rec")
            } else {
                symbol_target_str(target)
            };
            let head = format!("{base}{qmarks}");
            let ops: Vec<CallOperand<'_>> =
                args.iter().map(CallOperand::Expr).collect();
            write_prefix_call_wrapped(
                out,
                &head,
                &ops,
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::Return { value, .. } => {
            let head = format!("return{qmarks}");
            if let Some(v) = value
                && let Expr::Block { stmts, .. } = v.as_ref()
                && !stmts.is_empty()
            {
                let r_indent = if cur_line_cols(out) > indent {
                    let next = indent.saturating_add(4);
                    out.push('\n');
                    write_indent(out, next);
                    next
                } else {
                    indent
                };
                out.push_str(&head);
                out.push('\n');
                write_block_items(out, stmts, r_indent.saturating_add(4), ctx)?;
                return Ok(ExprEnd::EndedBlockWithNewline);
            }
            let ops: Vec<CallOperand<'_>> =
                value.iter().map(|v| CallOperand::Expr(v)).collect();
            write_prefix_call_wrapped(
                out,
                &head,
                &ops,
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::OptionSome {
            inner_ty, value, ..
        } => {
            let head = format!("option/{inner_ty}:some{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[CallOperand::Expr(value)],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::ResultOk { ok_ty, value, .. } => {
            let head = format!("result/{ok_ty}:ok{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[CallOperand::Expr(value)],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::ResultErr { ok_ty, error, .. } => {
            let head = format!("result/{ok_ty}:err{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[CallOperand::Expr(error)],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::EnumVariant {
            enum_ty,
            variant,
            payload,
            ..
        } => {
            let base = match enum_ty {
                StructTypeRef::Ident(n)
                | StructTypeRef::Canonical { name: n, .. } => {
                    format!("{n}:{variant}")
                }
                StructTypeRef::Dc(dc) => {
                    format!("dc/{}:{variant}", format_dc_shorthand(*dc))
                }
            };
            let head = format!("{base}{qmarks}");
            let ops: Vec<CallOperand<'_>> =
                payload.iter().map(|p| CallOperand::Expr(p)).collect();
            write_prefix_call_wrapped(
                out,
                &head,
                &ops,
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::Field { base, index, .. } => {
            let head = format!("field{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Expr(base),
                    CallOperand::Raw(format!("u32:{index}")),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::NamedField { base, field, .. } => {
            let head = format!("field{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[CallOperand::Expr(base), CallOperand::Raw(field.clone())],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::With {
            base, index, value, ..
        } => {
            let head = format!("with{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Expr(base),
                    CallOperand::Raw(format!("u32:{index}")),
                    CallOperand::Expr(value),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::NamedWith {
            base, field, value, ..
        } => {
            let head = format!("with{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Expr(base),
                    CallOperand::Raw(field.clone()),
                    CallOperand::Expr(value),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::BufNew {
            elem_ty, capacity, ..
        } => {
            let head = format!("bufNew{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Raw(elem_ty.to_string()),
                    CallOperand::Expr(capacity),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::Conv {
            expr, target_ty, ..
        } => {
            let head = format!("conv{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Expr(expr),
                    CallOperand::Raw(target_ty.to_string()),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::Bitcast {
            expr, target_ty, ..
        } => {
            let head = format!("bitcast{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Expr(expr),
                    CallOperand::Raw(target_ty.to_string()),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::WrapNominal {
            expr, target_ty, ..
        } => {
            let head = format!("wrap{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[
                    CallOperand::Expr(expr),
                    CallOperand::Raw(target_ty.to_string()),
                ],
                indent,
                trailing_cols,
                ctx,
            )
        }
        Expr::UnwrapNominal { expr, .. } => {
            let head = format!("unwrap{qmarks}");
            write_prefix_call_wrapped(
                out,
                &head,
                &[CallOperand::Expr(expr)],
                indent,
                trailing_cols,
                ctx,
            )
        }
    }
}
