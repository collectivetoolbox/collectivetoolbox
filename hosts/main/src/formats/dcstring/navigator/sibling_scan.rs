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

//! Data-driven sibling stub scanning, prefix-arity fast paths, and diagnostic recording.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl<'a> DcDocumentNavigator<'a> {
    /// Steps across the next sibling statement or container at the current level
    /// without allocating an AST for its children.
    ///
    /// When backed by a seekable file, binary regions (`203..204`) are skipped in
    /// $O(1)$ via `SeekFrom::Current`, and checksummed sections (`543..544` + `545`)
    /// are verified incrementally.
    pub fn next_sibling_stub(
        &mut self,
        policy: &DcProjectionPolicy,
    ) -> Result<Option<DcFrameStub>> {
        let default_res = Arc::clone(default_syntax_resolver());
        self.next_sibling_stub_with_resolver(policy, default_res.as_ref())
    }

    /// Advances to and returns the next sibling [`DcFrameStub`] using the
    /// specified [`SyntaxRuleResolver`].
    pub fn next_sibling_stub_with_resolver(
        &mut self,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<DcFrameStub>> {
        self.ensure_root_pin_or_fallback(policy, Some(resolver))?;
        let outer_resolver = resolver;
        let pinned_resolver = self.pinned_resolver.clone();
        let resolver: &dyn SyntaxRuleResolver =
            if let Some(ref pinned) = pinned_resolver
                && !self.uses_outer_resolver_for_header_pin_frame_at(
                    self.cursor,
                    pinned.as_ref(),
                    outer_resolver,
                )
            {
                pinned.as_ref()
            } else {
                outer_resolver
            };
        let mut assignment = None;
        let mut rhs_rule = None;
        loop {
            let Some(stub) =
                self.scan_sibling_stub_with_resolver(policy, resolver)?
            else {
                if let Some((start, operator, rhs_start)) = assignment {
                    self.syntax_issue(
                        policy,
                        rhs_start,
                        "Missing value on RHS of infix operator".to_owned(),
                    )?;
                    return Ok(Some(DcFrameStub {
                        head_dc: operator,
                        closer_dc: None,
                        outer_span: DcByteSpan::new(start, self.cursor),
                        inner_span: Some(DcByteSpan::new(
                            rhs_start,
                            self.cursor,
                        )),
                        header_info: DcFrameHeaderInfo::None,
                    }));
                }
                return Ok(None);
            };
            if let Some(elements) = rhs_rule.take() {
                self.check_infix_operand(
                    stub.outer_span,
                    elements,
                    policy,
                    resolver,
                )?;
            }
            if stub
                .head_dc
                .fills_role_with(DcRole::BeginIdentifier, resolver)
                && stub.closer_dc.is_some_and(|c| {
                    c.fills_role_with(DcRole::EndIdentifier, resolver)
                })
            {
                if let Some((operator, after_op)) =
                    self.read_token_or_binary_at(stub.outer_span.end)?
                {
                    if let Some((lhs, rhs)) =
                        resolver.resolve_infix_rule(operator.to_u128())
                    {
                        self.check_infix_operand(
                            stub.outer_span,
                            lhs,
                            policy,
                            resolver,
                        )?;
                        assignment.get_or_insert((
                            stub.outer_span.start,
                            operator,
                            after_op,
                        ));
                        rhs_rule = Some(rhs);
                        self.cursor = after_op;
                        continue;
                    }
                }
            }
            if let Some((start, operator, rhs_start)) = assignment {
                return Ok(Some(DcFrameStub {
                    head_dc: operator,
                    closer_dc: None,
                    outer_span: DcByteSpan::new(start, stub.outer_span.end),
                    inner_span: Some(DcByteSpan::new(
                        rhs_start,
                        stub.outer_span.end,
                    )),
                    header_info: DcFrameHeaderInfo::None,
                }));
            }
            return Ok(Some(stub));
        }
    }

    pub(super) fn check_infix_operand(
        &mut self,
        span: DcByteSpan,
        elements: &[SyntaxElement],
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<()> {
        let saved_span = self.active_span;
        let saved_cursor = self.cursor;
        self.active_span = span;
        self.cursor = span.start;
        let mut ctx = SyntaxEvalContext::new(resolver, None);
        ctx.policy.clone_from(policy);
        let result = self.eval_pattern(
            &SyntaxPattern::Sequence(elements.to_vec()),
            &mut ctx,
        );
        let complete = self.cursor == span.end && !ctx.has_errors;
        self.active_span = saved_span;
        self.cursor = saved_cursor;
        if !result? || !complete {
            self.syntax_issue(
                policy,
                span.start,
                "Infix operand does not match database syntax".to_owned(),
            )?;
        }
        Ok(())
    }

    pub(super) fn scan_sibling_stub(
        &mut self,
        policy: &DcProjectionPolicy,
    ) -> Result<Option<DcFrameStub>> {
        let resolver = self.effective_resolver();
        self.scan_sibling_stub_with_resolver(policy, resolver.as_ref())
    }

    pub(super) fn spliced_has_unescaped_closer(
        &self,
        closer: DcChar,
        escaped: bool,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        let mut iter = self.spliced_tokens().iter().skip(1);
        while let Some(&t) = iter.next() {
            if escaped && t.fills_role_with(DcRole::Escape, resolver) {
                let _ = iter.next();
            } else if t == closer
                || resolver.is_equivalent_to(t.to_u128(), closer.to_u128())
            {
                return true;
            }
        }
        false
    }

    pub(super) fn scan_spliced_sibling_stub(
        &mut self,
        head_dc: DcChar,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<DcFrameStub>> {
        let zero_span = DcByteSpan::new(self.cursor, self.cursor);
        if head_dc.fills_role_with(DcRole::Escape, resolver) {
            self.pop_spliced_token();
            let Some(escaped_dc) = self.pop_spliced_token() else {
                self.syntax_issue(
                    policy,
                    self.cursor,
                    format!(
                        "Dangling escape Dc 255 in spliced stream at offset {}",
                        self.cursor
                    ),
                )?;
                return Ok(Some(DcFrameStub {
                    head_dc,
                    closer_dc: None,
                    outer_span: zero_span,
                    inner_span: None,
                    header_info: DcFrameHeaderInfo::None,
                }));
            };
            return Ok(Some(DcFrameStub {
                head_dc: escaped_dc,
                closer_dc: None,
                outer_span: zero_span,
                inner_span: None,
                header_info: DcFrameHeaderInfo::Escaped,
            }));
        }

        if let Some(NavLevelState {
            closer_dc: Some(expected_closer),
            ..
        }) = self.level_stack.last()
            && (*expected_closer == head_dc
                || resolver.is_equivalent_to(
                    head_dc.to_u128(),
                    expected_closer.to_u128(),
                ))
        {
            self.pop_spliced_token();
            return Ok(None);
        }

        if head_dc.fills_role_with(DcRole::BeginLiteral, resolver)
            || head_dc.fills_role_with(DcRole::BeginIdentifier, resolver)
            || head_dc.fills_role_with(DcRole::BeginNumber, resolver)
        {
            let escaped =
                !head_dc.fills_role_with(DcRole::BeginNumber, resolver);
            if let Some(closer) = CharTarget::from_u128(head_dc.to_u128())
                .and_then(|t| resolver.closer_for_opener(&t))
                .map(DcChar::from_u128)
                && self.spliced_has_unescaped_closer(closer, escaped, resolver)
            {
                let mut tokens = Vec::new();
                while let Some(tok) = self.pop_spliced_token() {
                    tokens.push(tok);
                    if escaped && tok.fills_role_with(DcRole::Escape, resolver)
                    {
                        if let Some(esc) = self.pop_spliced_token() {
                            tokens.push(esc);
                        }
                    } else if tok == closer
                        || resolver
                            .is_equivalent_to(tok.to_u128(), closer.to_u128())
                    {
                        break;
                    }
                }
                return Ok(Some(DcFrameStub {
                    head_dc,
                    closer_dc: Some(closer),
                    outer_span: zero_span,
                    inner_span: None,
                    header_info: DcFrameHeaderInfo::SplicedTokens(tokens),
                }));
            }
        }

        let closer_opt = CharTarget::from_u128(head_dc.to_u128())
            .and_then(|t| resolver.closer_for_opener(&t))
            .map(DcChar::from_u128)
            .or_else(|| {
                head_dc
                    .fills_role_with(DcRole::BeginList, resolver)
                    .then_some(ctb_formats_dcdata::dc::DC_END_LIST)
            });
        if let Some(closer) = closer_opt
            && self.spliced_has_unescaped_closer(closer, false, resolver)
        {
            self.pop_spliced_token();
            return Ok(Some(DcFrameStub {
                head_dc,
                closer_dc: Some(closer),
                outer_span: zero_span,
                inner_span: Some(zero_span),
                header_info: DcFrameHeaderInfo::None,
            }));
        }

        self.pop_spliced_token();
        Ok(Some(DcFrameStub {
            head_dc,
            closer_dc: None,
            outer_span: zero_span,
            inner_span: None,
            header_info: DcFrameHeaderInfo::None,
        }))
    }

    pub(super) fn try_fast_scan_prefix_atom_arity(
        &mut self,
        after_first: u64,
        arity: u8,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<u64>> {
        let mut offset = after_first;
        for _ in 0..arity {
            if offset >= self.active_span.end {
                return Ok(None);
            }
            let Some((tok, after_tok)) =
                self.read_token_or_binary_at(offset)?
            else {
                return Ok(None);
            };
            if resolver.is_splice_trigger_token(tok.to_u128()) {
                return Ok(None);
            }
            if resolver.is_plain_atom_dc(tok.to_u128()) {
                offset = after_tok;
            } else if tok.fills_role_with(DcRole::Escape, resolver) {
                if after_tok >= self.active_span.end {
                    return Ok(None);
                }
                let Some((escaped_tok, after_escaped)) =
                    self.read_token_or_binary_at(after_tok)?
                else {
                    return Ok(None);
                };
                if !resolver.is_plain_atom_dc(escaped_tok.to_u128())
                    || escaped_tok.fills_role_with(DcRole::Escape, resolver)
                    || escaped_tok.fills_role_with(
                        DcRole::StartEncapsulationBinary,
                        resolver,
                    )
                    || escaped_tok
                        .fills_role_with(DcRole::EvaluateValueAsAtom, resolver)
                    || escaped_tok.fills_role_with(
                        DcRole::QuoteFollowingDcAsAtom,
                        resolver,
                    )
                {
                    offset = after_escaped;
                } else {
                    return Ok(None);
                }
            } else if tok
                .fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
            {
                if after_tok >= self.active_span.end {
                    return Ok(None);
                }
                let Some((_quoted_tok, after_quoted)) =
                    self.read_token_or_binary_at(after_tok)?
                else {
                    return Ok(None);
                };
                offset = after_quoted;
            } else if tok == ctb_formats_dcdata::dc::DC_EVALUATE_VALUE_AS_ATOM
                || resolver.is_equivalent_to(
                    tok.to_u128(),
                    ctb_formats_dcdata::dc::DC_EVALUATE_VALUE_AS_ATOM.to_u128(),
                )
            {
                if after_tok >= self.active_span.end {
                    return Ok(None);
                }
                let saved = self.save_checkpoint();
                self.cursor = after_tok;
                let mut ctx = SyntaxEvalContext::new(resolver, None);
                ctx.policy.clone_from(policy);
                let matched = self.eval_term_single(
                    &SyntaxTerm::NamedConstruct {
                        name: "value".to_owned(),
                        subtype: None,
                        capture_var: None,
                    },
                    &mut ctx,
                )?;
                let val_end = self.cursor;
                let has_spliced = self.has_spliced_tokens();
                self.restore_checkpoint(saved);
                if matched && !ctx.has_errors && !has_spliced {
                    offset = val_end;
                } else {
                    return Ok(None);
                }
            } else {
                return Ok(None);
            }
        }
        Ok(Some(offset))
    }

    pub(super) fn try_fast_scan_prefix_arity(
        &mut self,
        first_dc: DcChar,
        after_first: u64,
        arity: u8,
        rule: &ctb_formats_dcdata::syntax::DcSyntaxRule,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<u64>> {
        if after_first >= self.active_span.end
            || resolver.matches_script(".EM Routines", first_dc.to_u128())
            || resolver.matches_script(".EL Routines", first_dc.to_u128())
            || first_dc.fills_role_with(DcRole::RoutineInvocation, resolver)
            || resolver.is_representation_set(first_dc.to_u128())
        {
            return Ok(None);
        }
        let SyntaxPattern::Sequence(elements) = &rule.pattern else {
            return Ok(None);
        };
        if elements.len() != usize::from(arity).saturating_add(1)
            || !elements
                .iter()
                .all(|el| el.quantifier == Quantifier::ExactOne)
        {
            return Ok(None);
        }
        let Some(operands) = elements.get(1..) else {
            return Ok(None);
        };
        if arity == 1
            && let [
                SyntaxElement {
                    term:
                        SyntaxTerm::NamedConstruct {
                            name,
                            subtype: None,
                            capture_var: None,
                        },
                    quantifier: Quantifier::ExactOne,
                },
            ] = operands
            && name == "boolean"
            && let Some((arg_tok, after_arg)) =
                self.read_token_or_binary_at(after_first)?
            && !resolver.is_special_wrapper_token(arg_tok.to_u128())
            && !resolver.is_splice_trigger_token(arg_tok.to_u128())
            && !arg_tok
                .fills_role_with(DcRole::EvaluableExpressionStarter, resolver)
            && resolver.token_satisfies_type(arg_tok.to_u128(), "boolean", None)
        {
            return Ok(Some(after_arg));
        }
        let saved = self.save_checkpoint();
        self.cursor = after_first;
        let mut ctx =
            SyntaxEvalContext::new(resolver, Some(first_dc.to_u128()));
        ctx.policy.clone_from(policy);
        let ok = self.eval_fixed_prefix_operands(operands, &mut ctx)?;
        let end = self.cursor;
        let has_spliced = self.has_spliced_tokens();
        self.restore_checkpoint(saved);
        if ok && !ctx.has_errors && !has_spliced {
            Ok(Some(end))
        } else {
            Ok(None)
        }
    }

    pub(super) fn scan_sibling_stub_with_resolver(
        &mut self,
        policy: &DcProjectionPolicy,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Option<DcFrameStub>> {
        if let Some(head_dc) = self.peek_spliced_token() {
            return self.scan_spliced_sibling_stub(head_dc, policy, resolver);
        }

        if self.cursor >= self.active_span.end {
            return Ok(None);
        }
        let start_offset = self.cursor;
        let Some((first_dc, after_first)) =
            self.read_token_or_binary_at(start_offset)?
        else {
            return Ok(None);
        };

        if let Some(block_desc) =
            ctb_formats_dcdata::global_graph_layout::unsupported_graph_block_description(
                first_dc.to_u128(),
            )
        {
            self.syntax_issue(
                policy,
                start_offset,
                format!(
                    "Reference to unsupported graph block at offset {start_offset}: token l{} targets {block_desc}",
                    first_dc.to_u128()
                ),
            )?;
        }

        let prefix_stub = |end_offset: u64| -> DcFrameStub {
            DcFrameStub {
                head_dc: first_dc,
                closer_dc: None,
                outer_span: DcByteSpan::new(start_offset, end_offset),
                inner_span: (end_offset > after_first)
                    .then(|| DcByteSpan::new(after_first, end_offset)),
                header_info: DcFrameHeaderInfo::None,
            }
        };

        // Inside `Dc 2239` (`QuoteFollowingDcAsAtom`, `: ~ (255 | [^255])`), the single
        // operand token (even `Dc 255` or a container opener/closer) is an unevaluated atom.
        if self.level_stack.last().is_some_and(|st| {
            st.opener_dc
                .fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
        }) {
            self.cursor = after_first;
            return Ok(Some(DcFrameStub {
                head_dc: first_dc,
                closer_dc: None,
                outer_span: DcByteSpan::new(start_offset, after_first),
                inner_span: None,
                header_info: DcFrameHeaderInfo::Escaped,
            }));
        }

        // 0. Escape sequence (Dc 255 + escaped character)
        if first_dc.fills_role_with(DcRole::Escape, resolver) {
            let Some((escaped_dc, after_escaped)) =
                self.read_token_or_binary_at(after_first)?
            else {
                self.syntax_issue(
                    policy,
                    start_offset,
                    format!("Dangling escape Dc 255 at offset {start_offset}"),
                )?;
                self.cursor = after_first;
                return Ok(Some(prefix_stub(after_first)));
            };
            self.cursor = after_escaped;
            return Ok(Some(DcFrameStub {
                head_dc: escaped_dc,
                closer_dc: None,
                outer_span: DcByteSpan::new(start_offset, after_escaped),
                inner_span: None,
                header_info: DcFrameHeaderInfo::Escaped,
            }));
        }

        // 0.5. Plain `[atom_dc]` operand inside a `PrefixAtomArity` statement (e.g. `590 311 310`)
        // or the leading `[atom_dc]` node-ID header of `Dc 617` (`BeginGraphNodeDefinition`):
        // unevaluated atom references denote the character/node itself without evaluating its
        // container, closer, or prefix syntax rule.
        if self.level_stack.last().is_some_and(|st| {
            matches!(
                resolver.framing_shape(st.opener_dc.to_u128()),
                ctb_formats_dcdata::syntax::FramingShape::PrefixAtomArity(_)
            ) || (st
                .opener_dc
                .fills_role_with(DcRole::BeginGraphNodeDefinition, resolver)
                && start_offset == self.active_span.start)
        }) && !resolver.is_splice_trigger_token(first_dc.to_u128())
            && !first_dc
                .fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
            && !first_dc.fills_role_with(DcRole::EvaluateValueAsAtom, resolver)
            && resolver.is_plain_atom_dc(first_dc.to_u128())
        {
            self.cursor = after_first;
            return Ok(Some(prefix_stub(after_first)));
        }

        if Self::is_pin_description_opener(first_dc, resolver) {
            if self.is_header_position_for_pin(start_offset, resolver) {
                let cand = self.read_pin_description_candidate_at(
                    start_offset,
                    after_first,
                    self.active_span.end,
                    resolver,
                );
                self.apply_header_pin_candidate(cand, policy, Some(resolver))?;
            }
        } else if Self::is_most_recent_node_id_tag(first_dc, resolver) {
            let in_header =
                self.is_header_position_for_pin(start_offset, resolver);
            let cand = self.read_pin_candidate_after_tag(
                start_offset,
                after_first,
                self.active_span.end,
                resolver,
            );
            if in_header || !cand.arg_escaped {
                self.apply_header_pin_candidate(cand, policy, Some(resolver))?;
            }
        }

        // 1. Check if this is a raw or textual binary encapsulation (Dc 203)
        if first_dc.fills_role_with(DcRole::StartEncapsulationBinary, resolver)
        {
            let (end_offset, header_info) =
                self.scan_binary_at(start_offset, policy, resolver)?;
            if matches!(header_info, DcFrameHeaderInfo::Binary { .. }) {
                self.cursor = end_offset;
                return Ok(Some(DcFrameStub {
                    head_dc: first_dc,
                    closer_dc: Some(
                        ctb_formats_dcdata::dc::DC_END_ENCAPSULATION_BINARY,
                    ),
                    outer_span: DcByteSpan::new(start_offset, end_offset),
                    inner_span: None,
                    header_info,
                }));
            }
            self.cursor = after_first;
            return Ok(Some(prefix_stub(after_first)));
        }

        // 1.5. Stream splice invocation (Dc 256 or WASM-backed splice routine)
        if resolver.is_splice_trigger_token(first_dc.to_u128())
            && !self.level_stack.is_empty()
        {
            let evaluator = self.default_expression_evaluator();
            if self.splice_stream_invocation(&evaluator, resolver, policy)? {
                return self.scan_sibling_stub_with_resolver(policy, resolver);
            }
        }

        // Reject dangling closing delimiters
        if let Some(opener) = resolver.closing_opener_for(first_dc.to_u128()) {
            self.syntax_issue(
                policy,
                start_offset,
                format!(
                    "Unexpected closing delimiter {first_dc:?} (closes {opener}) at offset {start_offset}"
                ),
            )?;
            self.cursor = after_first;
            return Ok(Some(prefix_stub(after_first)));
        }

        if let Some(target) = CharTarget::from_u128(first_dc.to_u128()) {
            if resolver.is_deprecated(&target) {
                let msg = if let Some(pref) =
                    resolver.preferred_replacement(&target)
                {
                    format!(
                        "Deprecated construct {target} encountered (prefer {pref})"
                    )
                } else {
                    format!("Deprecated construct {target} encountered")
                };
                self.record_diagnostic(
                    policy,
                    policy.deprecated_syntax,
                    start_offset,
                    msg,
                )?;
            }

            // 4. Check if `first_dc` is a paired container opener in the database syntax table
            if let Some(closer_u128) = resolver.closer_for_opener(&target) {
                let closer_dc = DcChar::from_u128(closer_u128);
                let (closer_start, after_closer, is_spliced) = self
                    .scan_balanced_container(
                        after_first,
                        first_dc,
                        closer_dc,
                        policy,
                        resolver,
                    )?;
                let inner_span = DcByteSpan::new(after_first, closer_start);
                let mut outer_end = after_closer;
                let mut header_info = if is_spliced {
                    DcFrameHeaderInfo::SplicedCloser
                } else {
                    DcFrameHeaderInfo::None
                };

                let is_closed = closer_start < after_closer || is_spliced;

                // Handle trailing elements after closer (e.g. [545:] after 544 for Dc 543)
                let trailing_elems = resolver.trailing_after_closer(&target);
                if is_closed
                    && !trailing_elems.is_empty()
                    && first_dc.fills_role_with(
                        DcRole::BeginChecksummedSection,
                        resolver,
                    )
                {
                    let (final_end, seq_id, digest_ok) = self
                        .verify_checksummed_section(
                            inner_span,
                            after_closer,
                            policy,
                            resolver,
                        )?;
                    outer_end = final_end;
                    header_info = DcFrameHeaderInfo::ChecksummedSection {
                        sequence_id: seq_id,
                        body_span: inner_span,
                        digest_valid: digest_ok,
                    };
                } else if first_dc.fills_role_with(
                    DcRole::BeginFormatRepresentation,
                    resolver,
                ) {
                    if let Ok(Some((fmt_dc, _))) =
                        self.read_token_or_binary_at(after_first)
                    {
                        header_info = DcFrameHeaderInfo::FormatRepresentation {
                            format: fmt_dc,
                        };
                    }
                }

                if is_closed {
                    if Self::is_environment_description_opener(
                        first_dc, resolver,
                    ) && self
                        .is_header_position_for_pin(start_offset, resolver)
                    {
                        if let Some(cand) = self.find_header_pin_in_span(
                            inner_span,
                            Some(first_dc),
                            resolver,
                        ) {
                            self.apply_header_pin_candidate(
                                cand,
                                policy,
                                Some(resolver),
                            )?;
                        }
                    }
                    if Self::is_document_or_node_scope_opener(
                        first_dc, resolver,
                    ) {
                        let saved_id = self.document_most_recent_node_id;
                        let saved_res = self.pinned_resolver.clone();
                        let saved_prov = self.pin_provenance;
                        let is_full_root_doc = self.level_stack.is_empty()
                            && start_offset == self.active_span.start
                            && outer_end == self.active_span.end;
                        if (!is_full_root_doc
                            && self.document_most_recent_node_id.is_some())
                            || matches!(
                                self.pin_provenance,
                                DcPinProvenance::ExplicitPin
                                    | DcPinProvenance::InheritedPin
                                    | DcPinProvenance::CallerOverride
                            )
                        {
                            self.pin_provenance = DcPinProvenance::InheritedPin;
                        }
                        let pin_res = if let Some(cand) = self
                            .find_header_pin_in_span(
                                inner_span,
                                Some(first_dc),
                                resolver,
                            ) {
                            self.apply_header_pin_candidate(
                                cand,
                                policy,
                                Some(resolver),
                            )
                        } else if self.pin_provenance
                            == DcPinProvenance::UnpinnedLegacyFallback
                        {
                            self.apply_unpinned_fallback_policy(
                                start_offset,
                                policy,
                            )
                        } else {
                            Ok(())
                        };
                        let scoped_res = self.pinned_resolver.clone();
                        let active_res: &dyn SyntaxRuleResolver =
                            if let Some(ref r) = scoped_res {
                                r.as_ref()
                            } else {
                                resolver
                            };
                        let check_res = pin_res.and_then(|()| {
                            self.check_container_grammar_with_resolver(
                                &target,
                                DcByteSpan::new(start_offset, outer_end),
                                inner_span,
                                policy,
                                active_res,
                            )
                        });
                        if !is_full_root_doc {
                            self.document_most_recent_node_id = saved_id;
                            self.pinned_resolver = saved_res;
                            self.pin_provenance = saved_prov;
                        }
                        check_res?;
                    } else {
                        self.check_container_grammar_with_resolver(
                            &target,
                            DcByteSpan::new(start_offset, outer_end),
                            inner_span,
                            policy,
                            resolver,
                        )?;
                    }
                }
                self.cursor = outer_end;
                return Ok(Some(DcFrameStub {
                    head_dc: first_dc,
                    closer_dc: Some(closer_dc),
                    outer_span: DcByteSpan::new(start_offset, outer_end),
                    inner_span: Some(inner_span),
                    header_info,
                }));
            }

            // 5. Check if `first_dc` has a prefix syntax rule (`:~ ...`)
            if let Some(rule) = resolver.resolve_rule(&target) {
                if rule.pattern.starts_with_self() {
                    if !self.has_spliced_tokens() {
                        if let Some(&(cached_end, true)) = self
                            .scan_cache
                            .validated_rule_spans
                            .get(&(first_dc.to_u128(), start_offset))
                        {
                            if cached_end <= self.active_span.end {
                                self.cursor = cached_end;
                                return Ok(Some(prefix_stub(cached_end)));
                            }
                        }
                        let fast_end = match resolver
                            .framing_shape(first_dc.to_u128())
                        {
                            ctb_formats_dcdata::syntax::FramingShape::PrefixAtomArity(
                                arity,
                            ) => self.try_fast_scan_prefix_atom_arity(
                                after_first,
                                arity,
                                policy,
                                resolver,
                            )?,
                            ctb_formats_dcdata::syntax::FramingShape::PrefixArity(
                                arity,
                            ) => self.try_fast_scan_prefix_arity(
                                first_dc,
                                after_first,
                                arity,
                                rule,
                                policy,
                                resolver,
                            )?,
                            _ => None,
                        };
                        if let Some(end_offset) = fast_end {
                            if self.scan_cache.validated_rule_spans.len()
                                >= MAX_NAV_CACHE_ENTRIES
                            {
                                self.scan_cache.validated_rule_spans.clear();
                            }
                            self.scan_cache.validated_rule_spans.insert(
                                (first_dc.to_u128(), start_offset),
                                (end_offset, true),
                            );
                            self.cursor = end_offset;
                            return Ok(Some(prefix_stub(end_offset)));
                        }
                    }
                    if after_first >= self.active_span.end {
                        self.syntax_issue(
                            policy,
                            start_offset,
                            format!("Prefix operator {first_dc:?} with missing arguments at offset {start_offset}"),
                        )?;
                    }
                    self.cursor = start_offset;
                    let mut ctx = SyntaxEvalContext::new(
                        resolver,
                        Some(first_dc.to_u128()),
                    );
                    ctx.policy.clone_from(policy);
                    let mut matched = if let Some(raw_tokens) =
                        resolver.resolve_rule_tokens(&target)
                    {
                        self.eval_pattern_tokens(raw_tokens, &mut ctx)?
                    } else {
                        self.eval_pattern(&rule.pattern, &mut ctx)?
                    };
                    if matched
                        && !ctx.has_errors
                        && (resolver
                            .matches_script(".EM Routines", first_dc.to_u128())
                            || resolver.matches_script(
                                ".EL Routines",
                                first_dc.to_u128(),
                            ))
                        && self
                            .read_token_or_binary_at(self.cursor)?
                            .is_some_and(|(tok, _)| {
                                tok.fills_role_with(
                                    DcRole::BeginParameter,
                                    resolver,
                                )
                            })
                    {
                        matched = false;
                    }
                    if matched && !ctx.has_errors {
                        let mut last_end = self.cursor;
                        if first_dc.fills_role_with(
                            DcRole::RoutineInvocation,
                            resolver,
                        ) {
                            last_end = self
                                .scan_trailing_parameter_frames_with_resolver(
                                    last_end, policy, resolver,
                                )?;
                        }
                        if resolver.is_representation_set(first_dc.to_u128()) {
                            self.check_equivalent_list_grammar_with_resolver(
                                DcByteSpan::new(after_first, last_end),
                                policy,
                                resolver,
                            )?;
                        }
                        if !self.has_spliced_tokens() {
                            self.scan_cache.validated_rule_spans.insert(
                                (first_dc.to_u128(), start_offset),
                                (last_end, true),
                            );
                        }
                        self.cursor = last_end;
                        return Ok(Some(prefix_stub(last_end)));
                    }
                    for diag in ctx.diagnostics {
                        self.syntax_issue(
                            policy,
                            diag.token_offset,
                            diag.message,
                        )?;
                    }
                    self.syntax_issue(
                        policy,
                        start_offset,
                        format!("Syntax rule mismatch for {target} at offset {start_offset}"),
                    )?;
                    self.cursor = start_offset;
                }
            }

            // Built-in routine invocation (e.g. Dc 256 `lang.say` in `.EM Routines`)
            if resolver.matches_script(".EM Routines", first_dc.to_u128())
                || resolver.matches_script(".EL Routines", first_dc.to_u128())
            {
                let last_end = self
                    .scan_trailing_parameter_frames_with_resolver(
                        after_first,
                        policy,
                        resolver,
                    )?;
                self.cursor = last_end;
                return Ok(Some(prefix_stub(last_end)));
            }
        }

        // 6. Standalone atomic DcChar (e.g. boolean 517/518, 316, 551, enum discriminant)
        self.cursor = after_first;
        Ok(Some(prefix_stub(after_first)))
    }

    pub(super) fn record_diagnostic(
        &mut self,
        policy: &DcProjectionPolicy,
        action: DiagnosticAction,
        offset: u64,
        message: String,
    ) -> Result<()> {
        self.diagnostics.push(SyntaxDiagnostic {
            message: message.clone(),
            token_offset: offset,
            is_error: action == DiagnosticAction::Error,
        });
        policy.handle(action, message)
    }

    pub(super) fn syntax_issue(
        &mut self,
        policy: &DcProjectionPolicy,
        offset: u64,
        message: String,
    ) -> Result<()> {
        self.record_diagnostic(policy, policy.syntax_error, offset, message)
    }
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
    use crate::DcMixedEncode;
    use ctb_formats_dcdata::syntax::{DatasetRuleResolver, parse_dc_syntax};

    fn dc_string_from_tokens(tokens: &[u128]) -> DcString {
        let mut s = DcString::with_capacity(tokens.len().saturating_mul(6));
        for &tok in tokens {
            s.push(DcChar::from_u128(tok));
        }
        s
    }

    fn eval_tokens_complete(
        tokens: &[u128],
        pattern: &SyntaxPattern,
        self_dc: Option<u128>,
    ) -> Result<(bool, SyntaxEvalContext<'static>)> {
        let resolver = default_syntax_resolver();
        let s = dc_string_from_tokens(tokens);
        let mut nav = DcDocumentNavigator::from_dc_str(&s);
        let mut ctx = SyntaxEvalContext::new(&**resolver, self_dc);
        let matched = nav.eval_pattern(pattern, &mut ctx)?;
        let complete = matched
            && !ctx.has_errors
            && nav.position() == nav.active_span().end;
        Ok((complete, ctx))
    }

    fn literal(text: &str) -> Vec<u128> {
        let mut tokens = vec![
            DcChar::from_short(260).to_u128(),
            DcChar::from_short(262).to_u128(),
            DcChar::from_short(264).to_u128(),
            DcChar::from_short(263).to_u128(),
        ];
        tokens.extend(text.chars().map(u128::from));
        tokens.push(DcChar::from_short(261).to_u128());
        tokens
    }

    #[crate::ctb_test]
    fn constrained_strings_enforce_ascii_and_exact_length() -> Result<()> {
        let rule = parse_dc_syntax("[string:[asciiprintable]{4}]")?;
        for (text, valid) in [
            ("TEXT", true),
            ("    ", true),
            ("~ !A", true),
            ("", false),
            ("ABC", false),
            ("ABCDE", false),
            ("abc\n", false),
            ("abc\u{7f}", false),
            ("abc\u{e9}", false),
        ] {
            let tokens = literal(text);
            let (complete, _) =
                eval_tokens_complete(&tokens, &rule.pattern, None)?;
            ensure!(
                complete == valid,
                "Wrong string constraint result for {text:?}"
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn malformed_or_depth_limited_constraints_fail_explicitly() -> Result<()> {
        let tokens = literal("TEXT");
        let s = dc_string_from_tokens(&tokens);
        let resolver = default_syntax_resolver();
        let invalid = SyntaxTerm::NamedConstruct {
            name: "string".to_owned(),
            subtype: Some(SubtypeConstraint::Target("]".to_owned())),
            capture_var: None,
        };
        let mut nav = DcDocumentNavigator::from_dc_str(&s);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ensure!(
            !nav.eval_term_single(&invalid, &mut ctx)?,
            "Malformed string constraint was ignored"
        );
        ensure!(
            ctx.has_errors && !ctx.diagnostics.is_empty(),
            "Missing constraint error"
        );

        let rule = parse_dc_syntax("[string:[asciiprintable]{4}]")?;
        let mut nav = DcDocumentNavigator::from_dc_str(&s);
        let mut ctx = SyntaxEvalContext::new(&**resolver, None);
        ctx.max_depth = 0;
        ensure!(
            !nav.eval_pattern(&rule.pattern, &mut ctx)?,
            "String constraint exceeded depth limit"
        );
        ensure!(ctx.has_errors, "Missing depth error");

        let (complete, _) =
            eval_tokens_complete(&[u128::from('A')], &rule.pattern, None)?;
        ensure!(!complete, "Unframed string bypassed constraint");
        Ok(())
    }

    #[crate::ctb_test]
    fn test_expression_data_boundaries() -> Result<()> {
        let sdc = |id: u32| DcChar::from_short(id).to_u128();
        let fmt = |id: u32| DcChar::from_format(id).to_u128();

        let cases: &[(&str, Vec<u128>, bool)] = &[
            (
                "[string]",
                vec![sdc(260), sdc(262), sdc(264), sdc(263), sdc(261)],
                true,
            ),
            (
                "[string]",
                vec![
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(255),
                    sdc(261),
                    sdc(261),
                ],
                true,
            ),
            (
                "[string]",
                vec![
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(255),
                    sdc(255),
                    sdc(261),
                ],
                true,
            ),
            (
                "[string]",
                vec![
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(255),
                    65,
                    sdc(261),
                ],
                true,
            ),
            (
                "[string]",
                vec![
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(279),
                    sdc(270),
                    65,
                    sdc(271),
                    sdc(261),
                ],
                true,
            ),
            (
                "[string]",
                vec![
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(255),
                    sdc(261),
                    sdc(261),
                ],
                true,
            ),
            ("[string]", vec![], false),
            ("[string]", vec![65], false),
            ("[string]", vec![sdc(260), sdc(261)], false),
            (
                "[string]",
                vec![sdc(260), sdc(262), sdc(264), sdc(263), sdc(255)],
                false,
            ),
            (
                "[string]",
                vec![
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(255),
                    sdc(261),
                ],
                false,
            ),
            ("[identifier]", vec![sdc(270), 65, sdc(271)], true),
            (
                "[identifier]",
                vec![sdc(270), sdc(255), sdc(271), sdc(271)],
                true,
            ),
            (
                "[identifier]",
                vec![sdc(270), sdc(255), sdc(255), sdc(271)],
                true,
            ),
            ("[identifier]", vec![], false),
            ("[identifier]", vec![sdc(270), sdc(271)], false),
            ("[identifier]", vec![sdc(270), 65, sdc(255)], false),
            ("[value]", vec![], false),
            ("[value]", vec![65], false),
            ("[value]", vec![sdc(270), 65, sdc(271)], false),
            ("[value]", vec![sdc(276), sdc(270), 65, sdc(271)], true),
            (
                "[value]",
                vec![
                    sdc(276),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(270),
                    65,
                    sdc(271),
                ],
                true,
            ),
            (
                "[value]",
                vec![sdc(262), sdc(264), sdc(263), sdc(270), 65, sdc(271)],
                false,
            ),
            ("[value]", vec![sdc(279), sdc(270), 65, sdc(271)], true),
            ("[value]", vec![sdc(279)], false),
            ("[statement]", vec![], false),
            ("[statement]", vec![65], false),
            (
                "[statement]",
                vec![sdc(260), sdc(262), sdc(264), sdc(263), sdc(261)],
                true,
            ),
            ("[statement]", vec![sdc(279), sdc(270), 65, sdc(271)], true),
            (
                "[statement]",
                vec![
                    sdc(270),
                    65,
                    sdc(271),
                    sdc(269),
                    sdc(276),
                    sdc(270),
                    66,
                    sdc(271),
                ],
                true,
            ),
            ("[statement]", vec![sdc(270), 65, sdc(271), sdc(269)], false),
            (
                "[258:]",
                vec![sdc(258), sdc(279), sdc(270), 65, sdc(271), sdc(259)],
                true,
            ),
            (
                "[258:]",
                vec![
                    sdc(258),
                    sdc(260),
                    sdc(262),
                    sdc(264),
                    sdc(263),
                    sdc(259),
                    sdc(261),
                    sdc(259),
                ],
                true,
            ),
            ("[258:]", vec![sdc(258), sdc(259)], false),
            (
                "[315:]",
                vec![sdc(315), sdc(276), sdc(270), 65, sdc(271)],
                true,
            ),
            (
                "[checksum]",
                vec![sdc(203), fmt(245), sdc(127), sdc(128), sdc(204)],
                true,
            ),
            ("[checksum]", vec![sdc(203), fmt(245), sdc(204)], true),
            (
                "[checksum]",
                vec![sdc(203), sdc(127), sdc(128), sdc(204)],
                false,
            ),
            (
                "[checksum]",
                vec![sdc(203), 9999, sdc(127), sdc(204)],
                false,
            ),
        ];
        for (syntax, stream, expected) in cases {
            let rule = parse_dc_syntax(syntax)?;
            let (complete, _) =
                eval_tokens_complete(stream, &rule.pattern, None)?;
            assert_eq!(complete, *expected, "{syntax}: {stream:?}");
        }

        let rule = parse_dc_syntax("[value]")?;
        let prefix = vec![
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
            sdc(255),
            sdc(261),
            sdc(261),
        ];
        let mut stream = prefix.clone();
        stream.extend([sdc(279), sdc(270), 65, sdc(271)]);
        let s = dc_string_from_tokens(&stream);
        let prefix_s = dc_string_from_tokens(&prefix);
        let mut nav = DcDocumentNavigator::from_dc_str(&s);
        let mut ctx =
            SyntaxEvalContext::new(&**default_syntax_resolver(), None);
        assert!(nav.eval_pattern(&rule.pattern, &mut ctx)?);
        assert!(!ctx.has_errors);
        assert_eq!(nav.position(), u64::try_from(prefix_s.len())?);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_data_byte_constraints() -> Result<()> {
        let sdc = |id| DcChar::from_short(id).to_u128();
        for (digits, expected) in [
            (vec![], false),
            (vec![127, 127, 127, 195], false),
            (vec![127, 127, 127, 127, 127, 127, 195, 195], true),
            (vec![127, 127, 127, 127, 127, 127, 127, 195], false),
            (vec![127; 8], false),
            (vec![127, 127, 127, 127, 127, 128, 195, 195], false),
        ] {
            for typed in [false, true] {
                let mut stream = vec![sdc(203)];
                if typed {
                    stream.push(
                        FormatId::Wtf8
                            .dc_id()
                            .context("Missing WTF-8 format identifier")?,
                    );
                }
                stream.extend(digits.iter().map(|id| sdc(*id)));
                stream.push(sdc(204));
                for syntax in ["[data:bytes=4]", "[data:f84;bytes=4]"] {
                    let rule = parse_dc_syntax(syntax)?;
                    let (complete, _) =
                        eval_tokens_complete(&stream, &rule.pattern, None)?;
                    assert_eq!(
                        complete,
                        expected && (typed || syntax == "[data:bytes=4]"),
                        "{syntax}: {stream:?}"
                    );
                    let mut wrapped = vec![sdc(397), sdc(310), sdc(275)];
                    wrapped.extend_from_slice(&stream);
                    wrapped.push(sdc(311));
                    let (wrapped_ok, _) =
                        eval_tokens_complete(&wrapped, &rule.pattern, None)?;
                    assert_eq!(
                        wrapped_ok,
                        expected && (typed || syntax == "[data:bytes=4]"),
                        "wrapped {syntax}: {wrapped:?}"
                    );
                    if syntax == "[data:bytes=4]" {
                        let finder = parse_dc_syntax(
                            "~ ([string:[asciiprintable]{4}] | [data:bytes=4])",
                        )?;
                        let mut tagged = vec![sdc(403)];
                        tagged.extend_from_slice(&wrapped);
                        let (tagged_ok, _) = eval_tokens_complete(
                            &tagged,
                            &finder.pattern,
                            Some(sdc(403)),
                        )?;
                        assert_eq!(
                            tagged_ok, expected,
                            "constrained alternation: {tagged:?}"
                        );
                    }
                }
            }
        }
        for syntax in [
            "[data:bytes=]",
            "[data:bytes=-1]",
            "[data:f84;bytes=4;bytes=5]",
            "[data:f84;length=4]",
            "[data:bytes=999999999999999999999999999999]",
        ] {
            assert!(parse_dc_syntax(syntax).is_err(), "{syntax}");
        }
        let conflicting_lengths = vec![
            sdc(397),
            sdc(310),
            sdc(275),
            sdc(203),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(195),
            sdc(204),
            sdc(312),
            sdc(203),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(195),
            sdc(195),
            sdc(204),
            sdc(311),
        ];
        let rule = parse_dc_syntax("[data:bytes=4]")?;
        let (ok, _) =
            eval_tokens_complete(&conflicting_lengths, &rule.pattern, None)?;
        assert!(
            !ok,
            "A valid alternative hid an invalid payload byte length"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_mac_metadata_requires_typed_filename_and_rectangle() -> Result<()> {
        let resolver = default_syntax_resolver();
        let sdc = |id| DcChar::from_short(id).to_u128();
        let filename = FormatId::FileName
            .dc_id()
            .context("Missing filename format identifier")?;
        let rectangle = FormatId::QuickDrawRect
            .dc_id()
            .context("Missing rectangle format identifier")?;
        let text = vec![sdc(260), sdc(262), sdc(264), sdc(263), 65, sdc(261)];
        let number = ctb_formats_dcdata::u128_to_dc_number_chars(1)
            .into_iter()
            .map(DcChar::to_u128)
            .collect::<Vec<_>>();
        for (tag, format, payload) in
            [(496, filename, text), (510, rectangle, number.repeat(4))]
        {
            let rule = resolver
                .resolve_rule(&CharTarget::Dc(tag))
                .context("Missing Mac metadata syntax rule")?;
            for framed in [false, true] {
                let mut stream = vec![sdc(tag)];
                if framed {
                    stream.push(sdc(511));
                }
                stream.push(format);
                stream.extend_from_slice(&payload);
                if framed {
                    stream.push(sdc(512));
                }
                let (ok, _) = eval_tokens_complete(
                    &stream,
                    &rule.pattern,
                    Some(sdc(tag)),
                )?;
                assert_eq!(ok, framed, "{stream:?}");
            }
            let mut bare = vec![sdc(tag)];
            bare.extend_from_slice(&payload);
            let (bare_ok, _) =
                eval_tokens_complete(&bare, &rule.pattern, Some(sdc(tag)))?;
            assert!(!bare_ok);
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_syntax_typed_literal_headers_el_types() -> Result<()> {
        let sdc = |id: u32| DcChar::from_short(id).to_u128();
        let rule = parse_dc_syntax(":~ [script:.EM Types] 263")?;
        for type_dc in [264u32, 275, 278, 280, 306] {
            let stream = vec![sdc(262), sdc(type_dc), sdc(263)];
            let (ok, _) =
                eval_tokens_complete(&stream, &rule.pattern, Some(sdc(262)))?;
            assert!(ok, "Failed for type Dc {type_dc}");
        }
        let invalid_stream = vec![sdc(262), sdc(246), sdc(263)];
        let (ok, _) = eval_tokens_complete(
            &invalid_stream,
            &rule.pattern,
            Some(sdc(262)),
        )?;
        assert!(!ok);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_syntax_non_evaluating_document_parser() -> Result<()> {
        let sdc = |id: u32| DcChar::from_short(id).to_u128();

        // 1. Parse idiomatic-hello-world.sems: say 'Hello, World!'
        let stream = vec![
            sdc(256),
            sdc(258),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
            57,
            86,
            93,
            93,
            96,
            30,
            18,
            72,
            96,
            99,
            93,
            85,
            19,
            sdc(261),
            sdc(259),
        ];
        validate_dc_tokens_strict(&stream)?;
        let s = dc_string_from_tokens(&stream);
        let mut nav = DcDocumentNavigator::from_dc_str(&s);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(
            &mut arena,
            &DcProjectionPolicy::strict(),
        )?;
        assert!(!arena.roots().is_empty());
        let root_id = *arena.roots().first().context("Missing root")?;
        let root = arena.node(root_id).context("Missing root node")?;
        assert!(!root.children().is_empty());

        // 2. Mangled / broken document: unclosed literal followed by unparsed tokens
        let mangled =
            vec![sdc(260), sdc(262), sdc(264), sdc(263), 10, 20, 99, 100];
        assert!(validate_dc_tokens_strict(&mangled).is_err());
        let mangled_s = dc_string_from_tokens(&mangled);
        let mut mangled_nav = DcDocumentNavigator::from_dc_str(&mangled_s);
        let mut mangled_arena = DcSyntaxArena::new();
        mangled_nav.parse_document_into_arena(
            &mut mangled_arena,
            &DcProjectionPolicy::forgiving(),
        )?;
        assert!(!mangled_arena.nodes().is_empty());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_strict_document_syntax_validation() -> Result<()> {
        let sdc = |id: u32| DcChar::from_short(id).to_u128();
        let fmt = |id: u32| DcChar::from_format(id).to_u128();

        // 1. Valid operation session document (Dc 547 ... 548)
        let valid_session =
            vec![sdc(547), sdc(270), 99, 115, 99, sdc(271), sdc(548)];
        validate_dc_tokens_strict(&valid_session)?;

        // 2. Dangling closing delimiter: unexpected Dc 548 without opener
        let dangling_closer = vec![sdc(548)];
        let err = validate_dc_tokens_strict(&dangling_closer);
        assert!(err.is_err());
        assert!(
            err.unwrap_err()
                .to_string()
                .contains("Unexpected closing delimiter")
        );

        // 3. Unclosed container: Dc 547 without Dc 548
        let unclosed_session =
            vec![sdc(547), sdc(546), sdc(270), 99, 115, 99, sdc(271)];
        assert!(validate_dc_tokens_strict(&unclosed_session).is_err());

        // 4. Checksum section container: Dc 543 ... 544 [545:]
        let mut body = DcMstring::new();
        body.push_char(DC_BEGIN_IDENTIFIER);
        body.push_str("d");
        body.push_char(DC_END_IDENTIFIER);
        let mut valid_checksummed = DcMstring::new();
        valid_checksummed.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        for ch in body.to_dc_string()?.chars() {
            valid_checksummed.push_char(ch);
        }
        valid_checksummed
            .push_char(ctb_formats_dcdata::dc::DC_END_CHECKSUMMED_SECTION);
        valid_checksummed.push_char(DC_SECTION_DIGEST);
        valid_checksummed.push_checksum(
            ctb_utilities::format_id::DC_SHA256,
            &ctb_formats_checksum::sha256(body.payload_bytes()),
        )?;
        validate_dc_mixed_strict(&valid_checksummed)?;

        // 5. Dangling checksum section closer: Dc 544
        assert!(validate_dc_tokens_strict(&[sdc(544)]).is_err());

        // 6. Number container: Dc 6 ... Dc 7
        assert!(validate_dc_tokens_strict(&[sdc(7)]).is_err());

        // 7. Date timestamp with Dc 390 ... 391
        let valid_date = vec![
            sdc(330),
            sdc(390),
            fmt(487),
            sdc(6),
            fmt(199),
            sdc(127),
            sdc(7),
            sdc(391),
        ];
        validate_dc_tokens_strict(&valid_date)?;

        // 8. Raw number without Dc 390 fails strict validation
        let raw_number_date =
            vec![sdc(330), sdc(6), fmt(199), sdc(127), sdc(7)];
        assert!(validate_dc_tokens_strict(&raw_number_date).is_err());

        // 9. Host local network IP address (Dc 346: :~ [ipaddr]) with IPv4 (f490) and IPv6 (f491)
        for fmt_id in [490, 491] {
            let valid_ip = vec![
                sdc(346),
                sdc(511),
                fmt(fmt_id),
                sdc(6),
                fmt(199),
                sdc(127),
                sdc(7),
                sdc(512),
            ];
            validate_dc_tokens_strict(&valid_ip)?;
        }

        // 10. Raw number without 511/f490/f491 fails IP address strict validation
        let raw_number_ip = vec![sdc(346), sdc(6), fmt(199), sdc(127), sdc(7)];
        assert!(validate_dc_tokens_strict(&raw_number_ip).is_err());

        // 11. File flags description: Dc 388 ... 389 with [list:Semantic:fileflag]
        let valid_flags_list = vec![
            sdc(388),
            sdc(310),
            sdc(275),
            sdc(409),
            sdc(312),
            sdc(410),
            sdc(311),
            sdc(389),
        ];
        validate_dc_tokens_strict(&valid_flags_list)?;

        // 12. File flags description: Dc 388 ... 389 with raw flags Dc 539
        let valid_flags_raw = vec![
            sdc(388),
            sdc(539),
            sdc(203),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(204),
            sdc(389),
        ];
        validate_dc_tokens_strict(&valid_flags_raw)?;

        // 13. File flags description: Dc 388 ... 389 with equivalent representations Dc 397
        let valid_flags_equiv = vec![
            sdc(388),
            sdc(397),
            sdc(310),
            sdc(275),
            sdc(310),
            sdc(275),
            sdc(409),
            sdc(311),
            sdc(312),
            sdc(539),
            sdc(203),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(127),
            sdc(204),
            sdc(311),
            sdc(389),
        ];
        validate_dc_tokens_strict(&valid_flags_equiv)?;

        // 14. File flags description: empty Dc 388 389 is valid in strict mode
        let valid_flags_empty = vec![sdc(388), sdc(389)];
        validate_dc_tokens_strict(&valid_flags_empty)?;

        // 15. Mac OS Finder flags with empty flags: 406 388 389 is valid in strict mode
        let valid_finder_flags_empty = vec![sdc(406), sdc(388), sdc(389)];
        validate_dc_tokens_strict(&valid_finder_flags_empty)?;

        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_syntax_key_value_pair_arrays() -> Result<()> {
        let sdc = |id: u32| DcChar::from_short(id).to_u128();
        let pair = vec![sdc(514), 107, sdc(312), 118, sdc(515)];
        validate_dc_tokens_strict(&pair)?;
        let resolver = default_syntax_resolver();
        let pair_rule = resolver
            .resolve_rule(&CharTarget::Dc(514))
            .context("Missing pair rule")?;
        let (ok, _) =
            eval_tokens_complete(&pair, &pair_rule.pattern, Some(sdc(514)))?;
        assert!(ok);

        for (begin, end) in [(559, 560), (313, 314)] {
            let empty = vec![sdc(begin), sdc(275), sdc(275), sdc(end)];
            validate_dc_tokens_strict(&empty)?;
            let mut map = vec![sdc(begin), sdc(275), sdc(275)];
            if begin == 559 {
                map.extend_from_slice(&pair);
                map.extend_from_slice(&pair);
            } else {
                map.extend([107, sdc(312), 118, sdc(312), 107, sdc(312), 118]);
            }
            map.push(sdc(end));
            validate_dc_tokens_strict(&map)?;
        }

        let mut nested = vec![sdc(514)];
        nested.extend_from_slice(&pair);
        nested.push(sdc(312));
        nested.extend_from_slice(&pair);
        nested.push(sdc(515));
        validate_dc_tokens_strict(&nested)?;

        let quoted = vec![
            sdc(514),
            sdc(260),
            sdc(262),
            sdc(264),
            sdc(263),
            sdc(515),
            sdc(312),
            sdc(514),
            sdc(261),
            sdc(312),
            118,
            sdc(515),
        ];
        validate_dc_tokens_strict(&quoted)?;
        let escaped = vec![
            sdc(514),
            sdc(255),
            sdc(515),
            sdc(312),
            sdc(255),
            sdc(312),
            sdc(515),
        ];
        validate_dc_tokens_strict(&escaped)?;

        for broken in [
            vec![sdc(514), 107, sdc(312), 118],
            vec![sdc(514), sdc(312), 118, sdc(515)],
            vec![sdc(514), 107, sdc(312), sdc(515)],
            vec![sdc(559), sdc(275), sdc(275), 107, sdc(312), 118, sdc(560)],
            vec![
                sdc(559),
                sdc(275),
                sdc(275),
                sdc(514),
                107,
                sdc(312),
                118,
                sdc(560),
            ],
            vec![sdc(313), sdc(275), sdc(275), 107, sdc(314)],
        ] {
            assert!(validate_dc_tokens_strict(&broken).is_err(), "{broken:?}");
        }

        let mut legacy_tuple_key = vec![sdc(313), sdc(275), sdc(275)];
        legacy_tuple_key.extend_from_slice(&pair);
        legacy_tuple_key.extend([sdc(312), 118, sdc(314)]);
        validate_dc_tokens_strict(&legacy_tuple_key)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_syntax_resolver_and_expansion_bounds() -> Result<()> {
        let resolver = DatasetRuleResolver::load();

        assert!(resolver.resolve_named_type("list").is_some());
        assert!(resolver.resolve_named_type("key_value").is_some());
        assert!(resolver.resolve_named_type("string").is_some());

        let recursive_rule = parse_dc_syntax(":[value]")?;
        let s = dc_string_from_tokens(&[1u128, 2, 3]);
        let mut nav = DcDocumentNavigator::from_dc_str(&s);
        let mut ctx = SyntaxEvalContext::new(&resolver, None);
        ctx.max_depth = 5;
        ctx.depth = 5;
        assert!(!nav.eval_pattern(&recursive_rule.pattern, &mut ctx)?);
        Ok(())
    }
}
