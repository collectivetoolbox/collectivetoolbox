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

//! List/subtype constraint checking and whole-document strict grammar validation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl DcDocumentNavigator<'_> {
    pub(super) fn enter_list_body_after_header(
        &mut self,
        list_start: u64,
        list_end: u64,
        ctx: &mut SyntaxEvalContext<'_>,
    ) -> Result<Option<(u64, u64)>> {
        let Some((list_open, after_list_open)) =
            self.read_token_or_binary_at(list_start)?
        else {
            return Ok(None);
        };
        if !list_open.fills_role_with(DcRole::BeginList, ctx.resolver) {
            return Ok(None);
        }
        let list_target = CharTarget::from_u128(list_open.to_u128())
            .context("Missing list target")?;
        // Reason for fallback: default closer for BeginList is DC_END_LIST.
        let list_closer = ctx
            .resolver
            .closer_for_opener(&list_target)
            .map_or(ctb_formats_dcdata::dc::DC_END_LIST, DcChar::from_u128);
        let close_len = self.char_encoded_len(list_closer);
        if list_end < after_list_open.saturating_add(close_len) {
            return Ok(None);
        }
        let list_body_end = list_end.saturating_sub(close_len);
        self.active_span = DcByteSpan::new(after_list_open, list_body_end);
        self.cursor = after_list_open;
        let header = ctx.resolver.container_header_elements(&list_target);
        if !self.eval_fixed_prefix_operands(header, ctx)? || ctx.has_errors {
            return Ok(None);
        }
        Ok(Some((after_list_open, list_body_end)))
    }

    pub(super) fn eval_constrained_equivalent_list(
        &mut self,
        after_wrapper_tag: u64,
        wrapper_end: u64,
        term: &SyntaxTerm,
        ctx: &mut SyntaxEvalContext<'_>,
    ) -> Result<bool> {
        if ctx.depth >= ctx.max_depth {
            ctx.has_errors = true;
            ctx.diagnostics.push(SyntaxDiagnostic {
                message:
                    "Constrained representation expansion depth limit reached"
                        .to_owned(),
                token_offset: after_wrapper_tag,
                is_error: true,
            });
            return Ok(false);
        }
        let saved_span = self.active_span;
        let mut sub_ctx = ctx.clone();
        sub_ctx.depth = sub_ctx.depth.saturating_add(1);
        let Some((after_list_open, list_body_end)) = self
            .enter_list_body_after_header(
                after_wrapper_tag,
                wrapper_end,
                &mut sub_ctx,
            )?
        else {
            self.active_span = saved_span;
            return Ok(false);
        };

        let value_term = SyntaxTerm::NamedConstruct {
            name: "value".to_owned(),
            subtype: None,
            capture_var: None,
        };
        let mut matched_any = false;
        while self.cursor < list_body_end {
            let elem_start = self.cursor;
            let Some((tok, after_tok)) =
                self.read_token_or_binary_at(elem_start)?
            else {
                break;
            };
            if tok.fills_role_with(DcRole::ListElementSeparator, ctx.resolver) {
                self.cursor = after_tok;
                continue;
            }
            self.cursor = elem_start;
            self.active_span = saved_span;
            let mut cand_ctx = sub_ctx.clone();
            let cand_ok = self.eval_term_single(term, &mut cand_ctx)?;
            self.active_span = DcByteSpan::new(after_list_open, list_body_end);
            if cand_ok
                && !cand_ctx.has_errors
                && self.cursor > elem_start
                && self.cursor <= list_body_end
            {
                matched_any = true;
                continue;
            }
            self.cursor = elem_start;
            if let Some(unconstrained) = term.unconstrained() {
                self.active_span = saved_span;
                let mut trial_ctx = sub_ctx.clone();
                let trial_ok =
                    self.eval_term_single(&unconstrained, &mut trial_ctx)?;
                self.active_span =
                    DcByteSpan::new(after_list_open, list_body_end);
                if trial_ok
                    && !trial_ctx.has_errors
                    && self.cursor <= list_body_end
                {
                    self.active_span = saved_span;
                    return Ok(false);
                }
                self.cursor = elem_start;
            }
            self.active_span = saved_span;
            let mut val_ctx = sub_ctx.clone();
            let val_ok = self.eval_term_single(&value_term, &mut val_ctx)?;
            self.active_span = DcByteSpan::new(after_list_open, list_body_end);
            if val_ok
                && !val_ctx.has_errors
                && self.cursor > elem_start
                && self.cursor <= list_body_end
            {
                continue;
            }
            self.active_span = saved_span;
            return Ok(false);
        }
        self.active_span = saved_span;
        Ok(matched_any)
    }

    pub(super) fn try_eval_raw_binary_construct(
        &mut self,
        construct_name: &str,
        subtype: Option<&SubtypeConstraint>,
        start_offset: u64,
        ctx: &mut SyntaxEvalContext<'_>,
    ) -> Result<Option<bool>> {
        let Some((
            end_offset,
            DcFrameHeaderInfo::Binary {
                data_type,
                payload_len,
                ..
            },
        )) = self.try_scan_raw_binary_at(
            start_offset,
            &ctx.policy,
            ctx.resolver,
        )?
        else {
            return Ok(None);
        };
        if ctx.validate_interiors
            && matches!(self.backend, NavBackend::SeekableFile { .. })
        {
            self.parse_binary_arena_node(
                DcByteSpan::new(start_offset, end_offset),
                &ctx.policy,
                ctx.resolver,
            )?;
        }
        match construct_name {
            "value" if subtype.is_none() => {
                self.cursor = end_offset;
                Ok(Some(true))
            }
            "typed_data" => {
                let Some(ref dt) = data_type else {
                    return Ok(Some(false));
                };
                let mut sub_nav = DcDocumentNavigator::from_dc_str(dt);
                let mut sub_ctx = SyntaxEvalContext::new(ctx.resolver, None);
                sub_ctx.policy.clone_from(&ctx.policy);
                let type_term = SyntaxTerm::NamedConstruct {
                    name: "type".to_owned(),
                    subtype: subtype.cloned(),
                    capture_var: None,
                };
                if sub_nav.eval_term_single(&type_term, &mut sub_ctx)?
                    && sub_nav.position() == sub_nav.active_span().end
                {
                    self.cursor = end_offset;
                    Ok(Some(true))
                } else {
                    Ok(Some(false))
                }
            }
            "data" => {
                if let Some(sub) = subtype {
                    let Some((expected_fmt_id, expected_fmt, expected_bytes)) =
                        parse_data_subtype_constraint(sub, start_offset, ctx)
                    else {
                        return Ok(Some(false));
                    };
                    if expected_fmt.is_some() {
                        let actual_id = data_type.as_ref().and_then(|dt| {
                            let mut chars = dt.chars();
                            let first_ch = chars.next()?;
                            if first_ch.fills_role_with(
                                DcRole::BeginTypeDef,
                                ctx.resolver,
                            ) {
                                chars.next().map(DcChar::to_u128)
                            } else {
                                Some(first_ch.to_u128())
                            }
                        });
                        if !data_format_id_matches(
                            expected_fmt_id,
                            actual_id,
                            ctx.resolver,
                        ) {
                            return Ok(Some(false));
                        }
                    }
                    if let Some(req_bytes) = expected_bytes
                        && payload_len != u64::try_from(req_bytes)?
                    {
                        return Ok(Some(false));
                    }
                }
                self.cursor = end_offset;
                Ok(Some(true))
            }
            _ => Ok(None),
        }
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "Post-match constraint validation checks subtype, capture, and span parameters together"
    )]
    pub(super) fn validate_matched_construct(
        &mut self,
        construct_name: &str,
        subtype: Option<&SubtypeConstraint>,
        capture_var: Option<&str>,
        list_len_arg: Option<&str>,
        term_checkpoint: &NavigatorCheckpoint,
        start_offset: u64,
        from_spliced: bool,
        ctx: &mut SyntaxEvalContext<'_>,
    ) -> Result<bool> {
        match construct_name {
            "list" if subtype.is_some() || list_len_arg.is_some() => {
                if from_spliced {
                    let consumed =
                        self.consumed_tokens_since(term_checkpoint)?;
                    let mut mstr = DcMstring::new();
                    for ch in consumed {
                        mstr.push_char(ch.to_u128());
                    }
                    let mut sub_nav = DcDocumentNavigator::from_mstr(&mstr);
                    // Reason for fallback: length overflow yields 0 for an empty span.
                    let list_end = u64::try_from(mstr.len()).unwrap_or(0);
                    sub_nav.eval_list_constraints(
                        0,
                        list_end,
                        subtype,
                        list_len_arg,
                        ctx,
                    )
                } else {
                    let list_end = self.cursor;
                    let ok = self.eval_list_constraints(
                        start_offset,
                        list_end,
                        subtype,
                        list_len_arg,
                        ctx,
                    )?;
                    if ok {
                        self.cursor = list_end;
                    }
                    Ok(ok)
                }
            }
            "string" | "Routine" => {
                let prefix =
                    self.consumed_prefix_tokens_since(term_checkpoint, 3)?;
                if construct_name == "string" {
                    let Some(&type_dc) = prefix.get(2) else {
                        return Ok(false);
                    };
                    if !type_dc
                        .fills_role_with(DcRole::TypeString, ctx.resolver)
                        && !type_dc
                            .fills_role_with(DcRole::TypeAny, ctx.resolver)
                    {
                        return Ok(false);
                    }
                }
                let Some(sub) = subtype else {
                    return Ok(true);
                };
                if construct_name == "Routine"
                    && prefix.first().is_some_and(|ch| {
                        ch.fills_role_with(DcRole::BeginRoutine, ctx.resolver)
                    })
                {
                    return Ok(false);
                }
                if ctx.depth >= ctx.max_depth {
                    ctx.has_errors = true;
                    ctx.diagnostics.push(SyntaxDiagnostic {
                        message:
                            "String constraint expansion depth limit reached"
                                .to_owned(),
                        token_offset: start_offset,
                        is_error: true,
                    });
                    return Ok(false);
                }
                let SubtypeConstraint::Pattern(sub_pattern) = sub else {
                    ctx.has_errors = true;
                    ctx.diagnostics.push(SyntaxDiagnostic {
                        message: format!(
                            "Invalid string constraint: {}",
                            sub.format_dsl()
                        ),
                        token_offset: start_offset,
                        is_error: true,
                    });
                    return Ok(false);
                };
                let decoded_payload: Vec<DcChar> = if !from_spliced
                    && self.cursor > term_checkpoint.cursor
                {
                    let end_cp = self.save_checkpoint();
                    self.restore_checkpoint(*term_checkpoint);
                    let decoded_res = self
                        .decode_literal_from_cursor(&ctx.policy, ctx.resolver);
                    self.restore_checkpoint(end_cp);
                    let (_, decoded_mstr) = decoded_res?;
                    let dc_str = decoded_mstr
                        .to_dc_string_with_policy_and_resolver(
                            &ctx.policy,
                            ctx.resolver,
                        )?;
                    dc_str.chars().collect()
                } else {
                    let consumed =
                        self.consumed_tokens_since(term_checkpoint)?;
                    let mut payload_start = 4usize;
                    if consumed.get(1).is_some_and(|ch| {
                        ch.fills_role_with(DcRole::BeginTypeDef, ctx.resolver)
                    }) {
                        let mut depth = 0usize;
                        for (idx, ch) in consumed.iter().enumerate().skip(1) {
                            if ch.fills_role_with(
                                DcRole::BeginTypeDef,
                                ctx.resolver,
                            ) {
                                depth = depth.saturating_add(1);
                            } else if ch.fills_role_with(
                                DcRole::EndTypeDef,
                                ctx.resolver,
                            ) {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    payload_start = idx.saturating_add(1);
                                    break;
                                }
                            }
                        }
                    }
                    let Some(payload_slice) = consumed
                        .get(payload_start..consumed.len().saturating_sub(1))
                    else {
                        return Ok(false);
                    };
                    let mut out = Vec::with_capacity(payload_slice.len());
                    let mut iter = payload_slice.iter().copied();
                    while let Some(ch) = iter.next() {
                        if ch.fills_role_with(DcRole::Escape, ctx.resolver) {
                            if let Some(esc) = iter.next() {
                                out.push(esc);
                            }
                        } else {
                            out.push(ch);
                        }
                    }
                    out
                };
                let mut sub_nav =
                    DcDocumentNavigator::from_dc_str(<&DcStr>::from(""));
                sub_nav.push_spliced_tokens(decoded_payload);
                let mut sub_ctx = SyntaxEvalContext::new(ctx.resolver, None);
                sub_ctx.policy.clone_from(&ctx.policy);
                sub_ctx.depth = ctx.depth.saturating_add(1);
                sub_ctx.max_depth = ctx.max_depth;
                sub_ctx.call_stack.clone_from(&ctx.call_stack);
                sub_ctx.unescaped_literal_payload = true;
                let sub_ok = sub_nav.eval_pattern(sub_pattern, &mut sub_ctx)?;
                ctx.has_errors |= sub_ctx.has_errors;
                ctx.diagnostics.extend(sub_ctx.diagnostics);
                Ok(sub_ok
                    && !sub_ctx.has_errors
                    && !sub_nav.has_spliced_tokens())
            }
            "identifier" if subtype.is_some() => {
                let Some(sub_str) =
                    subtype.and_then(SubtypeConstraint::as_target_str)
                else {
                    return Ok(false);
                };
                let consumed = self.consumed_tokens_since(term_checkpoint)?;
                let mut mstr = DcMstring::new();
                for ch in consumed {
                    mstr.push_char(ch);
                }
                let mut id_nav = DcDocumentNavigator::from_mstr(&mstr);
                let _ = id_nav.pop_next_token()?;
                let closer = ctb_formats_dcdata::dc::DC_END_IDENTIFIER;
                let mut type_ctx = SyntaxEvalContext::new(ctx.resolver, None);
                type_ctx.policy.clone_from(&ctx.policy);
                let leading_type_tokens = id_nav
                    .try_consume_optional_leading_type(closer, &mut type_ctx)?;
                if let Some(ref type_tokens) = leading_type_tokens {
                    Ok(Self::type_tokens_satisfy(
                        type_tokens,
                        sub_str,
                        None,
                        ctx.resolver,
                    ))
                } else {
                    let mut name_mstr = DcMstring::new();
                    while let Some(ch) = id_nav.pop_next_token()? {
                        if ch.fills_role_with(DcRole::Escape, ctx.resolver) {
                            if let Some(esc) = id_nav.pop_next_token()? {
                                name_mstr.push_char(esc);
                            }
                        } else if ch.fills_role_with(
                            DcRole::EndIdentifier,
                            ctx.resolver,
                        ) {
                            break;
                        } else {
                            name_mstr.push_char(ch);
                        }
                    }
                    self.identifier_bound_to_type_in_scope(
                        &name_mstr,
                        start_offset,
                        sub_str,
                        ctx,
                    )
                }
            }
            "number" if subtype.is_some() || capture_var.is_some() => {
                let consumed = self.consumed_tokens_since(term_checkpoint)?;
                let Some(digits) =
                    consumed.get(2..consumed.len().saturating_sub(1))
                else {
                    return Ok(false);
                };
                let Ok(val) =
                    crate::dc_number::parse_dc_number_digits_with_resolver(
                        digits,
                        ctx.resolver,
                    )
                else {
                    return Ok(false);
                };
                if let Some(sub) = subtype
                    && !number_satisfies_subtype(&val, sub, ctx.resolver)
                {
                    return Ok(false);
                }
                if let Some(var) = capture_var {
                    ctx.captured_numbers
                        .insert(var.trim_start_matches('$').to_owned(), val);
                }
                Ok(true)
            }
            "data" if subtype.is_some() => {
                let Some(sub) = subtype else {
                    return Ok(true);
                };
                let Some((expected_fmt_id, expected_fmt, expected_bytes)) =
                    parse_data_subtype_constraint(sub, start_offset, ctx)
                else {
                    return Ok(false);
                };
                let consumed = self.consumed_tokens_since(term_checkpoint)?;
                let tokens: Vec<u128> =
                    consumed.into_iter().map(DcChar::to_u128).collect();
                if expected_fmt.is_some() {
                    let actual_id = if tokens.get(1).is_some_and(|&t| {
                        ctx.token_fills_role(t, DcRole::BeginTypeDef)
                    }) {
                        tokens.get(2).copied()
                    } else {
                        tokens.get(1).copied()
                    };
                    if !data_format_id_matches(
                        expected_fmt_id,
                        actual_id,
                        ctx.resolver,
                    ) {
                        return Ok(false);
                    }
                }
                if let Some(req_bytes) = expected_bytes {
                    match encapsulated_byte_length(&tokens, ctx.resolver) {
                        Ok(len) if len == req_bytes => {}
                        Ok(_) => return Ok(false),
                        Err(err) => {
                            ctx.has_errors = true;
                            ctx.diagnostics.push(SyntaxDiagnostic {
                                message: format!(
                                    "Invalid constrained binary payload: {err}"
                                ),
                                token_offset: start_offset,
                                is_error: true,
                            });
                            return Ok(false);
                        }
                    }
                }
                Ok(true)
            }
            _ => Ok(true),
        }
    }

    pub(crate) fn try_consume_optional_leading_type(
        &mut self,
        closer: DcChar,
        ctx: &mut SyntaxEvalContext<'_>,
    ) -> Result<Option<Vec<DcChar>>> {
        let Some(first_inner) = self.peek_next_token()? else {
            return Ok(None);
        };
        if first_inner.fills_role_with(DcRole::Escape, ctx.resolver)
            || first_inner == closer
            || ctx
                .resolver
                .is_equivalent_to(first_inner.to_u128(), closer.to_u128())
        {
            return Ok(None);
        }
        if is_compound_type_starter(first_inner, ctx.resolver) {
            let type_checkpoint = self.save_checkpoint();
            let mut type_ctx = ctx.clone();
            let type_term = SyntaxTerm::NamedConstruct {
                name: "type".to_owned(),
                subtype: None,
                capture_var: None,
            };
            let type_ok = self.eval_term_single(&type_term, &mut type_ctx)?;
            let type_toks = self.consumed_tokens_since(&type_checkpoint)?;
            if !type_ok || type_ctx.has_errors || type_toks.is_empty() {
                ctx.has_errors = true;
                ctx.diagnostics.push(SyntaxDiagnostic {
                    message: format!(
                        "Invalid leading [type] in identifier at offset {}",
                        type_checkpoint.cursor
                    ),
                    token_offset: type_checkpoint.cursor,
                    is_error: true,
                });
                return Ok(None);
            }
            Ok(Some(type_toks))
        } else if is_single_type_token(first_inner, ctx.resolver) {
            let _ = self.pop_next_token()?;
            Ok(Some(vec![first_inner]))
        } else {
            Ok(None)
        }
    }

    pub(super) fn identifier_bound_to_type_in_scope(
        &mut self,
        ident_name: &DcMstr,
        before_offset: u64,
        expected_type: &str,
        ctx: &SyntaxEvalContext<'_>,
    ) -> Result<bool> {
        let req = ValueRequirement::NamedConstruct {
            name: expected_type,
            subtype: None,
        };
        let term = SyntaxTerm::NamedConstruct {
            name: expected_type.to_owned(),
            subtype: None,
            capture_var: None,
        };
        if ctx.evaluator.is_some()
            && let Ok(dc_str) = ident_name.to_dc_string()
        {
            let mut expr_dcs = vec![
                ctb_formats_dcdata::dc::DC_REFERENCE_BOUND_VALUE,
                ctb_formats_dcdata::dc::DC_BEGIN_IDENTIFIER,
            ];
            for ch in dc_str.chars() {
                if ch.fills_role_with(DcRole::Escape, ctx.resolver)
                    || ch.fills_role_with(DcRole::EndIdentifier, ctx.resolver)
                {
                    expr_dcs.push(ctb_formats_dcdata::dc::DC_ESCAPE);
                }
                expr_dcs.push(ch);
            }
            expr_dcs.push(ctb_formats_dcdata::dc::DC_END_IDENTIFIER);
            if self.eval_expr_and_check_term(&expr_dcs, &req, &term, ctx)
                == Some(true)
            {
                return Ok(true);
            }
        }
        if ctx.depth > 8 {
            return Ok(false);
        }
        let doc_start = match &self.backend {
            NavBackend::MemoryMstr(_) => u64::try_from(DCMM_HEADER_LEN)?,
            NavBackend::MemoryText(_) => 0,
            NavBackend::SeekableFile { base_offset, .. } => {
                base_offset.saturating_add(u64::try_from(DCMM_HEADER_LEN)?)
            }
        };
        if before_offset <= doc_start {
            return Ok(false);
        }
        self.scan_cache.ensure_resolver(ctx.resolver);
        let saved_checkpoint = self.save_checkpoint();
        let saved_diag_len = self.diagnostics.len();
        let quiet = DcProjectionPolicy::forgiving_quiet();
        // Reason for fallback: when no prior assignment scan offset is cached, start scanning from doc_start.
        let scan_from = self
            .scan_cache
            .assignments_scanned_up_to
            .filter(|&pos| pos >= doc_start)
            .unwrap_or(doc_start);
        if scan_from < before_offset {
            self.active_span = DcByteSpan::new(scan_from, before_offset);
            self.cursor = scan_from;
            self.clear_spliced_tokens();
            while self.cursor < before_offset {
                let prev_cursor = self.cursor;
                let Ok(Some(stub)) =
                    self.next_sibling_stub_with_resolver(&quiet, ctx.resolver)
                else {
                    break;
                };
                if self.cursor <= prev_cursor {
                    break;
                }
                if ctx.resolver.is_assignment_construct(stub.head_dc.to_u128())
                {
                    let mut temp_arena = DcSyntaxArena::new();
                    if let Ok(root_id) = self
                        .build_arena_node_from_stub_with_resolver(
                            &stub,
                            &mut temp_arena,
                            &quiet,
                            ctx.resolver,
                        )
                        && let Some((ident, value)) = temp_arena
                            .decode_assignment_with_resolver(
                                root_id,
                                ctx.resolver,
                            )
                        && let Some(val_node) = temp_arena.get(value)
                    {
                        if self.scan_cache.top_level_assignments.len()
                            >= MAX_NAV_CACHE_ENTRIES
                        {
                            self.scan_cache.top_level_assignments.clear();
                        }
                        self.scan_cache.top_level_assignments.push((
                            stub.outer_span.end,
                            ident,
                            val_node.span,
                        ));
                    }
                }
            }
            self.scan_cache.assignments_scanned_up_to = Some(self.cursor);
            self.diagnostics.truncate(saved_diag_len);
            self.restore_checkpoint(saved_checkpoint);
        }
        let bound_value_span = self
            .scan_cache
            .top_level_assignments
            .iter()
            .rev()
            .find(|(end_pos, ident, _)| {
                *end_pos <= before_offset && ident.as_mstr() == ident_name
            })
            .map(|(_, _, span)| *span);
        let Some(val_span) = bound_value_span else {
            return Ok(false);
        };
        let saved_for_eval = self.save_checkpoint();
        self.active_span = val_span;
        self.cursor = val_span.start;
        self.clear_spliced_tokens();
        let mut sub_ctx = ctx.clone();
        sub_ctx.depth = sub_ctx.depth.saturating_add(1);
        // Reason for fallback: term evaluation errors or mismatches evaluate to non-match (false).
        let ok = self.eval_term_single(&term, &mut sub_ctx).unwrap_or(false)
            && !sub_ctx.has_errors
            && self.cursor == val_span.end;
        self.diagnostics.truncate(saved_diag_len);
        self.restore_checkpoint(saved_for_eval);
        Ok(ok)
    }

    pub(super) fn eval_list_constraints(
        &mut self,
        list_start: u64,
        list_end: u64,
        subtype: Option<&SubtypeConstraint>,
        len_arg: Option<&str>,
        ctx: &mut SyntaxEvalContext<'_>,
    ) -> Result<bool> {
        let expected_len: Option<malachite::Integer> =
            if let Some(raw_len) = len_arg {
                let trimmed = raw_len.trim();
                let val = if let Some(var_name) = trimmed.strip_prefix('$') {
                    ctx.captured_numbers.get(var_name).cloned()
                } else {
                    parse_bound(trimmed)
                };
                let Some(val) = val else {
                    return Ok(false);
                };
                if val < 0 {
                    return Ok(false);
                }
                Some(val)
            } else {
                None
            };

        let Some(elem_term) = ctx.resolver.resolve_list_element_term(subtype)
        else {
            return Ok(false);
        };

        let saved_span = self.active_span;
        let mut sub_ctx = ctx.clone();
        sub_ctx.captured_numbers.remove("length");
        let Some((_, list_body_end)) = self.enter_list_body_after_header(
            list_start,
            list_end,
            &mut sub_ctx,
        )?
        else {
            self.active_span = saved_span;
            return Ok(false);
        };
        let header_count = sub_ctx.captured_numbers.remove("length");

        // 3. Elements separated by Dc 312
        let mut elem_count: usize = 0;
        let mut expect_elem = false;
        while self.cursor < list_body_end {
            let elem_start = self.cursor;
            if !self.eval_term_single(&elem_term, &mut sub_ctx)?
                || sub_ctx.has_errors
                || self.cursor <= elem_start
            {
                self.active_span = saved_span;
                return Ok(false);
            }
            elem_count = elem_count.saturating_add(1);
            expect_elem = false;
            if self.cursor < list_body_end {
                let Some((sep_tok, after_sep)) =
                    self.read_token_or_binary_at(self.cursor)?
                else {
                    self.active_span = saved_span;
                    return Ok(false);
                };
                if sep_tok
                    .fills_role_with(DcRole::ListElementSeparator, ctx.resolver)
                {
                    self.cursor = after_sep;
                    expect_elem = true;
                } else if !matches!(elem_term, SyntaxTerm::Group(_)) {
                    self.active_span = saved_span;
                    return Ok(false);
                }
            }
        }
        self.active_span = saved_span;
        if expect_elem {
            return Ok(false);
        }
        let total_count = malachite::Integer::from(elem_count);
        if let Some(hdr) = header_count {
            if hdr != total_count {
                return Ok(false);
            }
        }
        if let Some(exp) = expected_len {
            if exp != total_count {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Strictly validates all constructs in the navigator's active span against
    /// the Document Character syntax rules and named-type definitions.
    pub fn validate_document_strict(&mut self) -> Result<()> {
        self.validate_document(&DcProjectionPolicy::strict())
    }
}

impl DcDocumentNavigator<'_> {

    /// Validates the active span with the same grammar and resource policy used
    /// by arena parsing, without retaining document nodes.
    pub fn validate_document(
        &mut self,
        policy: &DcProjectionPolicy,
    ) -> Result<()> {
        self.ensure_root_pin_or_fallback(policy, None)?;
        let resolver = self.effective_resolver();
        self.validate_document_with_resolver(policy, resolver.as_ref())
    }

    /// Validates the active span with the same grammar and resource policy used
    /// by arena parsing and the provided resolver, without retaining document nodes.
    pub fn validate_document_with_resolver(
        &mut self,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<()> {
        self.ensure_root_pin_or_fallback(policy, Some(resolver))?;
        self.validate_span_with_resolver(self.active_span, 0, policy, resolver)
    }

    pub(crate) fn check_container_grammar_with_resolver(
        &mut self,
        target: &CharTarget,
        outer: DcByteSpan,
        inner: DcByteSpan,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<()> {
        self.scan_cache.ensure_resolver(resolver);
        if !self.has_spliced_tokens()
            && self
                .scan_cache
                .validated_containers
                .contains(&(outer.start, outer.end))
        {
            return Ok(());
        }
        let diag_before = self.diagnostics.len();
        let saved_checkpoint = self.save_checkpoint();
        let result = (|| -> Result<()> {
            self.active_span = outer;
            self.cursor = outer.start;
            self.clear_spliced_tokens();
            if let Some(rule) = resolver.resolve_rule(target) {
                let mut ctx =
                    SyntaxEvalContext::new(resolver, Some(target.to_u128()));
                ctx.policy.clone_from(policy);
                let matched = if self
                    .scan_cache
                    .validated_rule_spans
                    .get(&(target.to_u128(), outer.start))
                    .is_some_and(|&(end, _)| end == outer.end)
                {
                    self.cursor = outer.end;
                    true
                } else if let Some(raw_tokens) =
                    resolver.resolve_rule_tokens(target)
                {
                    self.eval_pattern_tokens(raw_tokens, &mut ctx)?
                } else {
                    self.eval_pattern(&rule.pattern, &mut ctx)?
                };
                for diag in ctx.diagnostics {
                    self.syntax_issue(policy, diag.token_offset, diag.message)?;
                }
                if !matched || ctx.has_errors || self.cursor != outer.end {
                    self.syntax_issue(
                        policy,
                        outer.start,
                        format!(
                            "Syntax rule mismatch for {target} at offset {}",
                            outer.start
                        ),
                    )?;
                } else if !self.has_spliced_tokens() {
                    if self.scan_cache.validated_rule_spans.len()
                        >= MAX_NAV_CACHE_ENTRIES
                    {
                        self.scan_cache.validated_rule_spans.clear();
                    }
                    self.scan_cache.validated_rule_spans.insert(
                        (target.to_u128(), outer.start),
                        (outer.end, true),
                    );
                }
            }
            if resolver.is_opaque_container(target.to_u128()) {
                return Ok(());
            }
            self.active_span = inner;
            self.cursor = inner.start;
            self.clear_spliced_tokens();
            let is_list =
                resolver.token_fills_role(target.to_u128(), DcRole::BeginList);
            if resolver.resolve_rule(target).is_none() || is_list {
                let header = resolver.container_header_elements(target);
                let mut declared_list_len = None;
                if !header.is_empty() {
                    let mut ctx = SyntaxEvalContext::new(
                        resolver,
                        Some(target.to_u128()),
                    );
                    ctx.policy.clone_from(policy);
                    if !self.eval_fixed_prefix_operands(header, &mut ctx)?
                        || ctx.has_errors
                    {
                        self.syntax_issue(
                            policy,
                            inner.start,
                            format!(
                                "Container header mismatch inside {target} at offset {}",
                                inner.start
                            ),
                        )?;
                    }
                    declared_list_len = ctx.captured_numbers.remove("length");
                }
                if let Some(length) = declared_list_len
                    && is_list
                {
                    let body_start = self.cursor;
                    self.check_declared_list_length_with_resolver(
                        target, inner, body_start, &length, policy, resolver,
                    )?;
                }
            }
            if resolver.token_fills_role(
                target.to_u128(),
                DcRole::BeginFormatRepresentation,
            ) {
                if let Some((format, _)) =
                    self.read_token_or_binary_at(inner.start)?
                {
                    let canon_format =
                        resolver.canonical_token(format.to_u128());
                    if let Some(format_target @ CharTarget::Format(_)) =
                        CharTarget::from_u128(canon_format)
                    {
                        if resolver.resolve_rule(&format_target).is_some() {
                            self.cursor = inner.start;
                            let mut ctx =
                                SyntaxEvalContext::new(resolver, None);
                            ctx.policy.clone_from(policy);
                            if !self.eval_term_single(
                                &SyntaxTerm::RuleRef {
                                    target: format_target.clone(),
                                },
                                &mut ctx,
                            )? || ctx.has_errors
                                || self.cursor != inner.end
                            {
                                self.syntax_issue(
                                    policy,
                                    inner.start,
                                    format!("Format representation interior does not match syntax rule for {format_target} at offset {}", inner.start),
                                )?;
                            }
                        }
                    }
                }
            }
            Ok(())
        })();
        self.restore_checkpoint(saved_checkpoint);
        if result.is_ok()
            && self.diagnostics.len() == diag_before
            && !self.has_spliced_tokens()
        {
            if self.scan_cache.validated_containers.len()
                >= MAX_NAV_CACHE_ENTRIES
            {
                self.scan_cache.validated_containers.clear();
            }
            self.scan_cache
                .validated_containers
                .insert((outer.start, outer.end));
        }
        result
    }

    pub(super) fn check_declared_list_length_with_resolver(
        &mut self,
        list_target: &CharTarget,
        inner: DcByteSpan,
        body_start: u64,
        length: &malachite::Integer,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<()> {
        let Ok(expected) = usize::try_from(length) else {
            return self.syntax_issue(
                policy,
                inner.start,
                "Invalid declared list length".to_owned(),
            );
        };
        let mut ctx =
            SyntaxEvalContext::new(resolver, Some(list_target.to_u128()));
        ctx.policy.clone_from(policy);
        // Reason for fallback: ListElementSeparator role defaults to Dc 312.
        let sep_u128 = DcRole::ListElementSeparator
            .defining_short()
            .map_or(312u128, |s| DcChar::from_short(s).to_u128());
        let operand = SyntaxTerm::CharSet {
            negated: true,
            members: vec![
                CharTarget::from_u128(sep_u128)
                    .context("Missing separator target")?,
            ],
        };
        let mut actual = 0_usize;
        let mut in_element = false;
        self.cursor = body_start;
        while self.cursor < inner.end {
            let start = self.cursor;
            if let Some((tok, after)) = self.read_token_or_binary_at(start)? {
                if resolver.token_fills_role(
                    tok.to_u128(),
                    DcRole::ListElementSeparator,
                ) {
                    in_element = false;
                    self.cursor = after;
                    continue;
                }
            }
            if !in_element {
                actual = actual.saturating_add(1);
                in_element = true;
            }
            if !self.eval_term_single(&operand, &mut ctx)?
                || self.cursor <= start
            {
                break;
            }
        }
        if actual != expected {
            self.syntax_issue(policy, inner.start, format!(
                "List length mismatch: header declared {expected} elements, found {actual}",
            ))?;
        }
        Ok(())
    }

    pub(crate) fn check_equivalent_list_grammar_with_resolver(
        &mut self,
        span: DcByteSpan,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<()> {
        let saved_span = self.active_span;
        let saved_cursor = self.cursor;
        let result = (|| -> Result<()> {
            let mut ctx = SyntaxEvalContext::new(resolver, None);
            ctx.policy.clone_from(policy);
            let Some((_, body_end)) = self
                .enter_list_body_after_header(span.start, span.end, &mut ctx)?
            else {
                return self.syntax_issue(
                    policy,
                    span.start,
                    "Equivalent representations require a valid list header"
                        .to_owned(),
                );
            };
            let value = SyntaxTerm::NamedConstruct {
                name: "value".to_owned(),
                subtype: None,
                capture_var: None,
            };
            let mut previous_was_separator = true;
            while self.cursor < body_end {
                let start = self.cursor;
                let Some((head, after)) =
                    self.read_token_or_binary_at(start)?
                else {
                    break;
                };
                if head.fills_role_with(DcRole::ListElementSeparator, resolver)
                {
                    previous_was_separator = true;
                    self.cursor = after;
                    continue;
                }
                if !previous_was_separator {
                    self.syntax_issue(policy, start, "Malformed equivalent representations list: missing element separator (Dc 312)".to_owned())?;
                }
                previous_was_separator = false;
                let mut trial = ctx.clone();
                if self.eval_term_single(&value, &mut trial)?
                    && !trial.has_errors
                    && self.cursor > start
                {
                    continue;
                }
                self.cursor = start;
                if self
                    .next_sibling_stub_with_resolver(policy, resolver)?
                    .is_none()
                    || self.cursor <= start
                {
                    self.cursor = after;
                }
            }
            Ok(())
        })();
        self.active_span = saved_span;
        self.cursor = saved_cursor;
        result
    }

    pub(crate) fn scan_trailing_parameter_frames_with_resolver(
        &mut self,
        mut offset: u64,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<u64> {
        while let Some((next_dc, after_open)) =
            self.read_token_or_binary_at(offset)?
        {
            if !next_dc.fills_role_with(DcRole::BeginParameter, resolver) {
                break;
            }
            // Reason for fallback: default closer for BeginParameter is DC_END_PARAMETER.
            let closer = CharTarget::from_u128(next_dc.to_u128())
                .and_then(|t| resolver.closer_for_opener(&t))
                .map_or(
                    ctb_formats_dcdata::dc::DC_END_PARAMETER,
                    DcChar::from_u128,
                );
            let (_, after_close, _) = self.scan_balanced_container(
                after_open, next_dc, closer, policy, resolver,
            )?;
            offset = after_close;
        }
        Ok(offset)
    }

    pub(super) fn validate_span_with_resolver(
        &mut self,
        initial_span: DcByteSpan,
        initial_depth: usize,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<()> {
        enum ValidateWorkItem {
            Step {
                span: DcByteSpan,
                cursor: u64,
                depth: usize,
            },
            ExitFrame,
        }

        let base_level_depth = self.level_stack.len();
        let saved_span = self.active_span;
        let saved_cursor = self.cursor;
        let mut span_stack: Vec<ValidateWorkItem> =
            vec![ValidateWorkItem::Step {
                span: initial_span,
                cursor: initial_span.start,
                depth: initial_depth,
            }];

        let res = (|| -> Result<()> {
            while let Some(item) = span_stack.pop() {
                match item {
                    ValidateWorkItem::ExitFrame => {
                        self.exit_frame()?;
                    }
                    ValidateWorkItem::Step {
                        span,
                        cursor,
                        depth,
                    } => {
                        if cursor >= span.end && !self.has_spliced_tokens() {
                            continue;
                        }
                        self.active_span = span;
                        self.cursor = cursor;
                        let spliced_before = self.spliced_len();
                        let pinned_arc = self.pinned_resolver.clone();
                        let active_res: &dyn SyntaxRuleResolver =
                            if let Some(ref r) = pinned_arc
                                && !self
                                    .uses_outer_resolver_for_header_pin_frame_at(
                                        cursor,
                                        r.as_ref(),
                                        resolver,
                                    )
                            {
                                r.as_ref()
                            } else {
                                resolver
                            };
                        let Some(stub) = self.next_sibling_stub_with_resolver(
                            policy, active_res,
                        )?
                        else {
                            continue;
                        };
                        if stub.head_dc.fills_role_with(
                            DcRole::StartEncapsulationBinary,
                            active_res,
                        ) && matches!(
                            stub.header_info,
                            DcFrameHeaderInfo::Binary { .. }
                        ) {
                            self.parse_binary_arena_node(
                                stub.outer_span,
                                policy,
                                active_res,
                            )?;
                        }
                        let next_cursor = self.cursor;
                        ensure!(
                            next_cursor > cursor
                                || self.spliced_len() < spliced_before,
                            "Parser made no progress at offset {cursor}"
                        );
                        if next_cursor < span.end || self.has_spliced_tokens() {
                            span_stack.push(ValidateWorkItem::Step {
                                span,
                                cursor: next_cursor,
                                depth,
                            });
                        }
                        if let Some(inner) = stub.inner_span {
                            if !active_res
                                .is_opaque_container(stub.head_dc.to_u128())
                            {
                                if depth >= policy.max_depth {
                                    self.record_diagnostic(
                                        policy,
                                        policy.depth_limit_exceeded,
                                        stub.outer_span.start,
                                        format!(
                                            "Document nesting depth exceeds maximum limit ({}) at offset {}",
                                            policy.max_depth,
                                            stub.outer_span.start,
                                        ),
                                    )?;
                                } else if !inner.is_empty() {
                                    let post_stub_pinned =
                                        self.pinned_resolver.clone();
                                    let enter_res: &dyn SyntaxRuleResolver =
                                        if let Some(ref r) = post_stub_pinned {
                                            r.as_ref()
                                        } else {
                                            resolver
                                        };
                                    self.enter_frame_with_policy(
                                        &stub, policy, enter_res,
                                    )?;
                                    span_stack
                                        .push(ValidateWorkItem::ExitFrame);
                                    span_stack.push(ValidateWorkItem::Step {
                                        span: inner,
                                        cursor: inner.start,
                                        depth: depth.saturating_add(1),
                                    });
                                }
                            }
                        }
                    }
                }
            }
            Ok(())
        })();

        while self.level_stack.len() > base_level_depth {
            let _ = self.exit_frame();
        }
        self.active_span = saved_span;
        self.cursor = saved_cursor.min(saved_span.end);
        res
    }
}

pub(super) fn parse_data_subtype_constraint<'a>(
    sub: &'a SubtypeConstraint,
    start_offset: u64,
    ctx: &mut SyntaxEvalContext<'_>,
) -> Option<(Option<FormatId>, Option<&'a str>, Option<usize>)> {
    match sub {
        SubtypeConstraint::Data {
            format,
            format_id,
            bytes,
        } => Some((*format_id, format.as_deref(), *bytes)),
        SubtypeConstraint::Target(fmt) => {
            Some((sub.resolved_format_id(), Some(fmt.as_str()), None))
        }
        other => {
            ctx.has_errors = true;
            ctx.diagnostics.push(SyntaxDiagnostic {
                message: format!(
                    "Invalid data constraint: {}",
                    other.format_dsl()
                ),
                token_offset: start_offset,
                is_error: true,
            });
            None
        }
    }
}

pub(super) fn data_format_id_matches(
    expected_fmt_id: Option<FormatId>,
    actual_id: Option<u128>,
    resolver: &dyn SyntaxRuleResolver,
) -> bool {
    matches!(
        (expected_fmt_id.and_then(|f| f.dc_id()), actual_id),
        (Some(exp), Some(act)) if resolver.is_equivalent_to(act, exp)
    )
}

pub(super) fn numeric_bound_to_integer(
    bound: ctb_formats_dcdata::syntax::NumericBoundValue,
) -> malachite::Integer {
    use ctb_formats_dcdata::syntax::NumericBoundValue;
    use std::ops::{Neg, Shl};

    match bound {
        NumericBoundValue::Unsigned(v) => malachite::Integer::from(v),
        NumericBoundValue::Negative(abs) => malachite::Integer::from(abs).neg(),
        NumericBoundValue::TwoPow128 => {
            malachite::Integer::from(1u128).shl(128u32)
        }
    }
}

pub(crate) fn parse_bound(expr: &str) -> Option<malachite::Integer> {
    let bound =
        ctb_formats_dcdata::syntax::NumericBoundValue::parse_dsl_bound(expr)
            .ok()?;
    Some(numeric_bound_to_integer(bound))
}

pub(crate) fn number_satisfies_subtype(
    val: &malachite::Integer,
    subtype: &SubtypeConstraint,
    resolver: &dyn SyntaxRuleResolver,
) -> bool {
    let check_target = |part: &str, pre_fmt: Option<FormatId>| -> bool {
        let fmt = pre_fmt.or_else(|| {
            FormatId::from_shorthand(part)
                .or_else(|| FormatId::from_ident(part))
        });
        if let Some(fmt) = fmt {
            if let Some(rule) = resolver.resolve_rule(&CharTarget::Format(fmt))
                && let Some(ok) = check_pattern_number_constraint(
                    &rule.pattern,
                    val,
                    resolver,
                )
            {
                ok
            } else {
                fmt.dc_id().is_some_and(|dc_id| {
                    resolver.matches_script("Formats:number", dc_id)
                        || resolver
                            .matches_script("Formats:number_abstract", dc_id)
                })
            }
        } else if let Some(rule) = resolver.resolve_named_type(part) {
            // Reason for fallback: pattern evaluation errors or mismatches evaluate to non-match (false).
            check_pattern_number_constraint(rule, val, resolver)
                .unwrap_or(false)
        } else {
            false
        }
    };

    match subtype {
        SubtypeConstraint::Number(num) => {
            if let Some(part) = &num.format
                && !check_target(part, num.format_id)
            {
                return false;
            }
            if let Some((exclusive, bound)) = num.lower_bound {
                let b = numeric_bound_to_integer(bound);
                let ok = if exclusive { val > &b } else { val >= &b };
                if !ok {
                    return false;
                }
            }
            if let Some((exclusive, bound)) = num.upper_bound {
                let b = numeric_bound_to_integer(bound);
                let ok = if exclusive { val < &b } else { val <= &b };
                if !ok {
                    return false;
                }
            }
            true
        }
        SubtypeConstraint::Target(part) => {
            check_target(part, subtype.resolved_format_id())
        }
        _ => false,
    }
}

pub(super) fn check_pattern_number_constraint(
    pattern: &SyntaxPattern,
    val: &malachite::Integer,
    resolver: &dyn SyntaxRuleResolver,
) -> Option<bool> {
    match pattern {
        SyntaxPattern::Sequence(elements) => {
            for element in elements {
                if let Some(res) =
                    check_term_number_constraint(&element.term, val, resolver)
                {
                    return Some(res);
                }
            }
            None
        }
        SyntaxPattern::Alternation(branches) => {
            let mut any_found = false;
            for branch in branches {
                if let Some(res) =
                    check_pattern_number_constraint(branch, val, resolver)
                {
                    any_found = true;
                    if res {
                        return Some(true);
                    }
                }
            }
            if any_found { Some(false) } else { None }
        }
    }
}

pub(super) fn check_term_number_constraint(
    term: &SyntaxTerm,
    val: &malachite::Integer,
    resolver: &dyn SyntaxRuleResolver,
) -> Option<bool> {
    match term {
        SyntaxTerm::NamedConstruct { name, subtype, .. }
            if name == "number" =>
        {
            if let Some(sub) = subtype {
                Some(number_satisfies_subtype(val, sub, resolver))
            } else {
                Some(true)
            }
        }
        SyntaxTerm::RuleRef { target } => {
            if let Some(rule) = resolver.resolve_rule(target) {
                check_pattern_number_constraint(&rule.pattern, val, resolver)
            } else {
                None
            }
        }
        SyntaxTerm::Group(pattern) => {
            check_pattern_number_constraint(pattern, val, resolver)
        }
        _ => None,
    }
}

pub(crate) fn is_compound_type_starter(
    tok: DcChar,
    resolver: &dyn SyntaxRuleResolver,
) -> bool {
    tok.fills_role_with(DcRole::BeginTypeDef, resolver)
        || tok.fills_role_with(DcRole::TypeIntersection, resolver)
        || tok.fills_role_with(DcRole::TypeUnion, resolver)
        || tok.fills_role_with(DcRole::FormatParamApplication, resolver)
        || tok == ctb_formats_dcdata::dc::DC_VALUE_RANGE
        || resolver.is_equivalent_to(
            tok.to_u128(),
            ctb_formats_dcdata::dc::DC_VALUE_RANGE.to_u128(),
        )
}

pub(crate) fn is_single_type_token(
    tok: DcChar,
    resolver: &dyn SyntaxRuleResolver,
) -> bool {
    resolver.token_satisfies_type(tok.to_u128(), "type", None)
}

pub(crate) fn is_identifier_leading_type_starter(
    tok: DcChar,
    resolver: &dyn SyntaxRuleResolver,
) -> bool {
    is_compound_type_starter(tok, resolver)
        || is_single_type_token(tok, resolver)
}

impl DcDocumentNavigator<'_> {
    pub(super) fn type_tokens_satisfy(
        type_tokens: &[DcChar],
        req_name: &str,
        req_subtype: Option<&SubtypeConstraint>,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        let tokens = if type_tokens.len() >= 2
            && type_tokens.first().is_some_and(|c| {
                c.fills_role_with(DcRole::BeginTypeDef, resolver)
            })
            && type_tokens.last().is_some_and(|c| {
                c.fills_role_with(DcRole::EndTypeDef, resolver)
            }) {
            let end_idx = type_tokens.len().saturating_sub(1);
            // Reason for fallback: slice range out of bounds defaults to empty slice.
            type_tokens.get(1..end_idx).unwrap_or(&[])
        } else {
            type_tokens
        };

        if let [tok] = tokens {
            resolver.token_satisfies_type(tok.to_u128(), req_name, req_subtype)
        } else if let Some(&first_tok) = tokens.first()
            && first_tok.fills_role_with(DcRole::TypeRoutine, resolver)
            && resolver.token_satisfies_type(
                first_tok.to_u128(),
                req_name,
                req_subtype,
            )
        {
            true
        } else if !tokens.is_empty() && req_name == "type" {
            let mut mstr = DcMstring::new();
            for &t in tokens {
                mstr.push_char(t);
            }
            let mut nav = DcDocumentNavigator::from_mstr(&mstr);
            let mut ctx = SyntaxEvalContext::new(resolver, None);
            let type_term = SyntaxTerm::NamedConstruct {
                name: "type".to_owned(),
                subtype: req_subtype.cloned(),
                capture_var: None,
            };
            // Reason for fallback: evaluation errors treat requirement as unsatisfied (false).
            nav.eval_term_single(&type_term, &mut ctx).unwrap_or(false)
                && u64::try_from(mstr.len()).is_ok_and(|len| nav.cursor == len)
        } else {
            false
        }
    }
}

pub(super) fn encapsulated_byte_length(
    stream: &[u128],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<usize> {
    let payload_end = stream
        .len()
        .checked_sub(1)
        .context("Missing binary terminator")?;
    let mut payload_start = payload_end;
    while let Some(index) = payload_start.checked_sub(1) {
        let token = *stream.get(index).context("Missing binary token")?;
        if !resolver.token_fills_role(token, DcRole::Base64Digit)
            && !resolver.token_fills_role(token, DcRole::Base64Padding)
        {
            break;
        }
        payload_start = index;
    }
    let payload = stream
        .get(payload_start..payload_end)
        .context("Invalid binary bounds")?;
    ensure!(
        payload.len().is_multiple_of(4),
        "Invalid Base64 payload length"
    );
    let digits = payload
        .iter()
        .map(|&token| {
            if let Some(digit) = resolver.base64_digit_value(token) {
                Ok(digit)
            } else if resolver.token_fills_role(token, DcRole::Base64Padding) {
                Ok(64u8)
            } else {
                bail!("Invalid Base64 token in binary encapsulation: {token}")
            }
        })
        .collect::<Result<Vec<_>>>()?;
    let padding = digits
        .iter()
        .rev()
        .take_while(|digit| **digit == 64)
        .count();
    ensure!(padding <= 2, "Invalid Base64 padding");
    let unpadded = digits
        .len()
        .checked_sub(padding)
        .context("Invalid Base64 padding")?;
    ensure!(
        digits
            .get(..unpadded)
            .context("Invalid Base64 bounds")?
            .iter()
            .all(|digit| *digit < 64),
        "Embedded Base64 padding"
    );
    if padding > 0 {
        let last = digits
            .get(unpadded.checked_sub(1).context("Missing Base64 digit")?)
            .context("Missing Base64 digit")?;
        let mask = if padding == 2 { 15 } else { 3 };
        ensure!(last & mask == 0, "Noncanonical Base64 trailing bits");
    }
    digits
        .len()
        .checked_div(4)
        .and_then(|groups| groups.checked_mul(3))
        .and_then(|bytes| bytes.checked_sub(padding))
        .context("Binary byte count overflow")
}

/// Strictly validates a [`DcMstr`] buffer against all Document Character syntax
/// rules, paired container delimiters, and constraints.
pub fn validate_dc_mixed_strict(mstr: &DcMstr) -> Result<()> {
    let mut nav = DcDocumentNavigator::from_mstr(mstr);
    nav.validate_document_strict()
}

/// Strictly validates a [`DcStr`] buffer against all Document Character syntax
/// rules, paired container delimiters, and constraints.
pub fn validate_dc_str_strict(text: &DcStr) -> Result<()> {
    let mut nav = DcDocumentNavigator::from_dc_str(text);
    nav.validate_document_strict()
}

/// Strictly validates a raw `u128` Document Character token slice against all
/// Document Character syntax rules, paired container delimiters, and constraints.
pub fn validate_dc_tokens_strict(tokens: &[u128]) -> Result<()> {
    let mut dc_str = DcString::with_capacity(tokens.len().saturating_mul(6));
    for &tok in tokens {
        dc_str.push(DcChar::from_u128(tok));
    }
    validate_dc_str_strict(&dc_str)
}
