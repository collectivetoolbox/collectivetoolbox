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

//! Authenticated bundled system-graph provenance verification and trusted system supervisor resolution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl SeedGraphIndex {

    /// Returns `true` if `source` is a trusted Collective Toolbox seed graph provenance source:
    /// `Dc 636 "Collective Toolbox Dc CSV seed database"` or `Dc 637 "Manual entry"`.
    #[must_use]
    pub fn is_trusted_seed_graph_data_source(source: DcShorthand) -> bool {
        source == sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE)
            || source == sh(DC_MANUAL_ENTRY)
    }

    /// Returns `true` if `node_id` originated from the host-authenticated bundled asset
    /// (`ctoolbox.rsrc` / `system_graph_history.rsrc`).
    #[must_use]
    pub fn is_bundled_origin_node(&self, node_id: u128) -> bool {
        self.bundled_origin_node_ids.contains(&node_id)
    }

    /// Returns `true` when this index is an unmodified prefix or `HEAD` snapshot of the
    /// bundled System graph (either loaded via `load_from_asset_bundle` or reconstructed
    /// via `from_bundled_nodes_at_most_recent` from the bundled ledger).
    #[must_use]
    pub fn is_pure_bundled_system_snapshot(&self) -> bool {
        if self.from_asset_bundle {
            return true;
        }
        *self.pure_bundled_snapshot.get_or_init(|| {
            if self.nodes.is_empty()
                || self.bundled_origin_node_ids.len() != self.nodes.len()
            {
                return false;
            }
            let Some(last) = self.nodes.last() else {
                return false;
            };
            let matches_hist = Self::shared_with_history().is_ok_and(|hist| {
                hist.get_node(last.id)
                    .is_some_and(|hn| hn.tokens == last.tokens)
            });
            if !matches_hist {
                return false;
            }
            Self::shared().is_ok_and(|shared| {
                shared
                    .system_block_most_recent_node_id()
                    .is_some_and(|head_wm| last.id <= head_wm)
            })
        })
    }

    /// Verifies that `node_id` resides in the System block (`8_589_934_592..=17_179_869_183`),
    /// originated from the host-authenticated bundled asset (`ctoolbox.rsrc` /
    /// `system_graph_history.rsrc`), and carries verified `Dc 635`
    /// (`"Collective Toolbox seed graph data source"`) provenance (`Dc 636` or `Dc 637`)
    /// asserted by bundled System-block provenance statements.
    ///
    /// # Errors
    /// Returns an error if `node_id` is outside the System block, missing from the index,
    /// from an extra/unbundled resource, missing `Dc 635` provenance, or associated with an
    /// untrusted or unbundled `Dc 635` provenance statement.
    pub fn verify_authenticated_bundled_system_provenance(
        &self,
        node_id: u128,
    ) -> Result<()> {
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&node_id),
            "Node l{node_id} is outside the System block ({SYSTEM_REGION_START}..={SYSTEM_REGION_END}) and cannot supply bootstrap or supervisor authority"
        );
        ensure!(
            self.node_index_by_id.contains_key(&node_id),
            "System node l{node_id} is not present in the loaded seed graph"
        );
        ensure!(
            self.bundled_origin_node_ids.contains(&node_id),
            "Node l{node_id} did not originate from the authenticated bundled System asset (ctoolbox.rsrc); extra or unbundled resources cannot supply bootstrap authority"
        );

        if self.provenance_stmt_ids.contains(&node_id) {
            if let Some(assertions) =
                self.node_provenance_assertions.get(&node_id)
            {
                for &(has_a_id, has_val_id, source_tok) in assertions {
                    ensure!(
                        (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                            .contains(&has_a_id)
                            && (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                                .contains(&has_val_id),
                        "Provenance statement for l{node_id} (l{has_a_id} / l{has_val_id}) is outside the System block"
                    );
                    ensure!(
                        self.bundled_origin_node_ids.contains(&has_a_id)
                            && self
                                .bundled_origin_node_ids
                                .contains(&has_val_id),
                        "Provenance statement for l{node_id} (l{has_a_id} / l{has_val_id}) did not originate from the authenticated bundled asset"
                    );
                    ensure!(
                        Self::is_trusted_seed_graph_data_source(source_tok),
                        "Provenance statement for l{node_id} declares untrusted data source {source_tok} (expected Dc 636 or Dc 637)"
                    );
                }
            }
            return Ok(());
        }

        let Some(assertions) = self.node_provenance_assertions.get(&node_id)
        else {
            bail!(
                "System node l{node_id} has no active Dc 635 (Collective Toolbox seed graph data source) provenance assertion"
            );
        };
        ensure!(
            !assertions.is_empty(),
            "System node l{node_id} has no active Dc 635 (Collective Toolbox seed graph data source) provenance assertion"
        );
        for &(has_a_id, has_val_id, source_tok) in assertions {
            ensure!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&has_a_id)
                    && (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                        .contains(&has_val_id),
                "Provenance statement for System node l{node_id} (l{has_a_id} / l{has_val_id}) is outside the System block"
            );
            ensure!(
                self.bundled_origin_node_ids.contains(&has_a_id)
                    && self.bundled_origin_node_ids.contains(&has_val_id),
                "Provenance statement for System node l{node_id} (l{has_a_id} / l{has_val_id}) did not originate from the authenticated bundled asset"
            );
            ensure!(
                Self::is_trusted_seed_graph_data_source(source_tok),
                "System node l{node_id} has untrusted Dc 635 data source {source_tok} (expected Dc 636 or Dc 637)"
            );
        }
        Ok(())
    }

    /// Verifies that `node_id` and every `Dc 591 "Supersedes"` / `Dc 592 "Retracts"` statement
    /// along its revision chain satisfy [`Self::verify_authenticated_bundled_system_provenance`].
    pub fn verify_node_supersession_and_retraction_chain(
        &self,
        node_id: u128,
    ) -> Result<()> {
        let mut current = node_id;
        let mut visited = HashSet::new();
        loop {
            if !visited.insert(current) {
                bail!(
                    "Detected supersession cycle while verifying provenance chain starting at l{node_id}"
                );
            }
            self.verify_authenticated_bundled_system_provenance(current)?;
            if let Some(&retract_stmt_id) = self.retracted_by.get(&current) {
                self.verify_authenticated_bundled_system_provenance(
                    retract_stmt_id,
                )
                .with_context(|| {
                    format!(
                        "Untrusted or unbundled Dc 592 retraction statement l{retract_stmt_id} targeting l{current}"
                    )
                })?;
            }
            if let Some(&sup_stmt_id) =
                self.superseding_stmt_by_old_id.get(&current)
            {
                self.verify_authenticated_bundled_system_provenance(
                    sup_stmt_id,
                )
                .with_context(|| {
                    format!(
                        "Untrusted or unbundled Dc 591 supersession statement l{sup_stmt_id} targeting l{current}"
                    )
                })?;
            }
            if let Some(&next_id) = self.superseded_by.get(&current) {
                current = next_id;
            } else {
                break;
            }
        }
        Ok(())
    }

    /// Verifies that every statement (active or historical) touching `subj`, together with all
    /// `Dc 610 "Has value"` value statements and `Dc 591 "Supersedes"` / `Dc 592 "Retracts"`
    /// statements on those chains, satisfies [`Self::verify_authenticated_bundled_system_provenance`].
    pub fn verify_subject_provenance_and_history(
        &self,
        subj: DcShorthand,
    ) -> Result<()> {
        if let Some(stmt_ids) = self.subject_all_stmt_ids.get(&subj) {
            for &stmt_id in stmt_ids {
                self.verify_node_supersession_and_retraction_chain(stmt_id)
                    .with_context(|| {
                        format!(
                            "Statement l{stmt_id} on subject {subj} failed bundled System provenance verification"
                        )
                    })?;
                if let Some(has_vals) =
                    self.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(has_val_id, _) in has_vals {
                        self.verify_node_supersession_and_retraction_chain(
                            has_val_id,
                        )
                        .with_context(|| {
                            format!(
                                "Value statement l{has_val_id} on statement l{stmt_id} (subject {subj}) failed bundled System provenance verification"
                            )
                        })?;
                    }
                }
            }
        }
        let sh_this_element = sh(DC_THIS_ELEMENT);
        let sh_enclosing_doc = sh(DC_ENCLOSING_DOCUMENT);
        for &(stmt_id, inner_subj, ref spans) in &self.all_for_each_stmt_spans {
            let touches_subj = if inner_subj == sh_this_element {
                spans.iter().any(|sp| sp.contains(subj))
            } else if inner_subj == sh_enclosing_doc {
                subj == DcShorthand::Long(stmt_id)
            } else {
                inner_subj == subj
            };
            if touches_subj {
                self.verify_node_supersession_and_retraction_chain(stmt_id)
                    .with_context(|| {
                        format!(
                            "ForEach statement l{stmt_id} on subject {subj} failed bundled System provenance verification"
                        )
                    })?;
                if let Some(has_vals) =
                    self.has_val_stmt_ids_by_has_a.get(&stmt_id)
                {
                    for &(has_val_id, _) in has_vals {
                        self.verify_node_supersession_and_retraction_chain(
                            has_val_id,
                        )
                        .with_context(|| {
                            format!(
                                "Value statement l{has_val_id} on ForEach statement l{stmt_id} (subject {subj}) failed bundled System provenance verification"
                            )
                        })?;
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn resolve_active_wasm_definition_entry(
        &self,
        subj: DcShorthand,
    ) -> Option<(u128, u128, u128, Vec<DcShorthand>)> {
        let mut visited = HashSet::new();
        self.resolve_active_wasm_definition_entry_inner(subj, &mut visited)
    }

    fn resolve_active_wasm_definition_entry_inner(
        &self,
        subj: DcShorthand,
        visited: &mut HashSet<DcShorthand>,
    ) -> Option<(u128, u128, u128, Vec<DcShorthand>)> {
        if !visited.insert(subj) {
            return None;
        }
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
            DC_APPROXIMATE_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if let DcShorthand::Long(def_id) = entry.value
                    && let Some(resolved_def_id) =
                        self.resolve_latest_node_id(def_id)
                    && let Some(node) = self.get_node(resolved_def_id)
                    && self.tokens_are_wasm_helper_or_definition(&node.tokens)
                {
                    return Some((
                        entry.has_a_id,
                        entry.has_val_id,
                        resolved_def_id,
                        node.tokens.clone(),
                    ));
                }
            }
        }

        if let Some(rule_entry) =
            self.get_single_property_entry(subj, sh(DC_SYNTAX_RULE))
            && let DcShorthand::Long(rule_node_id) = rule_entry.value
            && let Some(resolved_rule_node_id) =
                self.resolve_latest_node_id(rule_node_id)
            && let Some(rule_node) = self.get_node(resolved_rule_node_id)
        {
            let rule_tokens = rule_node.tokens.as_slice();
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
                        && let Some(&DcShorthand::Long(target_id)) =
                            inner.first()
                        && let Some(resolved_target_id) =
                            self.resolve_latest_node_id(target_id)
                        && let Some(node) = self.get_node(resolved_target_id)
                    {
                        return Some((
                            rule_entry.has_a_id,
                            rule_entry.has_val_id,
                            resolved_target_id,
                            node.tokens.clone(),
                        ));
                    }
                    return Some((
                        rule_entry.has_a_id,
                        rule_entry.has_val_id,
                        resolved_rule_node_id,
                        inner.to_vec(),
                    ));
                }
            }
        }

        for &base_tok in self.get_direct_objects(sh(DC_IS_BASED_ON), subj) {
            if matches!(
                base_tok,
                DcShorthand::Short(_) | DcShorthand::Format(_)
            ) && let Some(entry) = self
                .resolve_active_wasm_definition_entry_inner(base_tok, visited)
            {
                return Some(entry);
            }
        }
        None
    }

    /// Resolves an unpinned 1-Short-Dc bootstrap entry document (`bootstrap_tokens`) to its
    /// latest trusted System-block definition from the application-bundled trusted base (`ctoolbox.rsrc`).
    ///
    /// # Errors
    /// Returns an error if `bootstrap_tokens` is empty, begins with a `Dc 641` pin, contains
    /// multiple tokens or a non-Short Dc, or if any statement, supersession/retraction chain,
    /// or transitive dependency fails authenticated bundled System provenance verification.
    pub fn resolve_trusted_system_supervisor_bootstrap_tokens(
        &self,
        bootstrap_tokens: &[DcShorthand],
    ) -> Result<TrustedSystemSupervisorResolution> {
        let Some(&first) = bootstrap_tokens.first() else {
            bail!(
                "System supervisor bootstrap entry document cannot be empty (expected 1 unpinned Short Dc)"
            );
        };
        if first == sh(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID) {
            bail!(
                "System supervisor bootstrap entry document must be unpinned; Dc 641 (Global graph system block most recent node ID at time of document creation) pin is not permitted"
            );
        }
        ensure!(
            bootstrap_tokens.len() == 1,
            "System supervisor bootstrap entry document must consist of exactly 1 unpinned Short Dc, found {} tokens",
            bootstrap_tokens.len()
        );
        let DcShorthand::Short(short_id) = first else {
            bail!(
                "System supervisor bootstrap entry document must be a Short Dc, found {first}"
            );
        };
        self.resolve_trusted_system_supervisor_dc(DcChar::from_short(short_id))
    }

    /// Resolves the unpinned Short Dc `entry_dc` to its latest active System-block supervisor
    /// definition, verifying authenticated bundled-origin statement provenance (`ctoolbox.rsrc` +
    /// trusted `Dc 635` = `Dc 636` or `Dc 637`) across the entry character's statements,
    /// supersession (`Dc 591`) and retraction (`Dc 592`) chains, and all transitive dependencies.
    pub fn resolve_trusted_system_supervisor_dc(
        &self,
        entry_dc: DcChar,
    ) -> Result<TrustedSystemSupervisorResolution> {
        ensure!(
            matches!(sh(entry_dc), DcShorthand::Short(_)),
            "System supervisor entry Dc must be a Short Dc, found {entry_dc}"
        );
        ensure!(
            entry_dc != DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            "Dc 641 (Global graph system block most recent node ID at time of document creation) cannot be used as the System supervisor entry Dc"
        );
        let system_head_node_id =
            self.system_block_most_recent_node_id().context(
                "System seed graph has no allocated System-block HEAD node ID",
            )?;
        ensure!(
            (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                .contains(&system_head_node_id),
            "System seed graph HEAD l{system_head_node_id} is outside the System block"
        );

        let subj = sh(entry_dc);
        let mut base_cur = subj;
        let mut base_visited = HashSet::new();
        while base_visited.insert(base_cur) {
            self.verify_subject_provenance_and_history(base_cur)?;
            if let Some(&next_base) = self
                .get_direct_objects(sh(DC_IS_BASED_ON), base_cur)
                .first()
            {
                base_cur = next_base;
            } else {
                break;
            }
        }

        let (
            statement_node_id,
            value_statement_node_id,
            supervisor_revision_node_id,
            definition_tokens,
        ) = self
            .resolve_active_wasm_definition_entry(subj)
            .with_context(|| {
                format!(
                    "No active System-block WASM supervisor definition found for {entry_dc}"
                )
            })?;

        self.verify_node_supersession_and_retraction_chain(statement_node_id)?;
        self.verify_node_supersession_and_retraction_chain(
            value_statement_node_id,
        )?;
        self.verify_node_supersession_and_retraction_chain(
            supervisor_revision_node_id,
        )?;

        // Traverse and verify all transitive dependencies reachable from the supervisor definition.
        let mut dependency_set = std::collections::BTreeSet::new();
        let mut queue = std::collections::VecDeque::new();
        let mut visited_subjects = HashSet::new();
        visited_subjects.insert(subj);
        queue.push_back(supervisor_revision_node_id);

        while let Some(node_id) = queue.pop_front() {
            if !dependency_set.insert(node_id) {
                continue;
            }
            self.verify_node_supersession_and_retraction_chain(node_id)
                .with_context(|| {
                    format!(
                        "Transitive supervisor dependency node l{node_id} failed bundled System provenance verification"
                    )
                })?;
            let resolved_id = self
                .resolve_latest_node_id(node_id)
                .with_context(|| {
                    format!(
                        "Transitive supervisor dependency node l{node_id} is retracted or unresolvable"
                    )
                })?;
            if resolved_id != node_id && dependency_set.insert(resolved_id) {
                self.verify_node_supersession_and_retraction_chain(
                    resolved_id,
                )?;
            }
            let node = self.get_node(resolved_id).with_context(|| {
                format!(
                    "Transitive supervisor dependency node l{resolved_id} is missing from seed graph"
                )
            })?;
            for &tok in &node.tokens {
                if let DcShorthand::Long(dep_id) = tok {
                    ensure!(
                        (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                            .contains(&dep_id),
                        "Supervisor definition node l{resolved_id} references non-System node l{dep_id}"
                    );
                    if !dependency_set.contains(&dep_id) {
                        queue.push_back(dep_id);
                    }
                }
                if visited_subjects.insert(tok)
                    && let Some((dep_stmt_id, dep_val_id, dep_def_id, _)) =
                        self.resolve_active_wasm_definition_entry(tok)
                {
                    self.verify_subject_provenance_and_history(tok)?;
                    self.verify_node_supersession_and_retraction_chain(
                        dep_stmt_id,
                    )?;
                    self.verify_node_supersession_and_retraction_chain(
                        dep_val_id,
                    )?;
                    if !dependency_set.contains(&dep_def_id) {
                        queue.push_back(dep_def_id);
                    }
                }
            }
        }

        Ok(TrustedSystemSupervisorResolution {
            entry_dc,
            statement_node_id,
            value_statement_node_id,
            supervisor_revision_node_id,
            system_head_node_id,
            dependency_snapshot_node_ids: dependency_set.into_iter().collect(),
            definition_tokens,
        })
    }

    pub(super) fn resolve_active_decomposition_defining_node_id(
        &self,
        subj: DcShorthand,
    ) -> u128 {
        let mut max_id = 0u128;
        for prop_dc in [
            DC_CANONICAL_DECOMPOSITION,
            DC_DECOMPOSITION,
            DC_SEMANTIC_DECOMPOSITION,
            DC_APPROXIMATE_DECOMPOSITION,
        ] {
            for entry in self.get_multi_properties(subj, sh(prop_dc)) {
                if let DcShorthand::Long(val_id) = entry.value {
                    max_id = max_id.max(val_id);
                } else {
                    max_id = max_id.max(entry.has_val_id);
                }
            }
        }
        if max_id == 0
            && let Some((has_a_id, has_val_id, val_tok)) = self
                .active_single_props
                .get(&(subj, sh(DC_SYNTAX_RULE)))
                .copied()
        {
            if let DcShorthand::Long(val_id) = val_tok {
                max_id = val_id.max(has_val_id).max(has_a_id);
            } else {
                max_id = has_val_id.max(has_a_id);
            }
        }
        if max_id == 0
            && let DcShorthand::Long(nid) = subj
        {
            max_id = nid;
        }
        if max_id == 0 {
            // Reason for fallback: Synthetic in-memory graphs with inline non-Long decompositions attribute to earliest graph node.
            max_id = self.nodes.first().map_or(SYSTEM_REGION_START, |n| n.id);
        }
        max_id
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
    fn test_gate2_trusted_system_supervisor_resolution_and_bundled_provenance()
    -> Result<()> {
        let base_id = SYSTEM_REGION_START;
        let entry_dc = DcChar::from_short(527);
        let helper_dc = DcChar::from_short(528);
        let sh_entry = sh(entry_dc);
        let sh_helper = sh(helper_dc);

        // Helper WASM routine node `l(base_id)`
        let helper_def_id = base_id;
        let helper_tokens = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            DcShorthand::Short(712),
            sh(crate::dc::DC_BEGIN_NUMBER),
            DcShorthand::Format(199),
            sh(crate::dc::DC_END_NUMBER),
            DcShorthand::Short(1928),
        ];
        // Helper statements `584 528 611` (`l(base_id + 1)`) and `610 l(base_id + 1) l(base_id)` (`l(base_id + 2)`)
        let helper_has_a_id = base_id + 1;
        let helper_has_val_id = base_id + 2;

        // Supervisor revision 1 (`l(base_id + 3)`), superseded by revision 2 (`l(base_id + 6)`)
        let sup_v1_def_id = base_id + 3;
        let sup_v1_has_a_id = base_id + 4;
        let sup_v1_has_val_id = base_id + 5;

        // Supervisor revision 2 (`l(base_id + 6)`) referencing `helper_dc` (`528`) and `l(helper_def_id)`
        let sup_v2_def_id = base_id + 6;
        let sup_v2_tokens = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh_helper,
            DcShorthand::Long(helper_def_id),
            DcShorthand::Short(1928),
        ];
        let sup_v2_has_a_id = base_id + 7;
        let sup_v2_has_val_id = base_id + 8;
        let sup_stmt_id = base_id + 9; // `591 l(sup_v2_has_a_id) l(sup_v1_has_a_id)`

        // Bundled `Dc 635` provenance (`Dc 636`) covering all bundled nodes `base_id..=sup_stmt_id`
        let prov_has_a_id = base_id + 10;
        let prov_has_val_id = base_id + 11;
        let mut prov_for_each_tokens = vec![
            sh(crate::dc::DC_DISTRIBUTE_STATEMENT_OVER_EACH),
            sh(DC_HAS_A),
            sh(DC_THIS_ELEMENT),
            sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
            sh(DC_BEGIN_LIST),
            sh(crate::dc::DC_TYPE_ATOM_DC),
        ];
        for id in base_id..=sup_stmt_id {
            if id > base_id {
                prov_for_each_tokens.push(DcShorthand::Short(312));
            }
            prov_for_each_tokens.push(DcShorthand::Long(id));
        }
        prov_for_each_tokens.push(sh(DC_END_LIST));

        let bundled_nodes = vec![
            LedgerNode {
                id: helper_def_id,
                tokens: helper_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: helper_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_helper,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: helper_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(helper_has_a_id),
                    DcShorthand::Long(helper_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v1_def_id,
                tokens: helper_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v1_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_entry,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v1_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(sup_v1_has_a_id),
                    DcShorthand::Long(sup_v1_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v2_def_id,
                tokens: sup_v2_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v2_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_entry,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_v2_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(sup_v2_has_a_id),
                    DcShorthand::Long(sup_v2_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_stmt_id,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(sup_v2_has_a_id),
                    DcShorthand::Long(sup_v1_has_a_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: prov_has_a_id,
                tokens: prov_for_each_tokens,
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: prov_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(prov_has_a_id),
                    sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];

        let trusted_idx =
            SeedGraphIndex::from_bundled_nodes(bundled_nodes.clone());
        let resolved = trusted_idx
            .resolve_trusted_system_supervisor_bootstrap_tokens(&[sh_entry])?;
        assert_eq!(resolved.entry_dc, entry_dc);
        assert_eq!(resolved.statement_node_id, sup_v2_has_a_id);
        assert_eq!(resolved.value_statement_node_id, sup_v2_has_val_id);
        assert_eq!(resolved.supervisor_revision_node_id, sup_v2_def_id);
        assert_eq!(resolved.system_head_node_id, prov_has_val_id);
        assert_eq!(
            resolved.dependency_snapshot_node_ids,
            vec![helper_def_id, sup_v2_def_id]
        );
        assert_eq!(resolved.definition_tokens, sup_v2_tokens);

        // 1. Reject `Dc 641` pinned or multi-token bootstrap documents.
        let pinned_err = trusted_idx
            .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                sh(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID),
                DcShorthand::Long(prov_has_val_id),
                sh_entry,
            ])
            .expect_err("Pinned bootstrap document must be rejected");
        assert!(pinned_err.to_string().contains("unpinned"));
        assert!(
            trusted_idx
                .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                    sh_entry, sh_helper
                ])
                .is_err()
        );
        assert!(
            trusted_idx
                .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                    DcShorthand::Long(sup_v2_def_id)
                ])
                .is_err()
        );

        // 2. Reject unbundled nodes even if they have System-block IDs and forged `Dc 635 = Dc 636` claims.
        let unbundled_idx = SeedGraphIndex::from_nodes(bundled_nodes.clone());
        let unbundled_err = unbundled_idx
            .resolve_trusted_system_supervisor_dc(entry_dc)
            .expect_err("Unbundled nodes must not supply bootstrap authority");
        assert!(
            format!("{unbundled_err:#}")
                .contains("authenticated bundled System asset"),
            "Unexpected error: {unbundled_err:#}"
        );

        // 3. Reject extra/unbundled nodes attempting to supersede (`Dc 591`) the bundled supervisor definition.
        let extra_def_id = base_id + 20;
        let extra_has_a_id = base_id + 21;
        let extra_has_val_id = base_id + 22;
        let extra_sup_id = base_id + 23;
        let extra_prov_a = base_id + 24;
        let extra_prov_v = base_id + 25;
        let extra_nodes = vec![
            LedgerNode {
                id: extra_def_id,
                tokens: helper_tokens.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_has_a_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    sh_entry,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_has_val_id,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(extra_has_a_id),
                    DcShorthand::Long(extra_def_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_sup_id,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(extra_has_a_id),
                    DcShorthand::Long(sup_v2_has_a_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_prov_a,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    DcShorthand::Long(extra_sup_id),
                    sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: extra_prov_v,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(extra_prov_a),
                    sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];
        let mixed_idx = SeedGraphIndex::from_bundled_and_extra_nodes(
            bundled_nodes.clone(),
            extra_nodes,
        )?;
        let poison_err = mixed_idx
            .resolve_trusted_system_supervisor_dc(entry_dc)
            .expect_err(
                "Extra unbundled supersession must fail provenance check",
            );
        assert!(
            format!("{poison_err:#}")
                .contains("authenticated bundled System asset"),
            "Unexpected error: {poison_err:#}"
        );

        // 4. Reject bundled nodes whose `Dc 635` provenance is an untrusted source (e.g. Wikidata / Format(999)).
        let mut untrusted_source_nodes = bundled_nodes;
        untrusted_source_nodes.last_mut().unwrap().tokens =
            encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(prov_has_a_id),
                DcShorthand::Format(999),
            );
        let untrusted_idx =
            SeedGraphIndex::from_bundled_nodes(untrusted_source_nodes);
        let untrusted_err = untrusted_idx
            .resolve_trusted_system_supervisor_dc(entry_dc)
            .expect_err("Untrusted Dc 635 data source must be rejected");
        assert!(
            format!("{untrusted_err:#}")
                .contains("untrusted Dc 635 data source"),
            "Unexpected error: {untrusted_err:#}"
        );

        Ok(())
    }
}
