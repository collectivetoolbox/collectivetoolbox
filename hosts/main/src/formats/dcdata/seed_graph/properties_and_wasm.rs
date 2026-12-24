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

//! Active property/triple queries, contextual `.WASM` definition lookup, and converter-chain discovery.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl SeedGraphIndex {

    /// Resolves `tok` as a string value node (`DcShorthand::Long(id)`), returning its decoded UTF-8 string.
    #[must_use]
    pub fn get_string(&self, tok: DcShorthand) -> Option<&str> {
        let DcShorthand::Long(id) = tok else {
            return None;
        };
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.string_by_node_id.get(&resolved_id).map(String::as_str)
    }

    /// Resolves `tok` as an integer value node (`DcShorthand::Long(id)`), returning its decoded `u128`.
    #[must_use]
    pub fn get_integer(&self, tok: DcShorthand) -> Option<u128> {
        let DcShorthand::Long(id) = tok else {
            return None;
        };
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.integer_by_node_id.get(&resolved_id).copied()
    }

    /// Looks up the allocated `u128` node ID for a `SeedEntityKey`.
    #[must_use]
    pub fn get_seed_entity_id(&self, key: &SeedEntityKey) -> Option<u128> {
        self.seed_entity_ids.get(key).copied()
    }

    /// Looks up the `SeedEntityKey` for a seed entity node ID (`u128`),
    /// resolving through any active `Dc 591` (`Supersedes`) chain in the snapshot.
    #[must_use]
    pub fn get_seed_entity(&self, id: u128) -> Option<&SeedEntityKey> {
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.seed_entity_by_id.get(&resolved_id)
    }

    /// Returns the active value token for a single-valued property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<DcShorthand> {
        self.active_single_props
            .get(&(subj, prop))
            .map(|&(_, _, val)| val)
    }

    /// Returns the full `ActivePropertyValue` (`has_a_id`, `has_val_id`, `value`) for a
    /// single-valued property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property_entry(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<ActivePropertyValue> {
        self.active_single_props.get(&(subj, prop)).map(
            |&(has_a_id, has_val_id, value)| ActivePropertyValue {
                has_a_id,
                has_val_id,
                value,
                preferred_id: None,
            },
        )
    }

    /// Returns the decoded UTF-8 string of a single-valued string property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property_string(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<&str> {
        let val_tok = self.get_single_property(subj, prop)?;
        self.get_string(val_tok)
    }

    /// Returns the decoded `u128` integer of a single-valued integer property `(subj, prop)`.
    #[must_use]
    pub fn get_single_property_integer(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<u128> {
        let val_tok = self.get_single_property(subj, prop)?;
        self.get_integer(val_tok)
    }

    /// Returns all active `ActivePropertyValue` entries for a multi-valued property `(subj, prop)`.
    #[must_use]
    pub fn get_multi_properties(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> &[ActivePropertyValue] {
        // Reason for fallback: subjects without any active multi-valued property values return an empty slice.
        self.multi_props_by_subj_prop
            .get(&(subj, prop))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns all active preferred replacement target tokens (`<prefer>`) for `subj`.
    #[must_use]
    pub fn get_preferred_replacements(
        &self,
        subj: DcShorthand,
    ) -> &[DcShorthand] {
        // Reason for fallback: subjects without preferred replacements return an empty slice.
        self.preferred_by_subject
            .get(&subj)
            .map_or(&[], Vec::as_slice)
    }

    /// Returns `true` if the direct binary statement `(verb, subj, obj)` is currently active.
    #[must_use]
    pub fn has_direct_statement(
        &self,
        verb: DcShorthand,
        subj: DcShorthand,
        obj: DcShorthand,
    ) -> bool {
        self.active_direct_stmts.contains_key(&(verb, subj, obj))
    }

    /// Returns `true` if this graph snapshot contains at least one active `Dc 2736` (`Is deterministic`)
    /// statement (distinguishing post-`Dc 2736` snapshots from historical pins predating `Dc 2736`).
    #[must_use]
    pub fn has_any_is_deterministic_statements(&self) -> bool {
        self.direct_subjects_by_verb_obj
            .get(&(sh(DC_IS_DETERMINISTIC), sh(DC_BOOLEAN_TRUE)))
            .is_some_and(|subjs| !subjs.is_empty())
    }

    /// Returns `true` if `subj` has an active `Dc 2736` (`Is deterministic`) == `Dc 517` (`Boolean true`)
    /// statement and is either a Format Dc or a `.WASM*` Short Dc.
    #[must_use]
    pub fn is_deterministic_wasm_subject(&self, subj: DcShorthand) -> bool {
        if !self.has_direct_statement(
            sh(DC_IS_DETERMINISTIC),
            subj,
            sh(DC_BOOLEAN_TRUE),
        ) {
            return false;
        }
        match subj {
            DcShorthand::Format(_) => true,
            DcShorthand::Short(_) => {
                let sh_inst = sh(DC_IS_INSTANCE_OF);
                self.direct_objects_by_verb_subj
                    .get(&(sh_inst, subj))
                    .is_some_and(|objs| {
                        objs.iter().any(|&obj| {
                            if let DcShorthand::Long(seed_id) = obj
                                && let Some(SeedEntityKey::Script(s)) =
                                    self.get_seed_entity(seed_id)
                            {
                                s == ".WASM" || s.starts_with(".WASM ")
                            } else {
                                false
                            }
                        })
                    })
            }
            _ => false,
        }
    }

    /// Returns `true` if `subj`'s active `Dc 574 "Programmatic identifier"` (`Has a` statement node)
    /// has an active `Dc 645 "Is stable"` statement (`645 l<ident_has_a_id> 517`) that is
    /// `Dc 646 "In context of"` `f649` (`Collective Toolbox`).
    #[must_use]
    pub fn has_stable_programmatic_identifier(
        &self,
        subj: DcShorthand,
    ) -> bool {
        let Some(&(ident_has_a_id, _, _)) = self
            .active_single_props
            .get(&(subj, sh(DC_PROGRAMMATIC_IDENTIFIER)))
        else {
            return false;
        };
        let Some(&stable_stmt_id) = self.active_direct_stmts.get(&(
            sh(DC_IS_STABLE),
            DcShorthand::Long(ident_has_a_id),
            sh(DC_BOOLEAN_TRUE),
        )) else {
            return false;
        };
        self.active_direct_stmts.contains_key(&(
            sh(DC_IN_CONTEXT_OF),
            DcShorthand::Long(stable_stmt_id),
            sh(DC_COLLECTIVE_TOOLBOX),
        ))
    }

    pub(crate) fn format_stable_or_shorthand_token(
        &self,
        tok: DcShorthand,
    ) -> String {
        if self.has_stable_programmatic_identifier(tok) {
            if let Some(ident) = self
                .get_single_property_string(tok, sh(DC_PROGRAMMATIC_IDENTIFIER))
            {
                return ident.to_string();
            }
        }
        // Fallback for historical graph snapshots prior to Dc 645 (Is stable) or synthetic unit tests
        if !self
            .active_direct_stmts
            .keys()
            .any(|&(v, _, _)| v == sh(DC_IS_STABLE))
        {
            match tok {
                DcShorthand::Format(199) => return "Integer".to_string(),
                DcShorthand::Format(200) => return "Natural0".to_string(),
                DcShorthand::Format(351) => return "Natural1".to_string(),
                _ => {}
            }
        }
        tok.to_string()
    }

    /// Returns all active object tokens `obj` for direct binary statements `(verb, subj, obj)`.
    #[must_use]
    pub fn get_direct_objects(
        &self,
        verb: DcShorthand,
        subj: DcShorthand,
    ) -> &[DcShorthand] {
        // Reason for fallback: (verb, subj) pairs without active statements return an empty slice.
        self.direct_objects_by_verb_subj
            .get(&(verb, subj))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns all active subject tokens `subj` for direct binary statements `(verb, subj, obj)`.
    #[must_use]
    pub fn get_direct_subjects(
        &self,
        verb: DcShorthand,
        obj: DcShorthand,
    ) -> &[DcShorthand] {
        // Reason for fallback: (verb, obj) pairs without active statements return an empty slice.
        self.direct_subjects_by_verb_obj
            .get(&(verb, obj))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns a map of all indexed `SeedEntityKey` entries to their allocated `u128` node IDs.
    #[must_use]
    pub fn seed_entities(&self) -> &HashMap<SeedEntityKey, u128> {
        &self.seed_entity_ids
    }

    /// Returns the map of all active single-valued properties `(subject, prop_token) -> (has_a_id, has_val_id, val_token)`.
    #[must_use]
    pub fn active_single_props(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand), (u128, u128, DcShorthand)> {
        &self.active_single_props
    }

    /// Returns the map of all active multi-valued properties `(subject, prop_token, val_token) -> (has_a_id, has_val_id)`.
    #[must_use]
    pub fn active_multi_props(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand, DcShorthand), (u128, u128)> {
        &self.active_multi_props
    }

    /// Returns the map of all active preferred replacements `(subject, val_token) -> (has_a_id, has_val_id, pref_qual_id)`.
    #[must_use]
    pub fn active_preferred(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand), (u128, u128, u128)> {
        &self.active_preferred
    }

    /// Returns the map of all active direct binary statements `(verb, subject, object) -> stmt_id`.
    #[must_use]
    pub fn active_direct_stmts(
        &self,
    ) -> &BTreeMap<(DcShorthand, DcShorthand, DcShorthand), u128> {
        &self.active_direct_stmts
    }

    /// Returns the raw `.Semantic:Pattern` token slice for the active `Dc 594` (`Syntax rule`)
    /// property on `subj`, without allocating or decoding a Rust `SyntaxPattern` AST.
    #[must_use]
    pub fn get_syntax_rule_tokens(
        &self,
        subj: DcShorthand,
    ) -> Option<&[DcShorthand]> {
        let DcShorthand::Long(node_id) =
            self.get_single_property(subj, sh(DC_SYNTAX_RULE))?
        else {
            return None;
        };
        self.get_active_node(node_id).map(|n| n.tokens.as_slice())
    }

    /// Returns the raw `.Semantic:Pattern` token slice for a named syntax construct
    /// (e.g. `"number"`, `"string"`, `"value"`), without allocating a Rust `SyntaxPattern` AST.
    #[must_use]
    pub fn get_named_construct_tokens(
        &self,
        name: &str,
    ) -> Option<&[DcShorthand]> {
        let key = SeedEntityKey::NamedConstruct(name.to_string());
        let seed_id = self.get_seed_entity_id(&key)?;
        self.get_syntax_rule_tokens(DcShorthand::Long(seed_id))
    }

    /// Returns `true` if `tokens` begins with a Dc-WASM program (`Dc 1927 "Begin WASM program"`)
    /// or a `wasm_routine` literal (`Dc 260 "Begin literal value"`, `Dc 262 "Begin type definition"`,
    /// `Dc 280 "Built-in type identifier: Routine"`).
    #[must_use]
    pub fn tokens_start_wasm_definition(tokens: &[DcShorthand]) -> bool {
        let Some(&first) = tokens.first() else {
            return false;
        };
        if first == sh(DC_BEGIN_WASM_PROGRAM) {
            return true;
        }
        first == sh(DC_BEGIN_LITERAL)
            && tokens.get(1) == Some(&sh(DC_BEGIN_TYPE_DEF))
            && tokens.get(2) == Some(&sh(DC_TYPE_ROUTINE))
    }

    /// Returns `true` if `tokens` represents a Dc-WASM program, `wasm_routine` literal,
    /// WASM instruction/member helper fragment, or transitive reference to one in this snapshot.
    #[must_use]
    pub fn tokens_are_wasm_helper_or_definition(
        &self,
        tokens: &[DcShorthand],
    ) -> bool {
        let mut visited_nodes = HashSet::new();
        let mut visited_shorthands = HashSet::new();
        self.tokens_are_wasm_helper_or_definition_inner(
            tokens,
            &mut visited_nodes,
            &mut visited_shorthands,
        )
    }

    const fn is_document_syntax_or_framing_short_dc(short_id: u32) -> bool {
        matches!(
            short_id,
            256 | 260
                | 268
                | 276
                | 279
                | 307
                | 540
                | 541
                | 584
                | 585
                | 610
                | 616
                | 638
                | 1936
                | 1937
        )
    }

    fn tokens_are_wasm_helper_or_definition_inner(
        &self,
        tokens: &[DcShorthand],
        visited_nodes: &mut HashSet<u128>,
        visited_shorthands: &mut HashSet<DcShorthand>,
    ) -> bool {
        if Self::tokens_start_wasm_definition(tokens) {
            return true;
        }
        if tokens.first() == Some(&sh(DC_BEGIN_LITERAL)) {
            return false;
        }
        if self.tokens_are_stagel_item_or_module(tokens) {
            return false;
        }
        if tokens
            .iter()
            .any(|&tok| matches!(tok, DcShorthand::Short(647..=1928)))
        {
            return true;
        }
        for &tok in tokens {
            match tok {
                DcShorthand::Long(node_id) => {
                    if !visited_nodes.insert(node_id) {
                        continue;
                    }
                    if self.entity_class_by_id.contains_key(&node_id) {
                        for prop_dc in [
                            DC_CANONICAL_DECOMPOSITION,
                            DC_DECOMPOSITION,
                            DC_SEMANTIC_DECOMPOSITION,
                        ] {
                            for entry in
                                self.get_multi_properties(tok, sh(prop_dc))
                            {
                                if let DcShorthand::Long(val_id) = entry.value {
                                    if !visited_nodes.insert(val_id) {
                                        continue;
                                    }
                                    if let Some(val_node) = self
                                        .get_active_node(val_id)
                                        .or_else(|| self.get_node(val_id))
                                        && self
                                            .tokens_are_wasm_helper_or_definition_inner(
                                                &val_node.tokens,
                                                visited_nodes,
                                                visited_shorthands,
                                            )
                                    {
                                        return true;
                                    }
                                }
                            }
                        }
                        continue;
                    }
                    let node_opt = self
                        .get_active_node(node_id)
                        .or_else(|| self.get_node(node_id));
                    if let Some(node) = node_opt
                        && self.tokens_are_wasm_helper_or_definition_inner(
                            &node.tokens,
                            visited_nodes,
                            visited_shorthands,
                        )
                    {
                        return true;
                    }
                }
                DcShorthand::Short(short_id) => {
                    if Self::is_document_syntax_or_framing_short_dc(short_id) {
                        continue;
                    }
                    if !visited_shorthands.insert(tok) {
                        continue;
                    }
                    for prop_dc in [
                        DC_CANONICAL_DECOMPOSITION,
                        DC_DECOMPOSITION,
                        DC_SEMANTIC_DECOMPOSITION,
                    ] {
                        for entry in self.get_multi_properties(tok, sh(prop_dc))
                        {
                            if let DcShorthand::Long(node_id) = entry.value {
                                if !visited_nodes.insert(node_id) {
                                    continue;
                                }
                                let node_opt = self
                                    .get_active_node(node_id)
                                    .or_else(|| self.get_node(node_id));
                                if let Some(node) = node_opt
                                    && self
                                        .tokens_are_wasm_helper_or_definition_inner(
                                            &node.tokens,
                                            visited_nodes,
                                            visited_shorthands,
                                        )
                                {
                                    return true;
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Resolves any active `.WASM` program (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`),
    /// `wasm_routine` definition, or transitive WASM helper attached to `subj` via
    /// `Dc 611 "Canonical decomposition"`, `Dc 571 "Decomposition"`,
    /// `Dc 614 "Semantic decomposition"`, or a trailing `Dc 607 "Pattern replacement"`
    /// action inside `subj`'s `Dc 594 "Syntax rule"`.
    #[must_use]
    pub fn get_wasm_definition_tokens(
        &self,
        subj: DcShorthand,
    ) -> Option<&[DcShorthand]> {
        let mut visited = HashSet::new();
        self.get_wasm_definition_tokens_inner(subj, &mut visited)
    }

    /// Resolves any active context-scoped `.WASM` program (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`)
    /// or `wasm_routine` definition attached to `subj` whose `Dc 646 "In context of"` qualifier
    /// matches `context_tokens` (preferring an exact match over a trailing `Dc 275 "*"` wildcard prefix).
    #[must_use]
    pub fn get_wasm_definition_tokens_in_context(
        &self,
        subj: DcShorthand,
        context_tokens: &[DcShorthand],
    ) -> Option<&[DcShorthand]> {
        if context_tokens.is_empty() {
            return self.get_wasm_definition_tokens(subj);
        }
        let props = [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ];
        // Pass 1: exact context match.
        for prop_dc in props {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                let DcShorthand::Long(node_id) = entry.value else {
                    continue;
                };
                let ctx_objs = self.get_direct_objects(
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(entry.has_a_id),
                );
                let exact_match = ctx_objs.iter().any(|&ctx_obj| {
                    self.context_object_exact_match(ctx_obj, context_tokens)
                });
                if exact_match
                    && let Some(node) = self.get_active_node(node_id)
                    && self.tokens_are_wasm_helper_or_definition(&node.tokens)
                {
                    return Some(node.tokens.as_slice());
                }
            }
        }
        // Pass 2: longest trailing `Dc 275 "*"` wildcard prefix match (e.g. `2576 275` or `2576 2576 275`).
        let mut best: Option<(usize, &[DcShorthand])> = None;
        for prop_dc in props {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                let DcShorthand::Long(node_id) = entry.value else {
                    continue;
                };
                let ctx_objs = self.get_direct_objects(
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(entry.has_a_id),
                );
                for &ctx_obj in ctx_objs {
                    if let Some(prefix_len) = self
                        .context_object_wildcard_prefix_len(
                            ctx_obj,
                            context_tokens,
                        )
                        && best
                            .is_none_or(|(best_len, _)| prefix_len > best_len)
                        && let Some(node) = self.get_active_node(node_id)
                        && self
                            .tokens_are_wasm_helper_or_definition(&node.tokens)
                    {
                        best = Some((prefix_len, node.tokens.as_slice()));
                    }
                }
            }
        }
        best.map(|(_, tokens)| tokens)
    }

    /// Lists all active context-scoped `.WASM` (`Dc 1927`..`Dc 1928`) definitions attached to
    /// `subj` in this snapshot (`(context_tokens, expanded_wasm_tokens)`), expanding interned
    /// Unicode runs and wrapping standalone `Dc 260`..`Dc 261` routines in `Dc 1927`..`Dc 1928`.
    #[must_use]
    pub fn list_active_contextual_wasm_definitions(
        &self,
        subj: DcShorthand,
    ) -> Vec<(Vec<DcShorthand>, Vec<DcShorthand>)> {
        let mut out: Vec<(Vec<DcShorthand>, Vec<DcShorthand>)> = Vec::new();
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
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
                if !self.tokens_are_wasm_helper_or_definition(&node.tokens) {
                    continue;
                }
                let ctx_objs = self.get_direct_objects(
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(entry.has_a_id),
                );
                if ctx_objs.is_empty() {
                    continue;
                }
                let mut expanded =
                    self.expand_interned_string_nodes(&node.tokens);
                if expanded.first() != Some(&sh(DC_BEGIN_WASM_PROGRAM)) {
                    let mut wrapped =
                        Vec::with_capacity(expanded.len().saturating_add(2));
                    wrapped.push(sh(DC_BEGIN_WASM_PROGRAM));
                    wrapped.extend(expanded);
                    wrapped.push(sh(DC_END_WASM_PROGRAM));
                    expanded = wrapped;
                }
                for &ctx_obj in ctx_objs {
                    let ctx_vec = if let Some(slice) =
                        self.context_object_tokens(ctx_obj)
                    {
                        slice.to_vec()
                    } else {
                        vec![ctx_obj]
                    };
                    if !out.iter().any(|(existing, _)| existing == &ctx_vec) {
                        out.push((ctx_vec, expanded.clone()));
                    }
                }
            }
        }
        out
    }

    fn context_object_tokens(
        &self,
        ctx_obj: DcShorthand,
    ) -> Option<&[DcShorthand]> {
        match ctx_obj {
            DcShorthand::Long(ctx_id) => {
                self.get_active_node(ctx_id).map(|n| n.tokens.as_slice())
            }
            _ => None,
        }
    }

    fn context_object_exact_match(
        &self,
        ctx_obj: DcShorthand,
        query: &[DcShorthand],
    ) -> bool {
        if let Some(slice) = self.context_object_tokens(ctx_obj) {
            slice == query
        } else {
            query.len() == 1 && query.first() == Some(&ctx_obj)
        }
    }

    fn context_object_wildcard_prefix_len(
        &self,
        ctx_obj: DcShorthand,
        query: &[DcShorthand],
    ) -> Option<usize> {
        let slice = self.context_object_tokens(ctx_obj)?;
        if slice.last() != Some(&sh(DC_TYPE_ANY)) {
            return None;
        }
        let prefix = slice.get(..slice.len().saturating_sub(1))?;
        if !prefix.is_empty()
            && query.len() > prefix.len()
            && query.starts_with(prefix)
        {
            Some(prefix.len())
        } else {
            None
        }
    }

    pub(super) fn has_any_context_qualifier(&self, stmt_id: u128) -> bool {
        if !self
            .get_direct_objects(
                sh(DC_IN_CONTEXT_OF),
                DcShorthand::Long(stmt_id),
            )
            .is_empty()
        {
            return true;
        }
        self.subject_all_stmt_ids
            .get(&DcShorthand::Long(stmt_id))
            .is_some_and(|ids| {
                ids.iter().any(|&qid| {
                    self.get_node(qid)
                        .and_then(|n| parse_statement_tokens(&n.tokens))
                        .is_some_and(|(v, _, _)| v == sh(DC_IN_CONTEXT_OF))
                })
            })
    }

    fn get_wasm_definition_tokens_inner(
        &self,
        subj: DcShorthand,
        visited: &mut HashSet<DcShorthand>,
    ) -> Option<&[DcShorthand]> {
        if !visited.insert(subj) {
            return None;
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
                match entry.value {
                    DcShorthand::Long(node_id) => {
                        if let Some(node) = self.get_active_node(node_id)
                            && self.tokens_are_wasm_helper_or_definition(
                                &node.tokens,
                            )
                        {
                            return Some(node.tokens.as_slice());
                        }
                    }
                    DcShorthand::Short(_) | DcShorthand::Format(_) => {
                        if let Some(tokens) = self
                            .get_wasm_definition_tokens_inner(
                                entry.value,
                                visited,
                            )
                        {
                            return Some(tokens);
                        }
                    }
                    DcShorthand::Unicode(_) | DcShorthand::Local(_) => {}
                }
            }
        }

        if let Some(rule_tokens) = self.get_syntax_rule_tokens(subj) {
            let sh_open = sh(DC_BEGIN_ASSOCIATIVITY_GROUP);
            let sh_close = sh(DC_END_ASSOCIATIVITY_GROUP);
            let sh_repl = sh(DC_PATTERN_REPLACEMENT);
            if rule_tokens.last() == Some(&sh_close) {
                let mut depth = 0usize;
                let mut open_idx = None;
                for (idx, &tok) in rule_tokens.iter().enumerate().rev() {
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
                if let Some(start) = open_idx
                    && let Some(group_slice) = rule_tokens.get(start..)
                    && group_slice.get(1) == Some(&sh_repl)
                    && let Some(inner) =
                        group_slice.get(2..group_slice.len().saturating_sub(1))
                    && self.tokens_are_wasm_helper_or_definition(inner)
                {
                    if inner.len() == 1
                        && let Some(&DcShorthand::Long(node_id)) = inner.first()
                        && let Some(node) = self.get_active_node(node_id)
                    {
                        return Some(node.tokens.as_slice());
                    }
                    return Some(inner);
                }
            }
        }

        for &base_tok in self.get_direct_objects(sh(DC_IS_BASED_ON), subj) {
            if matches!(
                base_tok,
                DcShorthand::Short(_) | DcShorthand::Format(_)
            ) && let Some(tokens) =
                self.get_wasm_definition_tokens_inner(base_tok, visited)
            {
                return Some(tokens);
            }
        }
        None
    }

    /// Resolves `subj` (`DcShorthand::Short` or `DcShorthand::Format`) as a WASM helper or
    /// definition in this snapshot via `Dc 611 "Canonical decomposition"`,
    /// `Dc 571 "Decomposition"`, `Dc 614 "Semantic decomposition"`, or a trailing
    /// `Dc 607 "Pattern replacement"` action inside `subj`'s `Dc 594 "Syntax rule"`.
    ///
    /// # Errors
    /// Returns an error if `subj`'s WASM decomposition or target node was retracted in this
    /// snapshot, targets an unsupported graph block, or exceeds the pinned System graph snapshot.
    pub fn resolve_wasm_helper_shorthand(
        &self,
        subj: DcShorthand,
    ) -> Result<Option<(Option<u128>, &[DcShorthand])>> {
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
                            "Graph WASM helper {subj} target l{node_id} references unsupported graph block ({block_desc})"
                        );
                    }
                    if let Some(pin_id) = self.system_block_most_recent_node_id
                        && node_id > pin_id
                    {
                        bail!(
                            "Graph WASM helper {subj} target l{node_id} exceeds pinned System graph snapshot l{pin_id}"
                        );
                    }
                    if let Some(node) = self.get_active_node(node_id) {
                        if let Some(pin_id) =
                            self.system_block_most_recent_node_id
                            && node.id > pin_id
                        {
                            bail!(
                                "Graph WASM helper {subj} target l{} exceeds pinned System graph snapshot l{pin_id}",
                                node.id
                            );
                        }
                        if self
                            .tokens_are_wasm_helper_or_definition(&node.tokens)
                        {
                            return Ok(Some((
                                Some(node.id),
                                node.tokens.as_slice(),
                            )));
                        }
                    } else if self.retracted_by(node_id).is_some() {
                        bail!(
                            "Graph WASM helper {subj} target node l{node_id} was retracted in the active System graph snapshot"
                        );
                    }
                }
            }
        }

        if let Some(tokens) = self.get_wasm_definition_tokens(subj) {
            return Ok(Some((None, tokens)));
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
                            let is_wasm_target =
                                self.get_node(target_id).is_some_and(|n| {
                                    self.tokens_are_wasm_helper_or_definition(
                                        &n.tokens,
                                    )
                                });
                            if is_wasm_target
                                && (self.retracted_by(stmt_id).is_some()
                                    || self.retracted_by(has_val_id).is_some()
                                    || self.retracted_by(target_id).is_some()
                                    || self.inactive_ids.contains(&stmt_id)
                                    || self.inactive_ids.contains(&has_val_id)
                                    || self.inactive_ids.contains(&target_id))
                            {
                                bail!(
                                    "Graph WASM helper {subj} (or target node l{target_id}) was retracted in the active System graph snapshot"
                                );
                            }
                        }
                    }
                }
            }
        }

        Ok(None)
    }

    /// Returns the `<class_tok>` of an active non-seed entity node (`586 615 <class_tok>`),
    /// if `entity_id` is an active entity in this snapshot.
    #[must_use]
    pub fn get_entity_class(&self, entity_id: u128) -> Option<DcShorthand> {
        self.entity_class_by_id.get(&entity_id).copied()
    }

    /// Returns `true` if `subj` is a `DcShorthand::Format(_)` whose active script in this
    /// snapshot is `.Formats:transformation`.
    #[must_use]
    pub fn is_transformation_format_subject(&self, subj: DcShorthand) -> bool {
        if !matches!(subj, DcShorthand::Format(_)) {
            return false;
        }
        for &obj in self.get_direct_objects(sh(DC_IS_INSTANCE_OF), subj) {
            if let DcShorthand::Long(seed_id) = obj
                && let Some(SeedEntityKey::Script(script_name)) =
                    self.get_seed_entity(seed_id)
                && crate::syntax::is_transformation_format_category(script_name)
            {
                return true;
            }
        }
        false
    }

    /// Lists all active single-step converters (`[Dc 302 "Type conversion", src, dst]`) in this
    /// snapshot across standalone `Routine` entities (`Dc 280`) and `.Formats:transformation`
    /// Format Dcs (`DcShorthand::Format(_)`), ordered with `Dc 570 "Preferred"` entries first and
    /// ties broken by ascending global Dc ID.
    ///
    /// # Errors
    /// Returns an error if an active converter's decomposition target node was retracted,
    /// references an unsupported graph block, or exceeds the pinned System graph snapshot.
    pub fn list_all_active_converter_steps(
        &self,
    ) -> Result<Vec<ActiveConverterStep<'_>>> {
        let mut candidate_subjects: Vec<DcShorthand> = Vec::new();
        for (&entity_id, &class_tok) in &self.entity_class_by_id {
            if class_tok != sh(DC_TYPE_ROUTINE) {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && entity_id > pin_id
            {
                continue;
            }
            candidate_subjects.push(DcShorthand::Long(entity_id));
        }
        for &(subj, prop) in self.active_single_props.keys() {
            if prop == sh(DC_DATA_FORMAT_DESCRIPTION)
                && self.is_transformation_format_subject(subj)
            {
                candidate_subjects.push(subj);
            }
        }

        let mut steps: Vec<(bool, u128, ActiveConverterStep<'_>)> = Vec::new();
        for subj in candidate_subjects {
            let Some(&(has_a_id, has_val_id, DcShorthand::Long(fmt_node_id))) =
                self.active_single_props
                    .get(&(subj, sh(DC_DATA_FORMAT_DESCRIPTION)))
            else {
                continue;
            };
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && (has_a_id > pin_id
                    || has_val_id > pin_id
                    || fmt_node_id > pin_id)
            {
                continue;
            }
            let Some(fmt_node) = self.get_active_node(fmt_node_id) else {
                continue;
            };
            let [conv_op, src, dst] = fmt_node.tokens.as_slice() else {
                continue;
            };
            if *conv_op != sh(DC_TYPE_CONVERSION) {
                continue;
            }

            let body = if let Some((_, wasm_tokens)) =
                self.resolve_wasm_helper_shorthand(subj)?
            {
                ActiveConverterBody::Wasm(wasm_tokens)
            } else if let Some((_, stagel_chars)) =
                self.resolve_stagel_decomposition_tokens(subj)?
            {
                ActiveConverterBody::StageL(stagel_chars)
            } else {
                continue;
            };

            let entity_pref =
                self.has_direct_statement(sh(DC_HAS_A), subj, sh(DC_PREFERRED));
            let decomp_pref = [
                DC_CANONICAL_DECOMPOSITION,
                DC_DECOMPOSITION,
                DC_SEMANTIC_DECOMPOSITION,
            ]
            .into_iter()
            .any(|prop_dc| {
                self.get_multi_properties(subj, sh(prop_dc))
                    .iter()
                    .any(|e| e.preferred_id.is_some())
            });
            let is_preferred = entity_pref || decomp_pref;
            let gid = subj.to_global_id()?;
            steps.push((
                !is_preferred,
                gid,
                ActiveConverterStep {
                    subject: subj,
                    src: *src,
                    dst: *dst,
                    is_preferred,
                    body,
                },
            ));
        }

        steps.sort_by_key(|&(not_pref, gid, _)| (not_pref, gid));
        Ok(steps.into_iter().map(|(_, _, step)| step).collect())
    }

    /// Resolves the shortest active conversion path (`[Dc 302 src_0 dst_0]`, ...,
    /// `[Dc 302 src_k dst]`) from `src` to `dst` in this snapshot, preferring `Dc 570 "Preferred"`
    /// converters at each hop and breaking ties deterministically by ascending global Dc ID.
    ///
    /// # Errors
    /// Returns an error if any candidate converter's target node is invalid in this snapshot.
    pub fn resolve_active_converter_chain(
        &self,
        src: DcShorthand,
        dst: DcShorthand,
    ) -> Result<Option<Vec<ActiveConverterStep<'_>>>> {
        let all_steps: Vec<ActiveConverterStep<'_>> = self
            .list_all_active_converter_steps()?
            .into_iter()
            .filter(|step| step.subject != DcShorthand::Format(1685))
            .collect();
        if all_steps.is_empty() {
            return Ok(None);
        }

        let mut queue: std::collections::VecDeque<DcShorthand> =
            std::collections::VecDeque::new();
        let mut prev_step_idx: HashMap<DcShorthand, usize> = HashMap::new();
        let mut visited: HashSet<DcShorthand> = HashSet::new();
        visited.insert(src);
        queue.push_back(src);

        while let Some(curr) = queue.pop_front() {
            for (idx, step) in all_steps.iter().enumerate() {
                if step.src != curr {
                    continue;
                }
                if step.dst == dst {
                    let mut rev_indices = vec![idx];
                    let mut back = curr;
                    while back != src {
                        let Some(&p_idx) = prev_step_idx.get(&back) else {
                            break;
                        };
                        rev_indices.push(p_idx);
                        let Some(p_step) = all_steps.get(p_idx) else {
                            break;
                        };
                        back = p_step.src;
                    }
                    rev_indices.reverse();
                    let mut chain = Vec::with_capacity(rev_indices.len());
                    for s_idx in rev_indices {
                        if let Some(s) = all_steps.get(s_idx) {
                            chain.push(s.clone());
                        }
                    }
                    return Ok(Some(chain));
                }
                if visited.insert(step.dst) {
                    prev_step_idx.insert(step.dst, idx);
                    queue.push_back(step.dst);
                }
            }
        }
        Ok(None)
    }

    /// Resolves the highest-precedence direct `.WASM` converter (`[Dc 302 "Type conversion", src, dst]`)
    /// in this snapshot (either a `.Formats:transformation` Format Dc or a standalone `Routine`
    /// entity), returning `(subject_global_dc_id, wasm_tokens)`.
    ///
    /// # Errors
    /// Returns an error if a matching active converter's target node was retracted, references an
    /// unsupported graph block, or exceeds the pinned System graph snapshot.
    pub fn resolve_active_converter_routine(
        &self,
        src: DcShorthand,
        dst: DcShorthand,
    ) -> Result<Option<(u128, &[DcShorthand])>> {
        for step in self.list_all_active_converter_steps()? {
            if step.src == src
                && step.dst == dst
                && let ActiveConverterBody::Wasm(wasm_tokens) = step.body
            {
                return Ok(Some((step.subject.to_global_id()?, wasm_tokens)));
            }
        }
        Ok(None)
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
    use crate::graph_store::{
        encode_integer_value_tokens, encode_nodes_to_ctbnbdl_bytes,
        encode_statement_tokens, encode_string_value_tokens,
        update_graph_in_memory,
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
    fn test_all_live_syntax_rules_and_named_constructs_roundtrip_from_seed_graph()
    -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let index = SeedGraphIndex::shared()?;

        // 1. Verify every named syntax construct in README-named-types.csv decodes identically
        let named_types_bytes =
            crate::get_dc_data_file("README-named-types.csv")
                .context("Missing embedded README-named-types.csv")?;
        let table = csv_tools::parse_csv_reader(
            &named_types_bytes,
            csv_tools::CsvParseOptions {
                has_header: true,
                flexible: true,
                ..Default::default()
            },
        )?;
        let reconstructed_named: HashMap<String, ReconstructedNamedType> =
            index
                .reconstruct_named_types()?
                .into_iter()
                .map(|r| (r.name.clone(), r))
                .collect();
        for row_idx in 0..table.row_count() {
            let Some(row) = table.row(row_idx) else {
                continue;
            };
            if row.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            let name = row[0].trim();
            let raw_syntax = row[1].trim();
            let expected_notes = row.get(2).map_or("", |s| s.trim());
            let expected = parse_dc_syntax(raw_syntax)?;
            let decoded_pat = index
                .decode_named_construct_pattern(name)?
                .with_context(|| {
                    format!(
                        "Named construct '{name}' missing from SeedGraphIndex"
                    )
                })?;
            assert_eq!(
                decoded_pat, expected.pattern,
                "Named construct '{name}' pattern mismatch after decoding from seed graph"
            );
            let rec = reconstructed_named.get(name).with_context(|| {
                format!(
                    "Named construct '{name}' missing from reconstruct_named_types()"
                )
            })?;
            assert_eq!(rec.syntax.pattern, expected.pattern);
            assert_eq!(
                rec.description, expected_notes,
                "Named construct '{name}' description (Dc 573) mismatch after decoding from seed graph"
            );
        }

        // 2. Verify every Dc syntax rule and @stable_ident() declaration in the dataset decodes identically from the seed graph
        for defn in crate::lookup::get_all_dc_defns() {
            let subj = DcShorthand::from_global_id(defn.dc_id);
            assert_eq!(
                index.has_stable_programmatic_identifier(subj),
                defn.stable_ident,
                "@stable_ident() mismatch in SeedGraphIndex for {subj} ({})",
                defn.name
            );
            let Some(expected_rule) = &defn.syntax else {
                continue;
            };
            let decoded_rule = index
                .decode_syntax_rule_for_subject(subj)?
                .with_context(|| {
                    format!(
                        "Missing syntax rule in SeedGraphIndex for {subj} ({})",
                        defn.name
                    )
                })?;
            assert_eq!(
                decoded_rule.pattern, expected_rule.pattern,
                "Syntax pattern mismatch in SeedGraphIndex for {subj} ({})",
                defn.name
            );
            assert_eq!(
                decoded_rule.action, expected_rule.action,
                "Syntax action mismatch in SeedGraphIndex for {subj} ({})",
                defn.name
            );
        }

        // Verify f199 (`Integer`), f200 (`Natural0`), and f351 (`Natural1`) reconstruct `stable_ident: true` in a vacuum
        assert!(
            index.has_stable_programmatic_identifier(DcShorthand::Format(199))
        );
        assert!(
            index.has_stable_programmatic_identifier(DcShorthand::Format(200))
        );
        assert!(
            index.has_stable_programmatic_identifier(DcShorthand::Format(351))
        );
        assert!(
            !index.has_stable_programmatic_identifier(DcShorthand::Format(207))
        );
        assert!(
            !index.has_stable_programmatic_identifier(DcShorthand::Format(84))
        );
        let reconstructed_formats = index.reconstruct_format_defns()?;
        for (fid, expected_ident) in
            [(199usize, "Integer"), (200, "Natural0"), (351, "Natural1")]
        {
            let rec_fmt = reconstructed_formats
                .iter()
                .find(|d| d.short_id == Some(fid))
                .expect("Expected format in reconstruct_format_defns()");
            assert!(
                rec_fmt.stable_ident,
                "Expected f{fid} ({expected_ident}) to reconstruct stable_ident == true from seed graph"
            );
            assert_eq!(rec_fmt.ident.as_deref(), Some(expected_ident));
        }

        // 3. Verify integer value node decoding roundtrip
        for &val in &[0u128, 1, 2, 63, 64, 230, 1024, 1_000_000] {
            let tokens = encode_integer_value_tokens(val);
            assert_eq!(decode_integer_value_tokens(&tokens), Some(val));
        }

        // 4. Verify that the active bundle (`SeedGraphIndex::shared()`) has all inactive/historical
        // nodes filtered out at build time, while `load_with_history_from_asset_bundle()` loads
        // both `data/graph/*.ctbnbdl` and `data/graph/system/*.ctbnbdl` (100% of `.ctbnodes`),
        // and both resolve identical active properties and statements.
        assert_eq!(
            index.inactive_count(),
            0,
            "Active-only SeedGraphIndex::shared() should contain 0 inactive nodes"
        );
        let full_index = SeedGraphIndex::load_with_history_from_asset_bundle()?;
        let repo_root = crate::updater::find_repository_root()?;
        let raw_graph_nodes = crate::graph_store::load_graph_nodes_from_dir(
            &repo_root.join("assets/data/graph"),
        )?;
        assert_eq!(
            full_index.node_count(),
            raw_graph_nodes.len(),
            "Active + history .ctbnbdl bundles must account for 100% of nodes in assets/data/graph/*.ctbnodes"
        );
        assert!(
            full_index.inactive_count() > 0,
            "Full index with history should include superseded nodes from data/graph/system/*.ctbnbdl"
        );
        assert_eq!(index.active_single_props, full_index.active_single_props);
        assert_eq!(index.active_multi_props, full_index.active_multi_props);
        assert_eq!(index.active_preferred, full_index.active_preferred);
        assert_eq!(index.active_direct_stmts, full_index.active_direct_stmts);
        assert_eq!(index.seed_entity_ids, full_index.seed_entity_ids);

        Ok(())
    }


    #[crate::ctb_test]
    fn test_seed_graph_and_syntax_resolver_at_most_recent() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        use crate::syntax::{CharTarget, SyntaxRuleResolver};

        let scripts = BTreeSet::from([".Semantic".to_string()]);
        let subj = DcShorthand::Short(915);

        // Revision 1: Dc 915 has syntax rule `:~ [atom_dc]`
        let mut defn = make_test_defn(915, "Test Op", "Test syntax rule op");
        defn.syntax = Some(parse_dc_syntax(":~ [atom_dc]")?);
        let (nodes1, _) = update_graph_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let t1 = nodes1.last().expect("Expected Revision 1 nodes").id;

        // Revision 2: Dc 915 syntax rule superseded by `:~ [atom_dc] [atom_dc]`
        defn.syntax = Some(parse_dc_syntax(":~ [atom_dc] [atom_dc]")?);
        let (nodes2, _) = update_graph_in_memory(
            nodes1,
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let t2 = nodes2.last().expect("Expected Revision 2 nodes").id;
        assert!(t2 > t1);

        // Revision 3: Dc 915 syntax rule retracted
        defn.syntax = None;
        let (nodes3, _) =
            update_graph_in_memory(nodes2, &[defn], &[], &scripts, None)?;
        let t3 = nodes3.last().expect("Expected Revision 3 nodes").id;
        assert!(t3 > t2);

        // Verify SeedGraphIndex::from_nodes_at_most_recent & DatasetRuleResolver::from_seed_graph at t1, t2, t3
        let idx_t1 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes3.clone(), t1);
        assert_eq!(idx_t1.system_block_most_recent_node_id(), Some(t1));
        let resolver_t1 =
            crate::syntax::DatasetRuleResolver::from_seed_graph(&idx_t1)?;
        let rule_t1 = resolver_t1
            .resolve_rule(&CharTarget::Dc(915))
            .expect("Expected syntax rule at t1");
        assert_eq!(rule_t1.pattern, parse_dc_syntax(":~ [atom_dc]")?.pattern);

        let idx_t2 =
            SeedGraphIndex::from_nodes_at_most_recent(nodes3.clone(), t2);
        assert_eq!(idx_t2.system_block_most_recent_node_id(), Some(t2));
        let resolver_t2 =
            crate::syntax::DatasetRuleResolver::from_seed_graph(&idx_t2)?;
        let rule_t2 = resolver_t2
            .resolve_rule(&CharTarget::Dc(915))
            .expect("Expected syntax rule at t2");
        assert_eq!(
            rule_t2.pattern,
            parse_dc_syntax(":~ [atom_dc] [atom_dc]")?.pattern
        );

        let idx_t3 = SeedGraphIndex::from_nodes_at_most_recent(nodes3, t3);
        assert_eq!(idx_t3.system_block_most_recent_node_id(), Some(t3));
        assert!(idx_t3.decode_syntax_rule_for_subject(subj)?.is_none());
        let resolver_t3 =
            crate::syntax::DatasetRuleResolver::from_seed_graph(&idx_t3)?;
        assert!(resolver_t3.resolve_rule(&CharTarget::Dc(915)).is_none());

        // Verify historical asset bundle reconstruction on a real historical System-block node ID:
        // At `l8589958834` (before the `AddSystemGraphMostRecent` rename supersession at `l8589958838`..`l8589958845`),
        // `f655` had programmatic identifier `"AddSystemGraphWatermark"`, whereas at HEAD it is `"AddSystemGraphMostRecent"`.
        let f655 = DcShorthand::Format(655);
        let hist_idx = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
            8_589_958_834,
        )?;
        assert_eq!(
            hist_idx.system_block_most_recent_node_id(),
            Some(8_589_958_834)
        );
        assert_eq!(
            hist_idx.get_single_property_string(
                f655,
                sh(DC_PROGRAMMATIC_IDENTIFIER)
            ),
            Some("AddSystemGraphWatermark")
        );

        let head_idx = SeedGraphIndex::shared()?;
        let head_id = head_idx
            .system_block_most_recent_node_id()
            .expect("Expected HEAD system_block_most_recent_node_id");
        let head_pinned =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(head_id)?;
        assert!(Arc::ptr_eq(head_idx, &head_pinned));
        assert_eq!(
            head_pinned.get_single_property_string(
                f655,
                sh(DC_PROGRAMMATIC_IDENTIFIER)
            ),
            Some("AddSystemGraphMostRecent")
        );

        // Gate 1: Reject pins newer than the local graph (`most_recent_node_id > head_id`)
        // rather than silently substituting `HEAD`.
        let future_id = head_id.saturating_add(1);
        let future_err =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(future_id)
                .expect_err("Pin newer than HEAD must fail");
        assert!(
            future_err
                .to_string()
                .contains(&format!("l{future_id} > l{head_id}")),
            "Unexpected error for future pin: {future_err}"
        );
        let future_res_err = crate::syntax::syntax_resolver_at_most_recent(
            future_id,
        )
        .expect_err(
            "syntax_resolver_at_most_recent must reject pin newer than HEAD",
        );
        assert!(
            future_res_err
                .to_string()
                .contains(&format!("l{future_id} > l{head_id}")),
            "Unexpected resolver error for future pin: {future_res_err}"
        );

        // Gate 1: Reject unsupported graph blocks (Data block and blocks above System).
        for unsupported_id in [
            ctb_storage_minimal::global_graph_layout::DATA_REGION_START,
            ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_END
                .saturating_add(1),
        ] {
            let err = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                unsupported_id,
            )
            .expect_err("Unsupported graph block pin must fail");
            assert!(
                err.to_string().contains("unsupported graph block"),
                "Expected unsupported graph block error for l{unsupported_id}, got: {err}"
            );
        }

        // Gate 1: Require complete historical graph bundles when resolving historical pins.
        let prefix_id = SYSTEM_REGION_START;
        let prefix_nodes = vec![
            GraphNode {
                id: prefix_id,
                tokens: Vec::new(),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: prefix_id.saturating_add(2),
                tokens: Vec::new(),
                comment: String::new(),
                created_ns: None,
            },
        ];
        let prefix_index =
            SeedGraphIndex::from_active_and_history_nodes_at_most_recent(
                Some(prefix_id.saturating_add(2)),
                prefix_nodes,
                None,
                Vec::new(),
                prefix_id,
            )?;
        assert_eq!(
            prefix_index.system_block_most_recent_node_id(),
            Some(prefix_id),
        );

        let full_hist = SeedGraphIndex::load_with_history_from_asset_bundle()?;
        let (part_active, part_history) =
            crate::ctbnbdl::partition_active_and_inactive_nodes_with(
                &full_hist.nodes,
                crate::graph_store::default_ctbnbdl_framing_dcs(),
            );
        let missing_hist_err =
            SeedGraphIndex::from_active_and_history_nodes_at_most_recent(
                Some(head_id),
                part_active.clone(),
                None,
                Vec::new(),
                8_589_958_834,
            )
            .expect_err("Historical pin without history bundle must fail");
        assert!(
            missing_hist_err
                .to_string()
                .contains("system_graph_history.rsrc"),
            "Expected system_graph_history.rsrc error when history is absent, got: {missing_hist_err}"
        );

        let mut gapped_history = part_history;
        let removed_hist_node = gapped_history.remove(0);
        let incomplete_hist_err =
            SeedGraphIndex::from_active_and_history_nodes_at_most_recent(
                Some(head_id),
                part_active,
                Some(head_id),
                gapped_history,
                8_589_958_834,
            )
            .expect_err("Historical pin with gap in history bundle must fail");
        assert!(
            incomplete_hist_err
                .to_string()
                .contains(&format!("missing node l{}", removed_hist_node.id)),
            "Expected missing node error for incomplete history, got: {incomplete_hist_err}"
        );

        // Verify that no active Dc 594 "Syntax rule" pattern node at HEAD uses deprecated Dc 4 "!Range (deprecated)"
        // or legacy Dc 584 "Has a" string subtype qualifiers, while pinning to `l8589958931` (before structured
        // range/subtype encoding) still decodes historical Dc 4 and Dc 584 pattern nodes cleanly.
        let sh_syntax_rule = sh(DC_SYNTAX_RULE);
        let sh_legacy_range = sh(DC_RANGE);
        let sh_has_a = sh(DC_HAS_A);
        for (&(subj, prop), &(_, _, val_tok)) in &head_idx.active_single_props {
            if prop == sh_syntax_rule
                && let DcShorthand::Long(pat_node_id) = val_tok
            {
                let pat_node = head_idx
                    .get_node(pat_node_id)
                    .expect("Active syntax rule node must exist");
                assert!(
                    !pat_node.tokens.contains(&sh_legacy_range),
                    "Active syntax rule node l{pat_node_id} on {subj} must not contain deprecated Dc 4 '!Range (deprecated)'"
                );
                assert!(
                    !pat_node.tokens.contains(&sh_has_a),
                    "Active syntax rule node l{pat_node_id} on {subj} must not contain legacy Dc 584 string subtype qualifier"
                );
            }
        }

        let pre_range_idx =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                8_589_958_931,
            )?;
        let pre_range_resolver =
            crate::syntax::DatasetRuleResolver::from_seed_graph(
                &pre_range_idx,
            )?;
        assert!(
            pre_range_resolver
                .resolve_rule(&CharTarget::Dc(405))
                .is_some(),
            "Historical Dc 405 rule with legacy subtype encoding should decode at l8589958931"
        );
        assert!(
            pre_range_resolver
                .resolve_named_type("asciiprintable")
                .is_some(),
            "Historical asciiprintable construct with legacy Dc 4 range should decode at l8589958931"
        );

        Ok(())
    }
}
