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

//! `Dc 1965..1966` (`[pin_description]`) and `Dc 641` System-block pin discovery,
//! header placement checks, fail-closed clause enforcement, and unpinned fallback resolution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

mod pin_description;
pub use pin_description::{DcOptionalPinDescription, DcPinDescription};

impl<'a> DcDocumentNavigator<'a> {
    pub(super) fn is_pin_description_opener(
        ch: DcChar,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        (ch == ctb_formats_dcdata::dc::DC_BEGIN_PIN_DESCRIPTION
            || ch.fills_role_with(DcRole::BeginPinDescription, resolver))
            && CharTarget::from_u128(ch.to_u128())
                .and_then(|target| resolver.closer_for_opener(&target))
                .is_some()
    }

    pub(super) fn is_global_graph_most_recent_node_id_tag(
        ch: DcChar,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        ch == ctb_formats_dcdata::dc::DC_MOST_RECENT_GLOBAL_GRAPH_NODE_ID
            || ch.fills_role_with(
                DcRole::MostRecentGlobalGraphNodeId,
                resolver,
            )
    }

    pub(super) fn is_most_recent_node_id_tag(
        ch: DcChar,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        ch == ctb_formats_dcdata::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
            || ch.fills_role_with(
                DcRole::GlobalGraphSystemBlockMostRecentNodeId,
                resolver,
            )
    }

    pub(super) fn is_document_or_node_scope_opener(
        ch: DcChar,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        let code = ch.to_u128();
        (ch == ctb_formats_dcdata::dc::DC_BEGIN_DOCUMENT
            || ch == ctb_formats_dcdata::dc::DC_BEGIN_GRAPH_NODE_DEFINITION
            || resolver.is_equivalent_to(
                code,
                ctb_formats_dcdata::dc::DC_BEGIN_DOCUMENT.to_u128(),
            )
            || resolver.is_equivalent_to(
                code,
                ctb_formats_dcdata::dc::DC_BEGIN_GRAPH_NODE_DEFINITION
                    .to_u128(),
            ))
            && CharTarget::from_u128(code)
                .and_then(|target| resolver.closer_for_opener(&target))
                .is_some()
    }

    pub(super) fn is_graph_node_definition_opener(
        ch: DcChar,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        ch == ctb_formats_dcdata::dc::DC_BEGIN_GRAPH_NODE_DEFINITION
            || resolver.is_equivalent_to(
                ch.to_u128(),
                ctb_formats_dcdata::dc::DC_BEGIN_GRAPH_NODE_DEFINITION
                    .to_u128(),
            )
    }

    pub(super) fn is_environment_description_opener(
        ch: DcChar,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        ch == ctb_formats_dcdata::dc::DC_BEGIN_ENVIRONMENT_DESCRIPTION
            || resolver.is_equivalent_to(
                ch.to_u128(),
                ctb_formats_dcdata::dc::DC_BEGIN_ENVIRONMENT_DESCRIPTION
                    .to_u128(),
            )
    }

    pub(super) fn is_header_position_for_pin(
        &self,
        offset: u64,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        if offset == self.active_span.start {
            return true;
        }
        if let Some(top) = self.level_stack.last() {
            if Self::is_environment_description_opener(top.opener_dc, resolver)
            {
                return true;
            }
            if Self::is_graph_node_definition_opener(top.opener_dc, resolver) {
                return true;
            }
        }
        false
    }

    pub(super) fn uses_outer_resolver_for_header_pin_frame_at(
        &mut self,
        offset: u64,
        pinned: &dyn SyntaxRuleResolver,
        outer: &dyn SyntaxRuleResolver,
    ) -> bool {
        if pinned.closer_for_opener(&CharTarget::Dc(1965)).is_some() {
            return false;
        }
        if !self.is_header_position_for_pin(offset, outer) {
            return false;
        }
        self.read_token_or_binary_at(offset)
            .ok()
            .flatten()
            .is_some_and(|(tok, _)| Self::is_pin_description_opener(tok, outer))
    }

    pub(super) fn pin_syntax_issue(
        &mut self,
        policy: &DcProjectionPolicy,
        offset: u64,
        message: String,
    ) -> Result<()> {
        if policy.syntax_error == DiagnosticAction::Error {
            return self.syntax_issue(policy, offset, message);
        }
        if self.scan_cache.diagnosed_pin_offsets.insert(offset) {
            return self.syntax_issue(policy, offset, message);
        }
        Ok(())
    }

    pub(super) fn bind_document_most_recent_node_id_with_policy(
        &mut self,
        offset: u64,
        node_id: u128,
        policy: &DcProjectionPolicy,
        caller_resolver: Option<&dyn SyntaxRuleResolver>,
    ) -> Result<()> {
        if let Some(block_desc) =
            ctb_formats_dcdata::global_graph_layout::unsupported_graph_block_description(node_id)
        {
            self.pinned_resolver = None;
            return self.pin_syntax_issue(
                policy,
                offset,
                format!(
                    "Unsupported graph block pin in Dc 641 at offset {offset}: node ID l{node_id} targets {block_desc}"
                ),
            );
        }
        if !(ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START
            ..=ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_END)
            .contains(&node_id)
        {
            self.pinned_resolver = None;
            return self.pin_syntax_issue(
                policy,
                offset,
                format!(
                    "Invalid System-block most recent node ID {node_id} for Dc 641 at offset {offset}: expected System block range {}..={}",
                    ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START,
                    ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_END,
                ),
            );
        }
        self.document_most_recent_node_id = Some(node_id);
        let resolved = if let Some(base_res) = caller_resolver
            && base_res.seed_graph().is_some()
        {
            super::eval::resolve_pinned_syntax_resolver(base_res, node_id)
        } else {
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(node_id)
        };
        match resolved {
            Ok(resolver) => {
                self.pinned_resolver = Some(resolver);
                self.pin_provenance = DcPinProvenance::ExplicitPin;
                Ok(())
            }
            Err(err) => {
                self.pinned_resolver = None;
                self.pin_syntax_issue(
                    policy,
                    offset,
                    format!(
                        "Failed to resolve System-block snapshot pin l{node_id} at offset {offset}: {err}"
                    ),
                )
            }
        }
    }

    pub(super) fn bind_document_most_recent_node_id(&mut self, node_id: u128) {
        if (ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START
            ..=ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_END)
            .contains(&node_id)
        {
            self.document_most_recent_node_id = Some(node_id);
            if let Ok(resolver) =
                ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                    node_id,
                )
            {
                self.pinned_resolver = Some(resolver);
                self.pin_provenance = DcPinProvenance::ExplicitPin;
            } else {
                self.pinned_resolver = None;
            }
        }
    }

    pub(super) fn read_pin_candidate_after_tag(
        &mut self,
        tag_offset: u64,
        after_tag: u64,
        limit: u64,
        resolver: &dyn SyntaxRuleResolver,
    ) -> HeaderPinCandidate {
        let (arg_dc, arg_escaped, _) =
            self.read_pin_atom_operand_at(after_tag, limit, resolver);
        HeaderPinCandidate {
            tag_offset,
            arg_dc,
            arg_escaped,
            global_dc: None,
            global_escaped: false,
            unknown_clause_dc: None,
            malformed_reason: None,
        }
    }

    fn read_pin_atom_operand_at(
        &mut self,
        after_tag: u64,
        limit: u64,
        resolver: &dyn SyntaxRuleResolver,
    ) -> (Option<DcChar>, bool, u64) {
        if after_tag >= limit {
            return (None, false, after_tag);
        }
        let Ok(Some((arg_tok, after_arg))) =
            self.read_token_or_binary_at(after_tag)
        else {
            return (None, false, limit);
        };
        if arg_tok.fills_role_with(DcRole::Escape, resolver) {
            if after_arg < limit
                && let Ok(Some((ch, after_esc))) =
                    self.read_token_or_binary_at(after_arg)
            {
                return (Some(ch), true, after_esc);
            }
            return (None, true, after_arg);
        }
        if arg_tok.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver) {
            if after_arg < limit
                && let Ok(Some((ch, after_q))) =
                    self.read_token_or_binary_at(after_arg)
            {
                if ch.fills_role_with(DcRole::Escape, resolver) {
                    if after_q < limit
                        && let Ok(Some((esc_ch, after_q_esc))) =
                            self.read_token_or_binary_at(after_q)
                    {
                        return (Some(esc_ch), false, after_q_esc);
                    }
                    return (None, true, after_q);
                }
                return (Some(ch), false, after_q);
            }
            return (None, false, after_arg);
        }
        (Some(arg_tok), false, after_arg)
    }

    pub(super) fn read_pin_description_candidate_at(
        &mut self,
        tag_offset: u64,
        after_opener: u64,
        limit: u64,
        resolver: &dyn SyntaxRuleResolver,
    ) -> HeaderPinCandidate {
        let pin_closer =
            ctb_formats_dcdata::dc::DC_END_PIN_DESCRIPTION.to_u128();
        let mut cand = HeaderPinCandidate {
            tag_offset,
            arg_dc: None,
            arg_escaped: false,
            global_dc: None,
            global_escaped: false,
            unknown_clause_dc: None,
            malformed_reason: None,
        };
        let mut saw_sys = false;
        let mut saw_glob = false;
        let mut closed = false;
        let mut pos = after_opener;
        while pos < limit {
            let Ok(Some((tok, after_tok))) = self.read_token_or_binary_at(pos)
            else {
                cand.malformed_reason
                    .get_or_insert("Malformed token inside header Dc 1965..Dc 1966 pin description");
                break;
            };
            if tok.to_u128() == pin_closer
                || resolver.is_equivalent_to(tok.to_u128(), pin_closer)
                || tok.fills_role_with(DcRole::EndPinDescription, resolver)
            {
                closed = true;
                break;
            }
            if Self::is_most_recent_node_id_tag(tok, resolver) {
                if saw_sys {
                    cand.malformed_reason.get_or_insert(
                        "Duplicate Dc 641 clause in header Dc 1965..Dc 1966 pin description",
                    );
                }
                saw_sys = true;
                let (dc_opt, esc, next_pos) =
                    self.read_pin_atom_operand_at(after_tok, limit, resolver);
                if dc_opt.is_none() && !esc {
                    cand.malformed_reason.get_or_insert(
                        "Missing System-block node ID operand for Dc 641 in header Dc 1965..Dc 1966 pin description",
                    );
                    break;
                }
                if dc_opt
                    == Some(ctb_formats_dcdata::dc::DC_END_PIN_DESCRIPTION)
                    && !esc
                {
                    cand.malformed_reason.get_or_insert(
                        "Missing System-block node ID operand before Dc 1966 in header pin description",
                    );
                    closed = true;
                    break;
                }
                cand.arg_dc = dc_opt;
                cand.arg_escaped = esc;
                pos = next_pos;
                continue;
            }
            if Self::is_global_graph_most_recent_node_id_tag(tok, resolver) {
                if saw_glob {
                    cand.malformed_reason.get_or_insert(
                        "Duplicate Dc 1967 clause in header Dc 1965..Dc 1966 pin description",
                    );
                }
                saw_glob = true;
                let (dc_opt, esc, next_pos) =
                    self.read_pin_atom_operand_at(after_tok, limit, resolver);
                if dc_opt.is_none() && !esc {
                    cand.malformed_reason.get_or_insert(
                        "Missing global-graph node ID operand for Dc 1967 in header Dc 1965..Dc 1966 pin description",
                    );
                    break;
                }
                if dc_opt
                    == Some(ctb_formats_dcdata::dc::DC_END_PIN_DESCRIPTION)
                    && !esc
                {
                    cand.malformed_reason.get_or_insert(
                        "Missing global-graph node ID operand before Dc 1966 in header pin description",
                    );
                    closed = true;
                    break;
                }
                cand.global_dc = dc_opt;
                cand.global_escaped = esc;
                pos = next_pos;
                continue;
            }
            cand.unknown_clause_dc.get_or_insert(tok);
            if tok.fills_role_with(DcRole::Escape, resolver)
                || tok.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
            {
                if let Ok(Some((_, after_esc))) =
                    self.read_token_or_binary_at(after_tok)
                {
                    pos = after_esc;
                    continue;
                }
                break;
            }
            if tok.fills_role_with(DcRole::StartEncapsulationBinary, resolver) {
                if let Ok((after_bin, DcFrameHeaderInfo::Binary { .. })) = self
                    .scan_binary_at(
                        pos,
                        &DcProjectionPolicy::forgiving_quiet(),
                        resolver,
                    )
                {
                    pos = after_bin;
                    continue;
                }
            }
            if let Some(target) = CharTarget::from_u128(tok.to_u128())
                && let Some(closer) = resolver.closer_for_opener(&target)
            {
                let Ok((_, after_closer, _)) = self.scan_balanced_container(
                    after_tok,
                    tok,
                    DcChar::from_u128(closer),
                    &DcProjectionPolicy::forgiving_quiet(),
                    resolver,
                ) else {
                    break;
                };
                if after_closer <= pos || after_closer > limit {
                    break;
                }
                pos = after_closer;
                continue;
            }
            pos = after_tok;
        }
        if !closed {
            cand.malformed_reason.get_or_insert(
                "Unclosed header Dc 1965..Dc 1966 pin description",
            );
        } else if !saw_sys
            && !saw_glob
            && cand.unknown_clause_dc.is_none()
            && cand.malformed_reason.is_none()
        {
            cand.malformed_reason =
                Some("Empty header Dc 1965..Dc 1966 pin description");
        }
        cand
    }

    pub(super) fn find_pin_in_environment_span(
        &mut self,
        span_start: u64,
        span_end: u64,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Option<HeaderPinCandidate> {
        let env_closer =
            ctb_formats_dcdata::dc::DC_END_ENVIRONMENT_DESCRIPTION.to_u128();
        let mut pos = span_start;
        while pos < span_end {
            let Ok(Some((tok, after_tok))) = self.read_token_or_binary_at(pos)
            else {
                break;
            };
            if tok.fills_role_with(DcRole::Escape, resolver)
                || tok.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
            {
                if let Ok(Some((_, after_esc))) =
                    self.read_token_or_binary_at(after_tok)
                {
                    pos = after_esc;
                    continue;
                }
                break;
            }
            if tok.fills_role_with(DcRole::StartEncapsulationBinary, resolver) {
                if let Ok((after_bin, DcFrameHeaderInfo::Binary { .. })) = self
                    .scan_binary_at(
                        pos,
                        &DcProjectionPolicy::forgiving_quiet(),
                        resolver,
                    )
                {
                    pos = after_bin;
                    continue;
                }
            }
            if tok.to_u128() == env_closer
                || resolver.is_equivalent_to(tok.to_u128(), env_closer)
            {
                break;
            }
            if Self::is_pin_description_opener(tok, resolver) {
                return Some(self.read_pin_description_candidate_at(
                    pos, after_tok, span_end, resolver,
                ));
            }
            if Self::is_most_recent_node_id_tag(tok, resolver) {
                return Some(self.read_pin_candidate_after_tag(
                    pos, after_tok, span_end, resolver,
                ));
            }
            if let Some(target) = CharTarget::from_u128(tok.to_u128())
                && let Some(closer) = resolver.closer_for_opener(&target)
            {
                let Ok((_, after_closer, _)) = self.scan_balanced_container(
                    after_tok,
                    tok,
                    DcChar::from_u128(closer),
                    &DcProjectionPolicy::forgiving_quiet(),
                    resolver,
                ) else {
                    break;
                };
                if after_closer <= pos || after_closer > span_end {
                    break;
                }
                pos = after_closer;
                continue;
            }
            pos = after_tok;
        }
        None
    }

    pub(super) fn find_header_pin_at_offset(
        &mut self,
        offset: u64,
        limit: u64,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Option<HeaderPinCandidate> {
        if offset >= limit {
            return None;
        }
        let Ok(Some((tok, after_tok))) = self.read_token_or_binary_at(offset)
        else {
            return None;
        };
        if Self::is_pin_description_opener(tok, resolver) {
            return Some(self.read_pin_description_candidate_at(
                offset, after_tok, limit, resolver,
            ));
        }
        if Self::is_most_recent_node_id_tag(tok, resolver) {
            return Some(self.read_pin_candidate_after_tag(
                offset, after_tok, limit, resolver,
            ));
        }
        if Self::is_environment_description_opener(tok, resolver) {
            let env_end = if let Ok((_, closer_end, _)) = self
                .scan_balanced_container(
                    after_tok,
                    tok,
                    ctb_formats_dcdata::dc::DC_END_ENVIRONMENT_DESCRIPTION,
                    &DcProjectionPolicy::forgiving_quiet(),
                    resolver,
                ) {
                closer_end.min(limit)
            } else {
                limit
            };
            return self
                .find_pin_in_environment_span(after_tok, env_end, resolver);
        }
        None
    }

    pub(super) fn find_header_pin_in_span(
        &mut self,
        span: DcByteSpan,
        opener_dc: Option<DcChar>,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Option<HeaderPinCandidate> {
        if span.start >= span.end {
            return None;
        }
        if let Some(op) = opener_dc {
            if Self::is_environment_description_opener(op, resolver) {
                return self.find_pin_in_environment_span(
                    span.start, span.end, resolver,
                );
            }
            if let Some(cand) =
                self.find_header_pin_at_offset(span.start, span.end, resolver)
            {
                return Some(cand);
            }
            if Self::is_graph_node_definition_opener(op, resolver) {
                if let Ok(Some((first_tok, after_first))) =
                    self.read_token_or_binary_at(span.start)
                {
                    let next_pos = if first_tok
                        .fills_role_with(DcRole::Escape, resolver)
                        || first_tok.fills_role_with(
                            DcRole::QuoteFollowingDcAsAtom,
                            resolver,
                        )
                    {
                        // Reason for fallback: a trailing escape token at EOF has no escaped operand, so header-pin scan stops at after_first.
                        self.read_token_or_binary_at(after_first)
                            .ok()
                            .flatten()
                            .map_or(after_first, |(_, after_esc)| after_esc)
                    } else {
                        after_first
                    };
                    return self.find_header_pin_at_offset(
                        next_pos, span.end, resolver,
                    );
                }
            }
            return None;
        }
        if let Some(cand) =
            self.find_header_pin_at_offset(span.start, span.end, resolver)
        {
            return Some(cand);
        }
        // Check if the entire stream is wrapped in a single Dc 235 or Dc 617 container
        if let Ok(Some((first_tok, after_first))) =
            self.read_token_or_binary_at(span.start)
            && Self::is_document_or_node_scope_opener(first_tok, resolver)
            && let Some(target) = CharTarget::from_u128(first_tok.to_u128())
            && let Some(closer_u128) = resolver.closer_for_opener(&target)
            && let Ok((closer_start, after_closer, _)) = self
                .scan_balanced_container(
                    after_first,
                    first_tok,
                    DcChar::from_u128(closer_u128),
                    &DcProjectionPolicy::forgiving_quiet(),
                    resolver,
                )
            && closer_start < after_closer
            && after_closer == span.end
        {
            return self.find_header_pin_in_span(
                DcByteSpan::new(after_first, closer_start),
                Some(first_tok),
                resolver,
            );
        }
        None
    }

    pub(super) fn apply_header_pin_candidate(
        &mut self,
        candidate: HeaderPinCandidate,
        policy: &DcProjectionPolicy,
        caller_resolver: Option<&dyn SyntaxRuleResolver>,
    ) -> Result<()> {
        if let Some(reason) = candidate.malformed_reason {
            self.pinned_resolver = None;
            return self.pin_syntax_issue(
                policy,
                candidate.tag_offset,
                format!("{reason} at offset {}", candidate.tag_offset),
            );
        }
        if candidate.arg_escaped || candidate.global_escaped {
            self.pinned_resolver = None;
            return self.pin_syntax_issue(
                policy,
                candidate.tag_offset,
                format!(
                    "Invalid escaped operand for header pin at offset {}: expected unescaped graph node ID",
                    candidate.tag_offset
                ),
            );
        }
        if let Some(glob_dc) = candidate.global_dc {
            let g_id = glob_dc.to_u128();
            if g_id
                < ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START
            {
                self.pinned_resolver = None;
                return self.pin_syntax_issue(
                    policy,
                    candidate.tag_offset,
                    format!(
                        "Invalid global-graph most recent node ID l{g_id} for Dc 1967 at offset {}: expected global graph node ID >= {}",
                        candidate.tag_offset,
                        ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START
                    ),
                );
            }
            if g_id > ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_END
            {
                self.pinned_resolver = None;
                return self.pin_syntax_issue(
                    policy,
                    candidate.tag_offset,
                    format!(
                        "Unsupported global-graph pin l{g_id} in Dc 1967 at offset {}: targets global-graph blocks above System block not-yet-implemented",
                        candidate.tag_offset
                    ),
                );
            }
            if let Some(sys_dc) = candidate.arg_dc
                && sys_dc.to_u128() > g_id
            {
                self.pinned_resolver = None;
                return self.pin_syntax_issue(
                    policy,
                    candidate.tag_offset,
                    format!(
                        "System-block pin l{} exceeds global-graph pin l{g_id} in header Dc 1965..Dc 1966 pin description at offset {}",
                        sys_dc.to_u128(),
                        candidate.tag_offset
                    ),
                );
            }
            if candidate.arg_dc.is_some() {
                let glob_res = if let Some(base_res) = caller_resolver
                    && base_res.seed_graph().is_some()
                {
                    super::eval::resolve_pinned_syntax_resolver(base_res, g_id)
                } else {
                    ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                        g_id,
                    )
                };
                if let Err(err) = glob_res {
                    self.pinned_resolver = None;
                    return self.pin_syntax_issue(
                        policy,
                        candidate.tag_offset,
                        format!(
                            "Failed to resolve global-graph snapshot pin l{g_id} at offset {}: {err}",
                            candidate.tag_offset
                        ),
                    );
                }
            }
        }
        if let Some(eff_dc) = candidate.arg_dc.or(candidate.global_dc) {
            return self.bind_document_most_recent_node_id_with_policy(
                candidate.tag_offset,
                eff_dc.to_u128(),
                policy,
                caller_resolver,
            );
        }
        if candidate.unknown_clause_dc.is_some() {
            return Ok(());
        }
        self.pin_syntax_issue(
            policy,
            candidate.tag_offset,
            format!(
                "Missing System-block node ID operand for header snapshot pin at offset {}",
                candidate.tag_offset
            ),
        )
    }

    pub(super) fn apply_unpinned_fallback_policy(
        &mut self,
        span_start: u64,
        policy: &DcProjectionPolicy,
    ) -> Result<()> {
        if self.pin_provenance != DcPinProvenance::UnpinnedLegacyFallback {
            return Ok(());
        }
        if let Some(fallback_id) = policy.unpinned_fallback_most_recent_node_id
        {
            if self.document_most_recent_node_id != Some(fallback_id)
                || self.pinned_resolver.is_none()
            {
                match ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                    fallback_id,
                ) {
                    Ok(resolver) => {
                        self.document_most_recent_node_id = Some(fallback_id);
                        self.pinned_resolver = Some(resolver);
                        self.pin_provenance =
                            DcPinProvenance::UnpinnedLegacyFallback;
                    }
                    Err(err) => {
                        return self.pin_syntax_issue(
                            policy,
                            span_start,
                            format!(
                                "Failed to resolve unpinned fallback System-block snapshot l{fallback_id} at offset {span_start}: {err}"
                            ),
                        );
                    }
                }
            }
        }
        if let Some(action) = policy.missing_system_graph_pin {
            if action == DiagnosticAction::Error
                || self.scan_cache.diagnosed_unpinned_spans.insert(span_start)
            {
                let msg = if let Some(fallback_id) =
                    policy.unpinned_fallback_most_recent_node_id
                {
                    format!(
                        "Document omits Dc 641 System-block snapshot pin at offset {span_start}; resolving against designated baseline snapshot l{fallback_id} (UnpinnedLegacyFallback)"
                    )
                } else {
                    format!(
                        "Document omits Dc 641 System-block snapshot pin at offset {span_start}; resolving against System graph HEAD (UnpinnedLegacyFallback)"
                    )
                };
                self.record_diagnostic(policy, action, span_start, msg)?;
            }
        }
        Ok(())
    }

    pub(super) fn detect_leading_document_most_recent(&mut self) {
        if !self.level_stack.is_empty()
            || self.document_most_recent_node_id.is_some()
        {
            return;
        }
        let default_res = Arc::clone(default_syntax_resolver());
        let span = self.active_span;
        let candidate =
            self.find_header_pin_in_span(span, None, default_res.as_ref());
        self.root_pin_scan_fallback_id = Some(None);
        self.root_header_pin_candidate = candidate;
        if let Some(cand) = candidate
            && let Some(sys_id) = cand.fast_bindable_system_node_id()
        {
            self.bind_document_most_recent_node_id(sys_id);
        }
        if let NavBackend::SeekableFile {
            reader, reader_pos, ..
        } = &mut self.backend
        {
            let _ = seek_buffered_file(reader, reader_pos, self.cursor);
        }
    }

    pub(super) fn init_root_pin_with_policy(
        &mut self,
        policy: &DcProjectionPolicy,
    ) {
        if !self.level_stack.is_empty()
            || self.pin_provenance == DcPinProvenance::CallerOverride
        {
            return;
        }
        let span = self.active_span;
        if let Some(fallback_id) = policy.unpinned_fallback_most_recent_node_id
        {
            if let Ok(fallback_res) =
                ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                    fallback_id,
                )
            {
                let candidate = self.find_header_pin_in_span(
                    span,
                    None,
                    fallback_res.as_ref(),
                );
                self.root_pin_scan_fallback_id = Some(Some(fallback_id));
                self.root_header_pin_candidate = candidate;
                if let Some(cand) = candidate {
                    if let Some(sys_id) = cand.fast_bindable_system_node_id() {
                        self.bind_document_most_recent_node_id(sys_id);
                    }
                } else {
                    self.document_most_recent_node_id = Some(fallback_id);
                    self.pinned_resolver = Some(fallback_res);
                    self.pin_provenance =
                        DcPinProvenance::UnpinnedLegacyFallback;
                }
            } else {
                let default_res = Arc::clone(default_syntax_resolver());
                let candidate = self.find_header_pin_in_span(
                    span,
                    None,
                    default_res.as_ref(),
                );
                self.root_pin_scan_fallback_id = Some(Some(fallback_id));
                self.root_header_pin_candidate = candidate;
                if let Some(cand) = candidate
                    && !cand.arg_escaped
                    && let Some(arg_dc) = cand.arg_dc
                {
                    self.bind_document_most_recent_node_id(arg_dc.to_u128());
                }
            }
        } else {
            self.detect_leading_document_most_recent();
        }
        if let NavBackend::SeekableFile {
            reader, reader_pos, ..
        } = &mut self.backend
        {
            let _ = seek_buffered_file(reader, reader_pos, self.cursor);
        }
    }

    pub(super) fn ensure_root_pin_or_fallback(
        &mut self,
        policy: &DcProjectionPolicy,
        caller_resolver: Option<&dyn SyntaxRuleResolver>,
    ) -> Result<()> {
        if !self.level_stack.is_empty()
            || self.cursor != self.active_span.start
            || self.pin_provenance == DcPinProvenance::CallerOverride
        {
            return Ok(());
        }
        if self.root_pin_scan_fallback_id
            != Some(policy.unpinned_fallback_most_recent_node_id)
        {
            self.document_most_recent_node_id = None;
            self.pinned_resolver = None;
            self.pin_provenance = DcPinProvenance::UnpinnedLegacyFallback;
            let span = self.active_span;
            if let Some(fallback_id) =
                policy.unpinned_fallback_most_recent_node_id
            {
                if let Ok(fallback_res) =
                    ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                        fallback_id,
                    )
                {
                    let candidate = self.find_header_pin_in_span(
                        span,
                        None,
                        fallback_res.as_ref(),
                    );
                    self.root_pin_scan_fallback_id = Some(Some(fallback_id));
                    self.root_header_pin_candidate = candidate;
                    if let Some(cand) = candidate {
                        if !cand.arg_escaped
                            && let Some(arg_dc) = cand.arg_dc
                        {
                            self.bind_document_most_recent_node_id(
                                arg_dc.to_u128(),
                            );
                        }
                    } else {
                        self.document_most_recent_node_id = Some(fallback_id);
                        self.pinned_resolver = Some(fallback_res);
                        self.pin_provenance =
                            DcPinProvenance::UnpinnedLegacyFallback;
                    }
                } else {
                    let default_res = Arc::clone(default_syntax_resolver());
                    // Reason for fallback: when no caller resolver is supplied, header-pin discovery uses the bundled default syntax resolver.
                    let scan_res: &dyn SyntaxRuleResolver =
                        caller_resolver.unwrap_or(default_res.as_ref());
                    let candidate =
                        self.find_header_pin_in_span(span, None, scan_res);
                    self.root_pin_scan_fallback_id = Some(Some(fallback_id));
                    self.root_header_pin_candidate = candidate;
                    if let Some(cand) = candidate
                        && !cand.arg_escaped
                        && let Some(arg_dc) = cand.arg_dc
                    {
                        self.bind_document_most_recent_node_id(
                            arg_dc.to_u128(),
                        );
                    }
                }
            } else {
                let default_res = Arc::clone(default_syntax_resolver());
                // Reason for fallback: when no caller resolver is supplied, header-pin discovery uses the bundled default syntax resolver.
                let scan_res: &dyn SyntaxRuleResolver =
                    caller_resolver.unwrap_or(default_res.as_ref());
                let candidate =
                    self.find_header_pin_in_span(span, None, scan_res);
                self.root_pin_scan_fallback_id = Some(None);
                self.root_header_pin_candidate = candidate;
                if let Some(cand) = candidate
                    && !cand.arg_escaped
                    && let Some(arg_dc) = cand.arg_dc
                {
                    self.bind_document_most_recent_node_id(arg_dc.to_u128());
                }
            }
            if let NavBackend::SeekableFile {
                reader, reader_pos, ..
            } = &mut self.backend
            {
                seek_buffered_file(reader, reader_pos, self.cursor)?;
            }
        }
        if let Some(candidate) = self.root_header_pin_candidate {
            self.apply_header_pin_candidate(
                candidate,
                policy,
                caller_resolver,
            )?;
        } else if self.pin_provenance == DcPinProvenance::UnpinnedLegacyFallback
        {
            self.apply_unpinned_fallback_policy(self.cursor, policy)?;
        }
        Ok(())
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

    #[crate::ctb_test]
    fn test_navigator_dc_641_pins_historical_syntax_resolver() -> Result<()> {
        // Construct two historical syntax resolvers for synthetic System-block
        // node IDs `t1` and `t2` where unassigned short Dc 3915 has unary syntax
        // `:~ [atom_dc]` at `t1` and binary syntax `:~ [atom_dc] [atom_dc]` at `t2`.
        let t1: u128 = 8_589_999_901;
        let t2: u128 = 8_589_999_902;

        let mut res_t1 = (**default_syntax_resolver()).clone();
        res_t1.add_rule(CharTarget::Dc(3915), parse_dc_syntax(":~ [atom_dc]")?);
        res_t1.rebuild_framing_and_wrapper_tables();
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            t1,
            Arc::new(res_t1),
        );

        let mut res_t2 = (**default_syntax_resolver()).clone();
        res_t2.add_rule(
            CharTarget::Dc(3915),
            parse_dc_syntax(":~ [atom_dc] [atom_dc]")?,
        );
        res_t2.rebuild_framing_and_wrapper_tables();
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            t2,
            Arc::new(res_t2),
        );

        let strict = DcProjectionPolicy::strict();

        // Document 1: stamped with `641 l<t1>`, followed by unary `3915 u65` and atom `u66`.
        let mut doc_t1 = DcMstring::new();
        for tok in [
            DcChar::from_short(641),
            DcChar::from_long(t1),
            DcChar::from_short(3915),
            DcChar::from_u128(65),
            DcChar::from_u128(66),
        ] {
            doc_t1.push_char(tok);
        }

        // Under `t1` (`3915` is unary), `doc_t1` has 3 roots: `(641 l<t1>)`, `(3915 u65)`, and `u66`.
        let mut nav_t1 = DcDocumentNavigator::from_mstr(&doc_t1);
        assert_eq!(nav_t1.document_most_recent_node_id(), Some(t1));
        let mut arena_t1 = DcSyntaxArena::new();
        nav_t1.parse_document_into_arena(&mut arena_t1, &strict)?;
        assert_eq!(arena_t1.roots().len(), 3);
        assert!(matches!(
            arena_t1.node(arena_t1.roots()[0]).map(|n| &n.kind),
            Some(DcSyntaxKind::Tagged { tag, args })
                if *tag == DcChar::from_short(641) && args.len() == 1
        ));
        assert!(matches!(
            arena_t1.node(arena_t1.roots()[1]).map(|n| &n.kind),
            Some(DcSyntaxKind::Tagged { tag, args })
                if *tag == DcChar::from_short(3915) && args.len() == 1
        ));
        assert!(matches!(
            arena_t1.node(arena_t1.roots()[2]).map(|n| &n.kind),
            Some(DcSyntaxKind::Atom(tok)) if *tok == DcChar::from_u128(66)
        ));

        // Verify `from_dc_str` and `from_dcmm_file` also auto-detect `Dc 641` and pin `t1`.
        let mut doc_t1_dc_str = crate::DcString::new();
        for tok in [
            DcChar::from_short(641),
            DcChar::from_long(t1),
            DcChar::from_short(3915),
            DcChar::from_u128(65),
            DcChar::from_u128(66),
        ] {
            doc_t1_dc_str.push(tok);
        }
        let nav_dc_str = DcDocumentNavigator::from_dc_str(&doc_t1_dc_str);
        assert_eq!(nav_dc_str.document_most_recent_node_id(), Some(t1));
        let tmp_dir = tempfile::tempdir()?;
        let dcmm_path = tmp_dir.path().join("pinned_t1.dcmm");
        std::fs::write(&dcmm_path, doc_t1.as_bytes())?;
        let mut nav_file =
            DcDocumentNavigator::from_dcmm_file(File::open(&dcmm_path)?, 0)?;
        assert_eq!(nav_file.document_most_recent_node_id(), Some(t1));
        nav_file.validate_document(&strict)?;

        // Document 2: identical payload (`3915 u65 u66`), but stamped with `641 l<t2>`.
        // Under `t2` (`3915` is binary), `doc_t2` has 2 roots: `(641 l<t2>)` and `(3915 u65 u66)`.
        let mut doc_t2 = DcMstring::new();
        for tok in [
            DcChar::from_short(641),
            DcChar::from_long(t2),
            DcChar::from_short(3915),
            DcChar::from_u128(65),
            DcChar::from_u128(66),
        ] {
            doc_t2.push_char(tok);
        }
        let mut nav_t2 = DcDocumentNavigator::from_mstr(&doc_t2);
        assert_eq!(nav_t2.document_most_recent_node_id(), Some(t2));
        let mut arena_t2 = DcSyntaxArena::new();
        nav_t2.parse_document_into_arena(&mut arena_t2, &strict)?;
        assert_eq!(arena_t2.roots().len(), 2);
        assert!(matches!(
            arena_t2.node(arena_t2.roots()[1]).map(|n| &n.kind),
            Some(DcSyntaxKind::Tagged { tag, args })
                if *tag == DcChar::from_short(3915) && args.len() == 2
        ));

        // Document 3: `641 l<t2> 3915 u65` (only 1 operand for binary `3915` at `t2`) must fail validation at `t2`,
        // whereas `641 l<t1> 3915 u65` succeeds at `t1`.
        let mut unary_only_at_t2 = DcMstring::new();
        for tok in [
            DcChar::from_short(641),
            DcChar::from_long(t2),
            DcChar::from_short(3915),
            DcChar::from_u128(65),
        ] {
            unary_only_at_t2.push_char(tok);
        }
        let mut bad_nav_t2 = DcDocumentNavigator::from_mstr(&unary_only_at_t2);
        assert!(bad_nav_t2.validate_document(&strict).is_err());

        let mut unary_at_t1 = DcMstring::new();
        for tok in [
            DcChar::from_short(641),
            DcChar::from_long(t1),
            DcChar::from_short(3915),
            DcChar::from_u128(65),
        ] {
            unary_at_t1.push_char(tok);
        }
        let mut ok_nav_t1 = DcDocumentNavigator::from_mstr(&unary_at_t1);
        ok_nav_t1.validate_document(&strict)?;

        // Verify `DcMstr::decode` and `DcMstr::inspect` on a typed single-value document
        // stamped with a leading `Dc 641` header (`push_system_graph_most_recent`) strip the
        // `Dc 641` header root and decode the value cleanly without unconsumed-root errors.
        let mut stamped_value = DcMstring::new();
        stamped_value.push_system_graph_most_recent()?;
        crate::DcMixedEncode::encode_dc_mixed(&42u32, &mut stamped_value)?;
        let decoded_val: u32 = stamped_value.decode(&strict)?;
        assert_eq!(decoded_val, 42u32);
        let inspected = stamped_value.inspect::<u32>();
        assert_eq!(inspected.value(), Some(&42u32));
        assert!(inspected.diagnostics().is_empty());

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate1_pin_resolution_errors_and_newer_pin_rejection() -> Result<()>
    {
        let missing_operand_doc = DcMstring::new();
        for policy in [
            DcProjectionPolicy::strict(),
            DcProjectionPolicy::forgiving(),
        ] {
            let mut nav = DcDocumentNavigator::from_mstr(&missing_operand_doc);
            let result = nav.apply_header_pin_candidate(
                HeaderPinCandidate {
                    tag_offset: 0,
                    arg_dc: None,
                    arg_escaped: false,
                    global_dc: None,
                    global_escaped: false,
                    unknown_clause_dc: None,
                    malformed_reason: None,
                },
                &policy,
                None,
            );
            if policy.syntax_error == DiagnosticAction::Error {
                assert!(result.is_err());
            } else {
                result?;
                assert!(nav.diagnostics().iter().any(|diagnostic| {
                    diagnostic
                        .message
                        .contains("Missing System-block node ID operand")
                }));
            }
        }
        let head_id: u128 =
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()
                .ok()
                .and_then(|sg| sg.system_block_most_recent_node_id())
                .unwrap_or(8_589_999_999);
        let future_id = head_id.saturating_add(500_000);

        let mut doc = DcMstring::new();
        for tok in [
            DcChar::from_short(641),
            DcChar::from_long(future_id),
            DcChar::from_short(517),
        ] {
            doc.push_char(tok);
        }

        // Strict policy rejects a pin newer than local HEAD instead of substituting HEAD.
        let strict = DcProjectionPolicy::strict();
        let mut strict_token_nav =
            DcDocumentNavigator::from_mstr_with_policy(&doc, &strict);
        assert!(strict_token_nav.peek_token().is_err());
        assert!(strict_token_nav.read_next_token().is_err());

        let mut nested_doc = DcMstring::new();
        for token in [
            DcChar::from_short(517),
            DcChar::from_short(235),
            DcChar::from_short(641),
            DcChar::from_long(future_id),
            DcChar::from_short(517),
            DcChar::from_short(236),
        ] {
            nested_doc.push_char(token);
        }
        let mut nested_nav =
            DcDocumentNavigator::from_mstr_with_policy(&nested_doc, &strict);
        assert!(nested_nav.next_sibling_stub(&strict)?.is_some());
        let nested_stub = nested_nav
            .next_sibling_stub(&DcProjectionPolicy::forgiving())?
            .context("Expected nested document frame")?;
        assert!(nested_nav.enter_frame(&nested_stub).is_err());

        let mut strict_nav = DcDocumentNavigator::from_mstr(&doc);
        assert_eq!(strict_nav.document_most_recent_node_id(), Some(future_id));
        let err = strict_nav.validate_document(&strict).expect_err(
            "Pin newer than local graph must fail strict validation",
        );
        assert!(
            err.to_string().contains("newer System graph")
                || err.to_string().contains(&format!("l{future_id}")),
            "Unexpected error message: {err}"
        );

        let mut strict_arena_nav = DcDocumentNavigator::from_mstr(&doc);
        let mut strict_arena = DcSyntaxArena::new();
        assert!(
            strict_arena_nav
                .parse_document_into_arena(&mut strict_arena, &strict)
                .is_err()
        );

        // Forgiving policy records the pin resolution diagnostic while still permitting
        // forgiving recovery and raw token inspection.
        let forgiving = DcProjectionPolicy::forgiving();
        let mut forg_nav = DcDocumentNavigator::from_mstr(&doc);
        forg_nav.validate_document(&forgiving)?;
        assert!(
            forg_nav
                .diagnostics()
                .iter()
                .any(|d| d.message.contains(&format!("l{future_id}"))),
            "Expected diagnostic for future pin, got: {:?}",
            forg_nav.diagnostics()
        );

        let mut forg_arena_nav = DcDocumentNavigator::from_mstr(&doc);
        let mut forg_arena = DcSyntaxArena::new();
        forg_arena_nav
            .parse_document_into_arena(&mut forg_arena, &forgiving)?;
        assert!(!forg_arena.diagnostics().is_empty());

        let mut raw_nav = DcDocumentNavigator::from_mstr(&doc);
        assert_eq!(raw_nav.pop_next_token()?, Some(DcChar::from_short(641)));
        assert_eq!(
            raw_nav.pop_next_token()?,
            Some(DcChar::from_long(future_id))
        );
        assert_eq!(raw_nav.pop_next_token()?, Some(DcChar::from_short(517)));
        assert_eq!(raw_nav.pop_next_token()?, None);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate1_header_pin_placement_nested_inheritance_and_unsupported_blocks()
    -> Result<()> {
        let historical_resolver =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                8_589_974_665,
            )?;
        assert!(!DcDocumentNavigator::is_document_or_node_scope_opener(
            ctb_formats_dcdata::dc::DC_BEGIN_DOCUMENT,
            historical_resolver.as_ref(),
        ));
        let t1: u128 = 8_589_999_911;
        let t2: u128 = 8_589_999_912;

        // Under `t1`, unassigned short Dc 3916 is unary `:~ [atom_dc]`.
        let mut res_t1 = (**default_syntax_resolver()).clone();
        res_t1.add_rule(CharTarget::Dc(3916), parse_dc_syntax(":~ [atom_dc]")?);
        res_t1.rebuild_framing_and_wrapper_tables();
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            t1,
            Arc::new(res_t1),
        );

        // Under `t2`, unassigned short Dc 3916 is binary `:~ [atom_dc] [atom_dc]`.
        let mut res_t2 = (**default_syntax_resolver()).clone();
        res_t2.add_rule(
            CharTarget::Dc(3916),
            parse_dc_syntax(":~ [atom_dc] [atom_dc]")?,
        );
        res_t2.rebuild_framing_and_wrapper_tables();
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            t2,
            Arc::new(res_t2),
        );

        let strict = DcProjectionPolicy::strict();

        // 1. Header pin inside `Dc 235 "Begin document"`..`Dc 236 "End document"`,
        //    with nested `Dc 235` inheriting `t1`, a second nested `Dc 235` overriding
        //    with `t2`, and outer scope restoring `t1` after the second nested `Dc 236`.
        let mut nested_doc = DcMstring::new();
        for tok in [
            // Outer document header pins `t1`
            DcChar::from_short(235),
            DcChar::from_short(641),
            DcChar::from_long(t1),
            // Nested document 1 omits `Dc 641` -> inherits `t1` (unary `3916 u65`, then `517`)
            DcChar::from_short(235),
            DcChar::from_short(3916),
            DcChar::from_u128(65),
            DcChar::from_short(517),
            DcChar::from_short(236),
            // Nested document 2 declares `Dc 641 l<t2>` -> overrides with `t2` (binary `3916 u65 u66`)
            DcChar::from_short(235),
            DcChar::from_short(641),
            DcChar::from_long(t2),
            DcChar::from_short(3916),
            DcChar::from_u128(65),
            DcChar::from_u128(66),
            DcChar::from_short(236),
            // Outer document after nested document 2 restores `t1` (unary `3916 u65`, then `517`)
            DcChar::from_short(3916),
            DcChar::from_u128(65),
            DcChar::from_short(517),
            DcChar::from_short(236),
        ] {
            nested_doc.push_char(tok);
        }

        let mut nav_nested = DcDocumentNavigator::from_mstr(&nested_doc);
        assert_eq!(nav_nested.document_most_recent_node_id(), Some(t1));
        assert_eq!(nav_nested.pin_provenance(), DcPinProvenance::ExplicitPin);
        nav_nested.validate_document(&strict)?;

        let mut arena_nav = DcDocumentNavigator::from_mstr(&nested_doc);
        let mut arena = DcSyntaxArena::new();
        arena_nav.parse_document_into_arena(&mut arena, &strict)?;
        assert_eq!(arena.roots().len(), 1);

        // 2. Header pin inside `Dc 340 "Begin execution environment description"`..`Dc 341`.
        let mut env_doc = DcMstring::new();
        for tok in [
            DcChar::from_short(340),
            DcChar::from_short(641),
            DcChar::from_long(t1),
            DcChar::from_short(3916),
            DcChar::from_u128(65),
            DcChar::from_short(517),
            DcChar::from_short(341),
        ] {
            env_doc.push_char(tok);
        }
        let mut nav_env = DcDocumentNavigator::from_mstr(&env_doc);
        assert_eq!(nav_env.document_most_recent_node_id(), Some(t1));
        nav_env.validate_document(&strict)?;

        for nested_tokens in [
            vec![
                ctb_formats_dcdata::dc::DC_BEGIN_LITERAL,
                DcChar::from_short(262),
                DcChar::from_short(264),
                DcChar::from_short(263),
                DcChar::from_short(641),
                DcChar::from_long(t2),
                ctb_formats_dcdata::dc::DC_END_LITERAL,
            ],
            vec![
                DcChar::from_short(235),
                DcChar::from_short(641),
                DcChar::from_long(t2),
                DcChar::from_short(236),
            ],
        ] {
            let mut scoped_env = DcMstring::new();
            scoped_env.push_char(DcChar::from_short(340));
            for token in nested_tokens {
                scoped_env.push_char(token);
            }
            scoped_env.push_char(DcChar::from_short(641));
            scoped_env.push_char(DcChar::from_long(t1));
            scoped_env.push_char(DcChar::from_short(341));
            let nav = DcDocumentNavigator::from_mstr(&scoped_env);
            assert_eq!(nav.document_most_recent_node_id(), Some(t1));
        }

        // 3. Header pin inside `Dc 617 "Begin graph node definition"`..`Dc 618` after its `[atom_dc]` node ID header token.
        let mut node_doc = DcMstring::new();
        for tok in [
            DcChar::from_short(617),
            DcChar::from_long(t1),
            DcChar::from_short(641),
            DcChar::from_long(t1),
            DcChar::from_short(3916),
            DcChar::from_u128(65),
            DcChar::from_short(517),
            DcChar::from_short(618),
        ] {
            node_doc.push_char(tok);
        }
        let mut nav_node = DcDocumentNavigator::from_mstr(&node_doc);
        assert_eq!(nav_node.document_most_recent_node_id(), Some(t1));
        nav_node.validate_document(&strict)?;

        // 4. Unsupported block pins and references (Data block `4294967296` and > System `12884901888`)
        for bad_block_id in [4_294_967_296_u128, 12_884_901_888_u128] {
            let mut bad_pin_doc = DcMstring::new();
            bad_pin_doc.push_char(DcChar::from_short(641));
            bad_pin_doc.push_char(DcChar::from_long(bad_block_id));
            bad_pin_doc.push_char(DcChar::from_short(517));

            let mut bad_pin_nav = DcDocumentNavigator::from_mstr(&bad_pin_doc);
            let err = bad_pin_nav.validate_document(&strict).expect_err(
                "Unsupported block pin must fail strict validation",
            );
            assert!(
                err.to_string().contains("not-yet-implemented")
                    || err.to_string().contains("reserved Data block")
                    || err.to_string().contains("above System"),
                "Unexpected error for bad pin {bad_block_id}: {err}"
            );

            let mut bad_ref_doc = DcMstring::new();
            bad_ref_doc.push_char(DcChar::from_short(641));
            bad_ref_doc.push_char(DcChar::from_long(t1));
            bad_ref_doc.push_char(DcChar::from_long(bad_block_id));
            let mut bad_ref_nav = DcDocumentNavigator::from_mstr(&bad_ref_doc);
            assert!(
                bad_ref_nav.validate_document(&strict).is_err(),
                "Reference to unsupported block {bad_block_id} must fail strict validation"
            );
        }

        // 5. Legacy unpinned document fallback policy
        let mut unpinned_doc = DcMstring::new();
        unpinned_doc.push_char(DcChar::from_short(3916));
        unpinned_doc.push_char(DcChar::from_u128(65));
        unpinned_doc.push_char(DcChar::from_short(517));

        let mut unpinned_nav = DcDocumentNavigator::from_mstr(&unpinned_doc);
        assert_eq!(
            unpinned_nav.pin_provenance(),
            DcPinProvenance::UnpinnedLegacyFallback
        );
        let require_pin_policy = DcProjectionPolicy::strict()
            .with_missing_system_graph_pin(DiagnosticAction::Error);
        let missing_err = unpinned_nav
            .validate_document(&require_pin_policy)
            .expect_err(
                "Policy requiring Dc 641 must reject unpinned document",
            );
        assert!(missing_err.to_string().contains("omits Dc 641"));

        // Configured baseline fallback snapshot `t1` with diagnostic recording
        let baseline_policy = DcProjectionPolicy::strict()
            .with_missing_system_graph_pin(DiagnosticAction::Warn)
            .with_unpinned_fallback_most_recent_node_id(t1);
        let mut first_baseline_nav =
            DcDocumentNavigator::from_mstr(&unpinned_doc);
        let first_baseline_stub = first_baseline_nav
            .next_sibling_stub(&baseline_policy)?
            .expect("Baseline document has a first construct");
        assert_eq!(
            first_baseline_nav
                .read_tokens_in_span(first_baseline_stub.outer_span)?,
            vec![
                DcChar::from_short(3916).to_u128(),
                DcChar::from_u128(65).to_u128(),
            ],
        );
        let mut baseline_nav = DcDocumentNavigator::from_mstr(&unpinned_doc);
        baseline_nav.validate_document(&baseline_policy)?;
        assert_eq!(baseline_nav.document_most_recent_node_id(), Some(t1));
        assert!(
            baseline_nav
                .diagnostics()
                .iter()
                .any(|d| d.message.contains("omits Dc 641")),
            "Expected missing-pin diagnostic, got: {:?}",
            baseline_nav.diagnostics()
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate1_unpinned_fallback_before_root_pin_discovery_and_non_stub_paths()
    -> Result<()> {
        use ctb_formats_dcdata::ctbnbdl::LedgerNode;
        use ctb_storage_minimal::shorthand::DcShorthand;

        let fb_id: u128 = 8_589_999_921;
        let explicit_id: u128 = 8_589_999_922;
        let i32_dc = FormatId::from_shorthand("f206")
            .and_then(|f| f.dc_id())
            .map(DcChar::from_u128)
            .context("Missing f206")?;

        // Build a WASM definition node in `fb_id`'s seed graph that emits `u65` ('A') for Short Dc 3923.
        let mut wasm_prog_mstr = DcMstring::new();
        wasm_prog_mstr.push_char(DcChar::from_short(1927));
        wasm_prog_mstr.push_char(DcChar::from_short(260));
        wasm_prog_mstr.push_char(DcChar::from_short(262));
        wasm_prog_mstr.push_char(DcChar::from_short(280));
        wasm_prog_mstr.push_char(i32_dc);
        wasm_prog_mstr.push_char(DcChar::from_short(263));
        // Store byte 65 ('A') at linear memory address 64:
        wasm_prog_mstr.push_char(DcChar::from_short(712)); // i32.const 64
        crate::DcMixedEncode::encode_dc_mixed(&64i32, &mut wasm_prog_mstr)?;
        wasm_prog_mstr.push_char(DcChar::from_short(712)); // i32.const 65
        crate::DcMixedEncode::encode_dc_mixed(&65i32, &mut wasm_prog_mstr)?;
        wasm_prog_mstr.push_char(DcChar::from_short(705)); // i32.store8 (flags=0, align=0, offset=0)
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut wasm_prog_mstr)?;
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut wasm_prog_mstr)?;
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut wasm_prog_mstr)?;
        // Store out_ptr = 64 at mailbox offset 8:
        wasm_prog_mstr.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&8i32, &mut wasm_prog_mstr)?;
        wasm_prog_mstr.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&64i32, &mut wasm_prog_mstr)?;
        wasm_prog_mstr.push_char(DcChar::from_short(701)); // i32.store
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut wasm_prog_mstr)?;
        crate::DcMixedEncode::encode_dc_mixed(&2u32, &mut wasm_prog_mstr)?;
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut wasm_prog_mstr)?;
        // Store out_len = 1 at mailbox offset 12:
        wasm_prog_mstr.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&12i32, &mut wasm_prog_mstr)?;
        wasm_prog_mstr.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&1i32, &mut wasm_prog_mstr)?;
        wasm_prog_mstr.push_char(DcChar::from_short(701)); // i32.store
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut wasm_prog_mstr)?;
        crate::DcMixedEncode::encode_dc_mixed(&2u32, &mut wasm_prog_mstr)?;
        crate::DcMixedEncode::encode_dc_mixed(&0u32, &mut wasm_prog_mstr)?;
        // Return 0 (Complete)
        wasm_prog_mstr.push_char(DcChar::from_short(712));
        crate::DcMixedEncode::encode_dc_mixed(&0i32, &mut wasm_prog_mstr)?;
        wasm_prog_mstr.push_char(DcChar::from_short(261));
        wasm_prog_mstr.push_char(DcChar::from_short(1928));

        let wasm_prog_shorthands: Vec<DcShorthand> = wasm_prog_mstr
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let mut base_nodes =
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()?
                .nodes()
                .to_vec();
        let def_node_id = 8_589_999_918_u128;
        let has_a_id = 8_589_999_919_u128;
        let has_val_id = fb_id;
        base_nodes.push(LedgerNode {
            id: def_node_id,
            tokens: wasm_prog_shorthands,
            comment: String::new(),
            created_ns: None,
        });
        base_nodes.push(LedgerNode {
            id: has_a_id,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3923),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        base_nodes.push(LedgerNode {
            id: has_val_id,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(has_a_id),
                DcShorthand::Long(def_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        let fb_sg = Arc::new(
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::from_nodes(
                base_nodes,
            ),
        );

        // Under `fb_id`:
        // - Short Dc 3921 is equivalent to Dc 235 (Begin document), closed by Short Dc 3922 (equiv to Dc 236).
        // - Short Dc 3920 is unary `:~ [atom_dc]`.
        // - Short Dc 3923 is a 0-arg WASM-backed splice routine emitting `u65`.
        let mut res_fb = (**default_syntax_resolver()).clone();
        res_fb.add_rule(CharTarget::Dc(3920), parse_dc_syntax(":~ [atom_dc]")?);
        res_fb
            .add_rule(CharTarget::Dc(3921), parse_dc_syntax(":~ [any]* 3922")?);
        res_fb.add_rule(CharTarget::Dc(3923), parse_dc_syntax(":~")?);
        res_fb.register_equivalence(
            DcChar::from_short(3921).to_u128(),
            DcChar::from_short(235).to_u128(),
        );
        res_fb.register_equivalence(
            DcChar::from_short(3922).to_u128(),
            DcChar::from_short(236).to_u128(),
        );
        res_fb.register_closing_delimiter(
            DcChar::from_short(3922).to_u128(),
            CharTarget::Dc(3921),
        );
        res_fb.rebuild_framing_and_wrapper_tables();
        res_fb.set_seed_graph(fb_sg);
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            fb_id,
            Arc::new(res_fb),
        );

        // Under `explicit_id`, Short Dc 3920 is binary `:~ [atom_dc] [atom_dc]` (and 3921..3922 is also valid).
        let mut res_explicit = (**default_syntax_resolver()).clone();
        res_explicit.add_rule(
            CharTarget::Dc(3920),
            parse_dc_syntax(":~ [atom_dc] [atom_dc]")?,
        );
        res_explicit
            .add_rule(CharTarget::Dc(3921), parse_dc_syntax(":~ [any]* 3922")?);
        res_explicit.register_equivalence(
            DcChar::from_short(3921).to_u128(),
            DcChar::from_short(235).to_u128(),
        );
        res_explicit.register_equivalence(
            DcChar::from_short(3922).to_u128(),
            DcChar::from_short(236).to_u128(),
        );
        res_explicit.register_closing_delimiter(
            DcChar::from_short(3922).to_u128(),
            CharTarget::Dc(3921),
        );
        res_explicit.rebuild_framing_and_wrapper_tables();
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            explicit_id,
            Arc::new(res_explicit),
        );

        let policy = DcProjectionPolicy::strict()
            .with_unpinned_fallback_most_recent_node_id(fb_id);

        // 1. Root header pin discovery uses `fb_id` (not HEAD):
        // `3921` is only recognized as a document scope opener under `fb_id` (not HEAD).
        // Inside `3921..3922`, header pin `641 l<explicit_id>` is discovered and overrides `fb_id`.
        let mut pinned_in_custom_doc = DcMstring::new();
        for tok in [
            DcChar::from_short(3921),
            DcChar::from_short(641),
            DcChar::from_long(explicit_id),
            DcChar::from_short(3920),
            DcChar::from_u128(65),
            DcChar::from_u128(66),
            DcChar::from_short(3922),
        ] {
            pinned_in_custom_doc.push_char(tok);
        }
        let mut nav_mstr_pinned = DcDocumentNavigator::from_mstr_with_policy(
            &pinned_in_custom_doc,
            &policy,
        );
        assert_eq!(
            nav_mstr_pinned.document_most_recent_node_id(),
            Some(explicit_id)
        );
        assert_eq!(
            nav_mstr_pinned.pin_provenance(),
            DcPinProvenance::ExplicitPin
        );
        nav_mstr_pinned.validate_document(&policy)?;

        // Also when constructed via `from_mstr` (without policy) and then validated/stepped with `policy`:
        let mut nav_mstr_late =
            DcDocumentNavigator::from_mstr(&pinned_in_custom_doc);
        nav_mstr_late.validate_document(&policy)?;
        assert_eq!(
            nav_mstr_late.document_most_recent_node_id(),
            Some(explicit_id)
        );

        // 2. Non-stub navigation paths (`effective_resolver()`, `peek_token()`, `read_next_token()`)
        // on an unpinned document using `from_mstr_with_policy`, `from_dc_str_with_policy`, and
        // `from_dcmm_file_with_policy`:
        let mut unpinned_splice_doc = DcMstring::new();
        unpinned_splice_doc.push_char(DcChar::from_short(3923));
        unpinned_splice_doc.push_char(DcChar::from_short(517));
        let unpinned_dc_str = unpinned_splice_doc.to_dc_string()?;

        let mut nav_from_mstr = DcDocumentNavigator::from_mstr_with_policy(
            &unpinned_splice_doc,
            &policy,
        );
        assert_eq!(nav_from_mstr.document_most_recent_node_id(), Some(fb_id));
        assert_eq!(
            nav_from_mstr.pin_provenance(),
            DcPinProvenance::UnpinnedLegacyFallback
        );
        assert!(
            nav_from_mstr
                .effective_resolver()
                .is_splice_trigger_token(DcChar::from_short(3923).to_u128())
        );
        assert_eq!(nav_from_mstr.peek_token()?, Some(DcChar::from_u128(65)));
        assert_eq!(
            nav_from_mstr.read_next_token()?,
            Some(DcChar::from_u128(65))
        );
        assert_eq!(
            nav_from_mstr.read_next_token()?,
            Some(DcChar::from_short(517))
        );
        assert_eq!(nav_from_mstr.read_next_token()?, None);

        let mut nav_from_dc_str = DcDocumentNavigator::from_dc_str_with_policy(
            &unpinned_dc_str,
            &policy,
        );
        assert_eq!(nav_from_dc_str.document_most_recent_node_id(), Some(fb_id));
        assert_eq!(
            nav_from_dc_str.read_next_token()?,
            Some(DcChar::from_u128(65))
        );
        assert_eq!(
            nav_from_dc_str.read_next_token()?,
            Some(DcChar::from_short(517))
        );

        let mut tmp_file = tempfile::tempfile()?;
        std::io::Write::write_all(
            &mut tmp_file,
            unpinned_splice_doc.as_bytes(),
        )?;
        let mut nav_from_file =
            DcDocumentNavigator::from_dcmm_file_with_policy(
                tmp_file.try_clone()?,
                0,
                &policy,
            )?;
        assert_eq!(nav_from_file.document_most_recent_node_id(), Some(fb_id));
        assert_eq!(
            nav_from_file.read_next_token()?,
            Some(DcChar::from_u128(65))
        );
        assert_eq!(
            nav_from_file.read_next_token()?,
            Some(DcChar::from_short(517))
        );

        let nav_file_kv =
            DcDocumentNavigator::try_from_dcmm_file_with_kernel_version_number(
                tmp_file.try_clone()?,
                0,
                1,
            )?;
        assert_eq!(nav_file_kv.kernel_version(), BootstrapKernelVersion::V1);
        assert!(
            DcDocumentNavigator::try_from_dcmm_file_with_kernel_version_number(
                tmp_file, 0, 99,
            )
            .is_err()
        );

        Ok(())
    }
}
