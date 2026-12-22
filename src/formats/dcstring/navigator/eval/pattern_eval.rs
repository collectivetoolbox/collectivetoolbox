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

//! Pattern, frame, and single-term syntax evaluation on [`DcDocumentNavigator`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl DcDocumentNavigator<'_> {
    /// Evaluates a [`SyntaxPattern`] starting at the navigator's current cursor.
    ///
    /// If the pattern matches, advances `self.cursor` past the matched span and
    /// returns `Ok(true)`. If the pattern does not match, rewinds `self.cursor`
    /// to its starting offset and returns `Ok(false)`.
    pub fn eval_pattern<'p, 'r: 'p>(
        &mut self,
        pattern: &'p SyntaxPattern,
        ctx: &mut SyntaxEvalContext<'r>,
    ) -> Result<bool> {
        self.run_eval_frames(EvalInit::Pattern(pattern), ctx)
    }

    /// Evaluates a `.Semantic:Pattern` `&[DcShorthand]` token slice from the seed graph,
    /// memoizing the decoded [`SyntaxPattern`] per `(SeedGraphIndex::instance_id, raw_tokens)`
    /// so repeated evaluations execute without per-step token re-decoding or heap allocations.
    pub fn eval_pattern_tokens<'p, 'r: 'p>(
        &mut self,
        raw_tokens: &'p [ctb_storage_minimal::shorthand::DcShorthand],
        ctx: &mut SyntaxEvalContext<'r>,
    ) -> Result<bool> {
        use ctb_storage_minimal::shorthand::DcShorthand;

        static CACHED_TOKEN_PATTERNS: std::sync::LazyLock<
            std::sync::RwLock<
                std::collections::HashMap<
                    u64,
                    std::collections::HashMap<
                        Vec<DcShorthand>,
                        Arc<SyntaxPattern>,
                    >,
                >,
            >,
        > = std::sync::LazyLock::new(|| {
            std::sync::RwLock::new(std::collections::HashMap::new())
        });

        fn decode_tokens_recursive(
            sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
            tokens: &[DcShorthand],
        ) -> Result<SyntaxPattern> {
            if let Some(branch_slices) =
                sg.split_alternation_branches(tokens)?
            {
                let mut branches = Vec::with_capacity(branch_slices.len());
                for branch_tokens in branch_slices {
                    branches.push(decode_tokens_recursive(sg, branch_tokens)?);
                }
                return Ok(SyntaxPattern::Alternation(branches));
            }
            let mut elements = Vec::new();
            let mut idx = 0usize;
            while idx < tokens.len() {
                let (elem, after_quant) =
                    sg.step_pattern_element_tokens(tokens, idx)?;
                elements.push(elem);
                idx = after_quant;
            }
            Ok(SyntaxPattern::Sequence(elements))
        }

        let Some(sg) = ctx.resolver.seed_graph() else {
            return Ok(false);
        };
        let sg_id = sg.instance_id();
        let cached = if let Ok(guard) = CACHED_TOKEN_PATTERNS.read()
            && let Some(by_tokens) = guard.get(&sg_id)
            && let Some(pat) = by_tokens.get(raw_tokens)
        {
            Some(Arc::clone(pat))
        } else {
            None
        };
        let pat_arc = if let Some(pat) = cached {
            pat
        } else {
            let stripped = sg.strip_pattern_action_tokens(raw_tokens)?;
            let decoded = Arc::new(decode_tokens_recursive(sg, stripped)?);
            if let Ok(mut guard) = CACHED_TOKEN_PATTERNS.write() {
                if guard.len() >= 128 {
                    guard.clear();
                }
                guard
                    .entry(sg_id)
                    .or_default()
                    .insert(raw_tokens.to_vec(), Arc::clone(&decoded));
            }
            decoded
        };
        self.run_eval_frames(EvalInit::Pattern(&pat_arc), ctx)
    }

    /// Evaluates a fixed-arity sequence of `ExactOne` operands starting at the current cursor.
    pub(crate) fn eval_fixed_prefix_operands<'p, 'r: 'p>(
        &mut self,
        operands: &'p [SyntaxElement],
        ctx: &mut SyntaxEvalContext<'r>,
    ) -> Result<bool> {
        self.run_eval_frames(EvalInit::Sequence(operands), ctx)
    }

    fn run_eval_frames<'p, 'r: 'p>(
        &mut self,
        init: EvalInit<'p>,
        ctx: &mut SyntaxEvalContext<'r>,
    ) -> Result<bool> {
        use ctb_formats_dcdata::syntax::PatternTokenStep;
        use ctb_storage_minimal::shorthand::DcShorthand;

        if ctx.evaluator.is_none() {
            ctx.evaluator = Some(Arc::new(self.default_expression_evaluator()));
        }

        #[derive(Clone)]
        enum EvalStep<'p> {
            Term(Cow<'p, SyntaxTerm>),
            TokenGroup(&'p [DcShorthand]),
        }

        enum EvalBranches<'p> {
            Ast(&'p [SyntaxPattern]),
            Tokens(Vec<&'p [DcShorthand]>),
        }

        enum EvalFrame<'p> {
            Pattern(&'p SyntaxPattern),
            Tokens(&'p [DcShorthand]),
            Sequence(&'p [SyntaxElement], usize, NavigatorCheckpoint),
            TokenSequence(&'p [DcShorthand], usize, NavigatorCheckpoint),
            Alternation {
                branches: EvalBranches<'p>,
                index: usize,
                branch_start: NavigatorCheckpoint,
                saved_ctx: EvalContextCheckpoint,
                zero_match:
                    Option<(EvalContextCheckpoint, NavigatorCheckpoint)>,
            },
            Element {
                step: EvalStep<'p>,
                quantifier: Quantifier,
                count: usize,
                element_start: NavigatorCheckpoint,
                iteration_start: NavigatorCheckpoint,
            },
            Step(EvalStep<'p>),
            Restore(Option<u128>, usize, NavigatorCheckpoint),
        }

        let sg_opt = ctx.resolver.seed_graph();
        let start = self.save_checkpoint();
        let old_depth = ctx.depth;
        let old_self = ctx.self_dc;
        let first_frame = match init {
            EvalInit::Pattern(p) => EvalFrame::Pattern(p),
            EvalInit::Tokens(t) => {
                if sg_opt.is_none() {
                    return Ok(false);
                }
                EvalFrame::Tokens(t)
            }
            EvalInit::Sequence(s) => EvalFrame::Sequence(s, 0, start),
        };
        let result = (|| -> Result<bool> {
            let mut frames = vec![first_frame];
            let mut matched = true;
            while let Some(frame) = frames.pop() {
                match frame {
                    EvalFrame::Step(step) => match step {
                        EvalStep::TokenGroup(group_tokens) => {
                            let Some(sg) = sg_opt else {
                                matched = false;
                                continue;
                            };
                            let token = self.peek_next_token()?;
                            let has_wrapper = !ctx.unescaped_literal_payload
                                && !sg
                                    .pattern_tokens_start_with_self_or_charset(
                                        group_tokens,
                                    )
                                && token.is_some_and(|ch| {
                                    ctx.resolver
                                        .is_special_wrapper_token(ch.to_u128())
                                });
                            if has_wrapper && let Some(first_dc) = token {
                                if first_dc.fills_role_with(
                                    DcRole::OptionalPresent,
                                    ctx.resolver,
                                ) && !sg.pattern_tokens_can_start_with_token(
                                    group_tokens,
                                    &mut |gid| {
                                        ctx.token_fills_role(
                                            gid,
                                            DcRole::OptionalPresent,
                                        )
                                    },
                                ) {
                                    let opt_cp = self.save_checkpoint();
                                    while self.peek_next_token()?.is_some_and(
                                        |ch| {
                                            ch.fills_role_with(
                                                DcRole::OptionalPresent,
                                                ctx.resolver,
                                            )
                                        },
                                    ) {
                                        let _ = self.pop_next_token()?;
                                    }
                                    if self.eval_pattern_tokens(
                                        group_tokens,
                                        ctx,
                                    )? {
                                        matched = true;
                                        continue;
                                    }
                                    ctx.has_errors = false;
                                    self.restore_checkpoint(opt_cp);
                                } else if first_dc.fills_role_with(
                                    DcRole::OptionalAbsent,
                                    ctx.resolver,
                                ) && !sg
                                    .pattern_tokens_can_start_with_token(
                                        group_tokens,
                                        &mut |gid| {
                                            ctx.token_fills_role(
                                                gid,
                                                DcRole::OptionalAbsent,
                                            )
                                        },
                                    )
                                {
                                    let _ = self.pop_next_token()?;
                                    matched = true;
                                    continue;
                                }
                            }
                            frames.push(EvalFrame::Tokens(group_tokens));
                        }
                        EvalStep::Term(term) => {
                            let token = self.peek_next_token()?;
                            let constructor = matches!(
                                term.as_ref(),
                                SyntaxTerm::NamedConstruct { name, subtype: None, .. } if name == "type"
                            ) && token.is_some_and(|ch| {
                                is_compound_type_starter(ch, ctx.resolver)
                            });
                            let has_term_wrapper = !ctx
                                .unescaped_literal_payload
                                && token.is_some_and(|ch| {
                                    ctx.resolver
                                        .is_special_wrapper_token(ch.to_u128())
                                        || ctx.resolver.is_splice_trigger_token(
                                            ch.to_u128(),
                                        )
                                });
                            if constructor {
                                let target_opt = token.and_then(|ch| {
                                    CharTarget::from_u128(ch.to_u128())
                                });
                                let rule_tokens_opt =
                                    target_opt.as_ref().and_then(|target| {
                                        ctx.resolver.resolve_rule_tokens(target)
                                    });
                                let rule_opt = if rule_tokens_opt.is_none() {
                                    target_opt.as_ref().and_then(|target| {
                                        ctx.resolver.resolve_rule(target)
                                    })
                                } else {
                                    None
                                };
                                if rule_tokens_opt.is_none()
                                    && rule_opt.is_none()
                                {
                                    matched = false;
                                    continue;
                                }
                                if ctx.depth >= ctx.max_depth {
                                    ctx.has_errors = true;
                                    ctx.diagnostics.push(SyntaxDiagnostic {
                                        message: format!(
                                            "Syntax expansion depth limit reached ({}) for type constructor",
                                            ctx.max_depth
                                        ),
                                        token_offset: self.cursor,
                                        is_error: true,
                                    });
                                    return Ok(false);
                                }
                                frames.push(EvalFrame::Restore(
                                    ctx.self_dc,
                                    ctx.depth,
                                    self.save_checkpoint(),
                                ));
                                ctx.depth = ctx.depth.saturating_add(1);
                                ctx.self_dc = token.map(DcChar::to_u128);
                                if let Some(rule_tokens) = rule_tokens_opt {
                                    frames.push(EvalFrame::Tokens(rule_tokens));
                                } else if let Some(rule) = rule_opt {
                                    frames.push(EvalFrame::Pattern(
                                        &rule.pattern,
                                    ));
                                }
                            } else if !has_term_wrapper
                                && let Cow::Borrowed(SyntaxTerm::Group(
                                    group_pat,
                                )) = term
                            {
                                frames.push(EvalFrame::Pattern(group_pat));
                            } else {
                                matched =
                                    self.eval_term_single(term.as_ref(), ctx)?;
                            }
                        }
                    },
                    EvalFrame::Pattern(pat) => match pat {
                        SyntaxPattern::Sequence(elements) => {
                            frames.push(EvalFrame::Sequence(
                                elements,
                                0,
                                self.save_checkpoint(),
                            ));
                            matched = true;
                        }
                        SyntaxPattern::Alternation(branches) => {
                            let Some(branch) = branches.first() else {
                                matched = false;
                                continue;
                            };
                            frames.push(EvalFrame::Alternation {
                                branches: EvalBranches::Ast(branches),
                                index: 1,
                                branch_start: self.save_checkpoint(),
                                saved_ctx: ctx.save_checkpoint(),
                                zero_match: None,
                            });
                            frames.push(EvalFrame::Pattern(branch));
                        }
                    },
                    EvalFrame::Tokens(raw_slice) => {
                        let Some(sg) = sg_opt else {
                            matched = false;
                            continue;
                        };
                        let tokens =
                            sg.strip_pattern_action_tokens(raw_slice)?;
                        if let Some(branches) =
                            sg.split_alternation_branches(tokens)?
                        {
                            let Some(&first_branch) = branches.first() else {
                                matched = false;
                                continue;
                            };
                            frames.push(EvalFrame::Alternation {
                                branches: EvalBranches::Tokens(branches),
                                index: 1,
                                branch_start: self.save_checkpoint(),
                                saved_ctx: ctx.save_checkpoint(),
                                zero_match: None,
                            });
                            frames.push(EvalFrame::Tokens(first_branch));
                        } else {
                            frames.push(EvalFrame::TokenSequence(
                                tokens,
                                0,
                                self.save_checkpoint(),
                            ));
                            matched = true;
                        }
                    }
                    EvalFrame::Sequence(elements, index, sequence_start) => {
                        if !matched {
                            self.restore_checkpoint(sequence_start);
                            continue;
                        }
                        let mut next_idx = index;
                        while let Some(elem) = elements.get(next_idx) {
                            let at_end = self.cursor >= self.active_span.end
                                && !self.has_spliced_tokens();
                            if at_end && elem.quantifier.allows_zero() {
                                next_idx = next_idx.saturating_add(1);
                                continue;
                            }
                            if at_end {
                                matched = false;
                                self.restore_checkpoint(sequence_start);
                                break;
                            }
                            let cp = self.save_checkpoint();
                            let step =
                                EvalStep::Term(Cow::Borrowed(&elem.term));
                            frames.push(EvalFrame::Sequence(
                                elements,
                                next_idx.saturating_add(1),
                                sequence_start,
                            ));
                            frames.push(EvalFrame::Element {
                                step: step.clone(),
                                quantifier: elem.quantifier,
                                count: 0,
                                element_start: cp,
                                iteration_start: cp,
                            });
                            frames.push(EvalFrame::Step(step));
                            break;
                        }
                    }
                    EvalFrame::TokenSequence(tokens, index, sequence_start) => {
                        if !matched {
                            self.restore_checkpoint(sequence_start);
                            continue;
                        }
                        let Some(sg) = sg_opt else {
                            matched = false;
                            continue;
                        };
                        let mut next_idx = index;
                        while next_idx < tokens.len() {
                            let (raw_step, quantifier, after_idx) =
                                sg.step_pattern_token_slice(tokens, next_idx)?;
                            let at_end = self.cursor >= self.active_span.end
                                && !self.has_spliced_tokens();
                            if at_end && quantifier.allows_zero() {
                                next_idx = after_idx;
                                continue;
                            }
                            if at_end {
                                matched = false;
                                self.restore_checkpoint(sequence_start);
                                break;
                            }
                            let cp = self.save_checkpoint();
                            let step = match raw_step {
                                PatternTokenStep::Group(g) => {
                                    EvalStep::TokenGroup(g)
                                }
                                PatternTokenStep::Term(t) => {
                                    EvalStep::Term(Cow::Owned(t))
                                }
                            };
                            frames.push(EvalFrame::TokenSequence(
                                tokens,
                                after_idx,
                                sequence_start,
                            ));
                            frames.push(EvalFrame::Element {
                                step: step.clone(),
                                quantifier,
                                count: 0,
                                element_start: cp,
                                iteration_start: cp,
                            });
                            frames.push(EvalFrame::Step(step));
                            break;
                        }
                    }
                    EvalFrame::Alternation {
                        branches,
                        index,
                        branch_start,
                        saved_ctx,
                        mut zero_match,
                    } => {
                        if matched && !ctx.has_errors {
                            let consumed = self.cursor > branch_start.cursor
                                || self.spliced_len()
                                    < branch_start.spliced_len();
                            if consumed {
                                continue;
                            }
                            if zero_match.is_none() {
                                zero_match = Some((
                                    ctx.save_checkpoint(),
                                    self.save_checkpoint(),
                                ));
                            }
                        }
                        self.restore_checkpoint(branch_start);
                        ctx.restore_checkpoint(&saved_ctx);
                        let next_branch = match &branches {
                            EvalBranches::Ast(b) => b.get(index).map(|pat| {
                                let need_self = b.first().is_some_and(
                                    SyntaxPattern::starts_with_self,
                                ) && !pat.starts_with_self();
                                (need_self, EvalFrame::Pattern(pat))
                            }),
                            EvalBranches::Tokens(b) => {
                                b.get(index).and_then(|&toks| {
                                    let sg = sg_opt?;
                                    let need_self =
                                        b.first().is_some_and(|first| {
                                            sg.pattern_tokens_start_with_self(
                                                first,
                                            )
                                        }) && !sg
                                            .pattern_tokens_start_with_self(
                                                toks,
                                            );
                                    Some((need_self, EvalFrame::Tokens(toks)))
                                })
                            }
                        };
                        if let Some((need_self, branch_frame)) = next_branch {
                            if need_self
                                && !self.eval_term_single(
                                    &SyntaxTerm::SelfChar,
                                    ctx,
                                )?
                            {
                                matched = false;
                                continue;
                            }
                            frames.push(EvalFrame::Alternation {
                                branches,
                                index: index.saturating_add(1),
                                branch_start,
                                saved_ctx,
                                zero_match,
                            });
                            frames.push(branch_frame);
                        } else if let Some((zm_ctx, zm_cp)) = zero_match {
                            self.restore_checkpoint(zm_cp);
                            ctx.restore_checkpoint(&zm_ctx);
                            matched = true;
                        } else {
                            matched = false;
                        }
                    }
                    EvalFrame::Element {
                        step,
                        quantifier,
                        count,
                        element_start,
                        iteration_start,
                    } => {
                        if ctx.has_errors {
                            self.restore_checkpoint(element_start);
                            return Ok(false);
                        }
                        let count = if matched {
                            count.saturating_add(1)
                        } else {
                            self.restore_checkpoint(iteration_start);
                            count
                        };
                        let progressed = self.cursor > iteration_start.cursor
                            || self.spliced_len()
                                < iteration_start.spliced_len();
                        let more_input = self.cursor < self.active_span.end
                            || self.has_spliced_tokens();
                        if matched
                            && progressed
                            && !quantifier.reached_max(count)
                            && more_input
                        {
                            let cp = self.save_checkpoint();
                            frames.push(EvalFrame::Element {
                                step: step.clone(),
                                quantifier,
                                count,
                                element_start,
                                iteration_start: cp,
                            });
                            frames.push(EvalFrame::Step(step));
                            continue;
                        }
                        matched = match quantifier {
                            Quantifier::ExactOne => count == 1,
                            Quantifier::Optional | Quantifier::ZeroOrMore => {
                                true
                            }
                            Quantifier::OneOrMore => count >= 1,
                            Quantifier::Range { min, max } => {
                                count >= min
                                    && max.is_none_or(|limit| count <= limit)
                            }
                        };
                        if !matched {
                            self.restore_checkpoint(element_start);
                        }
                    }
                    EvalFrame::Restore(self_dc, depth, rule_start) => {
                        ctx.self_dc = self_dc;
                        ctx.depth = depth;
                        if !matched {
                            self.restore_checkpoint(rule_start);
                        }
                    }
                }
            }
            Ok(matched)
        })();
        ctx.depth = old_depth;
        ctx.self_dc = old_self;
        if !matches!(result, Ok(true)) {
            self.restore_checkpoint(start);
        }
        result
    }

    /// Evaluates a single [`SyntaxTerm`] occurrence starting at the current cursor.
    pub fn eval_term_single(
        &mut self,
        term: &SyntaxTerm,
        ctx: &mut SyntaxEvalContext<'_>,
    ) -> Result<bool> {
        if ctx.evaluator.is_none() {
            ctx.evaluator = Some(Arc::new(self.default_expression_evaluator()));
        }
        let term_checkpoint = self.save_checkpoint();
        let mut pre_read = if !self.has_spliced_tokens()
            && self.cursor < self.active_span.end
        {
            self.read_token_or_binary_at(self.cursor)?
        } else {
            None
        };
        let mut active_checkpoint = term_checkpoint;
        if !ctx.unescaped_literal_payload
            && let Some((ch, _)) = pre_read
            && ctx.resolver.is_splice_trigger_token(ch.to_u128())
        {
            let ch_id = ch.to_u128();
            let term_targets_splice_self = match term {
                SyntaxTerm::SelfChar => ctx.self_dc.is_some_and(|t| {
                    t == ch_id || ctx.resolver.is_equivalent_to(t, ch_id)
                }),
                SyntaxTerm::CharRef(target) => {
                    let tid = target.to_u128();
                    tid == ch_id || ctx.resolver.is_equivalent_to(tid, ch_id)
                }
                SyntaxTerm::RuleRef { target } => {
                    ctx.resolver.is_equivalent_to(target.to_u128(), ch_id)
                }
                SyntaxTerm::CharSet {
                    negated: false,
                    members,
                } => members.iter().any(|target| {
                    let tid = target.to_u128();
                    tid == ch_id || ctx.resolver.is_equivalent_to(tid, ch_id)
                }),
                _ => false,
            };
            if !term_targets_splice_self {
                let spliced = if let Some(evaluator) = &ctx.evaluator {
                    self.splice_stream_invocation(
                        evaluator.as_ref(),
                        ctx.resolver,
                        &ctx.policy,
                    )?
                } else {
                    let evaluator = self.default_expression_evaluator();
                    self.splice_stream_invocation(
                        &evaluator,
                        ctx.resolver,
                        &ctx.policy,
                    )?
                };
                if spliced {
                    active_checkpoint = self.save_checkpoint();
                    pre_read = if !self.has_spliced_tokens()
                        && self.cursor < self.active_span.end
                    {
                        self.read_token_or_binary_at(self.cursor)?
                    } else {
                        None
                    };
                }
            }
        }

        let from_spliced = self.has_spliced_tokens();
        let (first_dc, after_first) = if from_spliced {
            let Some(ch) = self.peek_spliced_token() else {
                return Ok(false);
            };
            (ch, self.cursor)
        } else {
            let Some((dc, after)) = pre_read else {
                return Ok(false);
            };
            (dc, after)
        };

        let start_offset = self.cursor;
        let first = first_dc.to_u128();

        if let Some(block_desc) =
            ctb_formats_dcdata::global_graph_layout::unsupported_graph_block_description(
                first,
            )
        {
            ctx.has_errors = true;
            ctx.diagnostics.push(SyntaxDiagnostic {
                message: format!(
                    "Reference to unsupported graph block at offset {start_offset}: token l{first} targets {block_desc}"
                ),
                token_offset: start_offset,
                is_error: true,
            });
            self.restore_checkpoint(term_checkpoint);
            return Ok(false);
        }

        if !ctx.unescaped_literal_payload
            && ctx.resolver.is_special_wrapper_token(first)
        {
            // 2. Optional value wrappers: Dc 315 (present) and Dc 316 (absent)
            let term_targets_opt_present = match term {
                SyntaxTerm::SelfChar | SyntaxTerm::CharSet { .. } => true,
                SyntaxTerm::Group(pat) => {
                    pat.starts_with_self_or_charset()
                        || pat.can_start_with_token(&mut |gid| {
                            ctx.token_fills_role(gid, DcRole::OptionalPresent)
                        })
                }
                SyntaxTerm::CharRef(t) | SyntaxTerm::RuleRef { target: t } => {
                    ctx.token_fills_role(t.to_u128(), DcRole::OptionalPresent)
                }
                _ => false,
            };
            if first_dc.fills_role_with(DcRole::OptionalPresent, ctx.resolver)
                && !term_targets_opt_present
            {
                let opt_checkpoint = self.save_checkpoint();
                let _ = self.pop_next_token()?;
                while let Some(next_tok) = self.peek_next_token()? {
                    if next_tok
                        .fills_role_with(DcRole::OptionalPresent, ctx.resolver)
                    {
                        let _ = self.pop_next_token()?;
                    } else {
                        break;
                    }
                }
                if self.eval_term_single(term, ctx)? {
                    return Ok(true);
                }
                ctx.has_errors = false;
                self.restore_checkpoint(opt_checkpoint);
            }
            let term_targets_opt_absent = match term {
                SyntaxTerm::SelfChar | SyntaxTerm::CharSet { .. } => true,
                SyntaxTerm::Group(pat) => {
                    pat.starts_with_self_or_charset()
                        || pat.can_start_with_token(&mut |gid| {
                            ctx.token_fills_role(gid, DcRole::OptionalAbsent)
                        })
                }
                SyntaxTerm::CharRef(t) | SyntaxTerm::RuleRef { target: t } => {
                    ctx.token_fills_role(t.to_u128(), DcRole::OptionalAbsent)
                }
                _ => false,
            };
            if first_dc.fills_role_with(DcRole::OptionalAbsent, ctx.resolver)
                && !term_targets_opt_absent
            {
                let _ = self.pop_next_token()?;
                return Ok(true);
            }

            // 1. Equivalent (Dc 397) and partially equivalent (Dc 561) representations wrapper
            let is_equiv_wrapper = ctx.resolver.is_representation_set(first);
            let term_targets_equiv = match term {
                SyntaxTerm::SelfChar | SyntaxTerm::CharSet { .. } => true,
                SyntaxTerm::Group(pat) => pat.starts_with_self_or_charset(),
                SyntaxTerm::CharRef(t) | SyntaxTerm::RuleRef { target: t } => {
                    ctx.resolver.is_representation_set(t.to_u128())
                }
                _ => false,
            };
            if is_equiv_wrapper && !term_targets_equiv {
                let equiv_checkpoint = self.save_checkpoint();
                if let Some((list_open, after_list_open)) =
                    self.read_token_or_binary_at(after_first)?
                {
                    if list_open
                        .fills_role_with(DcRole::BeginList, ctx.resolver)
                    {
                        // Reason for fallback: default closer for BeginList is DC_END_LIST.
                        let list_closer =
                            CharTarget::from_u128(list_open.to_u128())
                                .and_then(|t| {
                                    ctx.resolver.closer_for_opener(&t)
                                })
                                .map_or(
                                    ctb_formats_dcdata::dc::DC_END_LIST,
                                    DcChar::from_u128,
                                );
                        if let Ok((_, wrapper_end, _)) = self
                            .scan_balanced_container(
                                after_list_open,
                                list_open,
                                list_closer,
                                &ctx.policy,
                                ctx.resolver,
                            )
                        {
                            let old_self = ctx.self_dc;
                            ctx.self_dc = Some(first);
                            let ok = self.eval_constrained_equivalent_list(
                                after_first,
                                wrapper_end,
                                term,
                                ctx,
                            )?;
                            ctx.self_dc = old_self;
                            if ok {
                                self.cursor = wrapper_end;
                                return Ok(true);
                            }
                            ctx.has_errors = false;
                            self.restore_checkpoint(equiv_checkpoint);
                            return Ok(false);
                        }
                    }
                }
                ctx.has_errors = false;
                self.restore_checkpoint(equiv_checkpoint);
            }
        }

        match term {
            SyntaxTerm::SelfChar => {
                if ctx.self_dc.is_none_or(|self_id| {
                    first == self_id
                        || ctx.resolver.is_equivalent_to(first, self_id)
                }) {
                    let _ = self.pop_next_token()?;
                    Ok(true)
                } else {
                    self.restore_checkpoint(term_checkpoint);
                    Ok(false)
                }
            }
            SyntaxTerm::CharRef(target) => {
                if first == target.to_u128()
                    || ctx.resolver.is_equivalent_to(first, target.to_u128())
                {
                    let _ = self.pop_next_token()?;
                    Ok(true)
                } else {
                    self.restore_checkpoint(term_checkpoint);
                    Ok(false)
                }
            }
            SyntaxTerm::CharRange { start, end } => {
                if (start.to_u128()..=end.to_u128()).contains(&first) {
                    let _ = self.pop_next_token()?;
                    Ok(true)
                } else {
                    self.restore_checkpoint(term_checkpoint);
                    Ok(false)
                }
            }
            SyntaxTerm::CharSet { negated, members } => {
                let in_set = members.iter().any(|m| {
                    m.to_u128() == first
                        || ctx.resolver.is_equivalent_to(first, m.to_u128())
                });
                if *negated {
                    let is_atom_dc_rule = !ctx.unescaped_literal_payload
                        && ctx.self_dc.is_some_and(|s| {
                            ctx.token_fills_role(s, DcRole::TypeAtomDc)
                                || ctx.token_fills_role(
                                    s,
                                    DcRole::QuoteFollowingDcAsAtom,
                                )
                        });
                    if !ctx.unescaped_literal_payload
                        && !is_atom_dc_rule
                        && (first_dc
                            .fills_role_with(DcRole::Escape, ctx.resolver)
                            || first_dc.fills_role_with(
                                DcRole::QuoteFollowingDcAsAtom,
                                ctx.resolver,
                            ))
                    {
                        let _ = self.pop_next_token()?;
                        let Some(_) = self.pop_next_token()? else {
                            ctx.has_errors = true;
                            ctx.diagnostics.push(SyntaxDiagnostic {
                                message: format!("Dangling escape or atom-quote Dc at offset {start_offset}"),
                                token_offset: start_offset,
                                is_error: true,
                            });
                            self.restore_checkpoint(term_checkpoint);
                            return Ok(false);
                        };
                        return Ok(true);
                    }
                    let in_opaque = ctx.unescaped_literal_payload
                        || is_atom_dc_rule
                        || ctx.self_dc.is_some_and(|s| {
                            ctx.resolver.is_opaque_container(s)
                        });
                    let in_graph_node_def = !ctx.unescaped_literal_payload
                        && ctx.self_dc.is_some_and(|s| {
                            ctx.token_fills_role(
                                s,
                                DcRole::BeginGraphNodeDefinition,
                            )
                        });
                    if in_opaque
                        && !is_atom_dc_rule
                        && !from_spliced
                        && !in_set
                        && first_dc.fills_role_with(
                            DcRole::StartEncapsulationBinary,
                            ctx.resolver,
                        )
                    {
                        if let Some((after_bin, _)) = self
                            .try_scan_raw_binary_at(
                                start_offset,
                                &ctx.policy,
                                ctx.resolver,
                            )?
                        {
                            self.cursor = after_bin;
                            return Ok(true);
                        }
                    }
                    if !in_opaque {
                        if !from_spliced
                            && first_dc.fills_role_with(
                                DcRole::StartEncapsulationBinary,
                                ctx.resolver,
                            )
                        {
                            if let Ok((
                                after_bin,
                                DcFrameHeaderInfo::Binary { .. },
                            )) = self.scan_binary_at(
                                start_offset,
                                &ctx.policy,
                                ctx.resolver,
                            ) {
                                self.cursor = after_bin;
                                return Ok(true);
                            }
                        }
                        if !in_graph_node_def
                            && let Some(target) = CharTarget::from_u128(first)
                            && let Some(closer_u128) =
                                ctx.resolver.closer_for_opener(&target)
                        {
                            let closer_dc = DcChar::from_u128(closer_u128);
                            if from_spliced {
                                let _ = self.pop_next_token()?;
                                let mut depth = 1usize;
                                while let Some(tok) = self.pop_next_token()? {
                                    if tok.fills_role_with(
                                        DcRole::Escape,
                                        ctx.resolver,
                                    ) || tok.fills_role_with(
                                        DcRole::QuoteFollowingDcAsAtom,
                                        ctx.resolver,
                                    ) {
                                        let _ = self.pop_next_token()?;
                                        continue;
                                    }
                                    if tok == closer_dc
                                        || ctx.resolver.is_equivalent_to(
                                            tok.to_u128(),
                                            closer_dc.to_u128(),
                                        )
                                    {
                                        depth = depth.saturating_sub(1);
                                        if depth == 0 {
                                            return Ok(true);
                                        }
                                    } else if tok == first_dc
                                        || ctx.resolver.is_equivalent_to(
                                            tok.to_u128(),
                                            first,
                                        )
                                    {
                                        depth = depth.saturating_add(1);
                                    }
                                }
                                self.restore_checkpoint(term_checkpoint);
                                return Ok(false);
                            }
                            if let Ok((_, after_closer, _)) = self
                                .scan_balanced_container(
                                    after_first,
                                    first_dc,
                                    closer_dc,
                                    &ctx.policy,
                                    ctx.resolver,
                                )
                            {
                                self.cursor = after_closer;
                                return Ok(true);
                            }
                            return Ok(false);
                        }
                    } else if !ctx.unescaped_literal_payload
                        && ctx.self_dc.is_some_and(|s| {
                            ctx.token_fills_role(s, DcRole::BeginIdentifier)
                        })
                        && is_compound_type_starter(first_dc, ctx.resolver)
                    {
                        self.restore_checkpoint(term_checkpoint);
                        return Ok(false);
                    }
                    if in_set {
                        self.restore_checkpoint(term_checkpoint);
                        return Ok(false);
                    }
                    let _ = self.pop_next_token()?;
                    Ok(true)
                } else if in_set {
                    let _ = self.pop_next_token()?;
                    Ok(true)
                } else {
                    self.restore_checkpoint(term_checkpoint);
                    Ok(false)
                }
            }
            SyntaxTerm::Group(group_pat) => self.eval_pattern(group_pat, ctx),
            SyntaxTerm::NamedConstruct {
                name,
                subtype,
                capture_var,
            } => {
                let direct_matched = if matches!(
                    name.as_str(),
                    "script" | "format" | "type"
                ) {
                    if name == "type"
                        && is_compound_type_starter(first_dc, ctx.resolver)
                        && let Some(target) = CharTarget::from_u128(first)
                        && ctx.resolver.resolve_rule(&target).is_some()
                    {
                        if subtype.is_none() {
                            self.eval_term_single(
                                &SyntaxTerm::RuleRef { target },
                                ctx,
                            )?
                        } else if first_dc
                            .fills_role_with(DcRole::BeginTypeDef, ctx.resolver)
                        {
                            let type_cp = self.save_checkpoint();
                            let matched = if self.eval_term_single(
                                &SyntaxTerm::RuleRef { target },
                                ctx,
                            )? {
                                let consumed =
                                    self.consumed_tokens_since(&type_cp)?;
                                consumed.get(1).is_some_and(|inner_dc| {
                                    ctx.resolver.token_satisfies_type(
                                        inner_dc.to_u128(),
                                        "type",
                                        subtype.as_ref(),
                                    )
                                })
                            } else {
                                false
                            };
                            if !matched {
                                self.restore_checkpoint(type_cp);
                            }
                            matched
                        } else {
                            false
                        }
                    } else if ctx.resolver.token_satisfies_type(
                        first,
                        name,
                        subtype.as_ref(),
                    ) {
                        if name == "script"
                            && let Some(target) = CharTarget::from_u128(first)
                            && ctx.resolver.resolve_rule(&target).is_some()
                        {
                            self.eval_term_single(
                                &SyntaxTerm::RuleRef { target },
                                ctx,
                            )?
                        } else {
                            let _ = self.pop_next_token()?;
                            true
                        }
                    } else {
                        false
                    }
                } else if name == "atom_dc"
                    && subtype.is_none()
                    && ctx.resolver.is_plain_atom_dc(first)
                {
                    let _ = self.pop_next_token()?;
                    true
                } else if !from_spliced
                    && first_dc.fills_role_with(
                        DcRole::StartEncapsulationBinary,
                        ctx.resolver,
                    )
                    && matches!(name.as_str(), "data" | "typed_data" | "value")
                    && let Some(raw_ok) = self.try_eval_raw_binary_construct(
                        name.as_str(),
                        subtype.as_ref(),
                        start_offset,
                        ctx,
                    )?
                {
                    raw_ok
                } else {
                    if ctx.depth >= ctx.max_depth {
                        ctx.has_errors = true;
                        ctx.diagnostics.push(SyntaxDiagnostic {
                            message: format!(
                                "Syntax expansion depth limit reached ({}) for named construct [{name}]",
                                ctx.max_depth
                            ),
                            token_offset: start_offset,
                            is_error: true,
                        });
                        return Ok(false);
                    }
                    let frame_key = format!(
                        "named:{name}@{start_offset}:{}",
                        self.spliced_len()
                    );
                    if ctx.call_stack.contains(&frame_key) {
                        return Ok(false);
                    }
                    let (lookup_name, list_len_arg) = if let Some(len_arg) =
                        name.strip_prefix("list(")
                            .and_then(|s| s.strip_suffix(')'))
                    {
                        ("list", Some(len_arg))
                    } else {
                        (name.as_str(), None)
                    };
                    let lookup_key = match lookup_name {
                        "String" => "string",
                        "Number" => "number",
                        other => other,
                    };
                    let mut matched = false;
                    let raw_tokens_opt = if subtype.is_none() {
                        ctx.resolver.resolve_named_type_tokens(lookup_key)
                    } else {
                        None
                    };
                    let resolved_pat = if raw_tokens_opt.is_some() {
                        None
                    } else if let Some(sub) = subtype.as_ref() {
                        ctx.resolver
                            .resolve_named_type_with_arg(lookup_key, Some(sub))
                            .map(Cow::Owned)
                    } else {
                        ctx.resolver
                            .resolve_named_type(lookup_key)
                            .map(Cow::Borrowed)
                            .or_else(|| {
                                ctx.resolver
                                    .resolve_named_type_with_arg(
                                        lookup_key, None,
                                    )
                                    .map(Cow::Owned)
                            })
                    };
                    if raw_tokens_opt.is_some() || resolved_pat.is_some() {
                        let skip_value_pattern = lookup_key == "value"
                            && subtype.is_none()
                            && !ctx
                                .resolver
                                .matches_named_type_starter("value", first)
                            && !first_dc.fills_role_with(
                                DcRole::EvaluableExpressionStarter,
                                ctx.resolver,
                            );
                        if !skip_value_pattern {
                            ctx.call_stack.push(frame_key);
                            ctx.depth = ctx.depth.saturating_add(1);
                            matched = if let Some(raw_tokens) = raw_tokens_opt {
                                self.eval_pattern_tokens(raw_tokens, ctx)?
                            } else if let Some(pattern) = &resolved_pat {
                                self.eval_pattern(pattern, ctx)?
                            } else {
                                false
                            };
                            ctx.depth = ctx.depth.saturating_sub(1);
                            ctx.call_stack.pop();
                        }
                        if matched {
                            matched = self.validate_matched_construct(
                                lookup_key,
                                subtype.as_ref(),
                                capture_var.as_deref(),
                                list_len_arg,
                                &active_checkpoint,
                                start_offset,
                                from_spliced,
                                ctx,
                            )?;
                        }
                        if !matched
                            && lookup_key == "value"
                            && subtype.is_none()
                        {
                            if let Some(target) = CharTarget::from_u128(first)
                                && !first_dc.fills_role_with(
                                    DcRole::BeginIdentifier,
                                    ctx.resolver,
                                )
                                && (ctx
                                    .resolver
                                    .closer_for_opener(&target)
                                    .is_some()
                                    || ctx
                                        .resolver
                                        .resolve_rule(&target)
                                        .is_some_and(|rule| {
                                            rule.pattern.starts_with_self()
                                        }))
                            {
                                let rule_term = SyntaxTerm::RuleRef { target };
                                matched =
                                    self.eval_term_single(&rule_term, ctx)?;
                            } else if Self::is_value_atom_with(
                                first_dc,
                                ctx.resolver,
                            ) || (ctx
                                .resolver
                                .matches_script(".Semantic", first)
                                && ctx.resolver.framing_shape(first)
                                    == ctb_formats_dcdata::syntax::FramingShape::Atom)
                            {
                                let _ = self.pop_next_token()?;
                                matched = true;
                            }
                        }
                        if !matched {
                            self.restore_checkpoint(term_checkpoint);
                        }
                    }
                    matched
                };
                if direct_matched {
                    return Ok(true);
                }

                if name != "value"
                    && (first_dc.fills_role_with(
                        DcRole::EvaluableExpressionStarter,
                        ctx.resolver,
                    ) || ctx.resolver.is_splice_trigger_token(first)
                        || first_dc.fills_role_with(
                            DcRole::BeginWasmProgram,
                            ctx.resolver,
                        ))
                {
                    let checkpoint = self.save_checkpoint();
                    if let Ok(Some(stub)) = self
                        .next_sibling_stub_with_resolver(
                            &ctx.policy,
                            ctx.resolver,
                        )
                    {
                        // Reason for fallback: unreadable token spans yield empty token vector.
                        let expr_tokens = self
                            .read_tokens_in_span(stub.outer_span)
                            .unwrap_or_default();
                        let expr_dc_chars: Vec<DcChar> = expr_tokens
                            .into_iter()
                            .map(DcChar::from_u128)
                            .collect();
                        let req = ValueRequirement::NamedConstruct {
                            name: name.as_str(),
                            subtype: subtype.as_ref(),
                        };

                        if first_dc.fills_role_with(
                            DcRole::ReferenceNamedObject,
                            ctx.resolver,
                        ) {
                            let id_pos = expr_dc_chars
                                .iter()
                                .enumerate()
                                .skip(1)
                                .position(|(_, ch)| {
                                    ch.fills_role_with(
                                        DcRole::BeginIdentifier,
                                        ctx.resolver,
                                    )
                                })
                                .map(|p| p.saturating_add(1));
                            let explicit_type = if let Some(pos) = id_pos {
                                if pos > 1 {
                                    expr_dc_chars.get(1..pos)
                                } else {
                                    None
                                }
                            } else {
                                None
                            };

                            if let Some(type_tokens) = explicit_type {
                                if !Self::type_tokens_satisfy(
                                    type_tokens,
                                    name,
                                    subtype.as_ref(),
                                    ctx.resolver,
                                ) {
                                    self.restore_checkpoint(checkpoint);
                                    return Ok(false);
                                }
                                match self.eval_expr_and_check_term(
                                    &expr_dc_chars,
                                    &req,
                                    term,
                                    ctx,
                                ) {
                                    Some(true) => {
                                        self.cursor = stub.outer_span.end;
                                        return Ok(true);
                                    }
                                    None if subtype.as_ref().is_none_or(
                                        |sub| {
                                            sub.as_target_str().is_some_and(
                                                |s| {
                                                    Self::type_tokens_satisfy(
                                                        type_tokens,
                                                        s,
                                                        None,
                                                        ctx.resolver,
                                                    )
                                                },
                                            )
                                        },
                                    ) =>
                                    {
                                        self.cursor = stub.outer_span.end;
                                        return Ok(true);
                                    }
                                    _ => {
                                        self.restore_checkpoint(checkpoint);
                                        return Ok(false);
                                    }
                                }
                            }
                        }

                        if self.eval_expr_and_check_term(
                            &expr_dc_chars,
                            &req,
                            term,
                            ctx,
                        ) == Some(true)
                        {
                            self.cursor = stub.outer_span.end;
                            return Ok(true);
                        }
                    }
                    self.restore_checkpoint(checkpoint);
                }
                self.restore_checkpoint(term_checkpoint);
                Ok(false)
            }
            SyntaxTerm::RuleRef { target } => {
                if ctx.token_fills_role(target.to_u128(), DcRole::TypeAtomDc)
                    && ctx.resolver.is_plain_atom_dc(first)
                {
                    let _ = self.pop_next_token()?;
                    return Ok(true);
                }
                if ctx.depth >= ctx.max_depth {
                    ctx.has_errors = true;
                    ctx.diagnostics.push(SyntaxDiagnostic {
                        message: format!(
                            "Syntax expansion depth limit reached ({}) for rule {target}",
                            ctx.max_depth
                        ),
                        token_offset: start_offset,
                        is_error: true,
                    });
                    self.restore_checkpoint(term_checkpoint);
                    return Ok(false);
                }
                let frame_key = format!(
                    "rule:{target}@{start_offset}:{}",
                    self.spliced_len()
                );
                if ctx.call_stack.contains(&frame_key) {
                    self.restore_checkpoint(term_checkpoint);
                    return Ok(false);
                }
                if let Some(rule) = ctx.resolver.resolve_rule(target) {
                    if !from_spliced
                        && target.to_u128()
                            == ctb_formats_dcdata::dc::DC_START_ENCAPSULATION_BINARY
                                .to_u128()
                        && first_dc.fills_role_with(
                            DcRole::StartEncapsulationBinary,
                            ctx.resolver,
                        )
                        && let Some((
                            end_offset,
                            DcFrameHeaderInfo::Binary { .. },
                        )) = self.try_scan_raw_binary_at(
                            start_offset,
                            &ctx.policy,
                            ctx.resolver,
                        )?
                    {
                        if ctx.validate_interiors
                            && matches!(
                                self.backend,
                                NavBackend::SeekableFile { .. }
                            )
                        {
                            self.parse_binary_arena_node(
                                DcByteSpan::new(start_offset, end_offset),
                                &ctx.policy,
                                ctx.resolver,
                            )?;
                        }
                        self.cursor = end_offset;
                        return Ok(true);
                    }
                    self.scan_cache.ensure_resolver(ctx.resolver);
                    if !from_spliced
                        && !ctx.validate_interiors
                        && let Some(&(cached_end, self_delimited)) = self
                            .scan_cache
                            .validated_rule_spans
                            .get(&(target.to_u128(), start_offset))
                        && (self_delimited
                            && cached_end <= self.active_span.end
                            || cached_end == self.active_span.end)
                    {
                        self.cursor = cached_end;
                        return Ok(true);
                    }

                    let old_self = ctx.self_dc;
                    ctx.self_dc = Some(target.to_u128());
                    ctx.call_stack.push(frame_key);
                    ctx.depth = ctx.depth.saturating_add(1);

                    let has_fmt_token = matches!(target, CharTarget::Format(_))
                        && (first == target.to_u128()
                            || ctx
                                .resolver
                                .is_equivalent_to(first, target.to_u128()));
                    if has_fmt_token && !rule.pattern.starts_with_self() {
                        let _ = self.pop_next_token()?;
                    }

                    let matched = if let Some(raw_tokens) =
                        ctx.resolver.resolve_rule_tokens(target)
                    {
                        self.eval_pattern_tokens(raw_tokens, ctx)?
                    } else {
                        self.eval_pattern(&rule.pattern, ctx)?
                    };

                    ctx.depth = ctx.depth.saturating_sub(1);
                    ctx.call_stack.pop();
                    ctx.self_dc = old_self;

                    if matched {
                        let matched_end = self.cursor;
                        if !from_spliced
                            && !ctx.has_errors
                            && !self.has_spliced_tokens()
                        {
                            if self.scan_cache.validated_rule_spans.len()
                                >= MAX_NAV_CACHE_ENTRIES
                            {
                                self.scan_cache.validated_rule_spans.clear();
                            }
                            let self_delimited = ctx
                                .resolver
                                .closer_for_opener(target)
                                .is_some()
                                || matched_end < self.active_span.end;
                            self.scan_cache.validated_rule_spans.insert(
                                (target.to_u128(), start_offset),
                                (matched_end, self_delimited),
                            );
                        }
                        if ctx.validate_interiors {
                            if let Some(closer_u128) =
                                ctx.resolver.closer_for_opener(target)
                            {
                                if !ctx.resolver.is_opaque_container(first) {
                                    let inner_end = matched_end.saturating_sub(
                                        self.char_encoded_len(
                                            DcChar::from_u128(closer_u128),
                                        ),
                                    );
                                    if self
                                        .validate_span_with_resolver(
                                            DcByteSpan::new(
                                                after_first,
                                                inner_end,
                                            ),
                                            0,
                                            &ctx.policy,
                                            ctx.resolver,
                                        )
                                        .is_err()
                                    {
                                        ctx.has_errors = true;
                                        self.restore_checkpoint(
                                            term_checkpoint,
                                        );
                                        return Ok(false);
                                    }
                                    self.cursor = matched_end;
                                }
                            }
                        }
                        return Ok(true);
                    }
                    self.restore_checkpoint(term_checkpoint);
                    return Ok(false);
                }
                if first == target.to_u128()
                    || ctx.resolver.is_equivalent_to(first, target.to_u128())
                {
                    let _ = self.pop_next_token()?;
                    Ok(true)
                } else {
                    self.restore_checkpoint(term_checkpoint);
                    Ok(false)
                }
            }
        }
    }

    pub(super) fn eval_expr_and_check_term(
        &self,
        expr_dc_chars: &[DcChar],
        req: &ValueRequirement<'_>,
        term: &SyntaxTerm,
        ctx: &SyntaxEvalContext<'_>,
    ) -> Option<bool> {
        let evaluator = ctx.evaluator.as_ref()?;
        let Ok(Some(DcEvaluatedValue::Document(doc))) = evaluator
            .eval_expression_for_requirement(expr_dc_chars, req, ctx.resolver)
        else {
            return None;
        };
        let mut sub_nav = DcDocumentNavigator::from_mstr(&doc);
        let mut sub_ctx = ctx.clone();
        Some(matches!(
            sub_nav.eval_term_single(term, &mut sub_ctx),
            Ok(true)
        ))
    }
}
