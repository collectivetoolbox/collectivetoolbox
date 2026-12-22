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

//! Interned string/comment/identifier node expansion and StageL/StageR decomposition & namespace queries.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl SeedGraphIndex {

    pub(crate) fn is_closed_string_literal_node(
        tokens: &[DcShorthand],
    ) -> bool {
        tokens.first() == Some(&sh(DC_BEGIN_LITERAL))
            && find_closed_delimited_span(
                tokens,
                0,
                sh(DC_END_LITERAL),
                sh(DC_ESCAPE),
            ) == Some(tokens.len().saturating_sub(1))
    }

    /// Returns `true` when `tokens` is a single self-contained single-line or
    /// block comment frame (`246`/`247`..`248` or `249`/`250`..`251`).
    #[must_use]
    pub(crate) fn is_closed_comment_node(tokens: &[DcShorthand]) -> bool {
        if tokens.len() < 2 {
            return false;
        }
        let sh_escape = sh(DC_ESCAPE);
        let Some(&first) = tokens.first() else {
            return false;
        };
        let close = if first == sh(DC_BEGIN_SINGLE_LINE_COMMENT)
            || first == sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE)
        {
            sh(DC_END_SINGLE_LINE_COMMENT)
        } else if first == sh(DC_BEGIN_BLOCK_COMMENT)
            || first == sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE)
        {
            sh(DC_END_BLOCK_COMMENT)
        } else {
            return false;
        };
        find_closed_delimited_span(tokens, 0, close, sh_escape)
            == Some(tokens.len().saturating_sub(1))
    }

    /// Returns `true` when `tokens` is a single self-contained identifier frame
    /// (`Dc 270 .. Dc 271`, length >= 3) without unescaped nested `270` openers.
    #[must_use]
    pub(crate) fn is_closed_identifier_node(tokens: &[DcShorthand]) -> bool {
        if tokens.len() < 3 {
            return false;
        }
        let sh_open = sh(DC_BEGIN_IDENTIFIER);
        let sh_close = sh(DC_END_IDENTIFIER);
        let sh_escape = sh(DC_ESCAPE);
        if tokens.first() != Some(&sh_open) {
            return false;
        }
        let end_pos = tokens.len().saturating_sub(1);
        if find_closed_delimited_span(tokens, 0, sh_close, sh_escape)
            != Some(end_pos)
        {
            return false;
        }
        let mut idx = 1usize;
        while idx < end_pos {
            let Some(&tok) = tokens.get(idx) else {
                break;
            };
            if tok == sh_escape {
                idx = idx.saturating_add(2);
                continue;
            }
            if tok == sh_open {
                return false;
            }
            idx = idx.saturating_add(1);
        }
        true
    }

    pub(crate) fn is_legacy_unicode_run_node(tokens: &[DcShorthand]) -> bool {
        !tokens.is_empty()
            && tokens.iter().all(|t| matches!(t, DcShorthand::Unicode(_)))
    }

    /// Returns `true` when `tokens` at `type_open_idx` starts with `Dc 262 "Begin type definition"`
    /// and finds its matching `Dc 263 "End type definition"` strictly before `limit_idx`.
    #[must_use]
    pub(crate) fn find_matching_type_def_end(
        tokens: &[DcShorthand],
        type_open_idx: usize,
        limit_idx: usize,
    ) -> Option<usize> {
        let sh_open = sh(DC_BEGIN_TYPE_DEF);
        let sh_close = sh(DC_END_TYPE_DEF);
        let sh_escape = sh(DC_ESCAPE);
        if tokens.get(type_open_idx) != Some(&sh_open) {
            return None;
        }
        let mut depth = 1usize;
        let mut cur = type_open_idx.saturating_add(1);
        while cur < limit_idx {
            let tok = *tokens.get(cur)?;
            if tok == sh_escape {
                cur = cur.saturating_add(2);
                continue;
            }
            if tok == sh_open {
                depth = depth.saturating_add(1);
            } else if tok == sh_close {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return Some(cur);
                }
            }
            cur = cur.saturating_add(1);
        }
        None
    }

    /// Returns `true` when the `Dc 260 "Begin literal value"` frame at `lit_open_idx`
    /// declares `Dc 640 "Built-in type identifier: Atom Dc (unevaluated Document Character reference)"`
    /// (or `[list:atom_dc]`), suppressing normalization across its payload.
    #[must_use]
    pub(crate) fn is_atom_dc_literal_header(
        tokens: &[DcShorthand],
        lit_open_idx: usize,
    ) -> bool {
        let sh_type_atom_dc = sh(DC_TYPE_ATOM_DC);
        let sh_type_open = sh(DC_BEGIN_TYPE_DEF);
        let sh_list_open = sh(DC_BEGIN_LIST);
        let nx1 = tokens.get(lit_open_idx.saturating_add(1));
        if nx1 == Some(&sh_type_atom_dc) {
            return true;
        }
        if nx1 == Some(&sh_type_open) {
            let nx2 = tokens.get(lit_open_idx.saturating_add(2));
            if nx2 == Some(&sh_type_atom_dc) {
                return true;
            }
            if nx2 == Some(&sh_list_open)
                && tokens.get(lit_open_idx.saturating_add(3))
                    == Some(&sh_type_atom_dc)
            {
                return true;
            }
        }
        false
    }

    /// Returns `true` when `tokens` is a bare sequence value node (without outer
    /// string/comment/identifier framing, statements, or module/WASM headers)
    /// eligible to splice inline inside `[string]`, comment, and `[identifier]` frames.
    #[must_use]
    pub(crate) fn is_bare_payload_value_node(tokens: &[DcShorthand]) -> bool {
        let Some(&first) = tokens.first() else {
            return false;
        };
        if parse_statement_tokens(tokens).is_some()
            || parse_for_each_statement_spans(tokens).is_some()
            || parse_ambiguous_values_tokens(tokens).is_some()
            || Self::tokens_start_wasm_definition(tokens)
            || Self::is_closed_string_literal_node(tokens)
            || Self::is_closed_comment_node(tokens)
            || Self::is_closed_identifier_node(tokens)
        {
            return false;
        }
        !matches!(
            first,
            t if t == sh(DC_BEGIN_MODULE)
                || t == sh(DC_BEGIN_STAGER_MODULE)
                || t == sh(DC_STAGE_L_INTERNAL_ITEM)
                || t == sh(DC_BEGIN_ROUTINE_DECL)
                || t == sh(DC_BEGIN_ROUTINE)
                || t == sh(DC_BEGIN_TEST_BLOCK)
                || t == sh(DC_DECLARE_CONST)
                || t == sh(DC_DECLARE_PUB)
                || t == sh(DC_BEGIN_POSITIONAL_STRUCT_DECL)
                || t == sh(DC_DECLARE_BRAND_TYPE)
                || t == sh(DC_BEGIN_NAMED_STRUCT_DECL)
                || t == sh(DC_BEGIN_ENUM_DECL)
        )
    }

    fn expand_bare_payload_with_lookup_inner<'a, F>(
        tokens: &[DcShorthand],
        lookup: &F,
        visiting: &mut HashSet<u128>,
    ) -> Vec<DcShorthand>
    where
        F: Fn(u128) -> Option<&'a [DcShorthand]>,
    {
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let mut out = Vec::with_capacity(tokens.len());
        let mut i = 0usize;
        while let Some(&tok) = tokens.get(i) {
            if tok == sh_escape || tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) = tokens.get(i.saturating_add(1)) {
                    out.push(next_tok);
                    i = i.saturating_add(2);
                } else {
                    i = i.saturating_add(1);
                }
                continue;
            }
            if let DcShorthand::Long(child_id) = tok
                && !visiting.contains(&child_id)
                && let Some(child_tokens) = lookup(child_id)
                && Self::is_bare_payload_value_node(child_tokens)
            {
                visiting.insert(child_id);
                let expanded = Self::expand_bare_payload_with_lookup_inner(
                    child_tokens,
                    lookup,
                    visiting,
                );
                visiting.remove(&child_id);
                out.extend(expanded);
            } else {
                out.push(tok);
            }
            i = i.saturating_add(1);
        }
        out
    }

    fn push_re_escaped_for_frame(
        out: &mut Vec<DcShorthand>,
        expanded_payload: &[DcShorthand],
        frame_closer: DcShorthand,
        escape_leading_type_or_format: bool,
    ) {
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let sh_type_open = sh(DC_BEGIN_TYPE_DEF);
        let mut idx = 0usize;
        while let Some(&tok) = expanded_payload.get(idx) {
            if tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) =
                    expanded_payload.get(idx.saturating_add(1))
                {
                    if next_tok == sh_escape
                        && let Some(&esc_tok) =
                            expanded_payload.get(idx.saturating_add(2))
                    {
                        out.push(sh_escape);
                        out.push(esc_tok);
                        idx = idx.saturating_add(3);
                        continue;
                    }
                    if next_tok == frame_closer {
                        out.push(sh_escape);
                    }
                    out.push(next_tok);
                    idx = idx.saturating_add(2);
                } else {
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            if tok == sh_escape {
                out.push(tok);
                if let Some(&next_tok) =
                    expanded_payload.get(idx.saturating_add(1))
                {
                    out.push(next_tok);
                    idx = idx.saturating_add(2);
                } else {
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            let needs_escape = tok == frame_closer
                || (escape_leading_type_or_format
                    && idx == 0
                    && (matches!(tok, DcShorthand::Format(_))
                        || tok == sh_type_open));
            if needs_escape {
                out.push(sh_escape);
            }
            out.push(tok);
            idx = idx.saturating_add(1);
        }
    }

    /// Expands interned bare sequence payloads inside `[string]`, comment, and
    /// `[identifier]` frames, as well as historical closed `[string]` (`260..261`),
    /// comment (`246/247..248`, `249/250..251`), identifier (`270..271`), and
    /// pure-Unicode run node references, honoring `Dc 2239` (`Quote following Dc as atom`)
    /// with cycle protection.
    #[must_use]
    pub(crate) fn expand_interned_nodes_with_lookup<'a, F>(
        tokens: &[DcShorthand],
        lookup: &F,
    ) -> Vec<DcShorthand>
    where
        F: Fn(u128) -> Option<&'a [DcShorthand]>,
    {
        let mut visiting = HashSet::new();
        Self::expand_interned_nodes_with_lookup_inner(
            tokens,
            lookup,
            &mut visiting,
        )
    }

    fn expand_interned_nodes_with_lookup_inner<'a, F>(
        tokens: &[DcShorthand],
        lookup: &F,
        visiting: &mut HashSet<u128>,
    ) -> Vec<DcShorthand>
    where
        F: Fn(u128) -> Option<&'a [DcShorthand]>,
    {
        let sh_escape = sh(DC_ESCAPE);
        let sh_atom = sh(DC_EVALUATE_VALUE_AS_ATOM);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let sh_type_atom_dc = sh(DC_TYPE_ATOM_DC);
        let sh_lit_open = sh(DC_BEGIN_LITERAL);
        let sh_lit_close = sh(DC_END_LITERAL);
        let sh_ident_open = sh(DC_BEGIN_IDENTIFIER);
        let sh_ident_close = sh(DC_END_IDENTIFIER);
        let sh_cmt_inline = sh(DC_BEGIN_SINGLE_LINE_COMMENT);
        let sh_cmt_nl = sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE);
        let sh_cmt_close = sh(DC_END_SINGLE_LINE_COMMENT);
        let sh_blk_inline = sh(DC_BEGIN_BLOCK_COMMENT);
        let sh_blk_nl = sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE);
        let sh_blk_close = sh(DC_END_BLOCK_COMMENT);

        let mut out = Vec::with_capacity(tokens.len());
        let mut in_lit = false;
        let mut lit_is_atom_dc = false;
        let mut in_ident = false;
        let mut ident_has_type = false;
        let mut ident_has_payload = false;
        let mut comment_close: Option<DcShorthand> = None;
        let mut i = 0usize;
        while let Some(&tok) = tokens.get(i) {
            if tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) = tokens.get(i.saturating_add(1)) {
                    out.push(next_tok);
                    if next_tok == sh_escape
                        && let Some(&esc_tok) = tokens.get(i.saturating_add(2))
                    {
                        out.push(esc_tok);
                        i = i.saturating_add(3);
                    } else {
                        i = i.saturating_add(2);
                    }
                } else {
                    i = i.saturating_add(1);
                }
                if in_ident {
                    ident_has_payload = true;
                }
                continue;
            }
            if tok == sh_escape {
                out.push(tok);
                if let Some(&next_tok) = tokens.get(i.saturating_add(1)) {
                    out.push(next_tok);
                    i = i.saturating_add(2);
                } else {
                    i = i.saturating_add(1);
                }
                if in_ident {
                    ident_has_payload = true;
                }
                continue;
            }
            if let Some(close_tok) = comment_close {
                if tok == close_tok {
                    comment_close = None;
                    out.push(tok);
                } else if let DcShorthand::Long(child_id) = tok
                    && !visiting.contains(&child_id)
                    && let Some(child_tokens) = lookup(child_id)
                    && Self::is_bare_payload_value_node(child_tokens)
                {
                    visiting.insert(child_id);
                    let expanded_child =
                        Self::expand_bare_payload_with_lookup_inner(
                            child_tokens,
                            lookup,
                            visiting,
                        );
                    visiting.remove(&child_id);
                    Self::push_re_escaped_for_frame(
                        &mut out,
                        &expanded_child,
                        close_tok,
                        false,
                    );
                } else {
                    out.push(tok);
                }
                i = i.saturating_add(1);
                continue;
            }
            if in_ident {
                if tok == sh_ident_close {
                    in_ident = false;
                    ident_has_type = false;
                    ident_has_payload = false;
                    out.push(tok);
                } else if let DcShorthand::Long(child_id) = tok
                    && !visiting.contains(&child_id)
                    && let Some(child_tokens) = lookup(child_id)
                    && Self::is_bare_payload_value_node(child_tokens)
                {
                    visiting.insert(child_id);
                    let expanded_child =
                        Self::expand_bare_payload_with_lookup_inner(
                            child_tokens,
                            lookup,
                            visiting,
                        );
                    visiting.remove(&child_id);
                    Self::push_re_escaped_for_frame(
                        &mut out,
                        &expanded_child,
                        sh_ident_close,
                        !ident_has_type && !ident_has_payload,
                    );
                    ident_has_payload = true;
                } else {
                    out.push(tok);
                    ident_has_payload = true;
                }
                i = i.saturating_add(1);
                continue;
            }
            if in_lit {
                if tok == sh_lit_close {
                    in_lit = false;
                    lit_is_atom_dc = false;
                    out.push(tok);
                } else if !lit_is_atom_dc
                    && let DcShorthand::Long(child_id) = tok
                    && !matches!(
                        out.last().copied(),
                        Some(t) if t == sh_atom || t == sh_type_atom_dc
                    )
                    && !visiting.contains(&child_id)
                    && let Some(child_tokens) = lookup(child_id)
                    && Self::is_bare_payload_value_node(child_tokens)
                {
                    visiting.insert(child_id);
                    let expanded_child =
                        Self::expand_bare_payload_with_lookup_inner(
                            child_tokens,
                            lookup,
                            visiting,
                        );
                    visiting.remove(&child_id);
                    Self::push_re_escaped_for_frame(
                        &mut out,
                        &expanded_child,
                        sh_lit_close,
                        false,
                    );
                } else {
                    // Note on historical commit range `0c62a50a4`..`8853f856e`
                    // (2026-11-21, nodes `l8589994095`..`l8589995915`, repaired
                    // in the next commit `fe9d129bf` at `l8589997484`):
                    // `0c62a50a4` interned the trailing `[Dc 260, Dc 261]` of
                    // `dc:260` (`260 262 640 263 260 261`) into `l8589994151`,
                    // leaving `260 262 640 263 l8589994151` unclosed. Because
                    // `0c62a50a4` failed its asset-bundle journal check and
                    // `8853f856e` genuinely failed `Dc 2608` compilation at
                    // `l8589995915`, we intentionally do NOT synthesize a
                    // missing `Dc 261` closer here so historical pin replay at
                    // `l8589995915` authentically preserves its contemporary
                    // failure rather than performing an ahistoric repair.
                    out.push(tok);
                }
                i = i.saturating_add(1);
                continue;
            }

            if tok == sh_cmt_inline || tok == sh_cmt_nl {
                comment_close = Some(sh_cmt_close);
                out.push(tok);
            } else if tok == sh_blk_inline || tok == sh_blk_nl {
                comment_close = Some(sh_blk_close);
                out.push(tok);
            } else if tok == sh_ident_open {
                out.push(tok);
                in_ident = true;
                ident_has_type = false;
                ident_has_payload = false;
                if let Some(end_idx) = find_closed_delimited_span(
                    tokens,
                    i,
                    sh_ident_close,
                    sh_escape,
                ) {
                    if let Some(&fmt_tok) = tokens.get(i.saturating_add(1))
                        && matches!(fmt_tok, DcShorthand::Format(_))
                        && i.saturating_add(2) < end_idx
                    {
                        out.push(fmt_tok);
                        ident_has_type = true;
                        i = i.saturating_add(2);
                        continue;
                    } else if tokens.get(i.saturating_add(1))
                        == Some(&sh(DC_BEGIN_TYPE_DEF))
                        && let Some(type_end) = Self::find_matching_type_def_end(
                            tokens,
                            i.saturating_add(1),
                            end_idx,
                        )
                        && type_end.saturating_add(1) < end_idx
                        && let Some(type_slice) =
                            tokens.get(i.saturating_add(1)..=type_end)
                    {
                        out.extend_from_slice(type_slice);
                        ident_has_type = true;
                        i = type_end.saturating_add(1);
                        continue;
                    }
                }
            } else if tok == sh_lit_open {
                let is_routine_lit = tokens.get(i.saturating_add(1))
                    == Some(&sh(DC_BEGIN_TYPE_DEF))
                    && tokens.get(i.saturating_add(2))
                        == Some(&sh(DC_TYPE_ROUTINE));
                out.push(tok);
                if !is_routine_lit {
                    in_lit = true;
                    lit_is_atom_dc = Self::is_atom_dc_literal_header(tokens, i);
                    if !lit_is_atom_dc
                        && tokens.get(i.saturating_add(1))
                            == Some(&sh(DC_BEGIN_TYPE_DEF))
                        && let Some(end_idx) = find_closed_delimited_span(
                            tokens,
                            i,
                            sh_lit_close,
                            sh_escape,
                        )
                        && let Some(type_end) = Self::find_matching_type_def_end(
                            tokens,
                            i.saturating_add(1),
                            end_idx,
                        )
                        && let Some(type_slice) =
                            tokens.get(i.saturating_add(1)..=type_end)
                    {
                        out.extend_from_slice(type_slice);
                        i = type_end.saturating_add(1);
                        continue;
                    }
                }
            } else if let DcShorthand::Long(child_id) = tok
                && out.last().copied() != Some(sh_atom)
                && !visiting.contains(&child_id)
                && let Some(child_tokens) = lookup(child_id)
                && (Self::is_closed_string_literal_node(child_tokens)
                    || Self::is_closed_comment_node(child_tokens)
                    || Self::is_closed_identifier_node(child_tokens)
                    || Self::is_legacy_unicode_run_node(child_tokens))
            {
                visiting.insert(child_id);
                let expanded_child =
                    Self::expand_interned_nodes_with_lookup_inner(
                        child_tokens,
                        lookup,
                        visiting,
                    );
                visiting.remove(&child_id);
                out.extend(expanded_child);
            } else {
                out.push(tok);
            }
            i = i.saturating_add(1);
        }
        out
    }

    /// Expands interned `[string]` (`Dc 260 .. Dc 261`), comment
    /// (`Dc 246/247..248`, `Dc 249/250..251`), identifier (`Dc 270..271`), and
    /// legacy pre-cleanup pure-Unicode run nodes back into inline Dc tokens.
    #[must_use]
    pub fn expand_interned_string_nodes(
        &self,
        tokens: &[DcShorthand],
    ) -> Vec<DcShorthand> {
        Self::expand_interned_nodes_with_lookup(tokens, &|child_id| {
            self.get_active_node(child_id).map(|n| n.tokens.as_slice())
        })
    }

    /// Returns `true` if `raw_tokens` (after expanding interned `[string]`
    /// nodes and skipping leading single-line comment frames) begins with a
    /// StageL 3 module or top-level declaration Token Dc.
    #[must_use]
    pub fn tokens_are_stagel_item_or_module(
        &self,
        raw_tokens: &[DcShorthand],
    ) -> bool {
        let expanded = self.expand_interned_string_nodes(raw_tokens);
        let mut chars = Vec::with_capacity(expanded.len());
        for tok in expanded {
            let Ok(gid) = tok.to_global_id() else {
                return false;
            };
            chars.push(DcChar::from_u128(gid));
        }
        let stripped = crate::stagel3::dc_tokens::strip_comment_frames(&chars);
        let Some(mut first) = stripped.first().copied() else {
            return false;
        };
        if self.token_fills_canonical_or_equiv_role(
            first.to_u128(),
            crate::syntax::DcRole::StageLInternalItem,
        ) {
            let Some(second) = stripped.get(1).copied() else {
                return false;
            };
            first = second;
        }
        let u = first.to_u128();
        self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginModule,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginStagerModule,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginRoutineDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginRoutine,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginPositionalStructDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::DeclareBrandType,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginNamedStructDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::BeginEnumDecl,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::DeclarePub,
        ) || self.token_fills_canonical_or_equiv_role(
            u,
            crate::syntax::DcRole::DeclareConst,
        )
    }

    pub(crate) fn token_fills_canonical_or_equiv_role(
        &self,
        token: u128,
        role: crate::syntax::DcRole,
    ) -> bool {
        if role.matches_canonical(token) {
            return true;
        }
        let eq_verb = sh(crate::dc::DC_IS_EQUAL_TO);
        let start = DcShorthand::from_global_id(token);
        let mut visited = HashSet::new();
        visited.insert(start);
        let mut stack = vec![start];
        while let Some(cur) = stack.pop() {
            if let Some(objs) =
                self.direct_objects_by_verb_subj.get(&(eq_verb, cur))
            {
                for &partner in objs {
                    if visited.insert(partner) {
                        if partner
                            .to_global_id()
                            .is_ok_and(|gid| role.matches_canonical(gid))
                        {
                            return true;
                        }
                        stack.push(partner);
                    }
                }
            }
            if let Some(subjs) =
                self.direct_subjects_by_verb_obj.get(&(eq_verb, cur))
            {
                for &partner in subjs {
                    if visited.insert(partner) {
                        if partner
                            .to_global_id()
                            .is_ok_and(|gid| role.matches_canonical(gid))
                        {
                            return true;
                        }
                        stack.push(partner);
                    }
                }
            }
        }
        false
    }

    /// Resolves `subj` (`DcShorthand::Long`, `Short`, or `Format`) to its active StageL 3
    /// Token-Dc decomposition (`(value_node_id, expanded_dc_chars)`) in this snapshot via
    /// `Dc 611 "Canonical decomposition"`, `Dc 571 "Decomposition"`, or
    /// `Dc 614 "Semantic decomposition"`.
    ///
    /// # Errors
    /// Returns an error if `subj` or its StageL decomposition target node was retracted in this
    /// snapshot (`Dc 592 "Retracts"`), references an unsupported graph block, or exceeds the
    /// pinned System graph snapshot (`Dc 641`).
    pub fn resolve_stagel_decomposition_tokens(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<(u128, Vec<DcChar>)>> {
        if let DcShorthand::Long(subj_id) = subj {
            if let Some(block_desc) =
                ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                    subj_id,
                )
            {
                bail!(
                    "Graph StageL entity {subj} references unsupported graph block ({block_desc})"
                );
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && subj_id > pin_id
            {
                bail!(
                    "Graph StageL entity {subj} exceeds pinned System graph snapshot l{pin_id}"
                );
            }
            if self.retracted_by(subj_id).is_some() {
                bail!(
                    "Graph StageL entity {subj} was retracted in the active System graph snapshot"
                );
            }
        }

        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if !self
                    .get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                {
                    continue;
                }
                if let DcShorthand::Long(node_id) = entry.value {
                    if let Some(block_desc) =
                        ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                            node_id,
                        )
                    {
                        bail!(
                            "Graph StageL item {subj} target l{node_id} references unsupported graph block ({block_desc})"
                        );
                    }
                    if let Some(pin_id) = self.system_block_most_recent_node_id
                        && node_id > pin_id
                    {
                        bail!(
                            "Graph StageL item {subj} target l{node_id} exceeds pinned System graph snapshot l{pin_id}"
                        );
                    }
                    if let Some(node) = self.get_active_node(node_id) {
                        if let Some(pin_id) =
                            self.system_block_most_recent_node_id
                            && node.id > pin_id
                        {
                            bail!(
                                "Graph StageL item {subj} target l{} exceeds pinned System graph snapshot l{pin_id}",
                                node.id
                            );
                        }
                        if self.tokens_are_stagel_item_or_module(&node.tokens) {
                            let expanded =
                                self.expand_interned_string_nodes(&node.tokens);
                            let mut dc_chars =
                                Vec::with_capacity(expanded.len());
                            for tok in expanded {
                                let gid = tok.to_global_id().with_context(
                                    || {
                                        format!(
                                            "Invalid DcShorthand token {tok} inside StageL decomposition l{}",
                                            node.id
                                        )
                                    },
                                )?;
                                dc_chars.push(DcChar::from_u128(gid));
                            }
                            return Ok(Some((node.id, dc_chars)));
                        }
                    } else if self.retracted_by(node_id).is_some() {
                        bail!(
                            "Graph StageL item {subj} target node l{node_id} was retracted in the active System graph snapshot"
                        );
                    }
                }
            }
        }

        if let DcShorthand::Long(subj_id) = subj
            && let Some(node) = self.get_active_node(subj_id)
            && self.tokens_are_stagel_item_or_module(&node.tokens)
        {
            let expanded = self.expand_interned_string_nodes(&node.tokens);
            let mut dc_chars = Vec::with_capacity(expanded.len());
            for tok in expanded {
                let gid = tok.to_global_id().with_context(|| {
                    format!(
                        "Invalid DcShorthand token {tok} inside StageL value node l{}",
                        node.id
                    )
                })?;
                dc_chars.push(DcChar::from_u128(gid));
            }
            return Ok(Some((node.id, dc_chars)));
        }

        if let Some(stmt_ids) = self.subject_all_stmt_ids.get(&subj) {
            for &stmt_id in stmt_ids {
                let Some(stmt_node) = self.get_node(stmt_id) else {
                    continue;
                };
                let Some((verb, _, obj)) =
                    parse_statement_tokens(&stmt_node.tokens)
                else {
                    continue;
                };
                if verb == sh(DC_HAS_A)
                    && (obj == sh(DC_CANONICAL_DECOMPOSITION)
                        || obj == sh(DC_DECOMPOSITION)
                        || obj == sh(DC_SEMANTIC_DECOMPOSITION))
                    && !self.has_any_context_qualifier(stmt_id)
                    && let Some(has_vals) =
                        self.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(has_val_id, val_tok) in has_vals {
                        if let DcShorthand::Long(target_id) = val_tok {
                            let is_stagel_target =
                                self.get_node(target_id).is_some_and(|n| {
                                    self.tokens_are_stagel_item_or_module(
                                        &n.tokens,
                                    )
                                });
                            if is_stagel_target
                                && (self.retracted_by(stmt_id).is_some()
                                    || self.retracted_by(has_val_id).is_some()
                                    || self.retracted_by(target_id).is_some()
                                    || self.inactive_ids.contains(&stmt_id)
                                    || self.inactive_ids.contains(&has_val_id)
                                    || self.inactive_ids.contains(&target_id))
                            {
                                bail!(
                                    "Graph StageL item {subj} (or target node l{target_id}) was retracted in the active System graph snapshot"
                                );
                            }
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Returns `true` when `tok`'s character class (`GeneralCategory` in the graph)
    /// is a non-Unicode Collective Toolbox document control character (`"!C*"`, such
    /// as `"!Cx"`), distinguishing computable document/routine/WASM controls from
    /// static Unicode characters and ASCII/Unicode `Cc`/`Cn` controls.
    #[must_use]
    pub fn token_has_non_unicode_control_class(&self, tok: DcShorthand) -> bool {
        match tok {
            DcShorthand::Unicode(cp) => {
                ctb_formats_unicode::general_category_code(cp).starts_with("!C")
            }
            DcShorthand::Local(_) => false,
            DcShorthand::Short(_)
            | DcShorthand::Format(_)
            | DcShorthand::Long(_) => {
                let objs = self.get_direct_objects(sh(DC_IS_INSTANCE_OF), tok);
                for &obj in objs {
                    if let DcShorthand::Long(seed_id) = obj
                        && let Some(SeedEntityKey::GeneralCategory(code)) =
                            self.get_seed_entity(seed_id)
                    {
                        return code.starts_with("!C");
                    }
                }
                matches!(tok, DcShorthand::Format(_) | DcShorthand::Long(_))
            }
        }
    }

    /// Resolves `subj` to its active uncontextualized decomposition tokens
    /// `(value_node_id, expanded_dc_chars)` iff `subj` is a standalone computable
    /// Dc document / template character:
    /// 1. `subj` is live and has no `Dc 594 "Syntax rule"` operand pattern,
    /// 2. `subj` owns an active uncontextualized `Long` decomposition value node
    ///    (`Dc 611`, `Dc 571`, or `Dc 614`) with non-empty data content,
    /// 3. 1-layer-deep expansion contains at least one `"!C"` document control character, and
    /// 4. the decomposition is neither a `.WASM` definition/helper nor a StageL/StageR item/module.
    ///
    /// # Errors
    /// Returns an error if `subj` or any decomposition token fails global-ID validation.
    pub fn resolve_computable_dc_document_decomposition_tokens(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<(u128, Vec<DcChar>)>> {
        if let DcShorthand::Long(subj_id) = subj {
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && subj_id > pin_id
            {
                return Ok(None);
            }
            if !self.is_node_active(subj_id) {
                return Ok(None);
            }
        }
        if self.get_syntax_rule_tokens(subj).is_some() {
            return Ok(None);
        }
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if !self
                    .get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                {
                    continue;
                }
                let DcShorthand::Long(node_id) = entry.value else {
                    continue;
                };
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && node_id > pin_id
                {
                    continue;
                }
                let Some(node) = self.get_active_node(node_id) else {
                    continue;
                };
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && node.id > pin_id
                {
                    continue;
                }
                if node.tokens.is_empty()
                    || self.tokens_are_wasm_helper_or_definition(&node.tokens)
                    || self.tokens_are_stagel_item_or_module(&node.tokens)
                {
                    continue;
                }
                let expanded = self.expand_interned_string_nodes(&node.tokens);
                if !expanded
                    .iter()
                    .any(|&t| self.token_has_non_unicode_control_class(t))
                {
                    continue;
                }
                let mut dc_chars = Vec::with_capacity(expanded.len());
                for tok in expanded {
                    let gid = tok.to_global_id().with_context(|| {
                        format!(
                            "Invalid DcShorthand token {tok} inside computable Dc document l{}",
                            node.id
                        )
                    })?;
                    dc_chars.push(DcChar::from_u128(gid));
                }
                return Ok(Some((node.id, dc_chars)));
            }
        }
        Ok(None)
    }

    /// Discovers all live StageL 3 and StageR 3 items/modules in this snapshot using
    /// the universal 2-pass character-class + 1-layer decomposition scan
    /// (`(subject, subject_gid, value_node_id, expanded_dc_chars)`), sorted by
    /// ascending `subject_gid`.
    ///
    /// # Errors
    /// Returns an error if any live StageL/StageR item fails shorthand resolution.
    pub fn discover_all_computable_stagel_items(
        &self,
    ) -> Result<Vec<(DcShorthand, u128, u128, Vec<DcChar>)>> {
        let mut decomp_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
        for (&(subj, prop, val_tok), &(has_a_id, has_val_id)) in
            &self.active_multi_props
        {
            if prop != sh(DC_CANONICAL_DECOMPOSITION)
                && prop != sh(DC_DECOMPOSITION)
                && prop != sh(DC_SEMANTIC_DECOMPOSITION)
            {
                continue;
            }
            if !matches!(val_tok, DcShorthand::Long(_)) {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && (has_a_id > pin_id || has_val_id > pin_id)
            {
                continue;
            }
            if let DcShorthand::Long(nid) = subj {
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && nid > pin_id
                {
                    continue;
                }
                if !self.is_node_active(nid) {
                    continue;
                }
            }
            decomp_subjects.insert(subj);
        }

        let mut items = Vec::new();
        for subj in decomp_subjects {
            let Some((val_node_id, dc_chars)) =
                self.resolve_stagel_decomposition_tokens(subj)?
            else {
                continue;
            };
            let has_doc_control = dc_chars.iter().any(|&ch| {
                self.token_has_non_unicode_control_class(
                    DcShorthand::from_global_id(ch.to_u128()),
                )
            });
            if !has_doc_control {
                continue;
            }
            items.push((subj, subj.to_global_id()?, val_node_id, dc_chars));
        }
        items.sort_by_key(|&(_, gid, _, _)| gid);
        Ok(items)
    }

    /// Resolves all active `pub` StageL symbols exported in `ns_segments` (`f229` `"File path"`
    /// context on `Dc 574 "Programmatic identifier"`), returning a deterministic map of
    /// `export_name -> Vec<subject_dc_shorthand>` (supporting fixed-arity parameter-type
    /// routine overloads and typed constant overloads within the same namespace).
    pub fn resolve_stagel_namespace_exports(
        &self,
        ns_segments: &[String],
    ) -> Result<BTreeMap<String, Vec<DcShorthand>>> {
        let expected_fp_chars =
            crate::stagel3::dc_tokens::encode_filepath_dc_tokens(ns_segments)?;
        let expected_fp_shorthands: Vec<DcShorthand> = expected_fp_chars
            .iter()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
        let mut exports: BTreeMap<String, Vec<DcShorthand>> = BTreeMap::new();

        for (&(subj, prop), &(has_a_id, _, val_tok)) in
            &self.active_single_props
        {
            if prop != sh_prog_ident {
                continue;
            }
            let ctx_objs =
                self.get_direct_objects(sh_in_ctx, DcShorthand::Long(has_a_id));
            let matches_ns = ctx_objs.iter().any(|&ctx_obj| {
                let DcShorthand::Long(ctx_id) = ctx_obj else {
                    return false;
                };
                self.get_active_node(ctx_id).is_some_and(|ctx_node| {
                    let expanded =
                        self.expand_interned_string_nodes(&ctx_node.tokens);
                    if expanded == expected_fp_shorthands {
                        return true;
                    }
                    if expanded.first().copied()
                        == Some(sh(crate::dc::DC_BEGIN_FORMAT_REPRESENTATION))
                    {
                        let mut dc_chars = Vec::with_capacity(expanded.len());
                        for tok in expanded {
                            let Ok(gid) = tok.to_global_id() else {
                                return false;
                            };
                            dc_chars.push(DcChar::from_u128(gid));
                        }
                        return crate::stagel3::dc_tokens::decode_filepath_dc_tokens(
                            &dc_chars,
                        )
                        .is_ok_and(|segs| segs == ns_segments);
                    }
                    false
                })
            });
            if !matches_ns {
                continue;
            }
            if let DcShorthand::Long(subj_id) = subj {
                if let Some(block_desc) =
                    ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                        subj_id,
                    )
                {
                    bail!(
                        "StageL export subject {subj} in namespace '{}' references unsupported graph block ({block_desc})",
                        ns_segments.join("/")
                    );
                }
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && subj_id > pin_id
                {
                    bail!(
                        "StageL export subject {subj} in namespace '{}' exceeds pinned System graph snapshot l{pin_id}",
                        ns_segments.join("/")
                    );
                }
            }
            let DcShorthand::Long(str_id) = val_tok else {
                continue;
            };
            let Some(ident_name) = self.string_by_node_id.get(&str_id) else {
                continue;
            };
            let list = exports.entry(ident_name.clone()).or_default();
            if !list.contains(&subj) {
                list.push(subj);
            }
        }

        for list in exports.values_mut() {
            list.sort();
        }

        Ok(exports)
    }

    /// Finds all active `Dc 1963` (or legacy `f229`) module-path context node IDs
    /// matching `ns_segments`.
    pub fn find_stagel_filepath_context_ids(
        &self,
        ns_segments: &[String],
    ) -> Result<Vec<u128>> {
        let expected_fp_chars =
            crate::stagel3::dc_tokens::encode_filepath_dc_tokens(ns_segments)?;
        let expected_fp_shorthands: Vec<DcShorthand> = expected_fp_chars
            .iter()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
        let mut out = Vec::new();
        for (&(_subj, prop), &(has_a_id, _, _)) in &self.active_single_props {
            if prop != sh_prog_ident {
                continue;
            }
            for &ctx_obj in
                self.get_direct_objects(sh_in_ctx, DcShorthand::Long(has_a_id))
            {
                let DcShorthand::Long(ctx_id) = ctx_obj else {
                    continue;
                };
                if out.contains(&ctx_id) {
                    continue;
                }
                let matches =
                    self.get_active_node(ctx_id).is_some_and(|ctx_node| {
                        let expanded =
                            self.expand_interned_string_nodes(&ctx_node.tokens);
                        if expanded == expected_fp_shorthands {
                            return true;
                        }
                        if expanded.first().copied()
                            == Some(sh(
                                crate::dc::DC_BEGIN_FORMAT_REPRESENTATION,
                            ))
                        {
                            let mut dc_chars =
                                Vec::with_capacity(expanded.len());
                            for tok in expanded {
                                let Ok(gid) = tok.to_global_id() else {
                                    return false;
                                };
                                dc_chars.push(DcChar::from_u128(gid));
                            }
                            return crate::stagel3::dc_tokens::decode_filepath_dc_tokens(
                                &dc_chars,
                            )
                            .is_ok_and(|segs| segs == ns_segments);
                        }
                        false
                    });
                if matches {
                    out.push(ctx_id);
                }
            }
        }
        out.sort_unstable();
        Ok(out)
    }

    fn is_module_path_context_node_raw(&self, ctx_id: u128) -> bool {
        let Some(ctx_node) = self.get_active_node(ctx_id) else {
            return false;
        };
        let toks = &ctx_node.tokens;
        let mut idx = 0usize;
        while let Some(&tok) = toks.get(idx) {
            let is_comment_open = tok == sh(DC_BEGIN_SINGLE_LINE_COMMENT)
                || tok == sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE)
                || tok == sh(DC_BEGIN_BLOCK_COMMENT)
                || tok == sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE);
            if !is_comment_open {
                break;
            }
            let close = if tok == sh(DC_BEGIN_SINGLE_LINE_COMMENT)
                || tok == sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE)
            {
                sh(DC_END_SINGLE_LINE_COMMENT)
            } else {
                sh(DC_END_BLOCK_COMMENT)
            };
            let Some(end_idx) =
                find_closed_delimited_span(toks, idx, close, sh(DC_ESCAPE))
            else {
                return false;
            };
            idx = end_idx.saturating_add(1);
        }
        let Some(&first) = toks.get(idx) else {
            return false;
        };
        if first == sh(crate::dc::DC_EM3_MODULE_PATH) {
            return true;
        }
        first == sh(crate::dc::DC_BEGIN_FORMAT_REPRESENTATION)
            && toks.get(idx.saturating_add(1)).copied()
                == ctb_utilities::format_id::FormatId::FilePath
                    .dc_char()
                    .map(sh)
    }

    /// Resolves `subj`'s declaring module context node ID (`(ctx_id, is_pub_ctx)` via
    /// `Dc 646 "In context of"` on `Dc 574` for `pub` exports, or `Dc 598 "Is associated with"`
    /// for module-private items) without reading or decoding any `Dc 574` or `Dc 1963` string nodes.
    pub fn resolve_stagel_entity_context_id(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<(u128, bool)>> {
        if let DcShorthand::Long(subj_id) = subj {
            if let Some(block_desc) =
                ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                    subj_id,
                )
            {
                bail!(
                    "Graph StageL entity {subj} references unsupported graph block ({block_desc})"
                );
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && subj_id > pin_id
            {
                bail!(
                    "Graph StageL entity {subj} exceeds pinned System graph snapshot l{pin_id}"
                );
            }
        }
        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
        if let Some(&(has_a_id, _, _)) =
            self.active_single_props.get(&(subj, sh_prog_ident))
        {
            for &ctx_obj in
                self.get_direct_objects(sh_in_ctx, DcShorthand::Long(has_a_id))
            {
                if let DcShorthand::Long(ctx_id) = ctx_obj
                    && self.is_module_path_context_node_raw(ctx_id)
                {
                    return Ok(Some((ctx_id, true)));
                }
            }
        }
        if matches!(subj, DcShorthand::Long(_)) {
            let sh_assoc = sh(DC_IS_ASSOCIATED_WITH);
            for &assoc_obj in self.get_direct_objects(sh_assoc, subj) {
                if let DcShorthand::Long(ctx_id) = assoc_obj
                    && self.is_module_path_context_node_raw(ctx_id)
                {
                    return Ok(Some((ctx_id, false)));
                }
            }
        }
        Ok(None)
    }

    /// Resolves the declared PSR-4 StageL/StageR namespace segments (`f229` `"File path"`
    /// context on `Dc 574 "Programmatic identifier"`) for an exported StageL/StageR entity
    /// `subj`, returning `Ok(None)` when `subj` has no `FilePath`-contextualized programmatic
    /// identifier in the active snapshot.
    pub fn resolve_stagel_entity_namespace(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<Vec<String>>> {
        if let DcShorthand::Long(subj_id) = subj {
            if let Some(block_desc) =
                ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(
                    subj_id,
                )
            {
                bail!(
                    "Graph StageL entity {subj} references unsupported graph block ({block_desc})"
                );
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && subj_id > pin_id
            {
                bail!(
                    "Graph StageL entity {subj} exceeds pinned System graph snapshot l{pin_id}"
                );
            }
        }
        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
        let Some(&(has_a_id, _, _)) =
            self.active_single_props.get(&(subj, sh_prog_ident))
        else {
            return Ok(None);
        };
        let ctx_objs =
            self.get_direct_objects(sh_in_ctx, DcShorthand::Long(has_a_id));
        for &ctx_obj in ctx_objs {
            let DcShorthand::Long(ctx_id) = ctx_obj else {
                continue;
            };
            let Some(ctx_node) = self.get_active_node(ctx_id) else {
                continue;
            };
            let expanded = self.expand_interned_string_nodes(&ctx_node.tokens);
            let mut dc_chars = Vec::with_capacity(expanded.len());
            let mut all_valid = true;
            for tok in expanded {
                if let Ok(gid) = tok.to_global_id() {
                    dc_chars.push(DcChar::from_u128(gid));
                } else {
                    all_valid = false;
                    break;
                }
            }
            if all_valid
                && let Ok(segs) =
                    crate::stagel3::dc_tokens::decode_filepath_dc_tokens(
                        &dc_chars,
                    )
            {
                return Ok(Some(segs));
            }
        }
        Ok(None)
    }

    /// Returns `true` when `subj` has an active `(Dc 2737 "Is a member of", subj, Dc 2006)`
    /// statement classifying it as a StageL-internal programmatic item.
    #[must_use]
    pub fn is_stagel_internal_item(&self, subj: DcShorthand) -> bool {
        self.get_direct_objects(sh(DC_IS_MEMBER_OF), subj)
            .contains(&sh(DC_STAGE_L_INTERNAL_ITEM))
    }

    /// Resolves decoupled non-executable metadata (`is_pub`, `stagel_internal`, `Dc 574` name,
    /// home namespace via `Dc 646` or `Dc 598`, `Dc 573` description, and `Dc 1942` test suite tokens)
    /// attached to a StageL/StageR routine entity or direct `Dc 2240..2241` value node `subj`.
    pub fn resolve_stagel_routine_metadata(
        &self,
        subj: DcShorthand,
    ) -> Result<StagelRoutineGraphMeta> {
        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_desc = sh(DC_DESCRIPTION);
        let sh_assoc = sh(DC_IS_ASSOCIATED_WITH);
        let sh_suite = sh(DC_ROUTINE_TEST_SUITE);
        let sh_in_ctx = sh(DC_IN_CONTEXT_OF);
        let stagel_internal = self.is_stagel_internal_item(subj);

        let exported_ns = self.resolve_stagel_entity_namespace(subj)?;
        let is_direct_value_node = match subj {
            DcShorthand::Long(id) => !self.entity_class_by_id.contains_key(&id),
            _ => false,
        };
        let is_pub =
            matches!(subj, DcShorthand::Short(_) | DcShorthand::Format(_))
                || exported_ns.is_some()
                || is_direct_value_node;

        let name = self
            .active_single_props
            .get(&(subj, sh_prog_ident))
            .and_then(|&(_, _, val_tok)| match val_tok {
                DcShorthand::Long(str_id) => {
                    self.string_by_node_id.get(&str_id).cloned()
                }
                _ => None,
            });

        let home_namespace = if let Some(ns) = exported_ns {
            Some(ns)
        } else {
            let mut found_ns = None;
            for &assoc_obj in self.get_direct_objects(sh_assoc, subj) {
                let DcShorthand::Long(ctx_id) = assoc_obj else {
                    continue;
                };
                let Some(ctx_node) = self.get_active_node(ctx_id) else {
                    continue;
                };
                let expanded =
                    self.expand_interned_string_nodes(&ctx_node.tokens);
                let mut dc_chars = Vec::with_capacity(expanded.len());
                let mut all_valid = true;
                for tok in expanded {
                    if let Ok(gid) = tok.to_global_id() {
                        dc_chars.push(DcChar::from_u128(gid));
                    } else {
                        all_valid = false;
                        break;
                    }
                }
                if all_valid
                    && let Ok(segs) =
                        crate::stagel3::dc_tokens::decode_filepath_dc_tokens(
                            &dc_chars,
                        )
                {
                    found_ns = Some(segs);
                    break;
                }
            }
            found_ns
        };

        let description = if matches!(subj, DcShorthand::Long(_)) {
            self.active_single_props.get(&(subj, sh_desc)).and_then(
                |&(_, _, val_tok)| match val_tok {
                    DcShorthand::Long(str_id) => {
                        self.string_by_node_id.get(&str_id).cloned()
                    }
                    _ => None,
                },
            )
        } else {
            None
        };

        let mut test_suite_tokens = None;
        for entry in self.get_multi_properties(subj, sh_suite) {
            if !self
                .get_direct_objects(
                    sh_in_ctx,
                    DcShorthand::Long(entry.has_a_id),
                )
                .is_empty()
            {
                continue;
            }
            if let DcShorthand::Long(node_id) = entry.value {
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && node_id > pin_id
                {
                    continue;
                }
                if let Some(node) = self.get_active_node(node_id) {
                    let expanded =
                        self.expand_interned_string_nodes(&node.tokens);
                    let mut dc_chars = Vec::with_capacity(expanded.len());
                    for tok in expanded {
                        let gid = tok.to_global_id().with_context(|| {
                            format!(
                                "Invalid DcShorthand token {tok} inside routine test suite l{}",
                                node.id
                            )
                        })?;
                        dc_chars.push(DcChar::from_u128(gid));
                    }
                    test_suite_tokens = Some(dc_chars);
                    break;
                }
            }
        }

        Ok(StagelRoutineGraphMeta {
            is_pub,
            stagel_internal,
            name,
            home_namespace,
            description,
            test_suite_tokens,
        })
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
    use crate::dc::{
        DC_APPROXIMATE_DECOMPOSITION, DC_BEGIN_GRAPH_NODE_DEFINITION,
        DC_CANONICAL_COMBINING_CLASS, DC_CANONICAL_DECOMPOSITION,
        DC_CASE_MAPPING_PARTNER, DC_COMPATIBILITY_DECOMPOSITION,
        DC_DESCRIPTION, DC_END_GRAPH_NODE_DEFINITION, DC_INFORMAL_ALIAS,
        DC_IS_CLOSING_DELIMITER_FOR, DC_IS_DEPRECATED, DC_IS_SUBTYPE_OF,
        DC_RANGE, DC_SEMANTIC_DECOMPOSITION,
    };
    use crate::dc_def::{BidiClass, DcDefn, GeneralCategory};
    use crate::graph_ledger::{
        encode_integer_value_tokens, encode_nodes_to_ctbnbdl_bytes,
        encode_statement_tokens, encode_string_value_tokens,
        update_ledger_in_memory,
    };
    use crate::syntax::parse_dc_syntax;
    use ctb_utilities::format_id::DC_FILE_EXTENSION;
    use std::collections::BTreeSet;

    fn make_test_defn(short_id: usize, name: &str, desc: &str) -> DcDefn {
        DcDefn {
            dc_id: 1_114_112 + u128::try_from(short_id).unwrap(),
            short_id: Some(short_id),
            ident: Some(format!("DC_TEST_{short_id}")),
            stable_ident: false,
            title: None,
            name: name.to_string(),
            category: "semantic".to_string(),
            combining_class: 0,
            bidi_class: BidiClass::BN,
            casing_partner: None,
            general_category: GeneralCategory::NonUnicodeControl,
            script: ".Semantic".to_string(),
            is_deprecated: false,
            is_deterministic: false,
            decompositions: Vec::new(),
            aliases: vec!["alias-one".to_string()],
            formal_aliases: Vec::new(),
            cross_references: Vec::new(),
            annotations: Vec::new(),
            implies: vec!["571".to_string()],
            based_on: Vec::new(),
            os_associations: Vec::new(),
            magic_names: Vec::new(),
            syntax: Some(parse_dc_syntax(":~ [value]").unwrap()),
            closes: None,
            description: desc.to_string(),
            format: None,
            source_file: "test.csv".to_string(),
            line_number: 2,
        }
    }


    #[crate::ctb_test]
    fn test_expand_interned_nodes_expands_comments_identifiers_and_blocks_literals_atoms_cycles()
    -> Result<()> {
        let str_id = SYSTEM_REGION_START;
        let sl_cmt_id = SYSTEM_REGION_START + 1;
        let blk_cmt_id = SYSTEM_REGION_START + 2;
        let ident_id = SYSTEM_REGION_START + 3;
        let cyc_id = SYSTEM_REGION_START + 4;

        let nodes = vec![
            LedgerNode {
                id: str_id,
                tokens: vec![
                    sh(DC_BEGIN_LITERAL),
                    DcShorthand::Unicode(0x61),
                    sh(DC_END_LITERAL),
                ],
                comment: "\"a\"".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: sl_cmt_id,
                tokens: vec![
                    sh(DC_BEGIN_SINGLE_LINE_COMMENT),
                    DcShorthand::Unicode(0x63),
                    sh(DC_END_SINGLE_LINE_COMMENT),
                ],
                comment: "// c".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: blk_cmt_id,
                tokens: vec![
                    sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE),
                    DcShorthand::Unicode(0x62),
                    sh(DC_END_BLOCK_COMMENT),
                ],
                comment: "/* b */".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: ident_id,
                tokens: vec![
                    sh(DC_BEGIN_IDENTIFIER),
                    DcShorthand::Unicode(0x78),
                    sh(DC_END_IDENTIFIER),
                ],
                comment: "x".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: cyc_id,
                tokens: vec![
                    sh(DC_BEGIN_IDENTIFIER),
                    DcShorthand::Long(cyc_id),
                    sh(DC_END_IDENTIFIER),
                ],
                comment: "cycle".to_string(),
                created_ns: None,
            },
        ];

        let idx = SeedGraphIndex::from_nodes(nodes);
        let input = vec![
            DcShorthand::Long(sl_cmt_id),
            DcShorthand::Long(blk_cmt_id),
            DcShorthand::Long(ident_id),
            sh(DC_TYPE_ATOM_DC),
            DcShorthand::Long(ident_id),
            sh(DC_EVALUATE_VALUE_AS_ATOM),
            DcShorthand::Long(sl_cmt_id),
            sh(DC_ESCAPE),
            DcShorthand::Long(str_id),
            sh(DC_BEGIN_LITERAL),
            sh(DC_TYPE_ATOM_DC),
            DcShorthand::Long(ident_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_LITERAL),
            DcShorthand::Long(ident_id),
            DcShorthand::Long(sl_cmt_id),
            DcShorthand::Long(str_id),
            sh(DC_END_LITERAL),
            DcShorthand::Long(cyc_id),
        ];

        let expected = vec![
            sh(DC_BEGIN_SINGLE_LINE_COMMENT),
            DcShorthand::Unicode(0x63),
            sh(DC_END_SINGLE_LINE_COMMENT),
            sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE),
            DcShorthand::Unicode(0x62),
            sh(DC_END_BLOCK_COMMENT),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Unicode(0x78),
            sh(DC_END_IDENTIFIER),
            sh(DC_TYPE_ATOM_DC),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Unicode(0x78),
            sh(DC_END_IDENTIFIER),
            sh(DC_EVALUATE_VALUE_AS_ATOM),
            DcShorthand::Long(sl_cmt_id),
            sh(DC_ESCAPE),
            DcShorthand::Long(str_id),
            sh(DC_BEGIN_LITERAL),
            sh(DC_TYPE_ATOM_DC),
            DcShorthand::Long(ident_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_LITERAL),
            DcShorthand::Long(ident_id),
            DcShorthand::Long(sl_cmt_id),
            DcShorthand::Long(str_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Long(cyc_id),
            sh(DC_END_IDENTIFIER),
        ];

        assert_eq!(idx.expand_interned_string_nodes(&input), expected);

        // Bare payload nodes shared across `[string]`, comments, and `[identifier]`,
        // plus `Dc 2239 "Quote following Dc as atom"` suppression & idempotence.
        let bare_hello_id = SYSTEM_REGION_START + 10;
        let bare_delim_id = SYSTEM_REGION_START + 11;
        let nodes_bare = vec![
            LedgerNode {
                id: bare_hello_id,
                tokens: vec![
                    DcShorthand::Unicode(0x48),
                    DcShorthand::Unicode(0x69),
                ],
                comment: "\"Hi\"".to_string(),
                created_ns: None,
            },
            LedgerNode {
                id: bare_delim_id,
                tokens: vec![
                    DcShorthand::Unicode(0x61),
                    sh(DC_END_LITERAL),
                    sh(DC_END_IDENTIFIER),
                    DcShorthand::Unicode(0x62),
                ],
                comment: "delim".to_string(),
                created_ns: None,
            },
        ];
        let idx_bare = SeedGraphIndex::from_nodes(nodes_bare);
        let bare_input = vec![
            sh(DC_BEGIN_LITERAL),
            sh(DC_BEGIN_TYPE_DEF),
            DcShorthand::Short(264),
            sh(DC_END_TYPE_DEF),
            DcShorthand::Long(bare_hello_id),
            sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM),
            DcShorthand::Long(bare_hello_id),
            DcShorthand::Long(bare_delim_id),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Long(bare_delim_id),
            sh(DC_END_IDENTIFIER),
            sh(DC_BEGIN_SINGLE_LINE_COMMENT),
            DcShorthand::Long(bare_hello_id),
            sh(DC_END_SINGLE_LINE_COMMENT),
        ];
        let bare_expected = vec![
            sh(DC_BEGIN_LITERAL),
            sh(DC_BEGIN_TYPE_DEF),
            DcShorthand::Short(264),
            sh(DC_END_TYPE_DEF),
            DcShorthand::Unicode(0x48),
            DcShorthand::Unicode(0x69),
            sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM),
            DcShorthand::Long(bare_hello_id),
            DcShorthand::Unicode(0x61),
            sh(DC_ESCAPE),
            sh(DC_END_LITERAL),
            sh(DC_END_IDENTIFIER),
            DcShorthand::Unicode(0x62),
            sh(DC_END_LITERAL),
            sh(DC_BEGIN_IDENTIFIER),
            DcShorthand::Unicode(0x61),
            sh(DC_END_LITERAL),
            sh(DC_ESCAPE),
            sh(DC_END_IDENTIFIER),
            DcShorthand::Unicode(0x62),
            sh(DC_END_IDENTIFIER),
            sh(DC_BEGIN_SINGLE_LINE_COMMENT),
            DcShorthand::Unicode(0x48),
            DcShorthand::Unicode(0x69),
            sh(DC_END_SINGLE_LINE_COMMENT),
        ];
        let once = idx_bare.expand_interned_string_nodes(&bare_input);
        assert_eq!(once, bare_expected);
        assert_eq!(idx_bare.expand_interned_string_nodes(&once), bare_expected);
        Ok(())
    }
}
