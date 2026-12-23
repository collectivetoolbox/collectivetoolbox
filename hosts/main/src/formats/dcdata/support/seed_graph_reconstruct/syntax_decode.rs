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

//! Reconstructs `DcSyntaxRule` and `SyntaxPattern` ASTs and steps raw `.Semantic:Pattern` token slices from `SeedGraphIndex`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::graph_store::is_pattern_escaped_target_dc;

use super::*;

/// Highest System-block node ID prior to `.Semantic:Pattern` `Dc 255` meta-token escaping.
/// Active pattern nodes in post-migration snapshots (`> l8590076764`) and all direct
/// `decode_syntax_rule_tokens` calls enforce strict `Dc 255` escaping of all 14 pattern
/// meta-tokens; legacy unescaped decoding applies strictly when replaying historical
/// System-graph snapshots pinned at or before `l8590076764`.
const LEGACY_UNESCAPED_PATTERN_MAX_NODE_ID: u128 = 8_590_076_764;
const HISTORICAL_PRE_ESCAPE_ATOM_DC_PATTERN_NODES: [u128; 3] = [
    8_589_937_423,
    8_589_958_696,
    8_589_997_874,
];

impl SeedGraphIndex {
    #[must_use]
    fn is_pre_pattern_escape_migration_system_snapshot(&self) -> bool {
        if self
            .system_block_most_recent_node_id()
            .is_some_and(|wm| wm > LEGACY_UNESCAPED_PATTERN_MAX_NODE_ID)
        {
            return false;
        }
        let Some(seed_id) = self.get_seed_entity_id(
            &SeedEntityKey::NamedConstruct("atom_dc".to_string()),
        ) else {
            return false;
        };
        matches!(
            self.get_single_property(
                DcShorthand::Long(seed_id),
                sh(DC_SYNTAX_RULE),
            ),
            Some(DcShorthand::Long(pat_id))
                if HISTORICAL_PRE_ESCAPE_ATOM_DC_PATTERN_NODES.contains(&pat_id)
        )
    }

    /// Decodes a `.Semantic:Pattern` value node by its `node_id` into a `DcSyntaxRule`.
    pub fn decode_pattern_node(&self, node_id: u128) -> Result<DcSyntaxRule> {
        let node = self.get_active_node(node_id).with_context(|| {
            format!("Pattern value node l{node_id} not found or inactive in seed graph")
        })?;
        let legacy_unescaped = node_id <= LEGACY_UNESCAPED_PATTERN_MAX_NODE_ID
            && self.is_pre_pattern_escape_migration_system_snapshot();
        self.decode_syntax_rule_tokens_mode(&node.tokens, legacy_unescaped)
            .with_context(|| {
                format!(
                    "Failed to decode .Semantic:Pattern tokens in node l{node_id}"
                )
            })
    }

    /// Resolves and decodes the active `Dc 594` (`Syntax rule`) property for `subj`, if present.
    pub fn decode_syntax_rule_for_subject(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<DcSyntaxRule>> {
        let Some(val_tok) = self.get_single_property(subj, sh(DC_SYNTAX_RULE))
        else {
            return Ok(None);
        };
        let DcShorthand::Long(node_id) = val_tok else {
            bail!(
                "Expected Long node ID for Syntax rule (Dc 594) on {subj}, found {val_tok}"
            );
        };
        self.decode_pattern_node(node_id).map(Some)
    }

    /// Resolves and decodes the active `SyntaxPattern` for a named syntax construct
    /// (e.g. `"number"`, `"string"`, `"value"`), if present in the seed graph.
    pub fn decode_named_construct_pattern(
        &self,
        name: &str,
    ) -> Result<Option<SyntaxPattern>> {
        let key = SeedEntityKey::NamedConstruct(name.to_string());
        let Some(seed_id) = self.get_seed_entity_id(&key) else {
            return Ok(None);
        };
        let Some(rule) =
            self.decode_syntax_rule_for_subject(DcShorthand::Long(seed_id))?
        else {
            return Ok(None);
        };
        Ok(Some(rule.pattern))
    }

    /// Decodes a `.Semantic:Pattern` token sequence into a `DcSyntaxRule` using strict
    /// `Dc 255` meta-token escaping validation.
    pub fn decode_syntax_rule_tokens(
        &self,
        tokens: &[DcShorthand],
    ) -> Result<DcSyntaxRule> {
        self.decode_syntax_rule_tokens_mode(tokens, false)
    }

    fn decode_syntax_rule_tokens_mode(
        &self,
        tokens: &[DcShorthand],
        legacy_unescaped: bool,
    ) -> Result<DcSyntaxRule> {
        ensure!(
            !tokens.is_empty(),
            "Cannot decode empty .Semantic:Pattern token sequence"
        );
        let (pattern_tokens, action) =
            self.split_trailing_syntax_action_mode(tokens, legacy_unescaped)?;
        let pattern = self
            .decode_syntax_pattern_tokens_mode(pattern_tokens, legacy_unescaped)?;
        let raw = DcSyntaxRule::format_dsl_parts(&pattern, action.as_ref());
        Ok(DcSyntaxRule {
            pattern,
            action,
            raw,
        })
    }

    fn split_trailing_syntax_action_mode<'a>(
        &self,
        tokens: &'a [DcShorthand],
        legacy_unescaped: bool,
    ) -> Result<(&'a [DcShorthand], Option<SyntaxAction>)> {
        let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
        let sh_close = sh(DC_END_ASSOCIATIVITY_GROUP);
        let sh_escape = sh(DC_ESCAPE);
        let sh_repl = sh(DC_PATTERN_REPLACEMENT);
        let sh_invoke = sh(DC_ROUTINE_INVOCATION);
        let sh_ref_var = sh(DC_REFERENCE_NAMED_OBJECT);

        if !legacy_unescaped {
            let last_idx = tokens.len().saturating_sub(1);
            if tokens.get(last_idx) == Some(&sh_escape)
                && !is_strictly_escaped_at(tokens, last_idx)
            {
                bail!(
                    "Dangling Dc 255 (Ignore following Dc) escape at end of .Semantic:Pattern token stream"
                );
            }
            if tokens.get(last_idx) != Some(&sh_close)
                || is_strictly_escaped_at(tokens, last_idx)
            {
                return Ok((tokens, None));
            }
            let mut depth = 0usize;
            let mut open_idx = None;
            for (idx, &tok) in tokens.iter().enumerate().rev() {
                if is_strictly_escaped_at(tokens, idx) {
                    continue;
                }
                if tok == sh_close {
                    depth = depth.saturating_add(1);
                } else if tok == sh_open {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        open_idx = Some(idx);
                        break;
                    }
                }
            }
            let Some(start) = open_idx else {
                bail!(
                    "Unbalanced EndAssociativityGroup (299) in pattern token stream"
                );
            };
            let group_slice = tokens
                .get(start..)
                .context("Invalid syntax action group token start index")?;
            if group_slice.get(1) != Some(&sh_repl)
                || is_strictly_escaped_at(tokens, start.saturating_add(1))
            {
                return Ok((tokens, None));
            }
            return self.parse_trailing_syntax_action_group(
                tokens,
                start,
                group_slice,
                sh_invoke,
                sh_ref_var,
            );
        }

        if tokens.last() != Some(&sh_close) {
            return Ok((tokens, None));
        }
        let Some(start) = tokens
            .iter()
            .enumerate()
            .rev()
            .find_map(|(idx, &tok)| {
                (tok == sh_repl
                    && idx >= 1
                    && tokens.get(idx.saturating_sub(1)) == Some(&sh_open))
                .then(|| idx.saturating_sub(1))
            })
        else {
            return Ok((tokens, None));
        };
        if find_matching_group_close_mode(tokens, start, true)?
            != Some(tokens.len().saturating_sub(1))
        {
            return Ok((tokens, None));
        }
        let group_slice = tokens
            .get(start..)
            .context("Invalid syntax action group token start index")?;
        self.parse_trailing_syntax_action_group(
            tokens,
            start,
            group_slice,
            sh_invoke,
            sh_ref_var,
        )
    }

    fn parse_trailing_syntax_action_group<'a>(
        &self,
        tokens: &'a [DcShorthand],
        start: usize,
        group_slice: &'a [DcShorthand],
        sh_invoke: DcShorthand,
        sh_ref_var: DcShorthand,
    ) -> Result<(&'a [DcShorthand], Option<SyntaxAction>)> {
        ensure!(
            group_slice.get(2) == Some(&sh_invoke),
            "Expected RoutineInvocation (273) after PatternReplacement (607) in syntax action"
        );
        let method_tok = *group_slice
            .get(3)
            .context("Missing method target token in syntax action")?;
        let method = if method_tok
            .to_global_id()
            .is_ok_and(|gid| {
                self.token_fills_canonical_or_equiv_role(
                    gid,
                    crate::syntax::DcRole::LangAssign,
                )
            })
            || method_tok == sh(DC_LANG_ASSIGN)
        {
            "lang.assign".to_string()
        } else if let Some(legacy_str) = self.get_string(method_tok) {
            legacy_str.to_string()
        } else {
            method_tok.to_string()
        };

        let mut args = Vec::new();
        let mut idx = 4usize;
        let end_exclusive = group_slice.len().saturating_sub(1);
        while idx < end_exclusive {
            let tok = *group_slice
                .get(idx)
                .context("Unexpected end of syntax action arguments")?;
            if tok == sh_ref_var {
                idx = idx.saturating_add(1);
                let var_tok = *group_slice.get(idx).context(
                    "Missing variable name token after ReferenceNamedObject (272)",
                )?;
                let var_name = self
                    .get_string(var_tok)
                    .with_context(|| {
                        format!(
                            "Action variable token {var_tok} is not a string value node"
                        )
                    })?
                    .to_string();
                args.push(ActionArg::Variable(var_name));
                idx = idx.saturating_add(1);
            } else {
                let lit_val = self
                    .get_string(tok)
                    .with_context(|| {
                        format!(
                            "Action literal token {tok} is not a string value node"
                        )
                    })?
                    .to_string();
                args.push(ActionArg::Literal(lit_val));
                idx = idx.saturating_add(1);
            }
        }

        let pattern_slice = tokens
            .get(..start)
            .context("Invalid token slice preceding syntax action")?;
        Ok((pattern_slice, Some(SyntaxAction { method, args })))
    }

    /// Strips any trailing `298 607 ... 299` (`Pattern replacement`) action group from `tokens`.
    pub fn strip_pattern_action_tokens<'a>(
        &self,
        tokens: &'a [DcShorthand],
    ) -> Result<&'a [DcShorthand]> {
        let legacy_unescaped =
            self.is_pre_pattern_escape_migration_system_snapshot();
        let (pattern_slice, _) =
            self.split_trailing_syntax_action_mode(tokens, legacy_unescaped)?;
        Ok(pattern_slice)
    }

    /// Returns true if the `.Semantic:Pattern` token sequence begins with `Dc 599 "Self reference"`
    /// (or an alternation whose first branch begins with `Dc 599 "Self reference"`).
    #[must_use]
    pub fn pattern_tokens_start_with_self(
        &self,
        tokens: &[DcShorthand],
    ) -> bool {
        let sh_self = sh(DC_SELF_REFERENCE);
        if tokens.first() == Some(&sh_self) {
            return true;
        }
        if let Ok(Some(branches)) = self.split_alternation_branches(tokens) {
            if let Some(first_branch) = branches.first() {
                return self.pattern_tokens_start_with_self(first_branch);
            }
        }
        false
    }

    /// Returns true if the `.Semantic:Pattern` token sequence begins with `Dc 599 "Self reference"`
    /// or a character set (`298 604 ...` or `298 602 <non-group> ...`).
    #[must_use]
    pub fn pattern_tokens_start_with_self_or_charset(
        &self,
        tokens: &[DcShorthand],
    ) -> bool {
        let sh_self = sh(DC_SELF_REFERENCE);
        let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
        let sh_neg = sh(DC_NEGATED_PATTERN);
        let sh_alt = sh(DC_PATTERN_ALTERNATION);
        if tokens.first() == Some(&sh_self) {
            return true;
        }
        if tokens.first() == Some(&sh_open) {
            if tokens.get(1) == Some(&sh_neg) {
                return true;
            }
            if tokens.get(1) == Some(&sh_alt) && tokens.get(2) != Some(&sh_open)
            {
                return true;
            }
        }
        if let Ok(Some(branches)) = self.split_alternation_branches(tokens) {
            if let Some(first_branch) = branches.first() {
                return self
                    .pattern_tokens_start_with_self_or_charset(first_branch);
            }
        }
        false
    }

    /// Returns true if any leading element of `tokens` (accounting for nullable
    /// leading elements) explicitly targets a character satisfying `pred`.
    #[must_use]
    pub fn pattern_tokens_can_start_with_token(
        &self,
        raw_tokens: &[DcShorthand],
        pred: &mut impl FnMut(u128) -> bool,
    ) -> bool {
        let Ok(tokens) = self.strip_pattern_action_tokens(raw_tokens) else {
            return false;
        };
        if let Ok(Some(branches)) = self.split_alternation_branches(tokens) {
            return branches
                .iter()
                .any(|b| self.pattern_tokens_can_start_with_token(b, pred));
        }
        let mut idx = 0usize;
        while idx < tokens.len() {
            let Ok((step, quantifier, after_idx)) =
                self.step_pattern_token_slice(tokens, idx)
            else {
                break;
            };
            let hit = match step {
                PatternTokenStep::Group(inner) => {
                    self.pattern_tokens_can_start_with_token(inner, pred)
                }
                PatternTokenStep::Term(
                    SyntaxTerm::CharRef(target)
                    | SyntaxTerm::RuleRef { target },
                ) => pred(target.to_u128()),
                PatternTokenStep::Term(SyntaxTerm::Group(pat)) => {
                    pat.can_start_with_token(pred)
                }
                PatternTokenStep::Term(_) => false,
            };
            if hit {
                return true;
            }
            if !quantifier.allows_zero() {
                break;
            }
            idx = after_idx;
        }
        false
    }

    /// Steps a single quantified element from `tokens` at `idx` without constructing
    /// a `SyntaxPattern` AST for nested groups (`298 ... 299`).
    pub fn step_pattern_token_slice<'a>(
        &self,
        tokens: &'a [DcShorthand],
        idx: usize,
    ) -> Result<(PatternTokenStep<'a>, Quantifier, usize)> {
        let legacy_unescaped =
            self.is_pre_pattern_escape_migration_system_snapshot();
        let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
        let sh_neg = sh(DC_NEGATED_PATTERN);
        let sh_alt = sh(DC_PATTERN_ALTERNATION);
        let sh_sub = sh(DC_SUBPATTERN_MATCH);

        if tokens.get(idx) == Some(&sh_open) {
            let close_idx =
                find_matching_group_close_mode(tokens, idx, legacy_unescaped)?
                    .context("Unclosed BeginAssociativityGroup (298) in pattern")?;
            let inner = tokens
                .get(idx.saturating_add(1)..close_idx)
                .context("Invalid group token range")?;
            let after_group = close_idx.saturating_add(1);
            let is_leaf_group = inner.first().is_some_and(|&f| {
                f == sh_neg
                    || f == sh_sub
                    || (f == sh_alt && inner.get(1) != Some(&sh_open))
            });
            if !is_leaf_group {
                let (quantifier, after_quant) = self
                    .decode_optional_quantifier_at_mode(
                        tokens,
                        after_group,
                        legacy_unescaped,
                    )?;
                return Ok((
                    PatternTokenStep::Group(inner),
                    quantifier,
                    after_quant,
                ));
            }
        }

        let (term, after_term) =
            self.decode_syntax_term_at_mode(tokens, idx, legacy_unescaped)?;
        let (quantifier, after_quant) = self
            .decode_optional_quantifier_at_mode(
                tokens,
                after_term,
                legacy_unescaped,
            )?;
        Ok((PatternTokenStep::Term(term), quantifier, after_quant))
    }

    /// If `tokens` is a top-level `298 602 (branch1) (branch2) ... 299` alternation, returns
    /// the inner token slices for each branch without allocating a recursive AST.
    pub fn split_alternation_branches<'a>(
        &self,
        tokens: &'a [DcShorthand],
    ) -> Result<Option<Vec<&'a [DcShorthand]>>> {
        let legacy_unescaped =
            self.is_pre_pattern_escape_migration_system_snapshot();
        self.split_alternation_branches_mode(tokens, legacy_unescaped)
    }

    fn split_alternation_branches_mode<'a>(
        &self,
        tokens: &'a [DcShorthand],
        legacy_unescaped: bool,
    ) -> Result<Option<Vec<&'a [DcShorthand]>>> {
        let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
        let sh_alt = sh(DC_PATTERN_ALTERNATION);

        if tokens.first() == Some(&sh_open) && tokens.get(1) == Some(&sh_alt) {
            if let Some(close_idx) =
                find_matching_group_close_mode(tokens, 0, legacy_unescaped)?
            {
                if close_idx.saturating_add(1) == tokens.len() {
                    let inner = tokens
                        .get(2..close_idx)
                        .context("Invalid alternation group bounds")?;
                    if inner.first() == Some(&sh_open) {
                        let mut branches = Vec::new();
                        let mut idx = 0usize;
                        while idx < inner.len() {
                            ensure!(
                                inner.get(idx) == Some(&sh_open),
                                "Expected BeginAssociativityGroup (298) for alternation branch at index {idx}"
                            );
                            let branch_close = find_matching_group_close_mode(
                                inner,
                                idx,
                                legacy_unescaped,
                            )?
                            .context("Unclosed alternation branch group")?;
                            let branch_tokens = inner
                                .get(idx.saturating_add(1)..branch_close)
                                .context(
                                    "Invalid alternation branch slice bounds",
                                )?;
                            branches.push(branch_tokens);
                            idx = branch_close.saturating_add(1);
                        }
                        return Ok(Some(branches));
                    }
                }
            }
        }
        Ok(None)
    }

    /// Decodes a single quantified [`SyntaxElement`] at `idx` from a `.Semantic:Pattern` token slice,
    /// returning `(element, next_idx)`.
    pub fn step_pattern_element_tokens(
        &self,
        tokens: &[DcShorthand],
        idx: usize,
    ) -> Result<(SyntaxElement, usize)> {
        let legacy_unescaped =
            self.is_pre_pattern_escape_migration_system_snapshot();
        self.step_pattern_element_tokens_mode(tokens, idx, legacy_unescaped)
    }

    fn step_pattern_element_tokens_mode(
        &self,
        tokens: &[DcShorthand],
        idx: usize,
        legacy_unescaped: bool,
    ) -> Result<(SyntaxElement, usize)> {
        let (term, after_term) =
            self.decode_syntax_term_at_mode(tokens, idx, legacy_unescaped)?;
        let (quantifier, after_quant) = self
            .decode_optional_quantifier_at_mode(
                tokens,
                after_term,
                legacy_unescaped,
            )?;
        Ok((
            SyntaxElement::with_quantifier(term, quantifier),
            after_quant,
        ))
    }

    fn decode_syntax_pattern_tokens_mode(
        &self,
        tokens: &[DcShorthand],
        legacy_unescaped: bool,
    ) -> Result<SyntaxPattern> {
        if let Some(branch_slices) =
            self.split_alternation_branches_mode(tokens, legacy_unescaped)?
        {
            let mut branches = Vec::with_capacity(branch_slices.len());
            for branch_tokens in branch_slices {
                branches.push(
                    self.decode_syntax_pattern_tokens_mode(
                        branch_tokens,
                        legacy_unescaped,
                    )?,
                );
            }
            return Ok(SyntaxPattern::Alternation(branches));
        }

        let mut elements = Vec::new();
        let mut idx = 0usize;
        while idx < tokens.len() {
            let (elem, after_quant) = self
                .step_pattern_element_tokens_mode(
                    tokens,
                    idx,
                    legacy_unescaped,
                )?;
            elements.push(elem);
            idx = after_quant;
        }
        Ok(SyntaxPattern::Sequence(elements))
    }

    fn decode_syntax_term_at_mode(
        &self,
        tokens: &[DcShorthand],
        idx: usize,
        legacy_unescaped: bool,
    ) -> Result<(SyntaxTerm, usize)> {
        let sh_self = sh(DC_SELF_REFERENCE);
        let sh_range = sh(DC_RANGE);
        let sh_value_range = sh(DC_VALUE_RANGE);
        let sh_atom_dc = sh(DC_TYPE_ATOM_DC);
        let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
        let sh_neg = sh(DC_NEGATED_PATTERN);
        let sh_alt = sh(DC_PATTERN_ALTERNATION);
        let sh_sub = sh(DC_SUBPATTERN_MATCH);
        let sh_type_union = sh(DC_TYPE_UNION);
        let sh_has_a = sh(DC_HAS_A);
        let sh_capture = sh(DC_PATTERN_CAPTURE);

        let tok = *tokens
            .get(idx)
            .context("Unexpected end of pattern token stream")?;

        if tok == sh_self {
            return Ok((SyntaxTerm::SelfChar, idx.saturating_add(1)));
        }

        if tok == sh_value_range {
            ensure!(
                tokens.get(idx.saturating_add(1)) == Some(&sh_atom_dc),
                "Expected AtomDc (Dc 640) domain token after Range (Dc 643) in pattern term"
            );
            let mut next_idx = idx.saturating_add(2);
            let start = consume_pattern_char_target_mode(
                tokens,
                &mut next_idx,
                legacy_unescaped,
            )
            .context(
                "Missing start token after Range (Dc 643) AtomDc (Dc 640)",
            )?;
            let end = consume_pattern_char_target_mode(
                tokens,
                &mut next_idx,
                legacy_unescaped,
            )
            .context(
                "Missing end token after Range (Dc 643) AtomDc (Dc 640)",
            )?;
            return Ok((SyntaxTerm::CharRange { start, end }, next_idx));
        }

        if tok == sh_range {
            let mut next_idx = idx.saturating_add(1);
            let start = consume_pattern_char_target_mode(
                tokens,
                &mut next_idx,
                legacy_unescaped,
            )
            .context("Missing start token after Range (Dc 4)")?;
            let end = consume_pattern_char_target_mode(
                tokens,
                &mut next_idx,
                legacy_unescaped,
            )
            .context("Missing end token after Range (Dc 4)")?;
            return Ok((SyntaxTerm::CharRange { start, end }, next_idx));
        }

        if tok == sh_open {
            let close_idx =
                find_matching_group_close_mode(tokens, idx, legacy_unescaped)?
                    .context("Unclosed BeginAssociativityGroup (298) in pattern")?;
            let inner = tokens
                .get(idx.saturating_add(1)..close_idx)
                .context("Invalid group token range")?;
            let next_idx = close_idx.saturating_add(1);

            let Some(&first_inner) = inner.first() else {
                return Ok((
                    SyntaxTerm::Group(SyntaxPattern::Sequence(Vec::new())),
                    next_idx,
                ));
            };

            if first_inner == sh_neg {
                let mut members =
                    Vec::with_capacity(inner.len().saturating_sub(1));
                let mut m_idx = 1usize;
                while m_idx < inner.len() {
                    members.push(consume_pattern_char_target_mode(
                        inner,
                        &mut m_idx,
                        legacy_unescaped,
                    )?);
                }
                return Ok((
                    SyntaxTerm::CharSet {
                        negated: true,
                        members,
                    },
                    next_idx,
                ));
            }

            if first_inner == sh_alt && inner.get(1) != Some(&sh_open) {
                let mut members =
                    Vec::with_capacity(inner.len().saturating_sub(1));
                let mut m_idx = 1usize;
                while m_idx < inner.len() {
                    members.push(consume_pattern_char_target_mode(
                        inner,
                        &mut m_idx,
                        legacy_unescaped,
                    )?);
                }
                return Ok((
                    SyntaxTerm::CharSet {
                        negated: false,
                        members,
                    },
                    next_idx,
                ));
            }

            if first_inner == sh_sub {
                let target_tok = *inner.get(1).context(
                    "Missing target token after SubpatternMatch (605)",
                )?;
                if target_tok == sh_type_union
                    && (!legacy_unescaped || inner.len() > 2)
                {
                    let construct_tok = *inner.get(2).context(
                        "Missing construct token after TypeUnion (300) in SubpatternMatch (605)",
                    )?;
                    let DcShorthand::Long(seed_id) = construct_tok else {
                        bail!(
                            "Expected Long seed entity ID after TypeUnion (300) in SubpatternMatch (605), found {construct_tok}"
                        );
                    };
                    let Some(SeedEntityKey::NamedConstruct(name)) =
                        self.get_seed_entity(seed_id)
                    else {
                        bail!(
                            "Expected NamedConstruct seed entity l{seed_id} in SubpatternMatch (605) TypeUnion (300)"
                        );
                    };
                    let (constraint_tokens, rem) = if inner.get(3)
                        == Some(&sh_open)
                    {
                        let group_close = find_matching_group_close_mode(
                            inner,
                            3,
                            legacy_unescaped,
                        )?
                        .context(
                            "Unclosed nested pattern group in NamedConstruct subtype",
                        )?;
                        let c_slice = inner
                            .get(3..=group_close)
                            .context("Invalid nested subtype group bounds")?;
                        let r_slice = inner
                            .get(group_close.saturating_add(1)..)
                            .context("Invalid trailing subtype slice bounds")?;
                        (c_slice, r_slice)
                    } else if inner.len() >= 5
                        && inner.get(inner.len().saturating_sub(2))
                            == Some(&sh_capture)
                    {
                        let split_at = inner.len().saturating_sub(2);
                        let c_slice = inner
                            .get(3..split_at)
                            .context("Invalid subtype token slice")?;
                        let r_slice = inner
                            .get(split_at..)
                            .context("Invalid capture token slice")?;
                        (c_slice, r_slice)
                    } else {
                        let c_slice = inner
                            .get(3..)
                            .context("Missing subtype constraint tokens")?;
                        (c_slice, &[][..])
                    };
                    let sub_constraint = self
                        .decode_named_construct_subtype_tokens_mode(
                            name,
                            constraint_tokens,
                            legacy_unescaped,
                        )?;
                    let capture_var = if rem.is_empty() {
                        None
                    } else {
                        ensure!(
                            rem.len() == 2 && rem.first() == Some(&sh_capture),
                            "Unexpected trailing tokens after NamedConstruct subtype: {rem:?}"
                        );
                        let var_tok = *rem.get(1).context(
                            "Missing capture variable token after PatternCapture (606)",
                        )?;
                        let var_str = self
                            .get_string(var_tok)
                            .with_context(|| {
                                format!(
                                    "NamedConstruct capture variable token {var_tok} is not a string node"
                                )
                            })?
                            .to_string();
                        Some(var_str)
                    };
                    return Ok((
                        SyntaxTerm::NamedConstruct {
                            name: name.clone(),
                            subtype: Some(sub_constraint),
                            capture_var,
                        },
                        next_idx,
                    ));
                }
                if let DcShorthand::Long(seed_id) = target_tok {
                    match self.get_seed_entity(seed_id) {
                        Some(SeedEntityKey::Script(script_name)) => {
                            let mut capture_var = None;
                            let mut pos = 2usize;
                            while pos < inner.len() {
                                let qual = *inner.get(pos).context(
                                    "Unexpected end of SubpatternMatch",
                                )?;
                                if qual == sh_capture {
                                    let var_tok = *inner
                                        .get(pos.saturating_add(1))
                                        .context(
                                            "Missing capture variable string node after PatternCapture (606)",
                                        )?;
                                    let var_str = self
                                        .get_string(var_tok)
                                        .with_context(|| {
                                            format!(
                                                "Script capture variable token {var_tok} is not a string node"
                                            )
                                        })?
                                        .to_string();
                                    capture_var = Some(var_str);
                                    pos = pos.saturating_add(2);
                                } else {
                                    bail!(
                                        "Unexpected qualifier token {qual} in Script SubpatternMatch"
                                    );
                                }
                            }
                            return Ok((
                                SyntaxTerm::NamedConstruct {
                                    name: "script".to_string(),
                                    subtype: Some(SubtypeConstraint::Target(
                                        script_name.clone(),
                                    )),
                                    capture_var,
                                },
                                next_idx,
                            ));
                        }
                        Some(SeedEntityKey::NamedConstruct(name)) => {
                            let mut subtype = None;
                            let mut capture_var = None;
                            let mut pos = 2usize;
                            while pos < inner.len() {
                                let qual = *inner.get(pos).context(
                                    "Unexpected end of SubpatternMatch",
                                )?;
                                if qual == sh_has_a {
                                    let sub_tok = *inner
                                        .get(pos.saturating_add(1))
                                        .context(
                                            "Missing subtype string node after HasA (584)",
                                        )?;
                                    let sub_str = self
                                        .get_string(sub_tok)
                                        .with_context(|| {
                                            format!(
                                                "NamedConstruct subtype token {sub_tok} is not a string node"
                                            )
                                        })?;
                                    subtype = Some(SubtypeConstraint::parse(
                                        name, sub_str,
                                    )?);
                                    pos = pos.saturating_add(2);
                                } else if qual == sh_capture {
                                    let var_tok = *inner
                                        .get(pos.saturating_add(1))
                                        .context(
                                            "Missing capture variable string node after PatternCapture (606)",
                                        )?;
                                    let var_str = self
                                        .get_string(var_tok)
                                        .with_context(|| {
                                            format!(
                                                "NamedConstruct capture variable token {var_tok} is not a string node"
                                            )
                                        })?
                                        .to_string();
                                    capture_var = Some(var_str);
                                    pos = pos.saturating_add(2);
                                } else {
                                    bail!(
                                        "Unexpected qualifier token {qual} in NamedConstruct SubpatternMatch"
                                    );
                                }
                            }
                            return Ok((
                                SyntaxTerm::NamedConstruct {
                                    name: name.clone(),
                                    subtype,
                                    capture_var,
                                },
                                next_idx,
                            ));
                        }
                        _ => {
                            ensure!(
                                inner.len() == 2,
                                "Unexpected extra tokens in Long SubpatternMatch: {inner:?}"
                            );
                            let resolved_id = self
                                .resolve_latest_node_id(seed_id)
                                .with_context(|| {
                                    format!(
                                        "Referenced subpattern node l{seed_id} not found or inactive in pinned seed graph"
                                    )
                                })?;
                            let sub_pat =
                                if let Some(DcShorthand::Long(rule_pat_id)) =
                                    self.get_single_property(
                                        DcShorthand::Long(resolved_id),
                                        sh(DC_SYNTAX_RULE),
                                    )
                                {
                                    self.decode_pattern_node(rule_pat_id)?
                                } else {
                                    self.decode_pattern_node(resolved_id)?
                                };
                            return Ok((
                                SyntaxTerm::Group(sub_pat.pattern),
                                next_idx,
                            ));
                        }
                    }
                }
                let mut r_idx = 1usize;
                let target = consume_pattern_char_target_mode(
                    inner,
                    &mut r_idx,
                    legacy_unescaped,
                )?;
                ensure!(
                    r_idx == inner.len(),
                    "Unexpected extra tokens in RuleRef SubpatternMatch: {inner:?}"
                );
                return Ok((SyntaxTerm::RuleRef { target }, next_idx));
            }

            let group_pat =
                self.decode_syntax_pattern_tokens_mode(inner, legacy_unescaped)?;
            return Ok((SyntaxTerm::Group(group_pat), next_idx));
        }

        ensure!(
            tok != sh_alt
                && tok != sh(DC_PATTERN_REPETITION)
                && tok != sh_neg
                && tok != sh_sub
                && tok != sh_capture
                && tok != sh(DC_PATTERN_REPLACEMENT),
            "Unexpected ungrouped .Semantic:Pattern operator {tok} at token index {idx}"
        );

        let mut next_idx = idx;
        let target = consume_pattern_char_target_mode(
            tokens,
            &mut next_idx,
            legacy_unescaped,
        )?;
        Ok((SyntaxTerm::CharRef(target), next_idx))
    }

    fn decode_named_construct_subtype_tokens_mode(
        &self,
        name: &str,
        tokens: &[DcShorthand],
        legacy_unescaped: bool,
    ) -> Result<SubtypeConstraint> {
        ensure!(
            !tokens.is_empty(),
            "Empty subtype constraint token slice for [{name}]"
        );
        let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
        let sh_close = sh(DC_END_ASSOCIATIVITY_GROUP);
        if tokens.first() == Some(&sh_open) {
            ensure!(
                tokens.last() == Some(&sh_close) && tokens.len() >= 2,
                "Unbalanced group in [{name}] nested pattern subtype: {tokens:?}"
            );
            let inner = tokens
                .get(1..tokens.len().saturating_sub(1))
                .context("Invalid nested subtype slice")?;
            let pat =
                self.decode_syntax_pattern_tokens_mode(inner, legacy_unescaped)?;
            return Ok(SubtypeConstraint::Pattern(Box::new(pat)));
        }
        if tokens.len() == 2
            && tokens.first() == Some(&sh(DC_REFERENCE_BOUND_VALUE))
        {
            let var_tok =
                *tokens.get(1).context("Missing bound value token")?;
            let var_name = self.get_string(var_tok).with_context(|| {
                format!(
                    "Bound variable token {var_tok} in [{name}] subtype is not a string node"
                )
            })?;
            return Ok(SubtypeConstraint::BoundVar(var_name.to_string()));
        }
        if name == "data" {
            if tokens.len() == 2
                && tokens.first() == Some(&sh(DC_DATA_BYTE_LENGTH))
            {
                let len_tok =
                    *tokens.get(1).context("Missing DataByteLength value")?;
                let bytes_u128 = self.get_integer(len_tok).with_context(|| {
                    format!(
                        "DataByteLength token {len_tok} in [data] subtype is not an integer node"
                    )
                })?;
                let bytes = usize::try_from(bytes_u128).context(
                    "DataByteLength in [data] subtype overflows usize",
                )?;
                return Ok(SubtypeConstraint::Data {
                    format: None,
                    format_id: None,
                    bytes: Some(bytes),
                });
            }
            if tokens.len() == 4
                && tokens.first() == Some(&sh(DC_TYPE_UNION))
                && tokens.get(2) == Some(&sh(DC_DATA_BYTE_LENGTH))
            {
                let fmt_tok =
                    *tokens.get(1).context("Missing format token in [data]")?;
                let len_tok =
                    *tokens.get(3).context("Missing DataByteLength value")?;
                let bytes_u128 = self.get_integer(len_tok).with_context(|| {
                    format!(
                        "DataByteLength token {len_tok} in [data] subtype is not an integer node"
                    )
                })?;
                let bytes = usize::try_from(bytes_u128).context(
                    "DataByteLength in [data] subtype overflows usize",
                )?;
                let fmt_str = self.format_stable_or_shorthand_token(fmt_tok);
                let format_id = fmt_tok
                    .to_global_id()
                    .ok()
                    .and_then(ctb_utilities::format_id::FormatId::from_dc_id);
                return Ok(SubtypeConstraint::Data {
                    format: Some(fmt_str),
                    format_id,
                    bytes: Some(bytes),
                });
            }
            if let [single] = tokens {
                let format_id = single
                    .to_global_id()
                    .ok()
                    .and_then(ctb_utilities::format_id::FormatId::from_dc_id);
                return Ok(SubtypeConstraint::Data {
                    format: Some(
                        self.format_stable_or_shorthand_token(*single),
                    ),
                    format_id,
                    bytes: None,
                });
            }
            bail!(
                "Unsupported token sequence for [data:...] subtype: {tokens:?}"
            );
        }
        if name == "number" {
            return Ok(SubtypeConstraint::Number(
                self.decode_number_subtype_tokens(tokens)?,
            ));
        }
        if tokens.len() == 4
            && tokens.first() == Some(&sh(DC_VALUE_RANGE))
            && tokens.get(1) == Some(&DcShorthand::Format(200))
        {
            let min_tok = *tokens.get(2).context("Missing range min token")?;
            let max_tok = *tokens.get(3).context("Missing range max token")?;
            let min = self.get_integer(min_tok).with_context(|| {
                format!(
                    "Range min token {min_tok} in [{name}] is not an integer node"
                )
            })?;
            let max = self.get_integer(max_tok).with_context(|| {
                format!(
                    "Range max token {max_tok} in [{name}] is not an integer node"
                )
            })?;
            return Ok(SubtypeConstraint::LengthRange { min, max });
        }
        if let [tok] = tokens {
            if *tok == sh(DC_TYPE_ROUTINE) {
                return Ok(SubtypeConstraint::Target("Routine".to_string()));
            }
            if let DcShorthand::Long(seed_id) = *tok {
                match self.get_seed_entity(seed_id) {
                    Some(SeedEntityKey::NamedConstruct(c)) => {
                        return Ok(SubtypeConstraint::Target(c.clone()));
                    }
                    Some(SeedEntityKey::Script(s)) => {
                        if name == "format"
                            || name == "type"
                            || name == "typed_data"
                        {
                            // Reason for fallback: scripts outside `.Formats:` strip only leading dot.
                            return Ok(SubtypeConstraint::Target(
                                s.strip_prefix(".Formats:")
                                    .or_else(|| s.strip_prefix('.'))
                                    .unwrap_or(s)
                                    .to_string(),
                            ));
                        }
                        // Reason for fallback: scripts without leading dot are returned as-is.
                        return Ok(SubtypeConstraint::Target(
                            s.strip_prefix('.').unwrap_or(s).to_string(),
                        ));
                    }
                    other => {
                        bail!(
                            "Unexpected seed entity {other:?} (l{seed_id}) in [{name}] subtype"
                        );
                    }
                }
            }
            return Ok(SubtypeConstraint::Target(tok.to_string()));
        }
        bail!("Unsupported subtype constraint tokens for [{name}]: {tokens:?}")
    }

    fn decode_number_subtype_tokens(
        &self,
        tokens: &[DcShorthand],
    ) -> Result<NumberSubtypeConstraint> {
        if let [single] = tokens {
            ensure!(
                matches!(*single, DcShorthand::Format(_)),
                "Unexpected single token {single} in [number:...] subtype"
            );
            let format_id = single
                .to_global_id()
                .ok()
                .and_then(ctb_utilities::format_id::FormatId::from_dc_id);
            return Ok(NumberSubtypeConstraint {
                format: Some(self.format_stable_or_shorthand_token(*single)),
                format_id,
                lower_bound: None,
                upper_bound: None,
            });
        }
        ensure!(
            tokens.first() == Some(&sh(DC_VALUE_RANGE)) && tokens.len() >= 4,
            "Expected Range (Dc 643) in [number:...] subtype tokens, found {tokens:?}"
        );
        let domain_tok = *tokens.get(1).context(
            "Missing domain type token in [number:...] Range (Dc 643)",
        )?;
        let mut idx = 2usize;
        let lower_bound =
            self.consume_number_range_endpoint(tokens, &mut idx)?;
        let upper_bound =
            self.consume_number_range_endpoint(tokens, &mut idx)?;
        ensure!(
            idx == tokens.len(),
            "Unexpected trailing tokens in [number:...] Range (Dc 643): {tokens:?}"
        );

        let (format, format_id) = match domain_tok {
            DcShorthand::Format(_) => (
                Some(self.format_stable_or_shorthand_token(domain_tok)),
                domain_tok
                    .to_global_id()
                    .ok()
                    .and_then(ctb_utilities::format_id::FormatId::from_dc_id),
            ),
            tok if tok == sh(DC_TYPE_NUMBER) => (None, None),
            other => {
                bail!(
                    "Unexpected domain type token {other} in [number:...] Range (Dc 643)"
                );
            }
        };
        Ok(NumberSubtypeConstraint {
            format,
            format_id,
            lower_bound,
            upper_bound,
        })
    }

    fn consume_number_range_endpoint(
        &self,
        tokens: &[DcShorthand],
        idx: &mut usize,
    ) -> Result<Option<(bool, NumericBoundValue)>> {
        let tok = *tokens
            .get(*idx)
            .context("Missing range endpoint token in Range (Dc 643)")?;
        if tok == sh(DC_OPTIONAL_ABSENT) {
            *idx = idx.saturating_add(1);
            return Ok(None);
        }
        let (is_exclusive, val_tok) = if tok == sh(DC_EXCLUSIVE_RANGE_ENDPOINT)
        {
            let next_tok = *tokens.get(idx.saturating_add(1)).context(
                    "Missing endpoint value token after ExclusiveRangeEndpoint (Dc 644)",
                )?;
            *idx = idx.saturating_add(2);
            (true, next_tok)
        } else {
            *idx = idx.saturating_add(1);
            (false, tok)
        };
        let bound_val = self.decode_numeric_bound_node(val_tok)?;
        Ok(Some((is_exclusive, bound_val)))
    }

    fn decode_numeric_bound_node(
        &self,
        tok: DcShorthand,
    ) -> Result<NumericBoundValue> {
        if let Some(val) = self.get_integer(tok) {
            return Ok(NumericBoundValue::Unsigned(val));
        }
        let DcShorthand::Long(node_id) = tok else {
            bail!(
                "Expected Long value node ID for numeric range bound, found {tok}"
            );
        };
        let node = self.get_active_node(node_id).with_context(|| {
            format!("Numeric range bound node l{node_id} not found or inactive in seed graph")
        })?;
        NumericBoundValue::decode_tokens(&node.tokens).with_context(|| {
            format!(
                "Failed to decode numeric range bound tokens in node l{node_id}: {:?}",
                node.tokens
            )
        })
    }

    fn decode_optional_quantifier_at_mode(
        &self,
        tokens: &[DcShorthand],
        idx: usize,
        legacy_unescaped: bool,
    ) -> Result<(Quantifier, usize)> {
        let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
        let sh_rep = sh(DC_PATTERN_REPETITION);
        let sh_range = sh(DC_RANGE);
        let sh_value_range = sh(DC_VALUE_RANGE);
        let sh_absent = sh(DC_OPTIONAL_ABSENT);

        if tokens.get(idx) != Some(&sh_open)
            || tokens.get(idx.saturating_add(1)) != Some(&sh_rep)
        {
            return Ok((Quantifier::ExactOne, idx));
        }

        let close_idx =
            find_matching_group_close_mode(tokens, idx, legacy_unescaped)?
                .context("Unclosed PatternRepetition (603) group")?;
        let inner = tokens
            .get(idx.saturating_add(1)..close_idx)
            .context("Invalid token slice for PatternRepetition (603) group")?;

        let (min, max) = if inner.get(1) == Some(&sh_value_range)
            && inner.get(2) == Some(&DcShorthand::Format(200))
        {
            ensure!(
                inner.len() == 5,
                "Expected 5 tokens in PatternRepetition (603) Range (643) group, found {inner:?}"
            );
            let min_tok = *inner
                .get(3)
                .context("Missing minimum bound in PatternRepetition (603)")?;
            let min_u128 = self.get_integer(min_tok).with_context(|| {
                format!(
                    "PatternRepetition min bound token {min_tok} is not an integer value node"
                )
            })?;
            let min = usize::try_from(min_u128)
                .context("PatternRepetition min bound overflows usize")?;
            let max_tok = *inner
                .get(4)
                .context("Missing maximum bound in PatternRepetition (603)")?;
            let max = if max_tok == sh_absent {
                None
            } else {
                let max_u128 = self.get_integer(max_tok).with_context(|| {
                    format!(
                        "PatternRepetition max bound token {max_tok} is not an integer value node"
                    )
                })?;
                Some(
                    usize::try_from(max_u128).context(
                        "PatternRepetition max bound overflows usize",
                    )?,
                )
            };
            (min, max)
        } else {
            ensure!(
                inner.get(1) == Some(&sh_range),
                "Expected Range (Dc 643 or Dc 4) after PatternRepetition (603)"
            );
            let min_tok = *inner
                .get(2)
                .context("Missing minimum bound in PatternRepetition (603)")?;
            let min_u128 = self.get_integer(min_tok).with_context(|| {
                format!(
                    "PatternRepetition min bound token {min_tok} is not an integer value node"
                )
            })?;
            let min = usize::try_from(min_u128)
                .context("PatternRepetition min bound overflows usize")?;

            let max = if let Some(&max_tok) = inner.get(3) {
                ensure!(
                    inner.len() == 4,
                    "Unexpected extra tokens in PatternRepetition (603): {inner:?}"
                );
                let max_u128 = self.get_integer(max_tok).with_context(|| {
                    format!(
                        "PatternRepetition max bound token {max_tok} is not an integer value node"
                    )
                })?;
                Some(
                    usize::try_from(max_u128).context(
                        "PatternRepetition max bound overflows usize",
                    )?,
                )
            } else {
                ensure!(
                    inner.len() == 3,
                    "Unexpected tokens in PatternRepetition (603): {inner:?}"
                );
                None
            };
            (min, max)
        };

        let quantifier = match (min, max) {
            (0, None) => Quantifier::ZeroOrMore,
            (1, None) => Quantifier::OneOrMore,
            (0, Some(1)) => Quantifier::Optional,
            _ => Quantifier::Range { min, max },
        };
        Ok((quantifier, close_idx.saturating_add(1)))
    }
}

#[must_use]
fn is_strictly_escaped_at(tokens: &[DcShorthand], idx: usize) -> bool {
    let sh_escape = sh(DC_ESCAPE);
    let mut escapes = 0usize;
    let mut scan = idx;
    while scan > 0 {
        let prev = scan.saturating_sub(1);
        if tokens.get(prev) == Some(&sh_escape) {
            escapes = escapes.saturating_add(1);
            scan = prev;
        } else {
            break;
        }
    }
    !escapes.is_multiple_of(2)
}

pub(crate) fn find_matching_group_close(
    tokens: &[DcShorthand],
    open_idx: usize,
) -> Result<Option<usize>> {
    find_matching_group_close_mode(tokens, open_idx, false)
}

fn find_matching_group_close_mode(
    tokens: &[DcShorthand],
    open_idx: usize,
    legacy_unescaped: bool,
) -> Result<Option<usize>> {
    let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
    let sh_close = sh(DC_END_ASSOCIATIVITY_GROUP);
    let sh_escape = sh(DC_ESCAPE);

    if !legacy_unescaped {
        if tokens.get(open_idx) != Some(&sh_open)
            || is_strictly_escaped_at(tokens, open_idx)
        {
            return Ok(None);
        }
        let mut depth = 0usize;
        let mut idx = open_idx;
        while let Some(&tok) = tokens.get(idx) {
            if tok == sh_escape {
                ensure!(
                    idx.saturating_add(1) < tokens.len(),
                    "Dangling Dc 255 (Ignore following Dc) escape at end of .Semantic:Pattern token stream"
                );
                idx = idx.saturating_add(2);
                continue;
            }
            if tok == sh_open {
                depth = depth.saturating_add(1);
            } else if tok == sh_close {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Ok(Some(idx));
                }
            }
            idx = idx.saturating_add(1);
        }
        bail!(
            "Unclosed BeginAssociativityGroup (298) starting at token index {open_idx}"
        );
    }

    let sh_bin = sh(DC_START_ENCAPSULATION_BINARY);
    let sh_sub = sh(DC_SUBPATTERN_MATCH);
    let sh_type_union = sh(DC_TYPE_UNION);
    let sh_value_range = sh(DC_VALUE_RANGE);
    let sh_atom_dc = sh(DC_TYPE_ATOM_DC);
    if tokens.get(open_idx) != Some(&sh_open) {
        return Ok(None);
    }
    let mut depth = 0usize;
    let mut idx = open_idx;
    while let Some(&tok) = tokens.get(idx) {
        if tok == sh_escape && tokens.get(idx.saturating_add(1)) == Some(&sh_bin)
        {
            idx = idx.saturating_add(2);
            continue;
        }
        if tok == sh_value_range
            && tokens.get(idx.saturating_add(1)) == Some(&sh_atom_dc)
        {
            let mut next_idx = idx.saturating_add(2);
            let _ = consume_pattern_char_target_mode(tokens, &mut next_idx, true)?;
            let _ = consume_pattern_char_target_mode(tokens, &mut next_idx, true)?;
            idx = next_idx;
            continue;
        }
        if tok == sh_open {
            depth = depth.saturating_add(1);
            if tokens.get(idx.saturating_add(1)) == Some(&sh_sub)
                && let Some(&target_tok) = tokens.get(idx.saturating_add(2))
                && target_tok != sh_type_union
                && !matches!(target_tok, DcShorthand::Long(_))
            {
                let mut next_idx = idx.saturating_add(2);
                let _ =
                    consume_pattern_char_target_mode(tokens, &mut next_idx, true)?;
                idx = next_idx;
                continue;
            }
        } else if tok == sh_close {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                return Ok(Some(idx));
            }
        }
        idx = idx.saturating_add(1);
    }
    bail!(
        "Unclosed BeginAssociativityGroup (298) starting at token index {open_idx}"
    )
}

fn consume_pattern_char_target_mode(
    tokens: &[DcShorthand],
    idx: &mut usize,
    legacy_unescaped: bool,
) -> Result<CharTarget> {
    let tok = *tokens
        .get(*idx)
        .context("Unexpected end of pattern token stream")?;
    *idx = idx.saturating_add(1);

    if !legacy_unescaped {
        if tok == sh(DC_ESCAPE) {
            let escaped = *tokens.get(*idx).context(
                "Dangling Dc 255 (Ignore following Dc) escape in .Semantic:Pattern CharTarget",
            )?;
            ensure!(
                is_pattern_escaped_target_dc(escaped),
                "Invalid Dc 255 escape before non-meta token {escaped} in .Semantic:Pattern CharTarget"
            );
            *idx = idx.saturating_add(1);
            return shorthand_to_char_target(escaped);
        }
        ensure!(
            !is_pattern_escaped_target_dc(tok),
            "Unescaped .Semantic:Pattern meta-token {tok} in CharTarget position (must be escaped with Dc 255)"
        );
        return shorthand_to_char_target(tok);
    }

    if tok == sh(DC_ESCAPE)
        && tokens.get(*idx) == Some(&sh(DC_START_ENCAPSULATION_BINARY))
    {
        let escaped = *tokens
            .get(*idx)
            .context("Unexpected end of pattern token stream after Dc 255")?;
        *idx = idx.saturating_add(1);
        return shorthand_to_char_target(escaped);
    }
    shorthand_to_char_target(tok)
}

fn shorthand_to_char_target(shorthand: DcShorthand) -> Result<CharTarget> {
    let gid = shorthand.to_global_id()?;
    CharTarget::from_u128(gid).with_context(|| {
        format!(
            "Token shorthand '{shorthand}' (GID {gid}) cannot be represented as a CharTarget"
        )
    })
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
    fn test_strict_pattern_meta_token_escaping_and_mangled_rejection() -> Result<()> {
        let empty = SeedGraphIndex::from_nodes(Vec::new());

        // 1. Properly `Dc 255`-escaped `255 299`, `255 255`, `255 298`, `255 300`, `255 643` decode cleanly:
        let escaped_trailing_299 = [
            DcShorthand::Short(599),
            DcShorthand::Short(298),
            DcShorthand::Short(298),
            DcShorthand::Short(602),
            DcShorthand::Short(298),
            DcShorthand::Short(255),
            DcShorthand::Short(255),
            DcShorthand::Short(299),
            DcShorthand::Short(298),
            DcShorthand::Short(518),
            DcShorthand::Short(299),
            DcShorthand::Short(299),
            DcShorthand::Short(299),
            DcShorthand::Short(255),
            DcShorthand::Short(299),
        ];
        let rule = empty.decode_syntax_rule_tokens(&escaped_trailing_299)?;
        assert_eq!(rule.raw, ":~ (255 | 518) 299");

        let escaped_rulerefs = [
            DcShorthand::Short(298),
            DcShorthand::Short(602),
            DcShorthand::Short(298),
            DcShorthand::Short(298),
            DcShorthand::Short(605),
            DcShorthand::Short(255),
            DcShorthand::Short(298),
            DcShorthand::Short(299),
            DcShorthand::Short(299),
            DcShorthand::Short(298),
            DcShorthand::Short(298),
            DcShorthand::Short(605),
            DcShorthand::Short(255),
            DcShorthand::Short(300),
            DcShorthand::Short(299),
            DcShorthand::Short(299),
            DcShorthand::Short(298),
            DcShorthand::Short(298),
            DcShorthand::Short(605),
            DcShorthand::Short(255),
            DcShorthand::Short(643),
            DcShorthand::Short(299),
            DcShorthand::Short(299),
            DcShorthand::Short(299),
        ];
        let rule2 = empty.decode_syntax_rule_tokens(&escaped_rulerefs)?;
        assert_eq!(rule2.raw, ":([298:] | [300:] | [643:])");

        // 2. Mangled / unescaped meta-tokens in new/live nodes MUST fail validation:
        let unescaped_255_in_charset = [
            DcShorthand::Short(298),
            DcShorthand::Short(604),
            DcShorthand::Short(248),
            DcShorthand::Short(255),
            DcShorthand::Short(299),
        ];
        assert!(empty.decode_syntax_rule_tokens(&unescaped_255_in_charset).is_err());

        let unescaped_trailing_299 = [
            DcShorthand::Short(599),
            DcShorthand::Short(299),
        ];
        assert!(empty.decode_syntax_rule_tokens(&unescaped_trailing_299).is_err());

        let unescaped_ruleref_298 = [
            DcShorthand::Short(298),
            DcShorthand::Short(605),
            DcShorthand::Short(298),
            DcShorthand::Short(299),
        ];
        assert!(empty.decode_syntax_rule_tokens(&unescaped_ruleref_298).is_err());

        let unescaped_ruleref_300 = [
            DcShorthand::Short(298),
            DcShorthand::Short(605),
            DcShorthand::Short(300),
            DcShorthand::Short(299),
        ];
        assert!(empty.decode_syntax_rule_tokens(&unescaped_ruleref_300).is_err());

        let unescaped_ruleref_643 = [
            DcShorthand::Short(298),
            DcShorthand::Short(605),
            DcShorthand::Short(643),
            DcShorthand::Short(299),
        ];
        assert!(empty.decode_syntax_rule_tokens(&unescaped_ruleref_643).is_err());

        let dangling_255 = [DcShorthand::Short(517), DcShorthand::Short(255)];
        assert!(empty.decode_syntax_rule_tokens(&dangling_255).is_err());

        Ok(())
    }
}
