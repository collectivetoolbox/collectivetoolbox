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

//! `LedgerBuilder` initialization, statement emission, embedded literal/comment/identifier interning, and syntax rule token encoding.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl LedgerBuilder {
    /// Initializes a `LedgerBuilder` from existing ledger nodes with default (`Csv`) provenance.
    #[cfg(test)]
    pub(super) fn from_existing(
        existing: Vec<LedgerNode>,
        single_valued_props: &HashSet<DcShorthand>,
        initial_token_labels: HashMap<DcShorthand, String>,
    ) -> Self {
        Self::from_existing_with_provenance(
            existing,
            single_valued_props,
            initial_token_labels,
            NodeProvenanceMap::default(),
        )
    }

    /// Initializes a `LedgerBuilder` from existing ledger nodes and indexes all active statements
    /// via `SeedGraphIndex::from_nodes_with_single_props`.
    pub(super) fn from_existing_with_provenance(
        existing: Vec<LedgerNode>,
        single_valued_props: &HashSet<DcShorthand>,
        initial_token_labels: HashMap<DcShorthand, String>,
        provenance_map: NodeProvenanceMap,
    ) -> Self {
        let mut token_labels = initial_token_labels;
        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes_with_single_props(
                existing,
                single_valued_props,
            );
        let write_state = SystemGraphWriteState::from_seed_index_and_provenance(
            &index,
            provenance_map,
        );

        for (&node_id, decoded) in &index.string_by_node_id {
            token_labels.insert(
                DcShorthand::Long(node_id),
                format_string_summary(decoded),
            );
        }
        for (&node_id, val) in &index.integer_by_node_id {
            token_labels.insert(DcShorthand::Long(node_id), val.to_string());
        }
        for node in &index.nodes {
            if !index.integer_by_node_id.contains_key(&node.id)
                && let Some(bound) =
                    NumericBoundValue::decode_tokens(&node.tokens)
            {
                token_labels
                    .insert(DcShorthand::Long(node.id), bound.summary_label());
            }
        }
        for (seed_key, &seed_id) in &index.seed_entity_ids {
            token_labels.insert(DcShorthand::Long(seed_id), seed_key.comment());
        }
        for node in &index.nodes {
            token_labels
                .entry(DcShorthand::Long(node.id))
                .or_insert_with(|| node.comment.clone());
        }

        let mut vary_as_to_format_variant = default_vary_as_to_format_variant();
        let sh_var_nick = sh(DC_DC_FORMAT_VARIATION_NICKNAME);
        for (&(subj, prop), cands) in &index.single_props_by_subj_prop {
            if prop == sh_var_nick {
                for &(_, _, val_tok) in cands {
                    if let DcShorthand::Long(str_id) = val_tok {
                        if let Some(nick) = index.string_by_node_id.get(&str_id)
                        {
                            vary_as_to_format_variant
                                .insert(nick.clone(), subj);
                        }
                    }
                }
            }
        }

        let mut stable_ident_to_shorthand = HashMap::from([
            ("Integer".to_string(), DcShorthand::Format(199)),
            ("Natural0".to_string(), DcShorthand::Format(200)),
            ("Natural1".to_string(), DcShorthand::Format(351)),
        ]);
        for (&(subj, prop), &(ident_has_a_id, _, val_tok)) in
            &index.active_single_props
        {
            if prop == sh(DC_PROGRAMMATIC_IDENTIFIER) {
                if let DcShorthand::Long(str_id) = val_tok
                    && let Some(ident) = index.string_by_node_id.get(&str_id)
                    && let Some(&stable_stmt_id) =
                        index.active_direct_stmts.get(&(
                            sh(DC_IS_STABLE),
                            DcShorthand::Long(ident_has_a_id),
                            sh(DC_BOOLEAN_TRUE),
                        ))
                    && index.active_direct_stmts.contains_key(&(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(stable_stmt_id),
                        sh(DC_COLLECTIVE_TOOLBOX),
                    ))
                {
                    stable_ident_to_shorthand.insert(ident.clone(), subj);
                }
            }
        }

        let mut multi_props_all_by_key: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            Vec<crate::seed_graph::ActivePropertyValue>,
        > = BTreeMap::new();
        for (&(subj, prop), entries) in &index.multi_props_by_subj_prop {
            for &entry in entries {
                multi_props_all_by_key
                    .entry((subj, prop, entry.value))
                    .or_default()
                    .push(entry);
            }
        }
        for cands in multi_props_all_by_key.values_mut() {
            cands.sort_by_key(|c| c.has_val_id);
        }

        let value_node_by_tokens = index.build_value_node_by_tokens();

        Self {
            write_state,
            appended_count: 0,
            superseded_count: 0,
            retracted_count: 0,
            token_labels,
            string_by_node_id: index.string_by_node_id,
            value_node_by_tokens,
            seed_entity_ids: index.seed_entity_ids,
            entity_class_by_id: index.entity_class_by_id,
            active_single_props: index.active_single_props,
            single_props_by_subj_prop: index.single_props_by_subj_prop,
            active_multi_props: index.active_multi_props,
            multi_props_all_by_key,
            active_multi_preferred: index.active_multi_preferred,
            active_preferred: index.active_preferred,
            preferred_all_by_subj_val: index.preferred_all_by_subj_val,
            active_direct_stmts: index.active_direct_stmts,
            direct_stmts_all: index.direct_stmts_all,
            active_for_each_stmts: index.active_for_each_stmts,
            for_each_stmts_all: index.for_each_stmts_all,
            orphaned_stmt_ids: index.orphaned_stmt_ids,
            stable_ident_to_shorthand,
            vary_as_to_format_variant,
        }
    }

    pub(super) fn get_node(&self, node_id: u128) -> Option<&LedgerNode> {
        self.write_state.get_node(node_id)
    }

    pub(super) fn is_manual_node(&self, node_id: u128) -> bool {
        self.write_state.is_manual_node(node_id)
    }

    pub(super) fn ensure_can_modify_csv_node(
        &self,
        target_id: u128,
        action: &str,
    ) -> Result<()> {
        self.write_state.ensure_can_modify_target(
            target_id,
            NodeProvenance::Csv,
            "CSV reconciliation",
            action,
        )
    }

    #[cfg(test)]
    pub(super) fn format_tokens_comment(&self, tokens: &[DcShorthand]) -> String {
        format_tokens_comment_with(&self.token_labels, tokens)
    }

    pub(super) fn append_raw_node_with_policy(
        &mut self,
        tokens: Vec<DcShorthand>,
        policy: DuplicatePolicy<'_>,
        label: &str,
    ) -> Result<u128> {
        let next_id = self.write_state.validate_and_append_node(
            tokens,
            NodeProvenance::Csv,
            None,
            None,
            policy,
            label,
        )?;
        self.appended_count = self.appended_count.saturating_add(1);
        Ok(next_id)
    }

    pub(super) fn append_statement_node(
        &mut self,
        verb: DcShorthand,
        subj: DcShorthand,
        obj: DcShorthand,
    ) -> Result<u128> {
        let policy = if (verb == sh(DC_HAS_A) && obj != sh(DC_PREFERRED))
            || (verb == sh(DC_IS_INSTANCE_OF)
                && subj == sh(DC_ENCLOSING_DOCUMENT))
        {
            DuplicatePolicy::AllowDistinctInstance
        } else {
            DuplicatePolicy::ForbidActiveDuplicate
        };
        self.append_raw_node_with_policy(
            encode_statement_tokens(verb, subj, obj),
            policy,
            "statement",
        )
    }

    pub(super) fn try_unretract_statement_node(
        &mut self,
        verb: DcShorthand,
        subj: DcShorthand,
        obj: DcShorthand,
    ) -> Result<Option<u128>> {
        let tokens = encode_statement_tokens(verb, subj, obj);
        let Some((reactivated_id, _)) = self
            .write_state
            .try_unretract_matching_node(&tokens, NodeProvenance::Csv)?
        else {
            return Ok(None);
        };
        self.appended_count = self.appended_count.saturating_add(1);
        self.retracted_count = self.retracted_count.saturating_add(1);
        Ok(Some(reactivated_id))
    }

    pub(super) fn try_unretract_property_pair(
        &mut self,
        subj: DcShorthand,
        prop: DcShorthand,
        val_tok: DcShorthand,
    ) -> Result<Option<(u128, u128)>> {
        let Some(pair) = self.write_state.try_unretract_property_pair(
            subj,
            prop,
            val_tok,
            NodeProvenance::Csv,
        )?
        else {
            return Ok(None);
        };
        self.appended_count = self.appended_count.saturating_add(2);
        self.retracted_count = self.retracted_count.saturating_add(2);
        Ok(Some(pair))
    }

    pub(super) fn get_or_insert_value_node(
        &mut self,
        tokens: Vec<DcShorthand>,
        summary_label: String,
    ) -> Result<u128> {
        if let Some(&existing_id) = self.value_node_by_tokens.get(&tokens) {
            if !summary_label.is_empty() {
                self.token_labels
                    .entry(DcShorthand::Long(existing_id))
                    .or_insert(summary_label);
            }
            return Ok(existing_id);
        }
        if let Some((reactivated_id, _)) = self
            .write_state
            .try_unretract_matching_node(&tokens, NodeProvenance::Csv)?
        {
            self.appended_count = self.appended_count.saturating_add(1);
            self.retracted_count = self.retracted_count.saturating_add(1);
            self.value_node_by_tokens
                .insert(tokens.clone(), reactivated_id);
            if !summary_label.is_empty() {
                self.token_labels
                    .insert(DcShorthand::Long(reactivated_id), summary_label);
            }
            if let Some(decoded_str) = decode_string_value_tokens(&tokens) {
                self.string_by_node_id.insert(reactivated_id, decoded_str);
            }
            return Ok(reactivated_id);
        }
        let id = self.append_raw_node_with_policy(
            tokens.clone(),
            DuplicatePolicy::ForbidActiveDuplicate,
            "value node",
        )?;
        self.value_node_by_tokens.insert(tokens.clone(), id);
        if !summary_label.is_empty() {
            self.token_labels
                .insert(DcShorthand::Long(id), summary_label);
        }
        if let Some(decoded_str) = decode_string_value_tokens(&tokens) {
            self.string_by_node_id.insert(id, decoded_str);
        }
        Ok(id)
    }

    pub(super) fn ensure_seed_entity(&mut self, key: &SeedEntityKey) -> Result<u128> {
        if let Some(&id) = self.seed_entity_ids.get(key) {
            return Ok(id);
        }
        let class_dc = key.class_dc();
        let entity_id = self.append_statement_node(
            sh(DC_IS_INSTANCE_OF),
            sh(DC_ENCLOSING_DOCUMENT),
            sh(class_dc),
        )?;
        self.seed_entity_ids.insert(key.clone(), entity_id);
        self.token_labels
            .insert(DcShorthand::Long(entity_id), key.comment());
        Ok(entity_id)
    }

    pub(super) fn is_standalone_internable_frame(tokens: &[DcShorthand]) -> bool {
        let sh_lit_open = sh(DC_BEGIN_LITERAL);
        let sh_lit_close = sh(DC_END_LITERAL);
        let sh_escape = sh(DC_ESCAPE);
        (tokens.first() == Some(&sh_lit_open)
            && find_closed_delimited_span(tokens, 0, sh_lit_close, sh_escape)
                == Some(tokens.len().saturating_sub(1)))
            || crate::seed_graph::SeedGraphIndex::is_closed_comment_node(tokens)
            || crate::seed_graph::SeedGraphIndex::is_closed_identifier_node(
                tokens,
            )
    }

    pub(super) fn unescape_frame_payload_for_bare_node(
        raw_inner: &[DcShorthand],
    ) -> Vec<DcShorthand> {
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let mut out = Vec::with_capacity(raw_inner.len());
        let mut cur = 0usize;
        while let Some(&tok) = raw_inner.get(cur) {
            if tok == sh_quote_atom {
                out.push(tok);
                if let Some(&next_tok) = raw_inner.get(cur.saturating_add(1)) {
                    if next_tok == sh_escape
                        && let Some(&esc_tok) =
                            raw_inner.get(cur.saturating_add(2))
                    {
                        if esc_tok == sh_escape || esc_tok == sh_quote_atom {
                            out.push(sh_escape);
                        }
                        out.push(esc_tok);
                        cur = cur.saturating_add(3);
                        continue;
                    }
                    out.push(next_tok);
                    cur = cur.saturating_add(2);
                } else {
                    cur = cur.saturating_add(1);
                }
                continue;
            }
            if tok == sh_escape {
                if let Some(&escaped) = raw_inner.get(cur.saturating_add(1)) {
                    if escaped == sh_escape || escaped == sh_quote_atom {
                        out.push(sh_escape);
                    }
                    out.push(escaped);
                    cur = cur.saturating_add(2);
                } else {
                    out.push(tok);
                    cur = cur.saturating_add(1);
                }
                continue;
            }
            out.push(tok);
            cur = cur.saturating_add(1);
        }
        out
    }

    /// Returns `(end_idx, Option<header_end_for_bare_or_zero_for_whole_frame>)`:
    /// - `Some((end_idx, None))` -> copy `tokens[idx..=end_idx]` verbatim without interning.
    /// - `Some((end_idx, Some(0)))` -> intern whole `tokens[idx..=end_idx]` frame (e.g. `.WASM` `Routine` inside `1927..1928`).
    /// - `Some((end_idx, Some(header_end)))` (`header_end > idx`) -> keep `tokens[idx..header_end]` + `tokens[end_idx]` in parent and intern bare unescaped payload `tokens[header_end..end_idx]`.
    pub(super) fn classify_internable_frame(
        tokens: &[DcShorthand],
        idx: usize,
        include_comments_and_idents: bool,
    ) -> Option<(usize, Option<usize>)> {
        use crate::seed_graph::SeedGraphIndex;

        let tok = *tokens.get(idx)?;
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
        let sh_escape = sh(DC_ESCAPE);

        if tok == sh_lit_open {
            let end_idx = find_closed_delimited_span(
                tokens,
                idx,
                sh_lit_close,
                sh_escape,
            )?;
            if tokens.get(idx.saturating_add(1)) == Some(&sh(DC_BEGIN_TYPE_DEF))
                && tokens.get(idx.saturating_add(2))
                    == Some(&sh(DC_TYPE_ROUTINE))
            {
                return Some((end_idx, Some(0)));
            }
            if SeedGraphIndex::is_atom_dc_literal_header(tokens, idx) {
                return Some((end_idx, None));
            }
            let header_end = if tokens.get(idx.saturating_add(1))
                == Some(&sh(DC_BEGIN_TYPE_DEF))
            {
                let Some(type_end) = SeedGraphIndex::find_matching_type_def_end(
                    tokens,
                    idx.saturating_add(1),
                    end_idx,
                ) else {
                    return Some((end_idx, None));
                };
                type_end.saturating_add(1)
            } else if let Some(&nx1) = tokens.get(idx.saturating_add(1))
                && (nx1 == sh(DC_TYPE_STRING)
                    || matches!(nx1, DcShorthand::Format(_)))
                && idx.saturating_add(2) <= end_idx
            {
                idx.saturating_add(2)
            } else {
                idx.saturating_add(1)
            };
            let raw_inner = tokens.get(header_end..end_idx)?;
            if raw_inner.is_empty()
                || raw_inner.first() == Some(&sh(DC_START_ENCAPSULATION_UTF8))
                || (raw_inner.len() == 1
                    && matches!(raw_inner.first(), Some(DcShorthand::Long(_))))
            {
                return Some((end_idx, None));
            }
            let bare_preview =
                Self::unescape_frame_payload_for_bare_node(raw_inner);
            if !SeedGraphIndex::is_bare_payload_value_node(&bare_preview) {
                return Some((end_idx, None));
            }
            return Some((end_idx, Some(header_end)));
        }

        if tok == sh_cmt_inline
            || tok == sh_cmt_nl
            || tok == sh_blk_inline
            || tok == sh_blk_nl
        {
            if !include_comments_and_idents {
                return None;
            }
            let close_tok = if tok == sh_cmt_inline || tok == sh_cmt_nl {
                sh_cmt_close
            } else {
                sh_blk_close
            };
            let end_idx =
                find_closed_delimited_span(tokens, idx, close_tok, sh_escape)?;
            let header_end = idx.saturating_add(1);
            let raw_inner = tokens.get(header_end..end_idx)?;
            if raw_inner.is_empty()
                || (raw_inner.len() == 1
                    && matches!(raw_inner.first(), Some(DcShorthand::Long(_))))
            {
                return Some((end_idx, None));
            }
            let bare_preview =
                Self::unescape_frame_payload_for_bare_node(raw_inner);
            if !SeedGraphIndex::is_bare_payload_value_node(&bare_preview) {
                return Some((end_idx, None));
            }
            return Some((end_idx, Some(header_end)));
        }

        if tok == sh_ident_open {
            if !include_comments_and_idents {
                return None;
            }
            let end_idx = find_closed_delimited_span(
                tokens,
                idx,
                sh_ident_close,
                sh_escape,
            )?;
            let slice = tokens.get(idx..=end_idx)?;
            if !SeedGraphIndex::is_closed_identifier_node(slice) {
                return Some((end_idx, None));
            }
            let header_end = if let Some(&fmt_tok) =
                tokens.get(idx.saturating_add(1))
                && matches!(fmt_tok, DcShorthand::Format(_))
                && idx.saturating_add(2) < end_idx
            {
                idx.saturating_add(2)
            } else if tokens.get(idx.saturating_add(1))
                == Some(&sh(DC_BEGIN_TYPE_DEF))
                && let Some(type_end) =
                    SeedGraphIndex::find_matching_type_def_end(
                        tokens,
                        idx.saturating_add(1),
                        end_idx,
                    )
                && type_end.saturating_add(1) < end_idx
            {
                type_end.saturating_add(1)
            } else {
                idx.saturating_add(1)
            };
            let raw_inner = tokens.get(header_end..end_idx)?;
            if raw_inner.is_empty()
                || (raw_inner.len() == 1
                    && matches!(raw_inner.first(), Some(DcShorthand::Long(_))))
            {
                return Some((end_idx, None));
            }
            let bare_preview =
                Self::unescape_frame_payload_for_bare_node(raw_inner);
            if !SeedGraphIndex::is_bare_payload_value_node(&bare_preview) {
                return Some((end_idx, None));
            }
            return Some((end_idx, Some(header_end)));
        }

        None
    }

    pub(super) fn intern_embedded_frames_in_value_node(
        &mut self,
        tokens: &[DcShorthand],
    ) -> Result<Vec<DcShorthand>> {
        let sh_lit_open = sh(DC_BEGIN_LITERAL);
        let sh_ident_open = sh(DC_BEGIN_IDENTIFIER);
        let sh_cmt_inline = sh(DC_BEGIN_SINGLE_LINE_COMMENT);
        let sh_cmt_nl = sh(DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE);
        let sh_blk_inline = sh(DC_BEGIN_BLOCK_COMMENT);
        let sh_blk_nl = sh(DC_BEGIN_BLOCK_COMMENT_NEW_LINE);
        let sh_escape = sh(DC_ESCAPE);
        let sh_quote_atom = sh(DC_QUOTE_FOLLOWING_DC_AS_ATOM);
        let sh_atom = sh(DC_EVALUATE_VALUE_AS_ATOM);

        // Standalone `[string]` (`Dc 260..261`), standalone comment
        // (`246/247..248`, `249/250..251`), or standalone identifier (`270..271`)
        // nodes must keep their frame verbatim rather than self-interning.
        if Self::is_standalone_internable_frame(tokens) {
            return Ok(tokens.to_vec());
        }
        if !tokens.iter().any(|&t| {
            t == sh_lit_open
                || t == sh_ident_open
                || t == sh_cmt_inline
                || t == sh_cmt_nl
                || t == sh_blk_inline
                || t == sh_blk_nl
        }) {
            return Ok(tokens.to_vec());
        }

        let mut out = Vec::with_capacity(tokens.len());
        let mut idx = 0usize;
        while let Some(&tok) = tokens.get(idx) {
            if tok == sh_escape || tok == sh_quote_atom {
                out.push(tok);
                if let Some(&escaped) = tokens.get(idx.saturating_add(1)) {
                    out.push(escaped);
                    idx = idx.saturating_add(2);
                } else {
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            if out.last().copied() != Some(sh_atom)
                && let Some((end_idx, mode)) =
                    Self::classify_internable_frame(tokens, idx, true)
                && let Some(frame_slice) = tokens.get(idx..=end_idx)
            {
                match mode {
                    None => out.extend_from_slice(frame_slice),
                    Some(0) => {
                        let interned_id = self.get_or_insert_value_node(
                            frame_slice.to_vec(),
                            String::new(),
                        )?;
                        out.push(DcShorthand::Long(interned_id));
                    }
                    Some(header_end) => {
                        let header_slice = tokens
                            .get(idx..header_end)
                            .context("Invalid frame header slice")?;
                        let raw_inner = tokens
                            .get(header_end..end_idx)
                            .context("Invalid frame inner slice")?;
                        let closer_tok = *tokens
                            .get(end_idx)
                            .context("Invalid frame closer index")?;
                        let bare_tokens =
                            Self::unescape_frame_payload_for_bare_node(
                                raw_inner,
                            );
                        let interned_id = self.get_or_insert_value_node(
                            bare_tokens,
                            String::new(),
                        )?;
                        out.extend_from_slice(header_slice);
                        out.push(DcShorthand::Long(interned_id));
                        out.push(closer_tok);
                    }
                }
                idx = end_idx.saturating_add(1);
                continue;
            }
            out.push(tok);
            idx = idx.saturating_add(1);
        }
        Ok(out)
    }

    pub(super) fn canonicalize_multi_prop_value_tok(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
        val_tok: DcShorthand,
    ) -> DcShorthand {
        if self
            .multi_props_all_by_key
            .contains_key(&(subj, prop, val_tok))
        {
            return val_tok;
        }
        for &(s, p, existing_val) in self.multi_props_all_by_key.keys() {
            if s == subj
                && p == prop
                && self
                    .write_state
                    .are_active_values_equivalent(existing_val, val_tok)
            {
                return existing_val;
            }
        }
        val_tok
    }

    pub(super) fn canonicalize_preferred_value_tok(
        &self,
        subj: DcShorthand,
        val_tok: DcShorthand,
    ) -> DcShorthand {
        if self.active_preferred.contains_key(&(subj, val_tok)) {
            return val_tok;
        }
        for &(s, existing_val) in self.active_preferred.keys() {
            if s == subj
                && self
                    .write_state
                    .are_active_values_equivalent(existing_val, val_tok)
            {
                return existing_val;
            }
        }
        val_tok
    }

    pub(super) fn resolve_value_spec(&mut self, spec: &ValueSpec) -> Result<DcShorthand> {
        match spec {
            ValueSpec::Direct(shorthand) => Ok(*shorthand),
            ValueSpec::SeedEntity(key) => {
                let id = self.ensure_seed_entity(key)?;
                Ok(DcShorthand::Long(id))
            }
            ValueSpec::ValueNode { tokens, comment } => {
                // 1. Exact raw token match.
                if let Some(&existing_id) =
                    self.value_node_by_tokens.get(tokens)
                {
                    self.token_labels
                        .entry(DcShorthand::Long(existing_id))
                        .or_insert_with(|| comment.clone());
                    return Ok(DcShorthand::Long(existing_id));
                }

                // 2. Expanded-equivalence active match (prefers newest active ID
                // across whole-frame and bare-payload representations, guaranteeing
                // zero churn on untouched historical graph nodes).
                let expanded = self.write_state.expand_tokens_active(tokens);
                if let Some(existing_id) = self
                    .write_state
                    .find_active_value_by_expanded_tokens(&expanded)
                {
                    self.token_labels
                        .entry(DcShorthand::Long(existing_id))
                        .or_insert_with(|| comment.clone());
                    return Ok(DcShorthand::Long(existing_id));
                }

                // 3. Expanded-equivalence retracted match (cancel Dc 592).
                if let Some((reactivated_id, _)) = self
                    .write_state
                    .try_unretract_matching_expanded_value_node(
                        &expanded,
                        NodeProvenance::Csv,
                    )?
                {
                    self.appended_count = self.appended_count.saturating_add(1);
                    self.retracted_count =
                        self.retracted_count.saturating_add(1);
                    if let Some(reactivated_tokens) =
                        self.get_node(reactivated_id).map(|n| n.tokens.clone())
                    {
                        self.value_node_by_tokens
                            .insert(reactivated_tokens.clone(), reactivated_id);
                        if let Some(decoded_str) =
                            decode_string_value_tokens(&reactivated_tokens)
                        {
                            self.string_by_node_id
                                .insert(reactivated_id, decoded_str);
                        }
                    }
                    self.token_labels.insert(
                        DcShorthand::Long(reactivated_id),
                        comment.clone(),
                    );
                    return Ok(DcShorthand::Long(reactivated_id));
                }

                // 6. Genuinely new or edited value node: intern frames and append.
                let normalized_tokens =
                    self.intern_embedded_frames_in_value_node(tokens)?;
                let id = self.get_or_insert_value_node(
                    normalized_tokens,
                    comment.clone(),
                )?;
                Ok(DcShorthand::Long(id))
            }
            ValueSpec::PatternNode { rule, comment } => {
                let tokens = self.encode_syntax_rule_tokens(rule)?;
                let id =
                    self.get_or_insert_value_node(tokens, comment.clone())?;
                Ok(DcShorthand::Long(id))
            }
            ValueSpec::FormatExprNode { expr, raw_comment } => {
                let tokens = self.encode_format_expr_tokens(expr)?;
                if tokens.len() == 1 {
                    if let Some(&single) = tokens.first() {
                        return Ok(single);
                    }
                }
                let id =
                    self.get_or_insert_value_node(tokens, raw_comment.clone())?;
                Ok(DcShorthand::Long(id))
            }
        }
    }

    pub(super) fn encode_syntax_rule_tokens(
        &mut self,
        rule: &DcSyntaxRule,
    ) -> Result<Vec<DcShorthand>> {
        let mut tokens = Vec::new();
        self.encode_syntax_pattern_tokens(&rule.pattern, &mut tokens)?;
        if let Some(action) = &rule.action {
            self.encode_syntax_action_tokens(action, &mut tokens)?;
        }
        if tokens.is_empty() {
            tokens.push(sh(DC_SELF_REFERENCE));
        }
        Ok(tokens)
    }

    pub(super) fn encode_syntax_pattern_tokens(
        &mut self,
        pattern: &SyntaxPattern,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        match pattern {
            SyntaxPattern::Sequence(elements) => {
                for elem in elements {
                    self.encode_syntax_element_tokens(elem, out)?;
                }
            }
            SyntaxPattern::Alternation(branches) => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_ALTERNATION));
                for branch in branches {
                    out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                    self.encode_syntax_pattern_tokens(branch, out)?;
                    out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                }
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
        }
        Ok(())
    }

    pub(super) fn encode_syntax_element_tokens(
        &mut self,
        elem: &SyntaxElement,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        match &elem.term {
            SyntaxTerm::SelfChar => {
                out.push(sh(DC_SELF_REFERENCE));
            }
            SyntaxTerm::CharRef(target) => {
                push_pattern_char_target(out, target);
            }
            SyntaxTerm::CharRange { start, end } => {
                out.push(sh(DC_VALUE_RANGE));
                out.push(sh(DC_TYPE_ATOM_DC));
                push_pattern_char_target(out, start);
                push_pattern_char_target(out, end);
            }
            SyntaxTerm::CharSet { negated, members } => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(if *negated {
                    DC_NEGATED_PATTERN
                } else {
                    DC_PATTERN_ALTERNATION
                }));
                for member in members {
                    push_pattern_char_target(out, member);
                }
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            SyntaxTerm::RuleRef { target } => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_SUBPATTERN_MATCH));
                push_pattern_char_target(out, target);
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            SyntaxTerm::NamedConstruct {
                name,
                subtype,
                capture_var,
            } => {
                if name == "script" {
                    let Some(script_name) = subtype
                        .as_ref()
                        .and_then(SubtypeConstraint::as_target_str)
                    else {
                        bail!("Missing script name in [script:...] construct");
                    };
                    let normalized_script = if script_name.starts_with('.') {
                        script_name.to_string()
                    } else {
                        format!(".{script_name}")
                    };
                    let construct_id = self.ensure_seed_entity(
                        &SeedEntityKey::Script(normalized_script),
                    )?;
                    out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                    out.push(sh(DC_SUBPATTERN_MATCH));
                    out.push(DcShorthand::Long(construct_id));
                    if let Some(var) = capture_var {
                        let var_id = self.get_or_insert_value_node(
                            encode_string_value_tokens(var),
                            format!("${var}"),
                        )?;
                        out.push(sh(DC_PATTERN_CAPTURE));
                        out.push(DcShorthand::Long(var_id));
                    }
                    out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                } else {
                    let construct_id = self.ensure_seed_entity(
                        &SeedEntityKey::NamedConstruct(name.clone()),
                    )?;
                    out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                    out.push(sh(DC_SUBPATTERN_MATCH));
                    if let Some(sub) = subtype {
                        out.push(sh(DC_TYPE_UNION));
                        out.push(DcShorthand::Long(construct_id));
                        self.encode_named_construct_subtype_tokens(
                            name, sub, out,
                        )?;
                    } else {
                        out.push(DcShorthand::Long(construct_id));
                    }
                    if let Some(var) = capture_var {
                        let var_id = self.get_or_insert_value_node(
                            encode_string_value_tokens(var),
                            format!("${var}"),
                        )?;
                        out.push(sh(DC_PATTERN_CAPTURE));
                        out.push(DcShorthand::Long(var_id));
                    }
                    out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                }
            }
            SyntaxTerm::Group(inner) => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                self.encode_syntax_pattern_tokens(inner, out)?;
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
        }

        match elem.quantifier {
            Quantifier::ExactOne => {}
            Quantifier::ZeroOrMore => {
                let zero_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(0),
                    "0".to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(zero_id));
                out.push(sh(DC_OPTIONAL_ABSENT));
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            Quantifier::OneOrMore => {
                let one_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(1),
                    "1".to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(one_id));
                out.push(sh(DC_OPTIONAL_ABSENT));
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            Quantifier::Optional => {
                let zero_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(0),
                    "0".to_string(),
                )?;
                let one_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(1),
                    "1".to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(zero_id));
                out.push(DcShorthand::Long(one_id));
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
            Quantifier::Range { min, max } => {
                // Reason for fallback: usize quantifier bounds always fit in u128 on all targets.
                let min_u128 = u128::try_from(min).unwrap_or(0);
                let min_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(min_u128),
                    min.to_string(),
                )?;
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                out.push(sh(DC_PATTERN_REPETITION));
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(min_id));
                if let Some(max_val) = max {
                    // Reason for fallback: usize quantifier bounds always fit in u128 on all targets.
                    let max_u128 = u128::try_from(max_val).unwrap_or(0);
                    let max_id = self.get_or_insert_value_node(
                        encode_integer_value_tokens(max_u128),
                        max_val.to_string(),
                    )?;
                    out.push(DcShorthand::Long(max_id));
                } else {
                    out.push(sh(DC_OPTIONAL_ABSENT));
                }
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
            }
        }
        Ok(())
    }

    pub(super) fn encode_named_construct_subtype_tokens(
        &mut self,
        name: &str,
        sub: &SubtypeConstraint,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        match sub {
            SubtypeConstraint::BoundVar(var_name) => {
                let var_id = self.get_or_insert_value_node(
                    encode_string_value_tokens(var_name),
                    format!("${var_name}"),
                )?;
                out.push(sh(DC_REFERENCE_BOUND_VALUE));
                out.push(DcShorthand::Long(var_id));
                Ok(())
            }
            SubtypeConstraint::Data { format, bytes, .. } => {
                match (format, bytes) {
                    (Some(fmt), Some(bytes)) => {
                        let fmt_sh = self
                            .resolve_stable_format_or_shorthand(fmt, "data")?;
                        // Reason for fallback: usize byte length fits in u128 on all targets.
                        let bytes_u128 = u128::try_from(*bytes).unwrap_or(0);
                        let int_id = self.get_or_insert_value_node(
                            encode_integer_value_tokens(bytes_u128),
                            bytes.to_string(),
                        )?;
                        out.push(sh(DC_TYPE_UNION));
                        out.push(fmt_sh);
                        out.push(sh(DC_DATA_BYTE_LENGTH));
                        out.push(DcShorthand::Long(int_id));
                        Ok(())
                    }
                    (None, Some(bytes)) => {
                        // Reason for fallback: usize byte length fits in u128 on all targets.
                        let bytes_u128 = u128::try_from(*bytes).unwrap_or(0);
                        let int_id = self.get_or_insert_value_node(
                            encode_integer_value_tokens(bytes_u128),
                            bytes.to_string(),
                        )?;
                        out.push(sh(DC_DATA_BYTE_LENGTH));
                        out.push(DcShorthand::Long(int_id));
                        Ok(())
                    }
                    (Some(fmt), None) => {
                        let fmt_sh = self
                            .resolve_stable_format_or_shorthand(fmt, "data")?;
                        out.push(fmt_sh);
                        Ok(())
                    }
                    (None, None) => {
                        bail!("Empty [data:] constraint");
                    }
                }
            }
            SubtypeConstraint::Number(num) => {
                self.encode_number_subtype_tokens(num, out)
            }
            SubtypeConstraint::LengthRange { min, max } => {
                let min_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(*min),
                    min.to_string(),
                )?;
                let max_id = self.get_or_insert_value_node(
                    encode_integer_value_tokens(*max),
                    max.to_string(),
                )?;
                out.push(sh(DC_VALUE_RANGE));
                out.push(DcShorthand::Format(200));
                out.push(DcShorthand::Long(min_id));
                out.push(DcShorthand::Long(max_id));
                Ok(())
            }
            SubtypeConstraint::Pattern(nested_pat) => {
                out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
                self.encode_syntax_pattern_tokens(nested_pat, out)?;
                out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
                Ok(())
            }
            SubtypeConstraint::Target(trimmed) => {
                if trimmed == "Routine" {
                    out.push(sh(DC_TYPE_ROUTINE));
                    return Ok(());
                }
                if let Ok(shorthand) = DcShorthand::parse(trimmed)
                    && matches!(
                        shorthand,
                        DcShorthand::Format(_) | DcShorthand::Short(_)
                    )
                {
                    out.push(shorthand);
                    return Ok(());
                }
                if name == "list" || name.starts_with("list(") {
                    if trimmed == "Semantic:fileflag" {
                        let script_id =
                            self.ensure_seed_entity(&SeedEntityKey::Script(
                                ".Semantic:fileflag".to_string(),
                            ))?;
                        out.push(DcShorthand::Long(script_id));
                        return Ok(());
                    }
                    let elem_construct_id = self.ensure_seed_entity(
                        &SeedEntityKey::NamedConstruct(trimmed.to_string()),
                    )?;
                    out.push(DcShorthand::Long(elem_construct_id));
                    return Ok(());
                }
                if name == "format" || name == "type" || name == "typed_data" {
                    let script_name = if trimmed.starts_with('.') {
                        trimmed.to_string()
                    } else if trimmed.starts_with("Formats:") {
                        format!(".{trimmed}")
                    } else {
                        format!(".Formats:{trimmed}")
                    };
                    let script_id = self.ensure_seed_entity(
                        &SeedEntityKey::Script(script_name),
                    )?;
                    out.push(DcShorthand::Long(script_id));
                    return Ok(());
                }
                bail!(
                    "Unsupported structured subtype constraint '[{name}:{trimmed}]'"
                )
            }
        }
    }

    pub(super) fn resolve_stable_format_or_shorthand(
        &self,
        raw: &str,
        context_construct: &str,
    ) -> Result<DcShorthand> {
        if let Some(&shorthand) = self.stable_ident_to_shorthand.get(raw) {
            return Ok(shorthand);
        }
        let parsed = DcShorthand::parse(raw).with_context(|| {
            format!(
                "Unsupported [{context_construct}:{raw}] format reference (must be a format shorthand f<N> or a @stable_ident() identifier)"
            )
        })?;
        ensure!(
            matches!(parsed, DcShorthand::Format(_)),
            "Expected Format shorthand in [{context_construct}:{raw}], found {parsed}"
        );
        Ok(parsed)
    }

    pub(super) fn encode_number_subtype_tokens(
        &mut self,
        num: &NumberSubtypeConstraint,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        if let (Some(fmt), None, None) =
            (&num.format, num.lower_bound, num.upper_bound)
        {
            let fmt_sh =
                self.resolve_stable_format_or_shorthand(fmt, "number")?;
            out.push(fmt_sh);
            return Ok(());
        }

        let domain_tok = if let Some(part) = &num.format {
            self.resolve_stable_format_or_shorthand(part, "number")
                .with_context(|| {
                    format!(
                        "Unsupported clause '{part}' in [number:{}] subtype constraint",
                        num.format_dsl()
                    )
                })?
        } else {
            sh(DC_TYPE_NUMBER)
        };

        out.push(sh(DC_VALUE_RANGE));
        out.push(domain_tok);
        for bound_opt in [num.lower_bound, num.upper_bound] {
            match bound_opt {
                None => {
                    out.push(sh(DC_OPTIONAL_ABSENT));
                }
                Some((is_exclusive, bound_val)) => {
                    if is_exclusive {
                        out.push(sh(DC_EXCLUSIVE_RANGE_ENDPOINT));
                    }
                    let bound_id = self.get_or_insert_value_node(
                        bound_val.encode_tokens(),
                        bound_val.summary_label(),
                    )?;
                    out.push(DcShorthand::Long(bound_id));
                }
            }
        }
        Ok(())
    }

    pub(super) fn encode_syntax_action_tokens(
        &mut self,
        action: &SyntaxAction,
        out: &mut Vec<DcShorthand>,
    ) -> Result<()> {
        let method_tok = if action.method == "lang.assign" {
            sh(DC_LANG_ASSIGN)
        } else if let Ok(parsed_sh) = DcShorthand::parse(&action.method) {
            parsed_sh
        } else {
            bail!(
                "Unsupported string syntax action method {:?}; map action routine to a canonical Dc",
                action.method
            );
        };
        out.push(sh(DC_BEGIN_ASSOCIATIVITY_GROUP));
        out.push(sh(DC_PATTERN_REPLACEMENT));
        out.push(sh(DC_ROUTINE_INVOCATION));
        out.push(method_tok);
        for arg in &action.args {
            match arg {
                ActionArg::Variable(var) => {
                    let var_id = self.get_or_insert_value_node(
                        encode_string_value_tokens(var),
                        format!("${var}"),
                    )?;
                    out.push(sh(DC_REFERENCE_NAMED_OBJECT));
                    out.push(DcShorthand::Long(var_id));
                }
                ActionArg::Literal(lit) => {
                    let lit_id = self.get_or_insert_value_node(
                        encode_string_value_tokens(lit),
                        format!("{lit:?}"),
                    )?;
                    out.push(DcShorthand::Long(lit_id));
                }
            }
        }
        out.push(sh(DC_END_ASSOCIATIVITY_GROUP));
        Ok(())
    }

    pub(super) fn encode_format_expr_tokens(
        &mut self,
        expr: &FormatExpr,
    ) -> Result<Vec<DcShorthand>> {
        let dc_tokens = encode_dc_stream(expr);
        let sh_begin_param = sh(DC_BEGIN_PARAMETER);
        let mut shorthands = Vec::with_capacity(dc_tokens.len());
        let mut prev_sh = None;
        for tok in dc_tokens {
            match tok {
                DcToken::Dc(shorthand) => {
                    shorthands.push(shorthand);
                    prev_sh = Some(shorthand);
                }
                DcToken::NamedType(name) => {
                    if prev_sh == Some(sh_begin_param) {
                        if let Some(&variant_sh) =
                            self.vary_as_to_format_variant.get(&name)
                        {
                            shorthands.push(variant_sh);
                            prev_sh = Some(variant_sh);
                            continue;
                        }
                    }
                    let seed_key = SeedEntityKey::NamedConstruct(name.clone());
                    let resolved = if let Some(&construct_id) =
                        self.seed_entity_ids.get(&seed_key)
                    {
                        DcShorthand::Long(construct_id)
                    } else if let Ok(int_val) = name.parse::<u128>() {
                        let int_id = self.get_or_insert_value_node(
                            encode_integer_value_tokens(int_val),
                            int_val.to_string(),
                        )?;
                        DcShorthand::Long(int_id)
                    } else {
                        // Reason for fallback: unquoted literal names are used as-is; quoted strings unescape interior quotes.
                        let clean = name
                            .strip_prefix('"')
                            .and_then(|s| s.strip_suffix('"'))
                            .map_or_else(
                                || name.clone(),
                                |s| s.replace("\\\"", "\""),
                            );
                        let str_id = self.get_or_insert_value_node(
                            encode_string_value_tokens(&clean),
                            format!("{clean:?}"),
                        )?;
                        DcShorthand::Long(str_id)
                    };
                    shorthands.push(resolved);
                    prev_sh = Some(resolved);
                }
            }
        }
        Ok(shorthands)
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
    use crate::dc::DC_WILDCARD_PATTERN;
    use crate::shared::{BidiClass, GeneralCategory};
    use ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START;

    fn sample_dc_defn(short_id: usize, name: &str, desc: &str) -> DcDefn {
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
            aliases: vec!["test-alias".to_string()],
            formal_aliases: Vec::new(),
            cross_references: Vec::new(),
            annotations: Vec::new(),
            implies: vec!["571".to_string()],
            based_on: Vec::new(),
            os_associations: Vec::new(),
            magic_names: Vec::new(),
            syntax: Some(parse_dc_syntax(":~").unwrap()),
            closes: None,
            description: desc.to_string(),
            format: None,
            source_file: "test.csv".to_string(),
            line_number: 2,
        }
    }


    #[crate::ctb_test]
    fn test_arbitrary_base_n_format_param_application_and_dc9() -> Result<()> {
        use crate::dc::DC_FORMAT_PARAM_APPLICATION;
        use crate::dc_def::FormatDetails;
        use crate::syntax::{DatasetRuleResolver, SyntaxRuleResolver};

        // 1. Test arbitrary Natural1 base (e.g. radix=123) in FormatExpr::Apply
        let mut fv_base =
            sample_dc_defn(354, "A radix in a number system", "Base");
        fv_base.dc_id = 2_228_578;
        fv_base.script = ".Formats:format_variant".to_string();
        fv_base.format = Some(FormatDetails {
            vary_as: Some("radix".to_string()),
            ..FormatDetails::default()
        });

        let mut base123 = sample_dc_defn(999, "Base 123 numeral", "Base123");
        base123.dc_id = 2_229_223;
        base123.script = ".Formats:number".to_string();
        base123.decompositions = vec!["<equiv>f350(radix=123)".to_string()];
        base123.format = Some(FormatDetails::default());

        let scripts = BTreeSet::from([
            ".Formats:format_variant".to_string(),
            ".Formats:number".to_string(),
        ]);
        let (nodes, _) = update_ledger_in_memory(
            Vec::new(),
            &[],
            &[fv_base, base123],
            &scripts,
            None,
        )?;
        let index = crate::seed_graph::SeedGraphIndex::from_nodes(nodes);

        // Verify integer value node 123 was created and referenced inside a `535 f350 258 f354 l<int_id> 259` node
        let expected_int_tokens = encode_integer_value_tokens(123);
        let int_node = index
            .nodes()
            .iter()
            .find(|n| n.tokens == expected_int_tokens)
            .expect("Expected integer value node for 123");
        assert_eq!(
            index.get_integer(DcShorthand::Long(int_node.id)),
            Some(123)
        );

        let apply_node = index
            .nodes()
            .iter()
            .find(|n| {
                n.tokens.first() == Some(&sh(DC_FORMAT_PARAM_APPLICATION))
            })
            .expect("Expected Dc 535 FormatParamApplication value node");
        assert_eq!(
            apply_node.tokens,
            vec![
                sh(DC_FORMAT_PARAM_APPLICATION),
                DcShorthand::Format(350),
                sh(DC_BEGIN_PARAMETER),
                DcShorthand::Format(354),
                DcShorthand::Long(int_node.id),
                sh(crate::dc::DC_END_PARAMETER),
            ]
        );

        let reconstructed = index.reconstruct_format_defns()?;
        let rec_base123 = reconstructed
            .iter()
            .find(|d| d.short_id == Some(999))
            .expect("Reconstructed Base123 format");
        assert_eq!(
            rec_base123.decompositions,
            vec!["<equiv>f350(radix=123)".to_string()]
        );

        // 2. Verify live SeedGraphIndex only uses `.Formats:format_variant` Dcs as targets of Dc 632,
        // and Dc 9 ("Gregorian calendar identifier") is recognized as a format in `.Formats:calendar`.
        let shared = crate::seed_graph::SeedGraphIndex::shared()?;
        for &(_, prop, val_tok) in shared.active_multi_props().keys() {
            if prop == sh(DC_FORMAT_VARIATION_ASPECT) {
                assert!(
                    matches!(val_tok, DcShorthand::Format(_)),
                    "Dc 632 (Format variation aspect) must only take a format_variant Dc, found {val_tok}"
                );
            }
        }

        let resolver = DatasetRuleResolver::load_from_seed_graph()?;
        let dc9_gid = crate::dc::short_to_long_dc(9);
        let calendar_sub = SubtypeConstraint::Target("calendar".to_string());
        assert!(resolver.token_satisfies_type(dc9_gid, "format", None));
        assert!(resolver.token_satisfies_type(
            dc9_gid,
            "format",
            Some(&calendar_sub)
        ));
        assert!(resolver.token_satisfies_type(dc9_gid, "type", None));
        assert!(resolver.token_satisfies_type(
            dc9_gid,
            "type",
            Some(&calendar_sub)
        ));

        Ok(())
    }


    #[crate::ctb_test]
    fn test_intern_embedded_frames_interns_strings_comments_identifiers_and_dedups()
    -> Result<()> {
        let mut builder = LedgerBuilder::from_existing(
            Vec::new(),
            &HashSet::new(),
            HashMap::new(),
        );

        let standalone = vec![
            DcShorthand::Short(260),
            DcShorthand::Unicode(0xD800),
            DcShorthand::Short(255),
            DcShorthand::Short(261),
            DcShorthand::Short(261),
        ];
        assert_eq!(
            builder.intern_embedded_frames_in_value_node(&standalone)?,
            standalone
        );
        let standalone_cmt = vec![
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x63),
            DcShorthand::Short(248),
        ];
        assert_eq!(
            builder.intern_embedded_frames_in_value_node(&standalone_cmt)?,
            standalone_cmt
        );
        let standalone_ident = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x78),
            DcShorthand::Short(271),
        ];
        assert_eq!(
            builder.intern_embedded_frames_in_value_node(&standalone_ident)?,
            standalone_ident
        );

        // Compound node interns bare payloads inside identifier (`270..271`),
        // single-line/block comments (`246..248`, `249..251`), and `[string]` (`260..261`).
        let compound = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x41),
            DcShorthand::Unicode(0x42),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x63),
            DcShorthand::Short(248),
            DcShorthand::Short(249),
            DcShorthand::Unicode(0x62),
            DcShorthand::Short(251),
            DcShorthand::Short(260),
            DcShorthand::Short(2580),
            DcShorthand::Unicode(0xD800),
            DcShorthand::Short(255),
            DcShorthand::Short(261),
            DcShorthand::Short(261),
            DcShorthand::Short(2204),
        ];
        let interned_compound =
            builder.intern_embedded_frames_in_value_node(&compound)?;
        assert_eq!(interned_compound.len(), 13);
        let (
            Some(&DcShorthand::Long(ab_id)),
            Some(&DcShorthand::Long(c_id)),
            Some(&DcShorthand::Long(b_id)),
            Some(&DcShorthand::Long(str_payload_id)),
        ) = (
            interned_compound.get(1),
            interned_compound.get(4),
            interned_compound.get(7),
            interned_compound.get(10),
        )
        else {
            bail!("Expected bare Long payload IDs inside interned frames");
        };
        assert_eq!(
            builder.get_node(ab_id).unwrap().tokens,
            vec![DcShorthand::Unicode(0x41), DcShorthand::Unicode(0x42)]
        );
        assert_eq!(
            builder.get_node(c_id).unwrap().tokens,
            vec![DcShorthand::Unicode(0x63)]
        );
        assert_eq!(
            builder.get_node(b_id).unwrap().tokens,
            vec![DcShorthand::Unicode(0x62)]
        );
        assert_eq!(
            builder.get_node(str_payload_id).unwrap().tokens,
            vec![
                DcShorthand::Short(2580),
                DcShorthand::Unicode(0xD800),
                DcShorthand::Short(261),
            ]
        );
        assert_eq!(interned_compound.get(12), Some(&DcShorthand::Short(2204)));

        // Historical pure-Unicode interned run node (`4ffe190f3`-era ledger chunks)
        // must still expand inline, while `dc/l<id>` atom references stay intact.
        let legacy_unicode_id = builder.get_or_insert_value_node(
            vec![DcShorthand::Unicode(0x66), DcShorthand::Unicode(0x6f)],
            "\"fo\"".to_string(),
        )?;
        let atom_str_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(260),
                DcShorthand::Unicode(0x78),
                DcShorthand::Short(261),
            ],
            "\"x\"".to_string(),
        )?;
        let legacy_ident_with_atom = vec![
            DcShorthand::Short(270),
            DcShorthand::Long(legacy_unicode_id),
            DcShorthand::Short(271),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(atom_str_id),
            DcShorthand::Short(261),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(legacy_unicode_id),
            DcShorthand::Short(261),
        ];
        let expected_legacy = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(atom_str_id),
            DcShorthand::Short(261),
            DcShorthand::Short(260),
            DcShorthand::Short(640),
            DcShorthand::Long(legacy_unicode_id),
            DcShorthand::Short(261),
        ];

        let index = crate::seed_graph::SeedGraphIndex::from_nodes(
            builder.write_state.nodes.clone(),
        );
        let expanded = index.expand_interned_string_nodes(&interned_compound);
        assert_eq!(expanded, compound);
        assert_eq!(
            index.expand_interned_string_nodes(&legacy_ident_with_atom),
            expected_legacy
        );

        // Zero-churn expanded-equivalence check + shared interned frame reuse:
        // An existing active un-interned compound node must be returned as-is
        // (zero churn), while new/edited nodes intern & reuse comments/idents.
        let untouched_tokens = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x7a),
            DcShorthand::Short(248),
            DcShorthand::Short(2204),
        ];
        let untouched_id = builder.get_or_insert_value_node(
            untouched_tokens.clone(),
            "untouched".to_string(),
        )?;
        let count_before_reuse = builder.write_state.nodes.len();
        let resolved_untouched =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: untouched_tokens,
                comment: "untouched".to_string(),
            })?;
        assert_eq!(resolved_untouched, DcShorthand::Long(untouched_id));
        assert_eq!(builder.write_state.nodes.len(), count_before_reuse);

        // Also when an existing active node had interned strings only, matching
        // its expanded tokens prevents re-interning or superseding it!
        let existing_str_interned_tokens = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Long(atom_str_id),
        ];
        let existing_str_interned_id = builder.get_or_insert_value_node(
            existing_str_interned_tokens,
            "str-interned-only".to_string(),
        )?;
        let expanded_equivalent = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(260),
            DcShorthand::Unicode(0x78),
            DcShorthand::Short(261),
        ];
        let count_before_equiv = builder.write_state.nodes.len();
        let resolved_equiv =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: expanded_equivalent,
                comment: "equiv".to_string(),
            })?;
        assert_eq!(resolved_equiv, DcShorthand::Long(existing_str_interned_id));
        assert_eq!(builder.write_state.nodes.len(), count_before_equiv);

        // Property strings (`make_string_value_spec("foo")`), `[string]` literals,
        // identifiers, and comments all share one bare `"foo"` node!
        let DcShorthand::Long(foo_bare_id) =
            builder.resolve_value_spec(&make_string_value_spec("foo"))?
        else {
            bail!("Expected Long node ID for property string \"foo\"");
        };
        let count_after_foo = builder.write_state.nodes.len();
        let edited1 = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x7a),
            DcShorthand::Short(248),
            DcShorthand::Short(260),
            DcShorthand::Short(262),
            DcShorthand::Short(264),
            DcShorthand::Short(263),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(261),
            DcShorthand::Short(2205),
        ];
        let edited2 = vec![
            DcShorthand::Short(270),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(271),
            DcShorthand::Short(246),
            DcShorthand::Unicode(0x66),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Unicode(0x6f),
            DcShorthand::Short(248),
            DcShorthand::Short(2206),
        ];
        let DcShorthand::Long(e1_id) =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: edited1,
                comment: "edited1".to_string(),
            })?
        else {
            bail!("Expected Long node ID for edited1");
        };
        let after_e1 = builder.write_state.nodes.len();
        // Reused bare "foo" for both ident and string; allocated only bare "z" + e1 = 2 nodes!
        assert_eq!(after_e1 - count_after_foo, 2);
        let DcShorthand::Long(e2_id) =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: edited2,
                comment: "edited2".to_string(),
            })?
        else {
            bail!("Expected Long node ID for edited2");
        };
        // Reused bare "foo" for both ident and comment -> only +1 node!
        assert_eq!(builder.write_state.nodes.len() - after_e1, 1);
        let e1_toks = &builder.get_node(e1_id).unwrap().tokens;
        let e2_toks = &builder.get_node(e2_id).unwrap().tokens;
        assert_eq!(e1_toks.get(1), Some(&DcShorthand::Long(foo_bare_id)));
        assert_eq!(e1_toks.get(10), Some(&DcShorthand::Long(foo_bare_id)));
        assert_eq!(e2_toks.get(1), Some(&DcShorthand::Long(foo_bare_id)));
        assert_eq!(e2_toks.get(4), Some(&DcShorthand::Long(foo_bare_id)));

        // StageL list of atom Dcs (`l/dc: dc:260 ::`) keeps `[260 262 640 263 260 261]`
        // unnormalized verbatim, while `.WASM` `Routine` literals (`260 262 280 .. 261`)
        // inside `1927..1928` still intern as complete routine nodes.
        let list_atom_tokens = vec![
            DcShorthand::Short(2578),
            DcShorthand::Short(640),
            DcShorthand::Short(260),
            DcShorthand::Short(262),
            DcShorthand::Short(640),
            DcShorthand::Short(263),
            DcShorthand::Short(260),
            DcShorthand::Short(261),
            DcShorthand::Short(2579),
        ];
        let interned_list_atom =
            builder.intern_embedded_frames_in_value_node(&list_atom_tokens)?;
        assert_eq!(interned_list_atom, list_atom_tokens);
        let wasm_prog_tokens = vec![
            DcShorthand::Short(1927),
            DcShorthand::Short(260),
            DcShorthand::Short(262),
            DcShorthand::Short(280),
            DcShorthand::Format(208),
            DcShorthand::Short(263),
            DcShorthand::Short(261),
            DcShorthand::Short(1928),
        ];
        let interned_wasm_prog =
            builder.intern_embedded_frames_in_value_node(&wasm_prog_tokens)?;
        assert_eq!(interned_wasm_prog.len(), 3);
        assert!(matches!(
            interned_wasm_prog.get(1),
            Some(DcShorthand::Long(_))
        ));
        let idx_after_atom = crate::seed_graph::SeedGraphIndex::from_nodes(
            builder.write_state.nodes.clone(),
        );
        assert_eq!(
            idx_after_atom.expand_interned_string_nodes(&interned_list_atom),
            list_atom_tokens
        );
        assert_eq!(
            idx_after_atom.expand_interned_string_nodes(&interned_wasm_prog),
            wasm_prog_tokens
        );

        // When two active nodes share identical expanded tokens (an older
        // legacy-unicode node `old_dup_id` and a newer string-interned node
        // `newer_dup_id`), `resolve_value_spec` must select `newer_dup_id`
        // (zero churn on string-interned nodes!).
        let y_legacy_id = builder.get_or_insert_value_node(
            vec![DcShorthand::Unicode(0x79)],
            "legacy y".to_string(),
        )?;
        let _old_dup_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(270),
                DcShorthand::Unicode(0x6e),
                DcShorthand::Short(271),
                DcShorthand::Short(260),
                DcShorthand::Long(y_legacy_id),
                DcShorthand::Short(261),
                DcShorthand::Short(2207),
            ],
            "old-legacy".to_string(),
        )?;
        let y_str_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(260),
                DcShorthand::Unicode(0x79),
                DcShorthand::Short(261),
            ],
            "\"y\"".to_string(),
        )?;
        let newer_dup_id = builder.get_or_insert_value_node(
            vec![
                DcShorthand::Short(270),
                DcShorthand::Unicode(0x6e),
                DcShorthand::Short(271),
                DcShorthand::Long(y_str_id),
                DcShorthand::Short(2207),
            ],
            "newer-str-interned".to_string(),
        )?;
        let count_before_dup_check = builder.write_state.nodes.len();
        let resolved_dup =
            builder.resolve_value_spec(&ValueSpec::ValueNode {
                tokens: vec![
                    DcShorthand::Short(270),
                    DcShorthand::Unicode(0x6e),
                    DcShorthand::Short(271),
                    DcShorthand::Short(260),
                    DcShorthand::Unicode(0x79),
                    DcShorthand::Short(261),
                    DcShorthand::Short(2207),
                ],
                comment: "check-priority".to_string(),
            })?;
        assert_eq!(resolved_dup, DcShorthand::Long(newer_dup_id));
        assert_eq!(builder.write_state.nodes.len(), count_before_dup_check);
        Ok(())
    }
}
