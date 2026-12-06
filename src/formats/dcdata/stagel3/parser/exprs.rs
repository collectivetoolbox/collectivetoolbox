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

//! Explicit call-closing and indented-block expression parser for StageL 3
//! (`.sl3`) and StageR 3 (`.sr3`).
//!
//! Open parameter lists never terminate mid-line by pre-scanned verb arity;
//! every call or prefix form remains open until closed by inline `}` (`::`),
//! statement-ending `.` (`;`), inline `elif`/`else` (inside inline `if`), or
//! newline dedent below its continuation column (`line_indent + 4 * (depth + 1)`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::HashMap;

use super::super::ast::{
    AnonRoutine, BlockItem, Expr, MatchArm, Param, Span, StageDialect,
    StageLType, StageRErrorTag, StructTypeRef, SymbolTarget, TypedIntLit,
    is_enclosing_routine_source_dc, parse_dc_shorthand,
};
use super::decls::NestedVerbPrescanScope;
use super::lexer::{LexKind, strip_trailing_prop, wrap_propagate};
use super::types_and_sigs::{
    is_forbidden_stagel_partial_op, match_binary_op, match_ternary_op,
    match_unary_op, parse_list_opener_with_ctx, parse_tup_type_outer_ctors_for,
    parse_type_segments_with_ctx, parse_typed_int_literal_for,
    parse_value_ref_word_with_ctx,
};
use super::{Parser, check_valid_ident};

enum FieldSelector {
    Slot(u32),
    Named(String),
}

fn collapse_single_expr_block(mut stmts: Vec<BlockItem>, span: Span) -> Expr {
    if stmts.len() == 1
        && matches!(
            stmts.first(),
            Some(BlockItem::Expr(e))
                if !matches!(
                    e,
                    Expr::Let { .. } | Expr::Const { .. } | Expr::RoutineDecl(_)
                )
        )
        && let Some(BlockItem::Expr(only)) = stmts.pop()
    {
        return only;
    }
    Expr::Block { stmts, span }
}

impl Parser {
    pub(super) fn parse_block_statement(
        &mut self,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let tok = self
            .peek()
            .context("Expected statement expression")?
            .clone();
        if self.check_nested_routine_stmt_start(&tok)? {
            let r = self.parse_routine_decl(
                false,
                false,
                None,
                Vec::new(),
                tok.span.col,
            )?;
            return Ok(Expr::RoutineDecl(Box::new(r)));
        }
        let (expr, ended_block) = self.parse_stmt_expr(enclosing_is_void)?;
        if !ended_block {
            self.expect_dot("at end of block statement")?;
        }
        Ok(expr)
    }

    pub(super) fn parse_stmt_expr(
        &mut self,
        enclosing_is_void: bool,
    ) -> Result<(Expr, bool)> {
        let expr = self.parse_expr(enclosing_is_void)?;
        Ok((expr, self.last_expr_ended_with_block))
    }

    pub(super) fn parse_expr(
        &mut self,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let _ = self.consume_comments(false)?;
        let head_tok_idx = self.pos;
        let tok = self
            .peek()
            .context("Expected expression, found EOF")?
            .clone();
        self.pos = self.pos.saturating_add(1);
        self.last_expr_ended_with_block = false;

        match &tok.kind {
            LexKind::Bytes(payload) => Ok(Expr::Bytes {
                value: payload.clone(),
                span: tok.span,
            }),
            LexKind::DctsString { raw_dcts, value } => Ok(Expr::DctsString {
                raw_dcts: raw_dcts.clone(),
                value: value.clone(),
                span: tok.span,
            }),
            LexKind::Dot | LexKind::DoubleColon => {
                bail!(
                    "Unexpected delimiter {:?} where expression was expected at {}",
                    tok.kind,
                    tok.span
                );
            }
            LexKind::Comment { .. } => {
                bail!(
                    "Internal parser error: unconsumed comment at {}",
                    tok.span
                );
            }
            LexKind::Word(word) => self.parse_word_expr(
                head_tok_idx,
                word,
                tok.span,
                enclosing_is_void,
            ),
        }
    }

    fn line_start_col_for_token_idx(&self, tok_idx: usize) -> usize {
        let Some(anchor) = self.tokens.get(tok_idx) else {
            return 1;
        };
        let target_line = anchor.span.line;
        let mut first_col = anchor.span.col;
        let mut idx = tok_idx;
        while let Some(prev_idx) = idx.checked_sub(1) {
            let Some(prev) = self.tokens.get(prev_idx) else {
                break;
            };
            if prev.span.line != target_line {
                break;
            }
            first_col = prev.span.col;
            idx = prev_idx;
        }
        first_col
    }

    fn same_line_open_call_depth(&self, line: usize) -> usize {
        self.open_call_lines
            .iter()
            .filter(|&&ln| ln == line)
            .count()
    }

    fn compute_call_cont_threshold(
        &self,
        head_tok_idx: usize,
        head_line: usize,
    ) -> (usize, usize, usize) {
        let line_indent_col = self.line_start_col_for_token_idx(head_tok_idx);
        let same_line_depth = self.same_line_open_call_depth(head_line);
        let cont_threshold = line_indent_col.saturating_add(
            4usize.saturating_mul(same_line_depth.saturating_add(1)),
        );
        (line_indent_col, same_line_depth, cont_threshold)
    }

    /// Checks whether an open call opened on `head_line` with continuation
    /// column `cont_threshold` is closed before the next non-comment token.
    ///
    /// Returns:
    /// - `Ok(Some(true))` when closed by inline `}` / `::` (consumed; resets
    ///   `last_expr_ended_with_block = false`).
    /// - `Ok(Some(false))` when closed by `.` / `;`, EOF, inline `elif`/`else`,
    ///   or newline dedent (`next.span.col < cont_threshold`), without consuming
    ///   the closing token or comments belonging to an outer indentation level.
    /// - `Ok(None)` when the open argument list continues.
    fn peek_call_close(
        &mut self,
        head_line: usize,
        cont_threshold: usize,
    ) -> Result<Option<bool>> {
        let Some(next) = self.peek_skip_comments().cloned() else {
            return Ok(Some(false));
        };
        if next.span.line > head_line && next.span.col < cont_threshold {
            return Ok(Some(false));
        }
        if matches!(next.kind, LexKind::Dot) {
            let _ = self.consume_comments(false)?;
            return Ok(Some(false));
        }
        if matches!(next.kind, LexKind::DoubleColon) {
            let _ = self.consume_comments(false)?;
            self.pos = self.pos.saturating_add(1);
            self.last_expr_ended_with_block = false;
            return Ok(Some(true));
        }
        if let Some(inline_if_line) = self.inline_if_stop_lines.last().copied()
            && next.span.line == inline_if_line
            && let LexKind::Word(ref raw_w) = next.kind
        {
            let (base_w, _) = if self.dialect == StageDialect::StageR3 {
                strip_trailing_prop(raw_w)
            } else {
                (raw_w.as_str(), 0)
            };
            if base_w == "elif" || base_w == "else" {
                let _ = self.consume_comments(false)?;
                return Ok(Some(false));
            }
        }
        let _ = self.consume_comments(false)?;
        Ok(None)
    }

    fn with_open_call_line<T, F>(&mut self, head_line: usize, f: F) -> Result<T>
    where
        F: FnOnce(&mut Self) -> Result<T>,
    {
        self.open_call_lines.push(head_line);
        let res = f(self);
        let _ = self.open_call_lines.pop();
        res
    }

    fn collect_open_call_args(
        &mut self,
        head_tok_idx: usize,
        head_span: Span,
        enclosing_is_void: bool,
    ) -> Result<Vec<Expr>> {
        let (_, _, cont_threshold) =
            self.compute_call_cont_threshold(head_tok_idx, head_span.line);
        self.with_open_call_line(head_span.line, |this| {
            this.collect_remaining_call_args(
                head_span.line,
                cont_threshold,
                enclosing_is_void,
            )
        })
    }

    fn collect_remaining_call_args(
        &mut self,
        head_line: usize,
        cont_threshold: usize,
        enclosing_is_void: bool,
    ) -> Result<Vec<Expr>> {
        let mut args = Vec::new();
        loop {
            if self.peek_call_close(head_line, cont_threshold)?.is_some() {
                break;
            }
            args.push(self.parse_expr(enclosing_is_void)?);
        }
        Ok(args)
    }

    fn ensure_call_not_closed_before_operand(
        &mut self,
        op_name: &str,
        head_span: Span,
        cont_threshold: usize,
        operand_desc: &str,
    ) -> Result<()> {
        if self.peek_call_close(head_span.line, cont_threshold)?.is_some() {
            bail!(
                "Missing {operand_desc} for '{op_name}' starting at {head_span}"
            );
        }
        Ok(())
    }

    fn finish_fixed_call(
        &mut self,
        op_name: &str,
        head_span: Span,
        cont_threshold: usize,
    ) -> Result<()> {
        if self.peek_call_close(head_span.line, cont_threshold)?.is_some() {
            return Ok(());
        }
        let extra_span = self
            .peek_skip_comments()
            .map_or(head_span, |t| t.span);
        bail!(
            "Unexpected extra argument at {extra_span} after '{op_name}' starting at {head_span} (did you forget '}}' to close '{op_name}'?)"
        )
    }

    fn ensure_arity(
        label: &str,
        span: Span,
        expected: usize,
        actual: usize,
    ) -> Result<()> {
        ensure!(
            actual == expected,
            "{label} at {span} expects {expected} argument(s), found {actual} (did you forget '}}' to close an inline argument list?)"
        );
        Ok(())
    }

    fn parse_indented_stmt_items(
        &mut self,
        parent_col: usize,
        body_col: usize,
        owner_desc: &str,
        owner_span: Span,
        enclosing_is_void: bool,
    ) -> Result<Vec<BlockItem>> {
        let nested_sigs = self.prescan_nested_verb_arities(
            self.pos,
            NestedVerbPrescanScope::Indented {
                parent_col,
                body_col,
            },
        )?;
        let mut inner_scope = HashMap::new();
        for (k, v) in nested_sigs {
            ensure!(
                !inner_scope.contains_key(&k),
                "Duplicate nested routine name '{k}' inside {owner_desc} at {owner_span}"
            );
            inner_scope.insert(k, v);
        }
        self.verb_scopes.push(inner_scope);
        let saved_if_stops = std::mem::take(&mut self.inline_if_stop_lines);

        let mut stmts = Vec::new();
        let mut stmt_count = 0usize;
        let res: Result<()> = (|| {
            loop {
                let mut pc =
                    self.consume_comments_indented_past(parent_col, false)?;
                for c in pc.comments.drain(..) {
                    stmts.push(BlockItem::Comment(c));
                }
                let Some(tok) = self.peek().cloned() else {
                    break;
                };
                if tok.span.col <= parent_col {
                    break;
                }
                ensure!(
                    tok.span.col == body_col,
                    "Unexpected indentation at {} inside {owner_desc} starting at {owner_span} (expected column {body_col}, found column {})",
                    tok.span,
                    tok.span.col
                );
                stmt_count = stmt_count.saturating_add(1);
                let stmt = self.parse_block_statement(enclosing_is_void)?;
                stmts.push(BlockItem::Expr(stmt));
            }
            Ok(())
        })();

        self.inline_if_stop_lines = saved_if_stops;
        let _ = self.verb_scopes.pop();
        res?;
        ensure!(
            stmt_count > 0,
            "Indented {owner_desc} starting at {owner_span} must contain at least one statement"
        );
        Ok(stmts)
    }

    fn parse_indented_value_or_block(
        &mut self,
        parent_col: usize,
        body_col: usize,
        owner_desc: &str,
        owner_span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let stmts = self.parse_indented_stmt_items(
            parent_col,
            body_col,
            owner_desc,
            owner_span,
            enclosing_is_void,
        )?;
        Ok(collapse_single_expr_block(stmts, owner_span))
    }

    fn next_starts_indented_block(
        &self,
        after_line: usize,
        expected_body_col: usize,
    ) -> bool {
        let Some(nt) = self.peek() else {
            return false;
        };
        if nt.span.line <= after_line {
            return false;
        }
        if nt.span.col == expected_body_col {
            return true;
        }
        if matches!(nt.kind, LexKind::Comment { .. })
            && nt.span.col > expected_body_col.saturating_sub(4)
            && let Some(code_tok) = self.peek_skip_comments()
        {
            return code_tok.span.col == expected_body_col;
        }
        false
    }

    fn parse_word_expr(
        &mut self,
        head_tok_idx: usize,
        raw_word: &str,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (word, prop_count) = if self.dialect == StageDialect::StageR3 {
            strip_trailing_prop(raw_word)
        } else {
            (raw_word, 0)
        };
        let expr = self.parse_word_expr_base(
            head_tok_idx,
            word,
            raw_word,
            span,
            enclosing_is_void,
        )?;
        Ok(wrap_propagate(expr, prop_count, span))
    }

    fn parse_word_expr_base(
        &mut self,
        head_tok_idx: usize,
        word: &str,
        raw_word: &str,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        if self.dialect == StageDialect::StageR3
            && is_forbidden_stagel_partial_op(word)
        {
            bail!(
                "Operation '{word}' at {span} is forbidden in StageR 3 (total checked semantics required)"
            );
        }

        if let Some(expr) = self.parse_shared_keyword_expr(
            head_tok_idx,
            word,
            span,
            enclosing_is_void,
        )? {
            return Ok(expr);
        }

        match word {
            "conv" => {
                let (_, _, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                return self.with_open_call_line(span.line, |this| {
                    this.ensure_call_not_closed_before_operand(
                        "conv",
                        span,
                        cont_threshold,
                        "target type",
                    )?;
                    let target_ty =
                        this.parse_colon_type_operand(span, "conv")?;
                    this.ensure_call_not_closed_before_operand(
                        "conv",
                        span,
                        cont_threshold,
                        "source expression",
                    )?;
                    let expr = Box::new(this.parse_expr(enclosing_is_void)?);
                    this.finish_fixed_call("conv", span, cont_threshold)?;
                    Ok(Expr::Conv {
                        total: this.dialect == StageDialect::StageR3,
                        expr,
                        target_ty,
                        span,
                    })
                });
            }
            "bitcast" if self.dialect == StageDialect::StageL3 => {
                let (_, _, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                return self.with_open_call_line(span.line, |this| {
                    this.ensure_call_not_closed_before_operand(
                        "bitcast",
                        span,
                        cont_threshold,
                        "target type",
                    )?;
                    let target_ty =
                        this.parse_colon_type_operand(span, "bitcast")?;
                    this.ensure_call_not_closed_before_operand(
                        "bitcast",
                        span,
                        cont_threshold,
                        "source expression",
                    )?;
                    let expr = Box::new(this.parse_expr(enclosing_is_void)?);
                    this.finish_fixed_call("bitcast", span, cont_threshold)?;
                    Ok(Expr::Bitcast {
                        expr,
                        target_ty,
                        span,
                    })
                });
            }
            "structNew" => {
                return self.parse_struct_new_expr(span, enclosing_is_void);
            }
            "field" => {
                return self.parse_field_expr(
                    head_tok_idx,
                    span,
                    enclosing_is_void,
                );
            }
            "with" => {
                return self.parse_with_expr(
                    head_tok_idx,
                    span,
                    enclosing_is_void,
                );
            }
            _ => {}
        }

        if let Some(op) = match_unary_op(word, self.dialect) {
            let mut args = self.collect_open_call_args(
                head_tok_idx,
                span,
                enclosing_is_void,
            )?;
            Self::ensure_arity(
                &format!("Unary operator '{word}'"),
                span,
                1,
                args.len(),
            )?;
            let operand = Box::new(args.remove(0));
            return Ok(Expr::Unary { op, operand, span });
        }
        if let Some(op) = match_binary_op(word, self.dialect) {
            let mut args = self.collect_open_call_args(
                head_tok_idx,
                span,
                enclosing_is_void,
            )?;
            Self::ensure_arity(
                &format!("Binary operator '{word}'"),
                span,
                2,
                args.len(),
            )?;
            let right = Box::new(args.remove(1));
            let left = Box::new(args.remove(0));
            return Ok(Expr::Binary {
                op,
                left,
                right,
                span,
            });
        }
        if let Some(op) = match_ternary_op(word, self.dialect) {
            let mut args = self.collect_open_call_args(
                head_tok_idx,
                span,
                enclosing_is_void,
            )?;
            Self::ensure_arity(
                &format!("Ternary operator '{word}'"),
                span,
                3,
                args.len(),
            )?;
            let third = Box::new(args.remove(2));
            let second = Box::new(args.remove(1));
            let first = Box::new(args.remove(0));
            return Ok(Expr::Ternary {
                op,
                first,
                second,
                third,
                span,
            });
        }

        if self.dialect == StageDialect::StageR3
            && let Some(expr) = self.try_parse_stager_colon_word_expr(
                head_tok_idx,
                word,
                raw_word,
                span,
                enclosing_is_void,
            )?
        {
            return Ok(expr);
        }

        self.parse_shared_tail_word_expr(
            head_tok_idx,
            word,
            span,
            enclosing_is_void,
        )
    }

    fn parse_shared_keyword_expr(
        &mut self,
        head_tok_idx: usize,
        word: &str,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Option<Expr>> {
        match word {
            "true" => Ok(Some(Expr::Bool { value: true, span })),
            "false" => Ok(Some(Expr::Bool { value: false, span })),
            "break" => Ok(Some(Expr::Break { span })),
            "continue" => Ok(Some(Expr::Continue { span })),
            "nop" => Ok(Some(Expr::Nop { span })),
            "fault" if self.dialect == StageDialect::StageL3 => {
                Ok(Some(Expr::Fault { span }))
            }
            "pub" => {
                bail!("'pub' at {span} is only allowed at module top level")
            }
            "struct" => bail!(
                "'struct' declaration at {span} is only allowed at module top level"
            ),
            "brand" | "type" | "enum"
                if self.dialect == StageDialect::StageR3 =>
            {
                bail!(
                    "'{word}' declaration at {span} is only allowed at module top level"
                )
            }
            "elif" => {
                bail!("Unexpected 'elif' outside 'if' at {span}")
            }
            "else" => {
                bail!("Unexpected 'else' outside 'if' or 'match' at {span}")
            }
            "case" if self.dialect == StageDialect::StageR3 => {
                bail!("Unexpected 'case' outside 'match' at {span}")
            }
            "ns" | "use" => {
                bail!("'{word}' at {span} is only allowed at module header")
            }
            "return" => {
                let (line_indent_col, same_line_depth, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                if enclosing_is_void {
                    self.with_open_call_line(span.line, |this| {
                        let args = this.collect_remaining_call_args(
                            span.line,
                            cont_threshold,
                            true,
                        )?;
                        Self::ensure_arity(
                            "Void 'return'",
                            span,
                            0,
                            args.len(),
                        )?;
                        Ok(())
                    })?;
                    return Ok(Some(Expr::Return { value: None, span }));
                }
                let expected_body_col = line_indent_col.saturating_add(4);
                if same_line_depth == 0
                    && self.next_starts_indented_block(
                        span.line,
                        expected_body_col,
                    )
                {
                    let val = self.parse_indented_value_or_block(
                        line_indent_col,
                        expected_body_col,
                        "'return' block",
                        span,
                        false,
                    )?;
                    self.last_expr_ended_with_block = true;
                    return Ok(Some(Expr::Return {
                        value: Some(Box::new(val)),
                        span,
                    }));
                }
                let mut args = self.with_open_call_line(span.line, |this| {
                    this.collect_remaining_call_args(
                        span.line,
                        cont_threshold,
                        false,
                    )
                })?;
                Self::ensure_arity("'return'", span, 1, args.len())?;
                Ok(Some(Expr::Return {
                    value: Some(Box::new(args.remove(0))),
                    span,
                }))
            }
            "rec" => {
                let arity = self
                    .enclosing_routine_arities
                    .last()
                    .copied()
                    .with_context(|| {
                        format!(
                            "'rec' recursive call at {span} is only allowed inside a routine body"
                        )
                    })?;
                let args = self.collect_open_call_args(
                    head_tok_idx,
                    span,
                    enclosing_is_void,
                )?;
                Self::ensure_arity("'rec' call", span, arity, args.len())?;
                Ok(Some(Expr::Call {
                    target: SymbolTarget::Dc(crate::dc::DC_ENCLOSING_ROUTINE),
                    args,
                    span,
                }))
            }
            "let" => {
                if let Some(target) = self.peek()
                    && let LexKind::Word(tw) = &target.kind
                    && tw.starts_with("v/")
                {
                    bail!(
                        "Nested routine declarations use 'const {tw} ...', not 'let' at {span}"
                    );
                }
                let (line_indent_col, same_line_depth, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                let (ty, name, _) =
                    self.parse_typed_name_from_tokens("after 'let'")?;
                let name_end_line = self
                    .pos
                    .checked_sub(1)
                    .and_then(|idx| self.tokens.get(idx))
                    .map_or(span.line, |t| t.span.line);
                let expected_body_col = line_indent_col.saturating_add(4);
                if same_line_depth == 0
                    && self.next_starts_indented_block(
                        name_end_line,
                        expected_body_col,
                    )
                {
                    let val = self.parse_indented_value_or_block(
                        line_indent_col,
                        expected_body_col,
                        "'let' initializer",
                        span,
                        enclosing_is_void,
                    )?;
                    self.last_expr_ended_with_block = true;
                    return Ok(Some(Expr::Let {
                        ty,
                        name,
                        init: Some(Box::new(val)),
                        span,
                    }));
                }
                let mut args = self.with_open_call_line(span.line, |this| {
                    this.collect_remaining_call_args(
                        span.line,
                        cont_threshold,
                        enclosing_is_void,
                    )
                })?;
                ensure!(
                    args.len() <= 1,
                    "'let {ty}/{name}' at {span} expects at most 1 initializer expression, found {} (did you forget '}}' to close an inline argument list?)",
                    args.len()
                );
                let init = args.pop().map(Box::new);
                Ok(Some(Expr::Let {
                    ty,
                    name,
                    init,
                    span,
                }))
            }
            "const" => {
                if let Some(target) = self.peek()
                    && let LexKind::Word(tw) = &target.kind
                    && tw.starts_with("v/")
                {
                    bail!(
                        "Nested routine declaration 'const {tw}' at {span} is only allowed as a direct statement inside an indented block"
                    );
                }
                let (line_indent_col, same_line_depth, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                let (ty, name, _) =
                    self.parse_typed_name_from_tokens("after 'const'")?;
                let name_end_line = self
                    .pos
                    .checked_sub(1)
                    .and_then(|idx| self.tokens.get(idx))
                    .map_or(span.line, |t| t.span.line);
                let expected_body_col = line_indent_col.saturating_add(4);
                let value = if same_line_depth == 0
                    && self.next_starts_indented_block(
                        name_end_line,
                        expected_body_col,
                    )
                {
                    let val = self.parse_indented_value_or_block(
                        line_indent_col,
                        expected_body_col,
                        "'const' initializer",
                        span,
                        enclosing_is_void,
                    )?;
                    self.last_expr_ended_with_block = true;
                    Box::new(val)
                } else {
                    let mut args =
                        self.with_open_call_line(span.line, |this| {
                            this.collect_remaining_call_args(
                                span.line,
                                cont_threshold,
                                enclosing_is_void,
                            )
                        })?;
                    Self::ensure_arity(
                        &format!("'const {ty}/{name}'"),
                        span,
                        1,
                        args.len(),
                    )?;
                    Box::new(args.remove(0))
                };
                Ok(Some(Expr::Const {
                    dc_id: None,
                    ty,
                    name,
                    value,
                    span,
                }))
            }
            "set" => {
                if let Some(target) = self.peek()
                    && let LexKind::Word(tw) = &target.kind
                    && tw.starts_with("v/")
                {
                    bail!(
                        "Routine '{tw}' cannot be mutated with 'set' at {span}"
                    );
                }
                let (line_indent_col, same_line_depth, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                let (ty, name, _) =
                    self.parse_optional_typed_name_from_tokens("after 'set'")?;
                let name_end_line = self
                    .pos
                    .checked_sub(1)
                    .and_then(|idx| self.tokens.get(idx))
                    .map_or(span.line, |t| t.span.line);
                let expected_body_col = line_indent_col.saturating_add(4);
                let value = if same_line_depth == 0
                    && self.next_starts_indented_block(
                        name_end_line,
                        expected_body_col,
                    )
                {
                    let val = self.parse_indented_value_or_block(
                        line_indent_col,
                        expected_body_col,
                        "'set' value",
                        span,
                        enclosing_is_void,
                    )?;
                    self.last_expr_ended_with_block = true;
                    Box::new(val)
                } else {
                    let mut args =
                        self.with_open_call_line(span.line, |this| {
                            this.collect_remaining_call_args(
                                span.line,
                                cont_threshold,
                                enclosing_is_void,
                            )
                        })?;
                    Self::ensure_arity(
                        &format!("'set /{name}'"),
                        span,
                        1,
                        args.len(),
                    )?;
                    Box::new(args.remove(0))
                };
                Ok(Some(Expr::Set {
                    ty,
                    name,
                    value,
                    span,
                }))
            }
            "if" => Ok(Some(self.parse_if_expr(
                head_tok_idx,
                span,
                enclosing_is_void,
            )?)),
            "while" => Ok(Some(self.parse_while_expr(
                head_tok_idx,
                span,
                enclosing_is_void,
            )?)),
            "foreach" => Ok(Some(self.parse_foreach_expr(
                head_tok_idx,
                span,
                enclosing_is_void,
            )?)),
            "bufNew" => {
                let (_, _, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                let expr = self.with_open_call_line(span.line, |this| {
                    this.ensure_call_not_closed_before_operand(
                        "bufNew",
                        span,
                        cont_threshold,
                        "element type",
                    )?;
                    let elem_ty =
                        this.parse_colon_type_operand(span, "bufNew")?;
                    this.ensure_call_not_closed_before_operand(
                        "bufNew",
                        span,
                        cont_threshold,
                        "capacity expression",
                    )?;
                    let capacity = Box::new(this.parse_expr(enclosing_is_void)?);
                    this.finish_fixed_call("bufNew", span, cont_threshold)?;
                    Ok(Expr::BufNew {
                        elem_ty,
                        capacity,
                        span,
                    })
                })?;
                Ok(Some(expr))
            }
            "tupNew" => {
                bail!(
                    "Expected ':' after 'tupNew' (write 'tupNew: ... }}') at {span}"
                );
            }
            "tupNew:" => {
                let elements = self.parse_exprs_until_double_colon(
                    &format!(
                        "Unclosed 'tupNew:' constructor starting at {span}"
                    ),
                    enclosing_is_void,
                )?;
                Ok(Some(Expr::TupleNew { elements, span }))
            }
            "wrap" if self.dialect == StageDialect::StageR3 => {
                let (_, _, cont_threshold) =
                    self.compute_call_cont_threshold(head_tok_idx, span.line);
                let expr = self.with_open_call_line(span.line, |this| {
                    this.ensure_call_not_closed_before_operand(
                        "wrap",
                        span,
                        cont_threshold,
                        "target brand/nominal type",
                    )?;
                    let target_ty =
                        this.parse_colon_type_operand(span, "wrap")?;
                    this.ensure_call_not_closed_before_operand(
                        "wrap",
                        span,
                        cont_threshold,
                        "inner expression",
                    )?;
                    let expr = Box::new(this.parse_expr(enclosing_is_void)?);
                    this.finish_fixed_call("wrap", span, cont_threshold)?;
                    Ok(Expr::WrapNominal {
                        expr,
                        target_ty,
                        span,
                    })
                })?;
                Ok(Some(expr))
            }
            "unwrap" if self.dialect == StageDialect::StageR3 => {
                let mut args = self.collect_open_call_args(
                    head_tok_idx,
                    span,
                    enclosing_is_void,
                )?;
                Self::ensure_arity("'unwrap'", span, 1, args.len())?;
                let expr = Box::new(args.remove(0));
                Ok(Some(Expr::UnwrapNominal { expr, span }))
            }
            "match" if self.dialect == StageDialect::StageR3 => Ok(Some(
                self.parse_match_expr(head_tok_idx, span, enclosing_is_void)?,
            )),
            _ => Ok(None),
        }
    }

    fn parse_while_expr(
        &mut self,
        head_tok_idx: usize,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (line_indent_col, same_line_depth, cont_threshold) =
            self.compute_call_cont_threshold(head_tok_idx, span.line);
        let cond = Box::new(self.with_open_call_line(span.line, |this| {
            this.ensure_call_not_closed_before_operand(
                "while",
                span,
                cont_threshold,
                "condition",
            )?;
            this.parse_expr(enclosing_is_void)
        })?);
        let cond_end_line = self
            .pos
            .checked_sub(1)
            .and_then(|idx| self.tokens.get(idx))
            .map_or(span.line, |t| t.span.line);
        let expected_body_col = line_indent_col.saturating_add(4);
        if same_line_depth == 0
            && self.next_starts_indented_block(cond_end_line, expected_body_col)
        {
            let stmts = self.parse_indented_stmt_items(
                line_indent_col,
                expected_body_col,
                "'while' loop",
                span,
                enclosing_is_void,
            )?;
            self.last_expr_ended_with_block = true;
            return Ok(Expr::While {
                cond,
                body: Box::new(Expr::Block { stmts, span }),
                span,
            });
        }
        let mut body_args = self.with_open_call_line(span.line, |this| {
            this.collect_remaining_call_args(
                span.line,
                cont_threshold,
                enclosing_is_void,
            )
        })?;
        Self::ensure_arity("Inline 'while'", span, 1, body_args.len())?;
        Ok(Expr::While {
            cond,
            body: Box::new(body_args.remove(0)),
            span,
        })
    }

    fn parse_foreach_expr(
        &mut self,
        head_tok_idx: usize,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (line_indent_col, same_line_depth, cont_threshold) =
            self.compute_call_cont_threshold(head_tok_idx, span.line);
        let (elem_ty, elem_name, _) =
            self.parse_colon_typed_name_from_tokens("after 'foreach'")?;
        let bind_line = self
            .pos
            .checked_sub(1)
            .and_then(|idx| self.tokens.get(idx))
            .map_or(span.line, |t| t.span.line);
        let list = Box::new(self.with_open_call_line(bind_line, |this| {
            this.ensure_call_not_closed_before_operand(
                "foreach",
                span,
                cont_threshold,
                "collection expression",
            )?;
            this.parse_expr(enclosing_is_void)
        })?);
        let list_end_line = self
            .pos
            .checked_sub(1)
            .and_then(|idx| self.tokens.get(idx))
            .map_or(span.line, |t| t.span.line);
        let expected_body_col = line_indent_col.saturating_add(4);
        if same_line_depth == 0
            && self.next_starts_indented_block(list_end_line, expected_body_col)
        {
            let stmts = self.parse_indented_stmt_items(
                line_indent_col,
                expected_body_col,
                "'foreach' loop",
                span,
                enclosing_is_void,
            )?;
            self.last_expr_ended_with_block = true;
            return Ok(Expr::ForEach {
                elem_ty,
                elem_name,
                list,
                body: Box::new(Expr::Block { stmts, span }),
                span,
            });
        }
        let mut body_args = self.with_open_call_line(span.line, |this| {
            this.collect_remaining_call_args(
                span.line,
                cont_threshold,
                enclosing_is_void,
            )
        })?;
        Self::ensure_arity("Inline 'foreach'", span, 1, body_args.len())?;
        Ok(Expr::ForEach {
            elem_ty,
            elem_name,
            list,
            body: Box::new(body_args.remove(0)),
            span,
        })
    }

    fn peek_elif_or_else_at_col(
        &self,
        expected_col: Option<usize>,
    ) -> Result<Option<(&'static str, Span)>> {
        let Some(next) = self.peek_skip_comments() else {
            return Ok(None);
        };
        if let Some(col) = expected_col
            && next.span.col != col
        {
            return Ok(None);
        }
        let LexKind::Word(ref raw_w) = next.kind else {
            return Ok(None);
        };
        let (base_w, props) = if self.dialect == StageDialect::StageR3 {
            strip_trailing_prop(raw_w)
        } else {
            (raw_w.as_str(), 0)
        };
        if base_w == "elif" {
            ensure!(
                props == 0,
                "Error propagation belongs on the leading 'if?' rather than 'elif' at {}",
                next.span
            );
            return Ok(Some(("elif", next.span)));
        }
        if base_w == "else" {
            ensure!(
                props == 0,
                "Error propagation belongs on the leading 'if?' rather than 'else' at {}",
                next.span
            );
            return Ok(Some(("else", next.span)));
        }
        Ok(None)
    }

    fn parse_if_expr(
        &mut self,
        head_tok_idx: usize,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (line_indent_col, same_line_depth, cont_threshold) =
            self.compute_call_cont_threshold(head_tok_idx, span.line);
        let cond = Box::new(self.with_open_call_line(span.line, |this| {
            this.ensure_call_not_closed_before_operand(
                "if",
                span,
                cont_threshold,
                "condition",
            )?;
            this.parse_expr(enclosing_is_void)
        })?);
        let cond_end_line = self
            .pos
            .checked_sub(1)
            .and_then(|idx| self.tokens.get(idx))
            .map_or(span.line, |t| t.span.line);
        let expected_body_col = line_indent_col.saturating_add(4);

        if same_line_depth == 0
            && self.next_starts_indented_block(cond_end_line, expected_body_col)
        {
            let then_branch = Box::new(self.parse_indented_value_or_block(
                line_indent_col,
                expected_body_col,
                "'if' branch",
                span,
                enclosing_is_void,
            )?);
            let mut clauses = vec![(cond, then_branch, span)];
            while let Some(("elif", elif_span)) =
                self.peek_elif_or_else_at_col(Some(line_indent_col))?
            {
                let _ =
                    self.consume_comments_indented_past(line_indent_col.saturating_sub(1), false)?;
                self.pos = self.pos.saturating_add(1);
                let elif_cond = Box::new(
                    self.with_open_call_line(elif_span.line, |this| {
                        this.parse_expr(enclosing_is_void)
                    })?,
                );
                let elif_then = Box::new(self.parse_indented_value_or_block(
                    line_indent_col,
                    expected_body_col,
                    "'elif' branch",
                    elif_span,
                    enclosing_is_void,
                )?);
                clauses.push((elif_cond, elif_then, elif_span));
            }
            let mut acc = if let Some(("else", else_span)) =
                self.peek_elif_or_else_at_col(Some(line_indent_col))?
            {
                let _ =
                    self.consume_comments_indented_past(line_indent_col.saturating_sub(1), false)?;
                self.pos = self.pos.saturating_add(1);
                self.parse_indented_value_or_block(
                    line_indent_col,
                    expected_body_col,
                    "'else' branch",
                    else_span,
                    enclosing_is_void,
                )?
            } else {
                Expr::Nop { span }
            };
            while let Some((c, t, s)) = clauses.pop() {
                acc = Expr::If {
                    cond: c,
                    then_branch: t,
                    else_branch: Box::new(acc),
                    span: s,
                };
            }
            self.last_expr_ended_with_block = true;
            return Ok(acc);
        }

        // Inline `if`: `if <cond> <then> [elif <c> <t>]* [[else] <else>]`
        self.with_open_call_line(span.line, |this| {
            this.ensure_call_not_closed_before_operand(
                "if",
                span,
                cont_threshold,
                "then-branch",
            )?;
            this.inline_if_stop_lines.push(span.line);
            let clauses_and_else: Result<(Vec<(Box<Expr>, Box<Expr>, Span)>, bool)> =
                (|| {
                    let then_branch =
                        Box::new(this.parse_expr(enclosing_is_void)?);
                    let mut clauses = vec![(cond, then_branch, span)];
                    let mut saw_else = false;
                    loop {
                        if let Some((kw, kw_span)) =
                            this.peek_elif_or_else_at_col(None)?
                            && kw_span.line == span.line
                        {
                            let _ = this.consume_comments(false)?;
                            this.pos = this.pos.saturating_add(1);
                            if kw == "elif" {
                                let ec =
                                    Box::new(this.with_open_call_line(span.line, |p| {
                                        p.parse_expr(enclosing_is_void)
                                    })?);
                                let et = Box::new(this.parse_expr(enclosing_is_void)?);
                                clauses.push((ec, et, kw_span));
                                continue;
                            }
                            saw_else = true;
                            break;
                        }
                        if this.peek_call_close(span.line, cont_threshold)?.is_some()
                        {
                            ensure!(
                                clauses.len() == 1,
                                "Inline 'if' with 'elif' starting at {span} requires an 'else' branch"
                            );
                            return Ok((clauses, false));
                        }
                        ensure!(
                            clauses.len() == 1 || saw_else,
                            "Expected 'else' before final branch after 'elif' in inline 'if' starting at {span}"
                        );
                        break;
                    }
                    Ok((clauses, true))
                })();
            let _ = this.inline_if_stop_lines.pop();
            let (mut clauses, has_else) = clauses_and_else?;
            let mut acc = if has_else {
                let else_expr = this.parse_expr(enclosing_is_void)?;
                this.finish_fixed_call("if", span, cont_threshold)?;
                else_expr
            } else {
                Expr::Nop { span }
            };
            while let Some((c, t, s)) = clauses.pop() {
                acc = Expr::If {
                    cond: c,
                    then_branch: t,
                    else_branch: Box::new(acc),
                    span: s,
                };
            }
            Ok(acc)
        })
    }

    fn parse_struct_new_expr(
        &mut self,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let placeholder = match self.dialect {
            StageDialect::StageL3 => "<struct>:",
            StageDialect::StageR3 => "<Struct>:",
        };
        let target_tok = self
            .peek()
            .with_context(|| {
                format!("Expected '{placeholder}' after 'structNew' at {span}")
            })?
            .clone();
        let LexKind::Word(raw_target) = target_tok.kind else {
            bail!(
                "Expected '{placeholder}' after 'structNew' at {}",
                target_tok.span
            );
        };
        let target_prefix = raw_target.strip_suffix(':').with_context(|| {
            format!(
                "Expected ':' ending struct name in 'structNew {raw_target}' at {}",
                target_tok.span
            )
        })?;
        let target = if let Some(sh) = target_prefix.strip_prefix("dc/") {
            SymbolTarget::Dc(parse_dc_shorthand(sh)?)
        } else {
            check_valid_ident(
                target_prefix,
                target_tok.span,
                "structNew target",
            )?;
            SymbolTarget::Ident(target_prefix.to_owned())
        };
        self.pos = self.pos.saturating_add(1);

        let unclosed_msg = format!(
            "Unclosed 'structNew {raw_target}' constructor starting at {span}"
        );
        match self.dialect {
            StageDialect::StageL3 => {
                let fields = self.parse_exprs_until_double_colon(
                    &unclosed_msg,
                    enclosing_is_void,
                )?;
                ensure!(
                    !fields.is_empty(),
                    "'structNew {raw_target}' at {span} must supply at least one positional slot expression"
                );
                Ok(Expr::StructNew {
                    target,
                    fields,
                    span,
                })
            }
            StageDialect::StageR3 => {
                let saved_stops = std::mem::take(&mut self.inline_if_stop_lines);
                let fields_res: Result<Vec<(String, Expr, Span)>> = (|| {
                    let mut fields = Vec::new();
                    loop {
                        let _ = self.consume_comments(false)?;
                        let next = self
                            .peek()
                            .with_context(|| unclosed_msg.clone())?
                            .clone();
                        if matches!(next.kind, LexKind::DoubleColon) {
                            self.pos = self.pos.saturating_add(1);
                            break;
                        }
                        let LexKind::Word(raw_fname) = next.kind else {
                            bail!(
                                "Expected '<field>:' or '}}' in 'structNew {raw_target}' at {}",
                                next.span
                            );
                        };
                        let fname = raw_fname.strip_suffix(':').with_context(|| {
                            format!(
                                "Expected ':' after field identifier '{raw_fname}' in 'structNew {raw_target}' at {} (write '{raw_fname}:')",
                                next.span
                            )
                        })?;
                        check_valid_ident(
                            fname,
                            next.span,
                            "named struct field",
                        )?;
                        self.pos = self.pos.saturating_add(1);
                        let val = self.parse_expr(enclosing_is_void)?;
                        fields.push((fname.to_owned(), val, next.span));
                    }
                    Ok(fields)
                })();
                self.inline_if_stop_lines = saved_stops;
                let fields = fields_res?;
                self.last_expr_ended_with_block = false;
                ensure!(
                    !fields.is_empty(),
                    "'structNew {raw_target}' at {span} must supply at least one field initializer"
                );
                Ok(Expr::NamedStructNew {
                    target,
                    fields,
                    span,
                })
            }
        }
    }

    fn parse_field_selector(
        &mut self,
        op_span: Span,
        op_name: &str,
    ) -> Result<FieldSelector> {
        if self.dialect == StageDialect::StageL3 {
            return Ok(FieldSelector::Slot(
                self.parse_u32_slot_index(op_span, op_name)?,
            ));
        }
        let _ = self.consume_comments(false)?;
        let next = self
            .peek()
            .with_context(|| {
                format!(
                    "Expected field identifier or 'u32:<index>' after '{op_name}' at {op_span}"
                )
            })?
            .clone();
        let LexKind::Word(w) = next.kind else {
            bail!(
                "Expected field identifier or 'u32:<index>' after '{op_name}' at {}",
                next.span
            );
        };
        if w.starts_with("u32:") {
            return Ok(FieldSelector::Slot(
                self.parse_u32_slot_index(op_span, op_name)?,
            ));
        }
        let fname = w.strip_suffix(':').with_context(|| {
            format!(
                "Expected ':' after field identifier '{w}' in '{op_name}' at {} (write '{w}:')",
                next.span
            )
        })?;
        check_valid_ident(fname, next.span, "struct field")?;
        self.pos = self.pos.saturating_add(1);
        Ok(FieldSelector::Named(fname.to_owned()))
    }

    fn parse_field_expr(
        &mut self,
        head_tok_idx: usize,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (_, _, cont_threshold) =
            self.compute_call_cont_threshold(head_tok_idx, span.line);
        self.with_open_call_line(span.line, |this| {
            this.ensure_call_not_closed_before_operand(
                "field",
                span,
                cont_threshold,
                "struct/tuple expression",
            )?;
            let base = Box::new(this.parse_expr(enclosing_is_void)?);
            this.ensure_call_not_closed_before_operand(
                "field",
                span,
                cont_threshold,
                "field selector",
            )?;
            let selector = this.parse_field_selector(span, "field")?;
            this.last_expr_ended_with_block = false;
            this.finish_fixed_call("field", span, cont_threshold)?;
            Ok(match selector {
                FieldSelector::Slot(index) => Expr::Field { base, index, span },
                FieldSelector::Named(field) => {
                    Expr::NamedField { base, field, span }
                }
            })
        })
    }

    fn parse_with_expr(
        &mut self,
        head_tok_idx: usize,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (_, _, cont_threshold) =
            self.compute_call_cont_threshold(head_tok_idx, span.line);
        self.with_open_call_line(span.line, |this| {
            this.ensure_call_not_closed_before_operand(
                "with",
                span,
                cont_threshold,
                "struct/tuple expression",
            )?;
            let base = Box::new(this.parse_expr(enclosing_is_void)?);
            this.ensure_call_not_closed_before_operand(
                "with",
                span,
                cont_threshold,
                "field selector",
            )?;
            let selector = this.parse_field_selector(span, "with")?;
            this.ensure_call_not_closed_before_operand(
                "with",
                span,
                cont_threshold,
                "replacement value",
            )?;
            let value = Box::new(this.parse_expr(enclosing_is_void)?);
            this.finish_fixed_call("with", span, cont_threshold)?;
            Ok(match selector {
                FieldSelector::Slot(index) => Expr::With {
                    base,
                    index,
                    value,
                    span,
                },
                FieldSelector::Named(field) => Expr::NamedWith {
                    base,
                    field,
                    value,
                    span,
                },
            })
        })
    }

    fn try_parse_stager_colon_word_expr(
        &mut self,
        head_tok_idx: usize,
        word: &str,
        raw_word: &str,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Option<Expr>> {
        let Some((prefix, suffix)) = word.split_once(':') else {
            return Ok(None);
        };
        if prefix == "dc" {
            ensure!(
                !suffix.is_empty(),
                "Empty Dc shorthand in 'dc:' literal at {span}"
            );
            let dc = parse_dc_shorthand(suffix)?;
            return Ok(Some(Expr::DcLit { value: dc, span }));
        }
        if prefix == "error" {
            let tag =
                StageRErrorTag::from_keyword(suffix).with_context(|| {
                    format!("Unknown StageR error tag '{word}' at {span}")
                })?;
            return Ok(Some(Expr::ErrorTag { tag, span }));
        }
        if suffix.is_empty()
            || matches!(
                prefix,
                "u8" | "i32" | "u32" | "i64" | "u64" | "i128" | "u128" | "int"
            )
            || parse_tup_type_outer_ctors_for(word, StageDialect::StageR3)
                .is_some()
        {
            return Ok(None);
        }
        if prefix.starts_with("option/") || prefix.starts_with("result/") {
            let segs: Vec<&str> = prefix.split('/').collect();
            let ty =
                parse_type_segments_with_ctx(&segs, span, &self.type_ctx())?;
            return self
                .parse_stager_compound_ctor(
                    head_tok_idx,
                    ty,
                    suffix,
                    span,
                    enclosing_is_void,
                )
                .map(Some);
        }
        let enum_ref = if let Some(sh) = prefix.strip_prefix("dc/")
            && !sh.contains('/')
        {
            StructTypeRef::Dc(parse_dc_shorthand(sh)?)
        } else {
            check_valid_ident(prefix, span, "enum constructor type")?;
            StructTypeRef::Ident(prefix.to_owned())
        };
        check_valid_ident(suffix, span, "enum variant")?;
        let has_payload = self
            .stager_enum_variants
            .get(&enum_ref)
            .and_then(|vars| vars.get(suffix))
            .copied()
            .with_context(|| {
                format!(
                    "Unknown enum variant '{word}' (originally '{raw_word}') at {span}"
                )
            })?;
        let mut args = self.collect_open_call_args(
            head_tok_idx,
            span,
            enclosing_is_void,
        )?;
        let expected_arity = usize::from(has_payload);
        Self::ensure_arity(
            &format!("Enum constructor '{word}'"),
            span,
            expected_arity,
            args.len(),
        )?;
        let payload = args.pop().map(Box::new);
        Ok(Some(Expr::EnumVariant {
            enum_ty: enum_ref,
            variant: suffix.to_owned(),
            payload,
            span,
        }))
    }

    fn parse_stager_compound_ctor(
        &mut self,
        head_tok_idx: usize,
        ty: StageLType,
        ctor_kind: &str,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        match ty {
            StageLType::Option(inner_ty) => match ctor_kind {
                "none" => Ok(Expr::OptionNone {
                    inner_ty: *inner_ty,
                    span,
                }),
                "some" => {
                    let mut args = self.collect_open_call_args(
                        head_tok_idx,
                        span,
                        enclosing_is_void,
                    )?;
                    Self::ensure_arity(
                        "'option/...:some'",
                        span,
                        1,
                        args.len(),
                    )?;
                    let value = Box::new(args.remove(0));
                    Ok(Expr::OptionSome {
                        inner_ty: *inner_ty,
                        value,
                        span,
                    })
                }
                other => bail!(
                    "Invalid option constructor ':{other}' at {span} (expected ':none' or ':some')"
                ),
            },
            StageLType::Result(ok_ty) => match ctor_kind {
                "ok" => {
                    let mut args = self.collect_open_call_args(
                        head_tok_idx,
                        span,
                        enclosing_is_void,
                    )?;
                    Self::ensure_arity("'result/...:ok'", span, 1, args.len())?;
                    let value = Box::new(args.remove(0));
                    Ok(Expr::ResultOk {
                        ok_ty: *ok_ty,
                        value,
                        span,
                    })
                }
                "err" => {
                    let mut args = self.collect_open_call_args(
                        head_tok_idx,
                        span,
                        enclosing_is_void,
                    )?;
                    Self::ensure_arity(
                        "'result/...:err'",
                        span,
                        1,
                        args.len(),
                    )?;
                    let error = Box::new(args.remove(0));
                    Ok(Expr::ResultErr {
                        ok_ty: *ok_ty,
                        error,
                        span,
                    })
                }
                other => bail!(
                    "Invalid result constructor ':{other}' at {span} (expected ':ok' or ':err')"
                ),
            },
            other => bail!(
                "Unexpected constructor ':{ctor_kind}' for non-sum type '{other}' at {span}"
            ),
        }
    }

    fn parse_exprs_until_double_colon(
        &mut self,
        unclosed_msg: &str,
        enclosing_is_void: bool,
    ) -> Result<Vec<Expr>> {
        let saved_stops = std::mem::take(&mut self.inline_if_stop_lines);
        let res: Result<Vec<Expr>> = (|| {
            let mut items = Vec::new();
            loop {
                let _ = self.consume_comments(false)?;
                let next = self
                    .peek()
                    .with_context(|| unclosed_msg.to_owned())?
                    .clone();
                if matches!(next.kind, LexKind::DoubleColon) {
                    self.pos = self.pos.saturating_add(1);
                    break;
                }
                items.push(self.parse_expr(enclosing_is_void)?);
            }
            Ok(items)
        })();
        self.inline_if_stop_lines = saved_stops;
        self.last_expr_ended_with_block = false;
        res
    }

    fn parse_list_literal_body(
        &mut self,
        elem_ty: StageLType,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let elements = self.parse_exprs_until_double_colon(
            &format!("Unclosed list literal starting at {span}"),
            enclosing_is_void,
        )?;
        Ok(Expr::List {
            elem_ty,
            elements,
            span,
        })
    }

    fn parse_shared_tail_word_expr(
        &mut self,
        head_tok_idx: usize,
        word: &str,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        if let Some(lit) =
            parse_typed_int_literal_for(word, span, self.dialect)?
        {
            return Ok(Expr::Int { value: lit, span });
        }

        if let Some(elem_ty) =
            parse_list_opener_with_ctx(word, span, &self.type_ctx())?
        {
            return self.parse_list_literal_body(
                elem_ty,
                span,
                enclosing_is_void,
            );
        }

        if parse_tup_type_outer_ctors_for(word, self.dialect).is_some() {
            self.pos = self.pos.saturating_sub(1);
            let (ty, close_tok) = self.parse_type_from_tokens("tuple type")?;
            let suffix_tok_idx = self.pos;
            let next_tok = self
                .peek()
                .with_context(|| {
                    format!(
                        "Expected '/name', '/dc/<shorthand>', or constructor suffix immediately after '{ty}' at {}",
                        close_tok.span
                    )
                })?
                .clone();
            ensure!(
                next_tok.span.line == close_tok.span.line
                    && next_tok.span.col == close_tok.end_col,
                "Expected '/name', '/dc/<shorthand>', or constructor suffix attached with no whitespace after '{ty}' at {}",
                close_tok.span
            );
            let LexKind::Word(ref suffix_word) = next_tok.kind else {
                bail!(
                    "Expected '/name', '/dc/<shorthand>', or constructor suffix immediately after '{ty}' at {}",
                    next_tok.span
                );
            };
            if suffix_word == ":" {
                let StageLType::List(elem_ty) = ty else {
                    bail!(
                        "Unexpected ':' list constructor suffix after non-list type '{ty}' at {}",
                        next_tok.span
                    );
                };
                self.pos = self.pos.saturating_add(1);
                return self.parse_list_literal_body(
                    *elem_ty,
                    span,
                    enclosing_is_void,
                );
            }
            if self.dialect == StageDialect::StageR3
                && let Some(ctor_base) = suffix_word.strip_prefix(':')
            {
                let (ctor_kind, suffix_prop_count) =
                    strip_trailing_prop(ctor_base);
                self.pos = self.pos.saturating_add(1);
                let ctor_expr = self.parse_stager_compound_ctor(
                    suffix_tok_idx,
                    ty,
                    ctor_kind,
                    next_tok.span,
                    enclosing_is_void,
                )?;
                return Ok(wrap_propagate(ctor_expr, suffix_prop_count, span));
            }
            let (raw_target_word, suffix_prop_count) =
                if self.dialect == StageDialect::StageR3 {
                    strip_trailing_prop(suffix_word)
                } else {
                    (suffix_word.as_str(), 0usize)
                };
            let target = if let Some(sh) = raw_target_word.strip_prefix("/dc/")
            {
                SymbolTarget::Dc(parse_dc_shorthand(sh)?)
            } else if let Some(name) = raw_target_word.strip_prefix('/') {
                ensure!(
                    !name.contains('/'),
                    "Expected '/name' or '/dc/<shorthand>' after '{ty}' at {}, found '{suffix_word}'",
                    next_tok.span
                );
                check_valid_ident(name, next_tok.span, "binding")?;
                SymbolTarget::Ident(name.to_owned())
            } else {
                bail!(
                    "Expected '/name' or '/dc/<shorthand>' immediately after '{ty}' at {}, found '{suffix_word}'",
                    next_tok.span
                );
            };
            self.pos = self.pos.saturating_add(1);
            let val_expr = Expr::ValueRef {
                ty: Some(ty),
                target,
                span,
            };
            return Ok(wrap_propagate(val_expr, suffix_prop_count, span));
        }

        if word.starts_with("v/") {
            ensure!(
                self.dialect == StageDialect::StageR3,
                "Inline anonymous routine call '{word}' at {span} belongs to StageR 3; declare a local named routine with 'const v/<RETURN>/<name> ...' in StageL 3"
            );
            return self.parse_inline_anon_call(
                head_tok_idx,
                word,
                span,
                enclosing_is_void,
            );
        }

        if word.contains('/') {
            if let Some(sh) = word.strip_prefix("dc/")
                && !sh.contains('/')
                && (self.dialect == StageDialect::StageL3
                    || parse_dc_shorthand(sh).is_ok())
            {
                let dc = parse_dc_shorthand(sh)?;
                let arity = if is_enclosing_routine_source_dc(
                    self.syntax_resolver,
                    dc,
                ) {
                    self.enclosing_routine_arities
                        .last()
                        .copied()
                        .with_context(|| {
                            format!(
                                "Enclosing-routine reference 'dc/{sh}' at {span} is only allowed inside a routine body"
                            )
                        })?
                } else {
                    self.lookup_verb_arity(word).with_context(|| {
                        format!(
                            "Unknown direct Dc routine 'dc/{sh}' at {span} (arity unknown without import or declaration)"
                        )
                    })?
                };
                let args = self.collect_open_call_args(
                    head_tok_idx,
                    span,
                    enclosing_is_void,
                )?;
                Self::ensure_arity(
                    &format!("Routine 'dc/{sh}'"),
                    span,
                    arity,
                    args.len(),
                )?;
                return Ok(Expr::Call {
                    target: SymbolTarget::Dc(dc),
                    args,
                    span,
                });
            }
            let (ty, target) =
                parse_value_ref_word_with_ctx(word, span, &self.type_ctx())?;
            return Ok(Expr::ValueRef { ty, target, span });
        }

        check_valid_ident(word, span, "routine call")?;
        let arity = self
            .lookup_verb_arity(word)
            .with_context(|| format!("Unknown routine '{word}' at {span}"))?;
        let args = self.collect_open_call_args(
            head_tok_idx,
            span,
            enclosing_is_void,
        )?;
        Self::ensure_arity(
            &format!("Routine '{word}'"),
            span,
            arity,
            args.len(),
        )?;
        Ok(Expr::Call {
            target: SymbolTarget::Ident(word.to_owned()),
            args,
            span,
        })
    }

    fn parse_inline_anon_call(
        &mut self,
        head_tok_idx: usize,
        word: &str,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (line_indent_col, _, single_line_cont_thresh) =
            self.compute_call_cont_threshold(head_tok_idx, span.line);
        let expected_close_col = line_indent_col.saturating_add(4);
        let expected_body_col = line_indent_col.saturating_add(8);

        let (return_type, extra_props) =
            self.parse_anon_routine_ret_after_head(word, span)?;
        let mut params = Vec::new();
        let open_dd_span = loop {
            let _ = self.consume_comments(false)?;
            let next = self
                .peek()
                .with_context(|| {
                    format!(
                        "Expected '}}' opening inline routine body for '{word}' starting at {span}"
                    )
                })?
                .clone();
            if next.span.line > span.line {
                ensure!(
                    next.span.col >= expected_close_col,
                    "Parameter/header continuation at {} for inline routine starting at {span} must be indented to at least column {expected_close_col}",
                    next.span
                );
            }
            if matches!(next.kind, LexKind::DoubleColon) {
                self.pos = self.pos.saturating_add(1);
                break next.span;
            }
            ensure!(
                !matches!(next.kind, LexKind::Dot),
                "Expected '}}' opening inline routine body for '{word}' starting at {span}, found '.' at {}",
                next.span
            );
            let (ty, pname, pspan) =
                self.parse_typed_name_from_tokens("on inline routine header")?;
            params.push(Param {
                ty,
                name: pname,
                span: pspan,
            });
        };

        let arity = params.len();
        let is_void = return_type == StageLType::Void;
        let first_body_tok = self.peek().with_context(|| {
            format!("Unclosed inline routine starting at {span}")
        })?;
        let starts_on_open_line = first_body_tok.span.line == open_dd_span.line;

        let saved_stops = std::mem::take(&mut self.inline_if_stop_lines);
        self.enclosing_routine_arities.push(arity);
        let body_res = if starts_on_open_line {
            self.parse_single_line_inline_routine_body(
                span,
                open_dd_span.line,
                line_indent_col,
                expected_body_col,
                is_void,
            )
        } else {
            self.parse_multiline_inline_routine_body(
                span,
                open_dd_span.line,
                line_indent_col,
                is_void,
            )
        };
        let _ = self.enclosing_routine_arities.pop();
        self.inline_if_stop_lines = saved_stops;
        let (body, close_dd_line) = body_res?;
        self.last_expr_ended_with_block = false;

        let args_cont_thresh = if starts_on_open_line {
            single_line_cont_thresh
        } else {
            expected_close_col
        };
        let args = self.with_open_call_line(close_dd_line, |this| {
            this.collect_remaining_call_args(
                close_dd_line,
                args_cont_thresh,
                enclosing_is_void,
            )
        })?;
        Self::ensure_arity("Inline routine call", span, arity, args.len())?;

        let inline_expr = Expr::InlineCall {
            routine: Box::new(AnonRoutine {
                return_type,
                params,
                is_slurpy: false,
                body,
                span,
            }),
            args,
            span,
        };
        Ok(wrap_propagate(inline_expr, extra_props, span))
    }

    fn parse_single_line_inline_routine_body(
        &mut self,
        span: Span,
        open_line: usize,
        line_indent_col: usize,
        expected_body_col: usize,
        is_void: bool,
    ) -> Result<(Expr, usize)> {
        let mut stmts = Vec::new();
        let close_line = loop {
            let mut pc = self.consume_comments(false)?;
            for c in pc.comments.drain(..) {
                stmts.push(BlockItem::Comment(c));
            }
            let next = self
                .peek()
                .with_context(|| {
                    format!("Unclosed inline routine starting at {span}")
                })?
                .clone();
            ensure!(
                next.span.line == open_line,
                "Multi-line inline routine starting at {span} must begin its body on a new line indented to column {expected_body_col} (+8 spaces from line start column {line_indent_col}), found newline continuation at {}",
                next.span
            );
            if matches!(next.kind, LexKind::DoubleColon) {
                self.pos = self.pos.saturating_add(1);
                break next.span.line;
            }
            if matches!(next.kind, LexKind::Dot) {
                self.pos = self.pos.saturating_add(1);
                continue;
            }
            let stmt = self.parse_expr(is_void)?;
            stmts.push(BlockItem::Expr(stmt));
            if let Some(after) = self.peek()
                && matches!(after.kind, LexKind::Dot)
            {
                self.pos = self.pos.saturating_add(1);
            }
        };
        let body = if stmts.is_empty() {
            Expr::Nop { span }
        } else {
            collapse_single_expr_block(stmts, span)
        };
        Ok((body, close_line))
    }

    fn parse_multiline_inline_routine_body(
        &mut self,
        span: Span,
        open_line: usize,
        line_indent_col: usize,
        is_void: bool,
    ) -> Result<(Expr, usize)> {
        let expected_close_col = line_indent_col.saturating_add(4);
        let expected_body_col = line_indent_col.saturating_add(8);

        let nested_sigs = self.prescan_nested_verb_arities(
            self.pos,
            NestedVerbPrescanScope::InlineAnonBody {
                close_col: expected_close_col,
                body_col: expected_body_col,
            },
        )?;
        let mut inner_scope = HashMap::new();
        for (k, v) in nested_sigs {
            ensure!(
                !inner_scope.contains_key(&k),
                "Duplicate nested routine name '{k}' inside inline routine at {span}"
            );
            inner_scope.insert(k, v);
        }
        self.verb_scopes.push(inner_scope);

        let mut stmts = Vec::new();
        let mut prev_line = open_line;
        let close_res: Result<usize> = (|| {
            loop {
                while let Some(ctok) = self.peek().cloned() {
                    if ctok.span.col <= expected_close_col {
                        break;
                    }
                    let LexKind::Comment {
                        inline,
                        text,
                        dc_directive,
                    } = ctok.kind
                    else {
                        break;
                    };
                    ensure!(
                        dc_directive.is_none(),
                        "': @dc' directive comment at {} is only allowed directly above top-level declarations",
                        ctok.span
                    );
                    ensure!(
                        ctok.span.line > prev_line,
                        "Comment at {} inside multi-line inline routine body must start on a new line",
                        ctok.span
                    );
                    ensure!(
                        ctok.span.col == expected_body_col,
                        "Invalid comment indentation inside multi-line inline routine body at {} (expected column {expected_body_col}, +8 spaces from line start column {line_indent_col}, found column {})",
                        ctok.span,
                        ctok.span.col
                    );
                    prev_line = ctok.span.line;
                    stmts.push(BlockItem::Comment(super::super::ast::Comment {
                        inline,
                        text,
                        span: ctok.span,
                    }));
                    self.pos = self.pos.saturating_add(1);
                }
                let next = self
                    .peek()
                    .with_context(|| {
                        format!("Unclosed inline routine starting at {span}")
                    })?
                    .clone();
                if matches!(next.kind, LexKind::DoubleColon)
                    && next.span.col == expected_close_col
                {
                    ensure!(
                        next.span.line > prev_line,
                        "Closing '}}' of multi-line inline routine at {} must start on its own line indented to column {expected_close_col}",
                        next.span
                    );
                    self.pos = self.pos.saturating_add(1);
                    return Ok(next.span.line);
                }
                ensure!(
                    next.span.line > prev_line,
                    "Statement at {} inside multi-line inline routine body must start on a new line indented to column {expected_body_col}",
                    next.span
                );
                ensure!(
                    next.span.col == expected_body_col,
                    "Invalid indentation inside multi-line inline routine body at {} (expected column {expected_body_col}, +8 spaces from line start column {line_indent_col}, found column {})",
                    next.span,
                    next.span.col
                );

                let stmt_tok_start = self.pos;
                let stmt = self.parse_block_statement(is_void)?;
                stmts.push(BlockItem::Expr(stmt));

                for tok in self
                    .tokens
                    .get(stmt_tok_start..self.pos)
                    .into_iter()
                    .flatten()
                {
                    ensure!(
                        tok.span.col >= expected_body_col,
                        "Continuation line at {} inside multi-line inline routine body must stay indented to at least column {expected_body_col} (found column {})",
                        tok.span,
                        tok.span.col
                    );
                    prev_line = tok.span.line;
                }
            }
        })();
        let _ = self.verb_scopes.pop();
        let close_line = close_res?;

        let body = if stmts.is_empty() {
            Expr::Nop { span }
        } else {
            collapse_single_expr_block(stmts, span)
        };
        Ok((body, close_line))
    }

    fn parse_u32_slot_index(
        &mut self,
        op_span: Span,
        op_name: &str,
    ) -> Result<u32> {
        let _ = self.consume_comments(false)?;
        let tok = self
            .peek()
            .with_context(|| {
                format!(
                    "Expected 'u32:<index>' slot index for '{op_name}' at {op_span}"
                )
            })?
            .clone();
        let LexKind::Word(w) = tok.kind else {
            bail!(
                "Expected 'u32:<index>' slot index for '{op_name}' at {}",
                tok.span
            );
        };
        let Some(TypedIntLit::U32(idx)) =
            parse_typed_int_literal_for(&w, tok.span, self.dialect)?
        else {
            bail!(
                "Expected 'u32:<index>' compile-time slot index for '{op_name}' at {}, found '{w}'",
                tok.span
            );
        };
        self.pos = self.pos.saturating_add(1);
        Ok(idx)
    }

    fn parse_colon_type_operand(
        &mut self,
        op_span: Span,
        op_name: &str,
    ) -> Result<StageLType> {
        let _ = op_span;
        let desc = format!("type operand for '{op_name}'");
        let (ty, _) = self.parse_colon_type_from_tokens(&desc)?;
        Ok(ty)
    }

    fn parse_match_expr(
        &mut self,
        head_tok_idx: usize,
        span: Span,
        enclosing_is_void: bool,
    ) -> Result<Expr> {
        let (m_line_indent_col, _, cont_threshold) =
            self.compute_call_cont_threshold(head_tok_idx, span.line);
        let scrutinee =
            Box::new(self.with_open_call_line(span.line, |this| {
                this.ensure_call_not_closed_before_operand(
                    "match",
                    span,
                    cont_threshold,
                    "scrutinee",
                )?;
                this.parse_expr(enclosing_is_void)
            })?);

        // 0-arm match (`match <scrutinee> }`)
        if let Some(next) = self.peek_skip_comments()
            && matches!(next.kind, LexKind::DoubleColon)
        {
            let _ = self.consume_comments(false)?;
            self.pos = self.pos.saturating_add(1);
            self.last_expr_ended_with_block = false;
            return Ok(Expr::Match {
                scrutinee,
                arms: Vec::new(),
                fallback: None,
                span,
            });
        }

        let arm_col = m_line_indent_col.saturating_add(4);
        let mut arms = Vec::new();
        let mut fallback: Option<Box<Expr>> = None;
        let saved_stops = std::mem::take(&mut self.inline_if_stop_lines);

        let loop_res: Result<()> = (|| {
            loop {
                let Some(peek_code) = self.peek_skip_comments().cloned() else {
                    break;
                };
                if peek_code.span.col < arm_col {
                    break;
                }
                let pc = self
                    .consume_comments_indented_past(m_line_indent_col, false)?;
                let next = self
                    .peek()
                    .with_context(|| {
                        format!("Unexpected EOF in 'match' starting at {span}")
                    })?
                    .clone();
                ensure!(
                    next.span.col == arm_col,
                    "Invalid arm indentation in 'match' starting at {span} (expected column {arm_col}, found column {} at {})",
                    next.span.col,
                    next.span
                );
                match &next.kind {
                    LexKind::Word(w) if w == "case" => {
                        ensure!(
                            fallback.is_none(),
                            "'case' arm at {} cannot follow 'else' arm in 'match' starting at {span}",
                            next.span
                        );
                        self.pos = self.pos.saturating_add(1);
                        let _ = self.consume_comments(false)?;
                        let var_tok = self
                            .peek()
                            .with_context(|| {
                                format!(
                                    "Expected variant name after 'case' at {}",
                                    next.span
                                )
                            })?
                            .clone();
                        let LexKind::Word(raw_variant) = var_tok.kind else {
                            bail!(
                                "Expected variant name after 'case' at {}",
                                var_tok.span
                            );
                        };
                        let (variant, binding) = if let Some(unit_var) =
                            raw_variant.strip_suffix(':')
                        {
                            check_valid_ident(
                                unit_var,
                                var_tok.span,
                                "match case variant",
                            )?;
                            self.pos = self.pos.saturating_add(1);
                            (unit_var.to_owned(), None)
                        } else {
                            check_valid_ident(
                                &raw_variant,
                                var_tok.span,
                                "match case variant",
                            )?;
                            self.pos = self.pos.saturating_add(1);
                            if let Some(cand_tok) = self.peek_skip_comments()
                                && cand_tok.span.line > var_tok.span.line
                            {
                                let expected_bind_col =
                                    arm_col.saturating_add(8);
                                ensure!(
                                    cand_tok.span.col == expected_bind_col,
                                    "Multi-line 'case {raw_variant}' binding at {} must be indented to column {expected_bind_col} (+8 spaces from 'case' column {arm_col})",
                                    cand_tok.span
                                );
                            }
                            let bind = self
                                .parse_colon_typed_name_from_tokens(
                                    "in 'case' arm",
                                )
                                .with_context(|| {
                                    format!(
                                        "Expected ':' after unit variant ('case {raw_variant}:') or 'TYPE/name:' payload binding after 'case {raw_variant}' at {}",
                                        var_tok.span
                                    )
                                })?;
                            (raw_variant, Some(bind))
                        };
                        let head_end_line = self
                            .pos
                            .checked_sub(1)
                            .and_then(|idx| self.tokens.get(idx))
                            .map_or(var_tok.span.line, |t| t.span.line);
                        let arm_body_col = arm_col.saturating_add(4);
                        let body = if self.next_starts_indented_block(
                            head_end_line,
                            arm_body_col,
                        ) {
                            self.parse_indented_value_or_block(
                                arm_col,
                                arm_body_col,
                                "'case' arm",
                                next.span,
                                enclosing_is_void,
                            )?
                        } else {
                            let (b, ended_block) =
                                self.parse_stmt_expr(enclosing_is_void)?;
                            if !ended_block {
                                self.expect_dot("after inline 'case' arm")?;
                            }
                            b
                        };
                        arms.push(MatchArm {
                            variant,
                            binding,
                            body,
                            comments_before: pc.comments,
                            span: next.span,
                        });
                    }
                    LexKind::Word(w) if w == "else" => {
                        ensure!(
                            fallback.is_none(),
                            "Duplicate 'else' arm at {} in 'match' starting at {span}",
                            next.span
                        );
                        self.pos = self.pos.saturating_add(1);
                        let arm_body_col = arm_col.saturating_add(4);
                        let fb = if self.next_starts_indented_block(
                            next.span.line,
                            arm_body_col,
                        ) {
                            self.parse_indented_value_or_block(
                                arm_col,
                                arm_body_col,
                                "'else' arm",
                                next.span,
                                enclosing_is_void,
                            )?
                        } else {
                            let (b, ended_block) =
                                self.parse_stmt_expr(enclosing_is_void)?;
                            if !ended_block {
                                self.expect_dot(
                                    "after inline 'else' arm in 'match'",
                                )?;
                            }
                            b
                        };
                        fallback = Some(Box::new(fb));
                    }
                    _ => {
                        bail!(
                            "Expected 'case' or 'else' arm in 'match' at {}, found {:?}",
                            next.span,
                            next.kind
                        );
                    }
                }
            }
            Ok(())
        })();
        self.inline_if_stop_lines = saved_stops;
        loop_res?;

        ensure!(
            !arms.is_empty() || fallback.is_some(),
            "'match' expression starting at {span} has no 'case' or 'else' arms (use 'match <scrutinee> }}' for an empty never-scrutinee match)"
        );
        self.last_expr_ended_with_block = true;
        Ok(Expr::Match {
            scrutinee,
            arms,
            fallback,
            span,
        })
    }
}
