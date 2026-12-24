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

//! `GraphBuilder` desired-state diffing, CSV ownership enforcement, entity allocation, supersession, and retraction.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl GraphBuilder {

    pub(super) fn apply_desired_state(
        &mut self,
        mut desired: DesiredDatasetState,
    ) -> Result<()> {
        for (ident, subj) in &desired.stable_ident_to_shorthand {
            self.stable_ident_to_shorthand.insert(ident.clone(), *subj);
        }
        for (nick, variant_sh) in &desired.vary_as_to_format_variant {
            self.vary_as_to_format_variant
                .insert(nick.clone(), *variant_sh);
        }

        // 0. Collect any orphaned CSV-owned structural statement nodes for retraction.
        let mut retract_targets: BTreeSet<u128> = BTreeSet::new();
        for stmt_id in std::mem::take(&mut self.orphaned_stmt_ids) {
            if !self.is_manual_node(stmt_id) {
                retract_targets.insert(stmt_id);
            }
        }

        // 1. Ensure all seed classification entities exist and add their label/syntax properties.
        for seed_key in &desired.seed_entities {
            let entity_id = self.ensure_seed_entity(seed_key)?;
            let subj = DcShorthand::Long(entity_id);
            let label_prop = sh(seed_key.label_prop_dc());
            let label = seed_key.label();
            desired.single_properties.insert(
                (subj, label_prop),
                (
                    make_string_value_spec(label),
                    format!("{} = {label:?}", seed_key.comment()),
                ),
            );
            if let SeedEntityKey::Script(script_name) = seed_key {
                if let Some((parent_prefix, _)) = script_name.rsplit_once(':') {
                    if !parent_prefix.is_empty() {
                        let parent_key =
                            SeedEntityKey::Script(parent_prefix.to_string());
                        let parent_id = self.ensure_seed_entity(&parent_key)?;
                        desired.direct_statements.insert(
                            (
                                sh(DC_IS_SUBTYPE_OF),
                                subj,
                                ValueSpec::Direct(DcShorthand::Long(parent_id)),
                            ),
                            format!("{script_name} subtype of {parent_prefix}"),
                        );
                    }
                }
            } else if let SeedEntityKey::UnicodeVersion(ver_ident) = seed_key
                && let Some(ver_num) = ver_ident.strip_prefix("Unicode-")
            {
                let display_name = format!("Unicode {ver_num}");
                desired.single_properties.insert(
                    (subj, sh(DC_CANONICAL_NAME)),
                    (
                        make_string_value_spec(&display_name),
                        format!("{} canonical name = {display_name:?}", seed_key.comment()),
                    ),
                );
            }
        }

        // Add syntax rules and descriptions for named syntax constructs (`README-named-types.csv`).
        for (name, (pattern, raw_str)) in &desired.named_construct_rules {
            let seed_key = SeedEntityKey::NamedConstruct(name.clone());
            let entity_id = self.ensure_seed_entity(&seed_key)?;
            let subj = DcShorthand::Long(entity_id);
            let rule = DcSyntaxRule {
                pattern: pattern.clone(),
                action: None,
                raw: raw_str.clone(),
            };
            desired.single_properties.insert(
                (subj, sh(DC_SYNTAX_RULE)),
                (
                    ValueSpec::PatternNode {
                        rule: Box::new(rule),
                        comment: format!("[{name}] {raw_str}"),
                    },
                    format!("Syntax rule ([{name}], {raw_str})"),
                ),
            );
            if let Some(desc) = desired.named_construct_descriptions.get(name) {
                desired.single_properties.insert(
                    (subj, sh(DC_DESCRIPTION)),
                    (
                        make_string_value_spec(desc),
                        format!("Description ([{name}])"),
                    ),
                );
            }
        }

        let mut seed_entity_id_set: HashSet<u128> =
            self.seed_entity_ids.values().copied().collect();
        seed_entity_id_set.extend(self.entity_class_by_id.keys().copied());

        for (&entity_id, (class_spec, label)) in &desired.allocated_entities {
            let expected_class = self.resolve_value_spec(class_spec)?;
            let actual_class =
                self.entity_class_by_id.get(&entity_id).copied().with_context(
                    || {
                        format!(
                            "StageL entity l{entity_id} ({label}) is not an active entity node in the System graph; remove ': @dc l{entity_id}' and re-run validate-data-tables --write to allocate a valid ID"
                        )
                    },
                )?;
            ensure!(
                actual_class == expected_class,
                "StageL entity l{entity_id} ({label}) has ontological class {actual_class} in the System graph, which cannot be mutated in-place to {expected_class}; remove ': @dc l{entity_id}' to allocate a new entity and retract l{entity_id}"
            );
            self.token_labels
                .entry(DcShorthand::Long(entity_id))
                .or_insert_with(|| label.clone());
            seed_entity_id_set.insert(entity_id);
        }

        let existing_allocated_entities: Vec<u128> =
            self.entity_class_by_id.keys().copied().collect();
        for existing_id in existing_allocated_entities {
            if !desired.allocated_entities.contains_key(&existing_id)
                && !self.is_manual_node(existing_id)
            {
                self.entity_class_by_id.remove(&existing_id);
                retract_targets.insert(existing_id);
            }
        }

        let existing_seed_entities: Vec<(SeedEntityKey, u128)> = self
            .seed_entity_ids
            .iter()
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        for (seed_key, seed_id) in existing_seed_entities {
            if !desired.seed_entities.contains(&seed_key)
                && !self.is_manual_node(seed_id)
            {
                self.seed_entity_ids.remove(&seed_key);
                retract_targets.insert(seed_id);
            }
        }

        // 2. Resolve all desired single-valued properties and diff against active single-valued properties.
        let mut resolved_single: BTreeMap<
            (DcShorthand, DcShorthand),
            (DcShorthand, String),
        > = BTreeMap::new();
        for ((subj, prop), (val_spec, comment)) in &desired.single_properties {
            let val_tok = self.resolve_value_spec(val_spec)?;
            resolved_single.insert((*subj, *prop), (val_tok, comment.clone()));
        }

        // Retract removed single-valued properties on top-level/seed subjects (qualifiers on
        // multi-valued property statement nodes are reconciled in Step 3 / Step 3c).
        let existing_single_keys: Vec<(DcShorthand, DcShorthand)> =
            self.single_props_by_subj_prop.keys().copied().collect();
        for key in existing_single_keys {
            if matches!(key.0, DcShorthand::Long(id) if !seed_entity_id_set.contains(&id))
            {
                continue;
            }
            if !resolved_single.contains_key(&key) {
                self.active_single_props.remove(&key);
                if let Some(cands) = self.single_props_by_subj_prop.remove(&key)
                {
                    for (has_a_id, has_val_id, val_tok) in cands {
                        if self.is_manual_node(has_a_id)
                            || self.is_manual_node(has_val_id)
                        {
                            self.active_single_props
                                .insert(key, (has_a_id, has_val_id, val_tok));
                            continue;
                        }
                        retract_targets.insert(has_val_id);
                        retract_targets.insert(has_a_id);
                    }
                }
            }
        }

        // Insert or update (`591` `Supersedes`) single-valued properties, retracting any duplicate
        // active assignments for the same `(subj, prop)`.
        for ((subj, prop), (val_tok, _comment)) in resolved_single {
            if let Some(mut cands) =
                self.single_props_by_subj_prop.remove(&(subj, prop))
                && !cands.is_empty()
            {
                cands.sort_by_key(|&(_, has_val_id, _)| has_val_id);
                // Reason for fallback: if no candidate already has an active-equivalent value to `val_tok`, supersede the earliest candidate.
                let keep_idx = cands
                    .iter()
                    .position(|&(_, _, v)| {
                        self.write_state
                            .are_active_values_equivalent(v, val_tok)
                    })
                    .unwrap_or(0);
                let kept_has_a_id = cands.get(keep_idx).map(|&(id, _, _)| id);
                for (idx, &(other_has_a_id, other_has_val_id, _)) in
                    cands.iter().enumerate()
                {
                    if idx != keep_idx
                        && !self.is_manual_node(other_has_a_id)
                        && !self.is_manual_node(other_has_val_id)
                    {
                        retract_targets.insert(other_has_val_id);
                        if Some(other_has_a_id) != kept_has_a_id {
                            retract_targets.insert(other_has_a_id);
                        }
                    }
                }
                if let Some(&(has_a_id, old_has_val_id, old_val_tok)) =
                    cands.get(keep_idx)
                {
                    let expected_has_a =
                        encode_statement_tokens(sh(DC_HAS_A), subj, prop);
                    let has_a_matches = self
                        .get_node(has_a_id)
                        .is_some_and(|n| n.tokens == expected_has_a);
                    if !has_a_matches
                        && !self.is_manual_node(has_a_id)
                        && !self.is_manual_node(old_has_val_id)
                    {
                        let new_has_a_id = self.append_statement_node(
                            sh(DC_HAS_A),
                            subj,
                            prop,
                        )?;
                        self.supersede_node(new_has_a_id, has_a_id)?;
                        let new_has_val_id = self.append_statement_node(
                            sh(DC_HAS_VALUE),
                            DcShorthand::Long(new_has_a_id),
                            val_tok,
                        )?;
                        self.supersede_node(new_has_val_id, old_has_val_id)?;
                        self.active_single_props.insert(
                            (subj, prop),
                            (new_has_a_id, new_has_val_id, val_tok),
                        );
                    } else if self
                        .write_state
                        .are_active_values_equivalent(old_val_tok, val_tok)
                    {
                        self.active_single_props.insert(
                            (subj, prop),
                            (has_a_id, old_has_val_id, old_val_tok),
                        );
                    } else {
                        ensure!(
                            !self.is_manual_node(has_a_id)
                                && !self.is_manual_node(old_has_val_id),
                            "Cross-ownership conflict: CSV reconciliation for single-valued property ({subj}, {prop}) with value {val_tok} conflicts with active manual node l{has_a_id}/l{old_has_val_id} (value {old_val_tok})"
                        );
                        let new_has_val_id = self.append_statement_node(
                            sh(DC_HAS_VALUE),
                            DcShorthand::Long(has_a_id),
                            val_tok,
                        )?;
                        self.supersede_node(new_has_val_id, old_has_val_id)?;
                        self.active_single_props.insert(
                            (subj, prop),
                            (has_a_id, new_has_val_id, val_tok),
                        );
                    }
                }
            } else {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) =
                    self.try_unretract_property_pair(subj, prop, val_tok)?
                {
                    (ha_id, hv_id)
                } else {
                    let ha_id =
                        self.append_statement_node(sh(DC_HAS_A), subj, prop)?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                self.active_single_props
                    .insert((subj, prop), (has_a_id, has_val_id, val_tok));
            }
        }

        // 3. Resolve and diff multi-valued properties.
        let mut resolved_multi: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            (Option<String>, String),
        > = BTreeMap::new();
        for ((subj, prop, val_spec), comment) in &desired.multi_properties {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok = self.canonicalize_multi_prop_value_tok(
                *subj,
                *prop,
                raw_val_tok,
            );
            let raw_source = match val_spec {
                ValueSpec::PatternNode { rule, .. } => Some(rule.raw.clone()),
                _ => None,
            };
            resolved_multi
                .insert((*subj, *prop, val_tok), (raw_source, comment.clone()));
        }

        let mut resolved_multi_pref: BTreeSet<(
            DcShorthand,
            DcShorthand,
            DcShorthand,
        )> = BTreeSet::new();
        for (subj, prop, val_spec) in &desired.preferred_multi_properties {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok = self.canonicalize_multi_prop_value_tok(
                *subj,
                *prop,
                raw_val_tok,
            );
            resolved_multi_pref.insert((*subj, *prop, val_tok));
        }

        let mut desired_multi_quals: BTreeMap<
            ((DcShorthand, DcShorthand, DcShorthand), DcShorthand),
            (DcShorthand, String),
        > = BTreeMap::new();
        for (((subj, prop, val_spec), qual_prop), (qual_val_spec, comment)) in
            &desired.multi_property_single_qualifiers
        {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok = self.canonicalize_multi_prop_value_tok(
                *subj,
                *prop,
                raw_val_tok,
            );
            let qual_val_tok = self.resolve_value_spec(qual_val_spec)?;
            desired_multi_quals.insert(
                ((*subj, *prop, val_tok), *qual_prop),
                (qual_val_tok, comment.clone()),
            );
        }

        // Deduplicate any multiple active `(has_a_id, has_val_id)` pairs for the same `(subj, prop, val_tok)`.
        for (key, cands) in std::mem::take(&mut self.multi_props_all_by_key) {
            if cands.is_empty() {
                continue;
            }
            let keep_idx = if cands.len() > 1 {
                let mut best_idx = 0usize;
                let mut best_score = 0usize;
                for (idx, cand) in cands.iter().enumerate() {
                    let mut score = usize::from(
                        cand.preferred_id.is_some()
                            == resolved_multi_pref.contains(&key),
                    );
                    for ((q_key, qual_prop), (desired_q_val, _)) in
                        &desired_multi_quals
                    {
                        if q_key == &key
                            && self
                                .single_props_by_subj_prop
                                .get(&(
                                    DcShorthand::Long(cand.has_a_id),
                                    *qual_prop,
                                ))
                                .is_some_and(|q_cands| {
                                    q_cands.iter().any(|&(_, _, v)| {
                                        self.write_state
                                            .are_active_values_equivalent(
                                                v,
                                                *desired_q_val,
                                            )
                                    })
                                })
                        {
                            score = score.saturating_add(1);
                        }
                    }
                    if idx == 0 || score > best_score {
                        best_score = score;
                        best_idx = idx;
                    }
                }
                best_idx
            } else {
                0usize
            };

            let kept_has_a_id = cands.get(keep_idx).map(|c| c.has_a_id);
            for (idx, cand) in cands.iter().enumerate() {
                if idx != keep_idx
                    && !self.is_manual_node(cand.has_a_id)
                    && !self.is_manual_node(cand.has_val_id)
                {
                    retract_targets.insert(cand.has_val_id);
                    if Some(cand.has_a_id) != kept_has_a_id {
                        if let Some(pref_id) = cand.preferred_id
                            && !self.is_manual_node(pref_id)
                        {
                            retract_targets.insert(pref_id);
                        }
                        let dup_qual_keys: Vec<(DcShorthand, DcShorthand)> =
                            self.single_props_by_subj_prop
                                .keys()
                                .filter(|&&(s, _)| {
                                    s == DcShorthand::Long(cand.has_a_id)
                                })
                                .copied()
                                .collect();
                        for qk in dup_qual_keys {
                            self.active_single_props.remove(&qk);
                            if let Some(q_cands) =
                                self.single_props_by_subj_prop.remove(&qk)
                            {
                                for (q_has_a_id, q_has_val_id, _) in q_cands {
                                    if !self.is_manual_node(q_has_a_id)
                                        && !self.is_manual_node(q_has_val_id)
                                    {
                                        retract_targets.insert(q_has_val_id);
                                        retract_targets.insert(q_has_a_id);
                                    }
                                }
                            }
                        }
                        retract_targets.insert(cand.has_a_id);
                    }
                }
            }

            if let Some(kept) = cands.get(keep_idx) {
                self.active_multi_props
                    .insert(key, (kept.has_a_id, kept.has_val_id));
                if let Some(pref_id) = kept.preferred_id {
                    self.active_multi_preferred.insert(key, pref_id);
                } else {
                    self.active_multi_preferred.remove(&key);
                }
            }
        }

        let mut removed_by_subj_prop: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(DcShorthand, u128, u128)>,
        > = BTreeMap::new();
        let existing_multi_keys: Vec<(DcShorthand, DcShorthand, DcShorthand)> =
            self.active_multi_props.keys().copied().collect();
        for key in existing_multi_keys {
            if !resolved_multi.contains_key(&key) {
                if let Some(&(has_a_id, has_val_id)) =
                    self.active_multi_props.get(&key)
                {
                    if self.is_manual_node(has_a_id)
                        || self.is_manual_node(has_val_id)
                    {
                        continue;
                    }
                }
                if let Some((has_a_id, has_val_id)) =
                    self.active_multi_props.remove(&key)
                {
                    removed_by_subj_prop
                        .entry((key.0, key.1))
                        .or_default()
                        .push((key.2, has_a_id, has_val_id));
                }
            }
        }

        let mut added_by_subj_prop: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(DcShorthand, Option<String>)>,
        > = BTreeMap::new();
        for ((subj, prop, val_tok), (raw_source, _comment)) in resolved_multi {
            if !self.active_multi_props.contains_key(&(subj, prop, val_tok)) {
                added_by_subj_prop
                    .entry((subj, prop))
                    .or_default()
                    .push((val_tok, raw_source));
            }
        }

        let mut all_multi_subj_props: BTreeSet<(DcShorthand, DcShorthand)> =
            removed_by_subj_prop.keys().copied().collect();
        all_multi_subj_props.extend(added_by_subj_prop.keys().copied());

        for (subj, prop) in all_multi_subj_props {
            // Reason for fallback: (subj, prop) may exist only in added_by_subj_prop, defaulting removed list to empty.
            let mut removed = removed_by_subj_prop
                .remove(&(subj, prop))
                .unwrap_or_default();
            // Sort by `has_a_id` so superseding preserves original statement order
            removed.sort_by_key(|&(_, has_a_id, _)| has_a_id);
            // Reason for fallback: (subj, prop) may exist only in removed_by_subj_prop, defaulting added list to empty.
            let mut added =
                added_by_subj_prop.remove(&(subj, prop)).unwrap_or_default();

            let mut superseded_pairs: Vec<(
                (u128, u128),
                (DcShorthand, DcShorthand),
            )> = Vec::new();

            // First pass: pair removed string value nodes whose text matches a new pattern's raw source
            let mut rem_idx = 0usize;
            while rem_idx < removed.len() {
                let Some(&(old_val_tok, has_a_id, old_has_val_id)) =
                    removed.get(rem_idx)
                else {
                    break;
                };
                let matched_add_idx =
                    if let DcShorthand::Long(old_node_id) = old_val_tok {
                        if let Some(old_str) =
                            self.string_by_node_id.get(&old_node_id)
                        {
                            added.iter().position(|(_, raw_opt)| {
                                raw_opt.as_deref() == Some(old_str.as_str())
                            })
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                if let Some(add_idx) = matched_add_idx {
                    let (new_val_tok, _) = added.remove(add_idx);
                    removed.remove(rem_idx);
                    superseded_pairs.push((
                        (has_a_id, old_has_val_id),
                        (old_val_tok, new_val_tok),
                    ));
                } else {
                    rem_idx = rem_idx.saturating_add(1);
                }
            }

            // Second pass: pair any remaining removed and added values on the same `(subj, prop)`
            while !removed.is_empty() && !added.is_empty() {
                let (old_val_tok, has_a_id, old_has_val_id) = removed.remove(0);
                let (new_val_tok, _) = added.remove(0);
                superseded_pairs.push((
                    (has_a_id, old_has_val_id),
                    (old_val_tok, new_val_tok),
                ));
            }

            superseded_pairs.sort_by_key(|&((has_a_id, _), _)| has_a_id);
            for ((has_a_id, old_has_val_id), (old_val_tok, new_val_tok)) in
                superseded_pairs
            {
                let new_has_val_id = self.append_statement_node(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(has_a_id),
                    new_val_tok,
                )?;
                self.supersede_node(new_has_val_id, old_has_val_id)?;
                if let Some(pref_id) = self.active_multi_preferred.remove(&(
                    subj,
                    prop,
                    old_val_tok,
                )) {
                    self.active_multi_preferred
                        .insert((subj, prop, new_val_tok), pref_id);
                }
                self.active_multi_props.insert(
                    (subj, prop, new_val_tok),
                    (has_a_id, new_has_val_id),
                );
            }

            // Retract any leftover unpaired removed values (and any qualifiers on their `has_a_id`)
            for (old_val_tok, has_a_id, old_has_val_id) in removed {
                let has_a_still_used = self
                    .active_multi_props
                    .values()
                    .any(|&(kept_has_a_id, _)| kept_has_a_id == has_a_id);
                retract_targets.insert(old_has_val_id);
                if !has_a_still_used {
                    if let Some(pref_id) = self
                        .active_multi_preferred
                        .remove(&(subj, prop, old_val_tok))
                    {
                        retract_targets.insert(pref_id);
                    }
                    let qual_keys: Vec<(DcShorthand, DcShorthand)> = self
                        .single_props_by_subj_prop
                        .keys()
                        .filter(|&&(s, _)| s == DcShorthand::Long(has_a_id))
                        .copied()
                        .collect();
                    for qk in qual_keys {
                        self.active_single_props.remove(&qk);
                        if let Some(q_cands) =
                            self.single_props_by_subj_prop.remove(&qk)
                        {
                            for (q_has_a_id, q_has_val_id, _) in q_cands {
                                if !self.is_manual_node(q_has_a_id)
                                    && !self.is_manual_node(q_has_val_id)
                                {
                                    retract_targets.insert(q_has_val_id);
                                    retract_targets.insert(q_has_a_id);
                                }
                            }
                        }
                    }
                    retract_targets.insert(has_a_id);
                }
            }

            // Append or un-retract any leftover unpaired added values
            for (new_val_tok, _) in added {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) =
                    self.try_unretract_property_pair(subj, prop, new_val_tok)?
                {
                    (ha_id, hv_id)
                } else {
                    let ha_id =
                        self.append_statement_node(sh(DC_HAS_A), subj, prop)?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        new_val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                self.active_multi_props
                    .insert((subj, prop, new_val_tok), (has_a_id, has_val_id));
            }
        }

        // 3b. Diff `Dc 570` (`Preferred`) qualifiers on multi-valued properties.
        let existing_multi_pref_keys: Vec<(
            DcShorthand,
            DcShorthand,
            DcShorthand,
        )> = self.active_multi_preferred.keys().copied().collect();
        for key in existing_multi_pref_keys {
            if !resolved_multi_pref.contains(&key) {
                if let Some(&pref_id) = self.active_multi_preferred.get(&key) {
                    if self.is_manual_node(pref_id) {
                        continue;
                    }
                }
                if let Some(pref_id) = self.active_multi_preferred.remove(&key)
                {
                    retract_targets.insert(pref_id);
                }
            }
        }

        for (subj, prop, val_tok) in resolved_multi_pref {
            if !self
                .active_multi_preferred
                .contains_key(&(subj, prop, val_tok))
            {
                if let Some(&(has_a_id, _)) =
                    self.active_multi_props.get(&(subj, prop, val_tok))
                {
                    let pref_id = if let Some(id) = self
                        .try_unretract_statement_node(
                            sh(DC_HAS_A),
                            DcShorthand::Long(has_a_id),
                            sh(DC_PREFERRED),
                        )? {
                        id
                    } else {
                        self.append_statement_node(
                            sh(DC_HAS_A),
                            DcShorthand::Long(has_a_id),
                            sh(DC_PREFERRED),
                        )?
                    };
                    self.active_multi_preferred
                        .insert((subj, prop, val_tok), pref_id);
                }
            }
        }

        // 3c. Resolve and diff single-valued qualifiers attached to multi-valued property statements.
        let mut resolved_qual_single: BTreeMap<
            (DcShorthand, DcShorthand),
            (DcShorthand, String),
        > = BTreeMap::new();
        for ((multi_key, qual_prop), (qual_val_tok, comment)) in
            desired_multi_quals
        {
            if let Some(&(has_a_id, _)) =
                self.active_multi_props.get(&multi_key)
            {
                resolved_qual_single.insert(
                    (DcShorthand::Long(has_a_id), qual_prop),
                    (qual_val_tok, comment),
                );
            }
        }

        let existing_qual_single_keys: Vec<(DcShorthand, DcShorthand)> = self
            .single_props_by_subj_prop
            .keys()
            .filter(|&&(s, _)| {
                matches!(s, DcShorthand::Long(id) if !seed_entity_id_set.contains(&id))
            })
            .copied()
            .collect();
        for key in existing_qual_single_keys {
            if !resolved_qual_single.contains_key(&key) {
                self.active_single_props.remove(&key);
                if let Some(cands) = self.single_props_by_subj_prop.remove(&key)
                {
                    for (has_a_id, has_val_id, val_tok) in cands {
                        if self.is_manual_node(has_a_id)
                            || self.is_manual_node(has_val_id)
                        {
                            self.active_single_props
                                .insert(key, (has_a_id, has_val_id, val_tok));
                            continue;
                        }
                        retract_targets.insert(has_val_id);
                        retract_targets.insert(has_a_id);
                    }
                }
            }
        }

        for ((qual_subj, qual_prop), (qual_val_tok, _comment)) in
            resolved_qual_single
        {
            if let Some(mut cands) = self
                .single_props_by_subj_prop
                .remove(&(qual_subj, qual_prop))
                && !cands.is_empty()
            {
                cands.sort_by_key(|&(_, has_val_id, _)| has_val_id);
                // Reason for fallback: if no candidate already has an active-equivalent value to `qual_val_tok`, supersede the earliest candidate.
                let keep_idx = cands
                    .iter()
                    .position(|&(_, _, v)| {
                        self.write_state
                            .are_active_values_equivalent(v, qual_val_tok)
                    })
                    .unwrap_or(0);
                let kept_has_a_id = cands.get(keep_idx).map(|&(id, _, _)| id);
                for (idx, &(other_has_a_id, other_has_val_id, _)) in
                    cands.iter().enumerate()
                {
                    if idx != keep_idx
                        && !self.is_manual_node(other_has_a_id)
                        && !self.is_manual_node(other_has_val_id)
                    {
                        retract_targets.insert(other_has_val_id);
                        if Some(other_has_a_id) != kept_has_a_id {
                            retract_targets.insert(other_has_a_id);
                        }
                    }
                }
                if let Some(&(kept_has_a_id, old_has_val_id, old_val_tok)) =
                    cands.get(keep_idx)
                {
                    let has_a_id = kept_has_a_id;
                    if self
                        .write_state
                        .are_active_values_equivalent(old_val_tok, qual_val_tok)
                    {
                        self.active_single_props.insert(
                            (qual_subj, qual_prop),
                            (has_a_id, old_has_val_id, old_val_tok),
                        );
                    } else {
                        ensure!(
                            !self.is_manual_node(has_a_id)
                                && !self.is_manual_node(old_has_val_id),
                            "Cross-ownership conflict: CSV reconciliation for qualifier ({qual_subj}, {qual_prop}) with value {qual_val_tok} conflicts with active manual node l{has_a_id}/l{old_has_val_id} (value {old_val_tok})"
                        );
                        let new_has_val_id = self.append_statement_node(
                            sh(DC_HAS_VALUE),
                            DcShorthand::Long(has_a_id),
                            qual_val_tok,
                        )?;
                        self.supersede_node(new_has_val_id, old_has_val_id)?;
                        self.active_single_props.insert(
                            (qual_subj, qual_prop),
                            (has_a_id, new_has_val_id, qual_val_tok),
                        );
                    }
                }
            } else {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) = self
                    .try_unretract_property_pair(
                        qual_subj,
                        qual_prop,
                        qual_val_tok,
                    )? {
                    (ha_id, hv_id)
                } else {
                    let ha_id = self.append_statement_node(
                        sh(DC_HAS_A),
                        qual_subj,
                        qual_prop,
                    )?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        qual_val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                self.active_single_props.insert(
                    (qual_subj, qual_prop),
                    (has_a_id, has_val_id, qual_val_tok),
                );
            }
        }

        // 4. Resolve and diff `<prefer>` replacements (`569` + `570`).
        for (key, triples) in
            std::mem::take(&mut self.preferred_all_by_subj_val)
        {
            if let Some(&first) = triples.first() {
                self.active_preferred.insert(key, first);
            }
            for &(dup_has_a_id, dup_has_val_id, dup_pref_id) in
                triples.iter().skip(1)
            {
                if !self.is_manual_node(dup_has_a_id)
                    && !self.is_manual_node(dup_has_val_id)
                    && !self.is_manual_node(dup_pref_id)
                {
                    retract_targets.insert(dup_pref_id);
                    retract_targets.insert(dup_has_val_id);
                    retract_targets.insert(dup_has_a_id);
                }
            }
        }

        let mut resolved_preferred: BTreeMap<
            (DcShorthand, DcShorthand),
            String,
        > = BTreeMap::new();
        for ((subj, val_spec), comment) in &desired.preferred_replacements {
            let raw_val_tok = self.resolve_value_spec(val_spec)?;
            let val_tok =
                self.canonicalize_preferred_value_tok(*subj, raw_val_tok);
            resolved_preferred.insert((*subj, val_tok), comment.clone());
        }

        let existing_pref_keys: Vec<(DcShorthand, DcShorthand)> =
            self.active_preferred.keys().copied().collect();
        for key in existing_pref_keys {
            if !resolved_preferred.contains_key(&key) {
                if let Some(&(has_a_id, has_val_id, pref_id)) =
                    self.active_preferred.get(&key)
                {
                    if self.is_manual_node(has_a_id)
                        || self.is_manual_node(has_val_id)
                        || self.is_manual_node(pref_id)
                    {
                        continue;
                    }
                }
                if let Some((has_a_id, has_val_id, pref_id)) =
                    self.active_preferred.remove(&key)
                {
                    retract_targets.insert(pref_id);
                    retract_targets.insert(has_val_id);
                    retract_targets.insert(has_a_id);
                }
            }
        }

        for ((subj, val_tok), _comment) in resolved_preferred {
            if !self.active_preferred.contains_key(&(subj, val_tok)) {
                let (has_a_id, has_val_id) = if let Some((ha_id, hv_id)) = self
                    .try_unretract_property_pair(
                        subj,
                        sh(DC_REPLACEMENT),
                        val_tok,
                    )? {
                    (ha_id, hv_id)
                } else {
                    let ha_id = self.append_statement_node(
                        sh(DC_HAS_A),
                        subj,
                        sh(DC_REPLACEMENT),
                    )?;
                    let hv_id = self.append_statement_node(
                        sh(DC_HAS_VALUE),
                        DcShorthand::Long(ha_id),
                        val_tok,
                    )?;
                    (ha_id, hv_id)
                };
                let pref_id = if let Some(id) = self
                    .try_unretract_statement_node(
                        sh(DC_HAS_A),
                        DcShorthand::Long(has_a_id),
                        sh(DC_PREFERRED),
                    )? {
                    id
                } else {
                    self.append_statement_node(
                        sh(DC_HAS_A),
                        DcShorthand::Long(has_a_id),
                        sh(DC_PREFERRED),
                    )?
                };
                self.active_preferred
                    .insert((subj, val_tok), (has_a_id, has_val_id, pref_id));
            }
        }

        // 4b. Resolve and diff direct `Dc 638 "Distribute statement over each element"` statements.
        for (key, stmt_ids) in std::mem::take(&mut self.for_each_stmts_all) {
            if let Some(&last_id) = stmt_ids.last() {
                self.active_for_each_stmts.insert(key, last_id);
            }
            for &dup_stmt_id in stmt_ids
                .get(..stmt_ids.len().saturating_sub(1))
                .into_iter()
                .flatten()
            {
                if !self.is_manual_node(dup_stmt_id) {
                    retract_targets.insert(dup_stmt_id);
                }
            }
        }

        let mut resolved_for_each: BTreeMap<
            (
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            (Vec<DcShorthand>, String),
        > = BTreeMap::new();
        for (
            (inner_verb, inner_subj, inner_obj_spec, list_type, spans),
            (ctx_specs, comment),
        ) in &desired.for_each_statements
        {
            let inner_obj_tok = self.resolve_value_spec(inner_obj_spec)?;
            let mut ctx_toks = Vec::with_capacity(ctx_specs.len());
            for ctx_spec in ctx_specs {
                ctx_toks.push(self.resolve_value_spec(ctx_spec)?);
            }
            resolved_for_each.insert(
                (
                    *inner_verb,
                    *inner_subj,
                    inner_obj_tok,
                    *list_type,
                    spans.clone(),
                ),
                (ctx_toks, comment.clone()),
            );
        }

        let existing_for_each_keys: Vec<(
            DcShorthand,
            DcShorthand,
            DcShorthand,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        )> = self.active_for_each_stmts.keys().cloned().collect();
        for key in existing_for_each_keys {
            if !resolved_for_each.contains_key(&key) {
                if let Some(&stmt_id) = self.active_for_each_stmts.get(&key)
                    && self.is_manual_node(stmt_id)
                {
                    continue;
                }
                if let Some(stmt_id) = self.active_for_each_stmts.remove(&key) {
                    retract_targets.insert(stmt_id);
                }
            }
        }

        let mut for_each_context_statements: Vec<(
            (DcShorthand, DcShorthand, DcShorthand),
            String,
        )> = Vec::new();
        for (key, (ctx_toks, _comment)) in resolved_for_each {
            let expected_tokens = encode_for_each_statement_spans(
                key.0, key.1, key.2, key.3, &key.4,
            );
            let active_stmt_id = if let Some(&stmt_id) =
                self.active_for_each_stmts.get(&key)
            {
                let tokens_match = self
                    .get_node(stmt_id)
                    .is_some_and(|n| n.tokens == expected_tokens);
                if !tokens_match && !self.is_manual_node(stmt_id) {
                    let new_stmt_id = self.append_raw_node_with_policy(
                        expected_tokens,
                        DuplicatePolicy::ForbidActiveDuplicate,
                        "for_each statement",
                    )?;
                    self.supersede_node(new_stmt_id, stmt_id)?;
                    self.active_for_each_stmts.insert(key, new_stmt_id);
                    new_stmt_id
                } else {
                    stmt_id
                }
            } else if let Some((reactivated_id, _)) = self
                .write_state
                .try_unretract_matching_node(
                    &expected_tokens,
                    NodeProvenance::Csv,
                )?
            {
                self.appended_count = self.appended_count.saturating_add(1);
                self.retracted_count = self.retracted_count.saturating_add(1);
                self.active_for_each_stmts.insert(key, reactivated_id);
                reactivated_id
            } else {
                let new_stmt_id = self.append_raw_node_with_policy(
                    expected_tokens,
                    DuplicatePolicy::ForbidActiveDuplicate,
                    "for_each statement",
                )?;
                self.active_for_each_stmts.insert(key, new_stmt_id);
                new_stmt_id
            };
            for ctx_tok in ctx_toks {
                for_each_context_statements.push((
                    (
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(active_stmt_id),
                        ctx_tok,
                    ),
                    format!("In context of (l{active_stmt_id}, {ctx_tok})"),
                ));
            }
        }

        // 5. Resolve and diff direct 3-token statements (`586`, `587`, `588`, `589`, `590`, `598`).
        for (key, stmt_ids) in std::mem::take(&mut self.direct_stmts_all) {
            if let Some(&last_id) = stmt_ids.last() {
                self.active_direct_stmts.insert(key, last_id);
            }
            for &dup_stmt_id in stmt_ids
                .get(..stmt_ids.len().saturating_sub(1))
                .into_iter()
                .flatten()
            {
                if !self.is_manual_node(dup_stmt_id) {
                    retract_targets.insert(dup_stmt_id);
                }
            }
        }

        let mut resolved_direct: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            String,
        > = BTreeMap::new();
        for (ctx_key, ctx_comment) in for_each_context_statements {
            resolved_direct.insert(ctx_key, ctx_comment);
        }
        for ((verb, subj, obj_spec), comment) in &desired.direct_statements {
            let obj_tok = self.resolve_value_spec(obj_spec)?;
            resolved_direct.insert((*verb, *subj, obj_tok), comment.clone());
        }
        for ((verb, subj_spec, obj_spec), comment) in
            &desired.value_direct_statements
        {
            let subj_tok = self.resolve_value_spec(subj_spec)?;
            let obj_tok = self.resolve_value_spec(obj_spec)?;
            resolved_direct.insert((*verb, subj_tok, obj_tok), comment.clone());
        }

        for &subj in &desired.stable_programmatic_identifiers {
            if let Some(&(ident_has_a_id, _, _)) = self
                .active_single_props
                .get(&(subj, sh(DC_PROGRAMMATIC_IDENTIFIER)))
            {
                let stable_key = (
                    sh(DC_IS_STABLE),
                    DcShorthand::Long(ident_has_a_id),
                    sh(DC_BOOLEAN_TRUE),
                );
                let stable_stmt_id = if let Some(&existing_id) =
                    self.active_direct_stmts.get(&stable_key)
                {
                    existing_id
                } else if let Some(reactivated_id) = self
                    .try_unretract_statement_node(
                        stable_key.0,
                        stable_key.1,
                        stable_key.2,
                    )?
                {
                    self.active_direct_stmts.insert(stable_key, reactivated_id);
                    reactivated_id
                } else {
                    let new_id = self.append_statement_node(
                        stable_key.0,
                        stable_key.1,
                        stable_key.2,
                    )?;
                    self.active_direct_stmts.insert(stable_key, new_id);
                    new_id
                };
                resolved_direct.insert(
                    stable_key,
                    format!("Is stable (l{ident_has_a_id}, true)"),
                );
                let ctx_key = (
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(stable_stmt_id),
                    sh(DC_COLLECTIVE_TOOLBOX),
                );
                resolved_direct.insert(
                    ctx_key,
                    format!("In context of (l{stable_stmt_id}, f649)"),
                );
            }
        }

        for (((subj, prop), ctx_spec), _comment) in
            &desired.single_property_contexts
        {
            let ctx_tok = self.resolve_value_spec(ctx_spec)?;
            if let Some(&(has_a_id, _, _)) =
                self.active_single_props.get(&(*subj, *prop))
            {
                let ctx_key = (
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(has_a_id),
                    ctx_tok,
                );
                resolved_direct.insert(
                    ctx_key,
                    format!("In context of (l{has_a_id}, {ctx_tok})"),
                );
            }
        }

        for (((subj, prop, val_spec), ctx_spec), _comment) in
            &desired.multi_property_contexts
        {
            let val_tok = self.resolve_value_spec(val_spec)?;
            let ctx_tok = self.resolve_value_spec(ctx_spec)?;
            if let Some(&(has_a_id, _)) =
                self.active_multi_props.get(&(*subj, *prop, val_tok))
            {
                let ctx_key = (
                    sh(DC_IN_CONTEXT_OF),
                    DcShorthand::Long(has_a_id),
                    ctx_tok,
                );
                resolved_direct.insert(
                    ctx_key,
                    format!("In context of (l{has_a_id}, {ctx_tok})"),
                );
            }
        }

        let existing_direct_keys: Vec<(DcShorthand, DcShorthand, DcShorthand)> =
            self.active_direct_stmts.keys().copied().collect();
        for key in existing_direct_keys {
            if !resolved_direct.contains_key(&key) {
                if let Some(&stmt_id) = self.active_direct_stmts.get(&key) {
                    if self.is_manual_node(stmt_id) {
                        continue;
                    }
                }
                if let Some(stmt_id) = self.active_direct_stmts.remove(&key) {
                    retract_targets.insert(stmt_id);
                }
            }
        }

        for ((verb, subj, obj_tok), _comment) in resolved_direct {
            if let Some(&stmt_id) =
                self.active_direct_stmts.get(&(verb, subj, obj_tok))
            {
                let expected_tokens =
                    encode_statement_tokens(verb, subj, obj_tok);
                let tokens_match = self
                    .get_node(stmt_id)
                    .is_some_and(|n| n.tokens == expected_tokens);
                if !tokens_match && !self.is_manual_node(stmt_id) {
                    let new_stmt_id =
                        self.append_statement_node(verb, subj, obj_tok)?;
                    self.supersede_node(new_stmt_id, stmt_id)?;
                    self.active_direct_stmts
                        .insert((verb, subj, obj_tok), new_stmt_id);
                }
            } else {
                let stmt_id = if let Some(id) =
                    self.try_unretract_statement_node(verb, subj, obj_tok)?
                {
                    id
                } else {
                    self.append_statement_node(verb, subj, obj_tok)?
                };
                self.active_direct_stmts
                    .insert((verb, subj, obj_tok), stmt_id);
            }
        }

        for target_id in retract_targets {
            self.retract_node(target_id)?;
        }

        self.tag_untagged_csv_nodes()?;

        Ok(())
    }

    pub(super) fn tag_untagged_csv_nodes(&mut self) -> Result<()> {
        let start_idx = if self.write_state.had_initial_in_graph_provenance {
            self.write_state.initial_node_count
        } else {
            0
        };
        // Reason for fallback: start_idx is either 0 or initial_node_count (which never exceeds write_state.nodes.len() because nodes are append-only).
        let untagged_csv_nodes: Vec<DcShorthand> = self
            .write_state
            .nodes
            .get(start_idx..)
            .unwrap_or_default()
            .iter()
            .filter(|n| {
                !self.write_state.provenance_stmt_ids.contains(&n.id)
                    && !self.is_manual_node(n.id)
                    && self.write_state.node_data_source.get(&n.id)
                        != Some(&sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE))
            })
            .map(|n| DcShorthand::Long(n.id))
            .collect();

        if !untagged_csv_nodes.is_empty() {
            let for_each_tokens = encode_for_each_statement_tokens(
                sh(DC_HAS_A),
                sh(DC_THIS_ELEMENT),
                sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
                sh(DC_TYPE_ATOM_DC),
                &untagged_csv_nodes,
            );
            let for_each_id = self.append_raw_node_with_policy(
                for_each_tokens,
                DuplicatePolicy::ForbidActiveDuplicate,
                "provenance for_each",
            )?;
            let has_val_id = self.append_statement_node(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(for_each_id),
                sh(DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE),
            )?;
            self.write_state.mark_csv_provenance_stmt(for_each_id);
            self.write_state.mark_csv_provenance_stmt(has_val_id);
            for tok in untagged_csv_nodes {
                if let DcShorthand::Long(nid) = tok {
                    self.write_state.mark_in_graph_csv_source(nid);
                }
            }
        }
        Ok(())
    }

    pub(super) fn allocate_entity_nodes(
        &mut self,
        specs: &[(ValueSpec, String)],
    ) -> Result<Vec<u128>> {
        let mut ids = Vec::with_capacity(specs.len());
        for (class_spec, label) in specs {
            let class_tok = self.resolve_value_spec(class_spec)?;
            let entity_id = self.append_statement_node(
                sh(DC_IS_INSTANCE_OF),
                sh(DC_ENCLOSING_DOCUMENT),
                class_tok,
            )?;
            self.entity_class_by_id.insert(entity_id, class_tok);
            self.token_labels
                .insert(DcShorthand::Long(entity_id), label.clone());
            ids.push(entity_id);
        }
        self.tag_untagged_csv_nodes()?;
        Ok(ids)
    }

    pub(super) fn supersede_node(&mut self, new_id: u128, old_id: u128) -> Result<u128> {
        self.ensure_can_modify_csv_node(old_id, "supersede")?;
        let id = self.append_statement_node(
            sh(DC_SUPERSEDES),
            DcShorthand::Long(new_id),
            DcShorthand::Long(old_id),
        )?;
        self.superseded_count = self.superseded_count.saturating_add(1);
        Ok(id)
    }

    pub(super) fn retract_node(&mut self, target_id: u128) -> Result<u128> {
        self.ensure_can_modify_csv_node(target_id, "retract")?;
        let id = self.append_statement_node(
            sh(DC_RETRACTS),
            sh(DC_ENCLOSING_DOCUMENT),
            DcShorthand::Long(target_id),
        )?;
        self.retracted_count = self.retracted_count.saturating_add(1);
        Ok(id)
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
    fn test_graph_initial_generation_and_idempotence() -> Result<()> {
        let defn = sample_dc_defn(900, "Test character", "Initial description");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, stats1) = update_graph_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        assert!(stats1.total_nodes > 0);
        assert_eq!(stats1.nodes_appended, stats1.total_nodes);
        assert_eq!(stats1.nodes_superseded, 0);
        assert_eq!(stats1.nodes_retracted, 0);

        // Second run with identical inputs must be a no-op
        let (nodes2, stats2) = update_graph_in_memory(
            nodes1.clone(),
            &[defn],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(stats2.nodes_superseded, 0);
        assert_eq!(stats2.nodes_retracted, 0);
        assert_eq!(nodes1, nodes2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_graph_supersedes_on_single_value_property_change() -> Result<()> {
        let mut defn =
            sample_dc_defn(900, "Original name", "Original description");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, _) = update_graph_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let initial_len = nodes1.len();

        // Modify the single-valued Canonical name (`572`)
        defn.name = "Updated name".to_string();
        let (nodes2, stats2) = update_graph_in_memory(
            nodes1.clone(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;

        // Existing prefix of nodes must be byte-for-byte identical
        assert_eq!(&nodes2[..initial_len], &nodes1[..]);
        assert_eq!(stats2.nodes_superseded, 1);
        assert_eq!(stats2.nodes_retracted, 0);
        // Appended: 1 new string value node + 1 new `610` (`Has value`) node + 1 `591` (`Supersedes`) node + 2 provenance nodes (`638` + `610`) = 5
        assert_eq!(stats2.nodes_appended, 5);
        assert_eq!(
            nodes2[nodes2.len() - 3].tokens.first(),
            Some(&sh(DC_SUPERSEDES))
        );
        assert_eq!(
            nodes2[nodes2.len() - 2].tokens.first(),
            Some(&sh(DC_DISTRIBUTE_STATEMENT_OVER_EACH))
        );
        assert_eq!(
            nodes2.last().unwrap().tokens.first(),
            Some(&sh(DC_HAS_VALUE))
        );
        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes2.clone());
        assert_eq!(
            index.get_single_property_string(
                DcShorthand::Short(900),
                sh(DC_CANONICAL_NAME),
            ),
            Some("Updated name"),
        );
        let (nodes3, stats3) = update_graph_in_memory(
            nodes2.clone(),
            &[defn],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats3.nodes_appended, 0);
        assert_eq!(stats3.nodes_superseded, 0);
        assert_eq!(stats3.nodes_retracted, 0);
        assert_eq!(nodes3, nodes2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_graph_retracts_on_statement_removal() -> Result<()> {
        let mut defn =
            sample_dc_defn(900, "Test character", "Description text");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, _) = update_graph_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let initial_len = nodes1.len();

        // Remove `@implies(571)` (`587`) and informal alias (`576`)
        defn.implies.clear();
        defn.aliases.clear();
        let (nodes2, stats2) = update_graph_in_memory(
            nodes1.clone(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;

        assert_eq!(&nodes2[..initial_len], &nodes1[..]);
        // Retracted: 1 direct `587` statement + 2 nodes (`584` and `610`) for the multi-valued alias = 3
        // Appended: 3 retraction nodes + 2 provenance nodes (`638` + `610`) = 5
        assert_eq!(stats2.nodes_retracted, 3);
        assert_eq!(stats2.nodes_appended, 5);
        for node in &nodes2[initial_len..initial_len + 3] {
            assert_eq!(node.tokens.first(), Some(&sh(DC_RETRACTS)));
            assert_eq!(node.tokens.get(1), Some(&sh(DC_ENCLOSING_DOCUMENT)));
        }
        assert_eq!(
            nodes2[initial_len + 3].tokens.first(),
            Some(&sh(DC_DISTRIBUTE_STATEMENT_OVER_EACH))
        );
        assert_eq!(
            nodes2[initial_len + 4].tokens.first(),
            Some(&sh(DC_HAS_VALUE))
        );
        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes2.clone());
        assert!(!index.has_direct_statement(
            DcShorthand::Short(587),
            DcShorthand::Short(900),
            DcShorthand::Short(571),
        ));
        assert!(
            index
                .get_multi_properties(
                    DcShorthand::Short(900),
                    DcShorthand::Short(576),
                )
                .is_empty()
        );
        let (nodes3, stats3) = update_graph_in_memory(
            nodes2.clone(),
            &[defn],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats3.nodes_appended, 0);
        assert_eq!(stats3.nodes_superseded, 0);
        assert_eq!(stats3.nodes_retracted, 0);
        assert_eq!(nodes3, nodes2);
        Ok(())
    }


    #[crate::ctb_test]
    fn test_idempotent_csv_reconciliation_retracts_duplicates_and_preserves_ambiguous_values()
    -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::parent)
            .and_then(Path::parent)
            .context("Failed to resolve repo_root from CARGO_MANIFEST_DIR")?;
        let graph_dir = repo_root.join("assets/data/graph");
        let full_nodes = load_graph_nodes_from_dir(&graph_dir)?;
        assert!(full_nodes.len() >= 23_752);

        // 1. Re-running CSV reconciliation on the current graph must be an idempotent 0-append no-op,
        // and all 602 Dc 348 ("Ambiguous values") nodes in the committed graph must remain active.
        let journal_path = repo_root.join(GRAPH_JOURNAL_REL_PATH);
        let parsed_journal = inspect_graph_journal(&journal_path)?;
        let committed_pairs = parsed_journal.committed_pairs;
        let full_nodes_len = full_nodes.len();
        let (noop_items, _, noop_updated, noop_stats) =
            plan_csv_reconciliation_items_for_repo(
                repo_root,
                &full_nodes,
                &committed_pairs,
                None,
            )?;
        assert_eq!(noop_items.len(), 0);
        assert_eq!(noop_stats.nodes_appended, 0);
        assert_eq!(noop_stats.nodes_superseded, 0);
        assert_eq!(noop_stats.nodes_retracted, 0);
        assert_eq!(noop_updated.len(), full_nodes_len);
        drop(noop_items);
        drop(noop_updated);
        drop(committed_pairs);

        let live_index =
            crate::seed_graph::SeedGraphIndex::from_nodes(full_nodes);
        let active_ambiguous_count = live_index
            .nodes()
            .iter()
            .filter(|n| {
                !live_index.inactive_ids.contains(&n.id)
                    && crate::seed_graph::parse_ambiguous_values_tokens(
                        &n.tokens,
                    )
                    .is_some()
            })
            .count();
        assert_eq!(active_ambiguous_count, 602);
        drop(live_index);

        // 2. Self-contained synthetic test: when an existing graph contains duplicate active
        // single-valued and multi-valued property statements alongside an active Dc 348
        // ("Ambiguous values") list node, general-purpose CSV reconciliation retracts the
        // duplicate statements via Dc 592 ("Retracts"), leaves the Dc 348 node untouched,
        // and is idempotent on subsequent runs.
        let defn = sample_dc_defn(900, "Test character", "Description text");
        let scripts = BTreeSet::from([".Semantic".to_string()]);
        let (mut seeded_nodes, _) = update_graph_in_memory(
            Vec::new(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        // Drop the trailing 2 provenance nodes (`638` + `610`) so the synthetic duplicate
        // statements and Dc 348 list node are treated as pre-provenance CSV-owned seed nodes.
        seeded_nodes.truncate(seeded_nodes.len().saturating_sub(2));

        // Find the existing string value node for "Test character" (`Canonical name`, `Dc 572`)
        // and for "test-alias" (`Informal alias`, `Dc 576`).
        let name_tokens = encode_string_value_tokens("Test character");
        let name_val_id = seeded_nodes
            .iter()
            .find(|n| n.tokens == name_tokens)
            .context("Expected string value node for Canonical name")?
            .id;
        let alias_tokens = encode_string_value_tokens("test-alias");
        let alias_val_id = seeded_nodes
            .iter()
            .find(|n| n.tokens == alias_tokens)
            .context("Expected string value node for Informal alias")?
            .id;

        let next_id = seeded_nodes
            .last()
            .map_or(SYSTEM_REGION_START, |n| n.id.saturating_add(1));
        let dup_single_has_a_id = next_id;
        let dup_single_has_val_id = next_id.saturating_add(1);
        let dup_multi_has_a_id = next_id.saturating_add(2);
        let dup_multi_has_val_id = next_id.saturating_add(3);
        let ambiguous_node_id = next_id.saturating_add(4);

        seeded_nodes.push(GraphNode {
            id: dup_single_has_a_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_A),
                DcShorthand::Short(900),
                sh(DC_CANONICAL_NAME),
            ),
            comment: "Duplicate single-valued Has a".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(GraphNode {
            id: dup_single_has_val_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(dup_single_has_a_id),
                DcShorthand::Long(name_val_id),
            ),
            comment: "Duplicate single-valued Has value".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(GraphNode {
            id: dup_multi_has_a_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_A),
                DcShorthand::Short(900),
                DcShorthand::Short(576),
            ),
            comment: "Duplicate multi-valued Has a".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(GraphNode {
            id: dup_multi_has_val_id,
            tokens: encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(dup_multi_has_a_id),
                DcShorthand::Long(alias_val_id),
            ),
            comment: "Duplicate multi-valued Has value".to_string(),
            created_ns: None,
        });
        seeded_nodes.push(GraphNode {
            id: ambiguous_node_id,
            tokens: vec![
                DcShorthand::Short(348),
                sh(DC_BEGIN_LIST),
                DcShorthand::Short(275),
                DcShorthand::Long(dup_single_has_val_id),
                DcShorthand::Short(312),
                DcShorthand::Long(dup_multi_has_val_id),
                sh(DC_END_LIST),
            ],
            comment: "Ambiguous values candidate list".to_string(),
            created_ns: None,
        });

        let pre_reconcile_len = seeded_nodes.len();
        let (reconciled_nodes, reconciled_stats) = update_graph_in_memory(
            seeded_nodes,
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(reconciled_stats.nodes_superseded, 0);
        assert_eq!(reconciled_stats.nodes_retracted, 4);

        let actual_retracted_targets: BTreeSet<u128> = reconciled_nodes
            [pre_reconcile_len..]
            .iter()
            .filter_map(|n| {
                let (verb, subj, DcShorthand::Long(target_id)) =
                    parse_statement_tokens(&n.tokens)?
                else {
                    return None;
                };
                if verb == sh(DC_RETRACTS) && subj == sh(DC_ENCLOSING_DOCUMENT)
                {
                    Some(target_id)
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(
            actual_retracted_targets,
            BTreeSet::from([
                dup_single_has_a_id,
                dup_single_has_val_id,
                dup_multi_has_a_id,
                dup_multi_has_val_id,
            ])
        );

        let index_after = crate::seed_graph::SeedGraphIndex::from_nodes(
            reconciled_nodes.clone(),
        );
        assert!(
            !index_after.inactive_ids.contains(&ambiguous_node_id),
            "Expected Dc 348 (Ambiguous values) node to remain active after duplicate retraction"
        );

        // 3. Re-running CSV reconciliation on `reconciled_nodes` must be a 0-append no-op.
        let (re_nodes, re_stats) = update_graph_in_memory(
            reconciled_nodes.clone(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(re_stats.nodes_appended, 0);
        assert_eq!(re_stats.nodes_superseded, 0);
        assert_eq!(re_stats.nodes_retracted, 0);
        assert_eq!(re_nodes, reconciled_nodes);

        Ok(())
    }
}
