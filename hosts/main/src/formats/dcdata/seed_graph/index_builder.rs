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

//! `SeedGraphIndex` active/inactive statement evaluation, ambiguity tracking, and raw token posting queries.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl SeedGraphIndex {

    /// Builds a `SeedGraphIndex` from `nodes` and a custom set of single-valued property Dcs.
    #[must_use]
    pub fn from_nodes_with_single_props(
        nodes: Vec<GraphNode>,
        single_valued_props: &HashSet<DcShorthand>,
    ) -> Self {
        let sh_supersedes = sh(DC_SUPERSEDES);
        let sh_retracts = sh(DC_RETRACTS);
        let sh_has_value = sh(DC_HAS_VALUE);
        let sh_has_a = sh(DC_HAS_A);
        let sh_preferred = sh(DC_PREFERRED);
        let sh_replacement = sh(DC_REPLACEMENT);
        let sh_is_instance_of = sh(DC_IS_INSTANCE_OF);
        let sh_enclosing_doc = sh(DC_ENCLOSING_DOCUMENT);
        let sh_prog_ident = sh(DC_PROGRAMMATIC_IDENTIFIER);
        let sh_canon_name = sh(DC_CANONICAL_NAME);
        let sh_bidi_class = sh(DC_BIDIRECTIONAL_CLASS);
        let sh_char_gen_cat = sh(DC_CHARACTER_GENERAL_CATEGORY);
        let sh_dc_gen_cat = sh(DC_DC_GENERAL_CATEGORY);
        let sh_char_script = sh(DC_CHARACTER_SCRIPT);
        let sh_uni_script = sh(DC_UNICODE_SCRIPT);
        let sh_entity_type = sh(DC_ENTITY_TYPE);
        let sh_unicode = sh(DC_UNICODE);
        let sh_data_source = sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE);
        let sh_this_element = sh(DC_THIS_ELEMENT);

        enum ParsedNodeForm {
            Statement(DcShorthand, DcShorthand, DcShorthand),
            ForEach(
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            Value,
        }

        let mut node_index_by_id = HashMap::with_capacity(nodes.len());
        let mut parsed_forms = Vec::with_capacity(nodes.len());
        for (idx, node) in nodes.iter().enumerate() {
            node_index_by_id.insert(node.id, idx);
            let form = if let Some((verb, subj, obj)) =
                parse_statement_tokens(&node.tokens)
            {
                ParsedNodeForm::Statement(verb, subj, obj)
            } else if let Some((
                inner_verb,
                inner_subj,
                inner_obj,
                list_type,
                spans,
            )) = parse_for_each_statement_spans(&node.tokens)
            {
                ParsedNodeForm::ForEach(
                    inner_verb, inner_subj, inner_obj, list_type, spans,
                )
            } else {
                ParsedNodeForm::Value
            };
            parsed_forms.push(form);
        }

        let mut inactive_ids = HashSet::new();
        let mut superseded_by = HashMap::new();
        let mut retracted_by = HashMap::new();
        for (node, form) in nodes.iter().zip(&parsed_forms).rev() {
            if inactive_ids.contains(&node.id) {
                continue;
            }
            if let &ParsedNodeForm::Statement(verb, subj, obj) = form {
                if verb == sh_supersedes {
                    if let DcShorthand::Long(old_id) = obj {
                        let new_id = match subj {
                            DcShorthand::Long(n_id) => n_id,
                            _ => node.id,
                        };
                        inactive_ids.insert(old_id);
                        superseded_by.insert(old_id, new_id);
                    }
                } else if verb == sh_retracts
                    && let DcShorthand::Long(old_id) = obj
                {
                    inactive_ids.insert(old_id);
                    retracted_by.insert(old_id, node.id);
                }
            }
        }

        let mut superseding_stmt_by_old_id: HashMap<u128, u128> =
            HashMap::new();
        let mut subject_all_stmt_ids: HashMap<DcShorthand, Vec<u128>> =
            HashMap::new();
        let mut has_val_stmt_ids_by_has_a: HashMap<
            u128,
            Vec<(u128, DcShorthand)>,
        > = HashMap::new();
        let mut node_provenance_assertions: HashMap<
            u128,
            Vec<(u128, u128, DcShorthand)>,
        > = HashMap::new();

        let mut all_for_each_stmt_spans: Vec<(
            u128,
            DcShorthand,
            Vec<ForEachTargetSpan>,
        )> = Vec::new();

        for (node, form) in nodes.iter().zip(&parsed_forms) {
            match form {
                &ParsedNodeForm::Statement(verb, subj, obj) => {
                    if verb == sh_supersedes {
                        if let DcShorthand::Long(old_id) = obj
                            && !inactive_ids.contains(&node.id)
                        {
                            superseding_stmt_by_old_id.insert(old_id, node.id);
                        }
                    } else if verb == sh_has_value {
                        if let DcShorthand::Long(has_a_id) = subj {
                            has_val_stmt_ids_by_has_a
                                .entry(has_a_id)
                                .or_default()
                                .push((node.id, obj));
                        }
                    } else if verb != sh_retracts {
                        let eff_subj = if subj == sh_enclosing_doc {
                            DcShorthand::Long(node.id)
                        } else {
                            subj
                        };
                        subject_all_stmt_ids
                            .entry(eff_subj)
                            .or_default()
                            .push(node.id);
                    }
                }
                ParsedNodeForm::ForEach(
                    inner_verb,
                    inner_subj,
                    _inner_obj,
                    _list_type,
                    spans,
                ) if *inner_verb != sh_has_value
                    && *inner_verb != sh_supersedes
                    && *inner_verb != sh_retracts =>
                {
                    all_for_each_stmt_spans.push((
                        node.id,
                        *inner_subj,
                        spans.clone(),
                    ));
                }
                ParsedNodeForm::ForEach(..) | ParsedNodeForm::Value => {}
            }
        }

        // First pass: decode literal value nodes and find active `610` (`Has value`) and `584 <s1> 570` (`Preferred`) nodes.
        let mut string_by_node_id: HashMap<u128, String> = HashMap::new();
        let mut integer_by_node_id: HashMap<u128, u128> = HashMap::new();
        let mut active_has_val_by_stmt: HashMap<
            u128,
            Vec<(u128, DcShorthand)>,
        > = HashMap::new();
        let mut active_pref_qual_by_stmt: HashMap<u128, Vec<u128>> =
            HashMap::new();
        let mut orphaned_stmt_ids: Vec<u128> = Vec::new();
        let mut node_data_source: HashMap<u128, DcShorthand> = HashMap::new();
        let mut provenance_stmt_ids: HashSet<u128> = HashSet::new();

        for (node, form) in nodes.iter().zip(&parsed_forms) {
            if matches!(form, ParsedNodeForm::Value) {
                if let Some(decoded_str) =
                    decode_string_value_tokens(&node.tokens)
                {
                    string_by_node_id.insert(node.id, decoded_str);
                } else if let Some(decoded_int) =
                    decode_integer_value_tokens(&node.tokens)
                {
                    integer_by_node_id.insert(node.id, decoded_int);
                }
            }
            if inactive_ids.contains(&node.id) {
                continue;
            }
            if let &ParsedNodeForm::Statement(verb, subj, obj) = form {
                if verb == sh_has_value {
                    if let DcShorthand::Long(has_a_id) = subj {
                        if inactive_ids.contains(&has_a_id) {
                            inactive_ids.insert(node.id);
                        } else {
                            let is_prop_has_a = node_index_by_id
                                .get(&has_a_id)
                                .and_then(|&idx| parsed_forms.get(idx))
                                .is_some_and(|f| match f {
                                    ParsedNodeForm::Statement(v, _, _)
                                    | ParsedNodeForm::ForEach(v, ..) => {
                                        *v == sh_has_a
                                    }
                                    ParsedNodeForm::Value => false,
                                });
                            if is_prop_has_a {
                                active_has_val_by_stmt
                                    .entry(has_a_id)
                                    .or_default()
                                    .push((node.id, obj));
                            } else {
                                orphaned_stmt_ids.push(node.id);
                            }
                        }
                    } else {
                        orphaned_stmt_ids.push(node.id);
                    }
                } else if verb == sh_has_a && obj == sh_preferred {
                    if let DcShorthand::Long(has_a_id) = subj {
                        let targets_has_a = node_index_by_id
                            .get(&has_a_id)
                            .and_then(|&idx| parsed_forms.get(idx))
                            .is_some_and(|f| match f {
                                ParsedNodeForm::Statement(v, _, _)
                                | ParsedNodeForm::ForEach(v, ..) => {
                                    *v == sh_has_a
                                }
                                ParsedNodeForm::Value => false,
                            });
                        if targets_has_a {
                            if inactive_ids.contains(&has_a_id) {
                                inactive_ids.insert(node.id);
                            } else {
                                active_pref_qual_by_stmt
                                    .entry(has_a_id)
                                    .or_default()
                                    .push(node.id);
                            }
                        }
                    }
                }
            }
        }

        // Second pass: reconstruct seed entities and active statements.
        let mut seed_candidate_class: HashMap<u128, DcShorthand> =
            HashMap::new();
        let mut entity_class_by_id: HashMap<u128, DcShorthand> = HashMap::new();
        let mut seed_entity_ids = HashMap::new();
        let mut seed_entity_by_id = HashMap::new();
        let mut active_single_props = BTreeMap::new();
        let mut single_props_by_subj_prop: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(u128, u128, DcShorthand)>,
        > = BTreeMap::new();
        let mut active_multi_props = BTreeMap::new();
        let mut active_multi_preferred = BTreeMap::new();
        let mut multi_props_by_subj_prop: HashMap<
            (DcShorthand, DcShorthand),
            Vec<ActivePropertyValue>,
        > = HashMap::new();
        let mut active_preferred = BTreeMap::new();
        let mut preferred_all_by_subj_val: BTreeMap<
            (DcShorthand, DcShorthand),
            Vec<(u128, u128, u128)>,
        > = BTreeMap::new();
        let mut preferred_by_subject: HashMap<DcShorthand, Vec<DcShorthand>> =
            HashMap::new();
        let mut active_direct_stmts = BTreeMap::new();
        let mut direct_stmts_all: BTreeMap<
            (DcShorthand, DcShorthand, DcShorthand),
            Vec<u128>,
        > = BTreeMap::new();
        let mut active_for_each_stmts: BTreeMap<
            (
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            u128,
        > = BTreeMap::new();
        let mut for_each_stmts_all: BTreeMap<
            (
                DcShorthand,
                DcShorthand,
                DcShorthand,
                DcShorthand,
                Vec<ForEachTargetSpan>,
            ),
            Vec<u128>,
        > = BTreeMap::new();
        let mut direct_objects_by_verb_subj: HashMap<
            (DcShorthand, DcShorthand),
            Vec<DcShorthand>,
        > = HashMap::new();
        let mut direct_subjects_by_verb_obj: HashMap<
            (DcShorthand, DcShorthand),
            Vec<DcShorthand>,
        > = HashMap::new();
        let mut consumed_pref_qual_has_a_ids: HashSet<u128> = HashSet::new();

        for (node, form) in nodes.iter().zip(&parsed_forms) {
            if inactive_ids.contains(&node.id) {
                continue;
            }
            if let ParsedNodeForm::ForEach(
                inner_verb,
                inner_subj,
                inner_obj,
                list_type,
                spans,
            ) = form
            {
                let inner_verb = *inner_verb;
                let inner_subj = *inner_subj;
                let inner_obj = *inner_obj;
                let list_type = *list_type;
                let resolve_iter_tok =
                    |pat: DcShorthand, elem: DcShorthand| -> DcShorthand {
                        if pat == sh_this_element {
                            elem
                        } else if pat == sh_enclosing_doc {
                            DcShorthand::Long(node.id)
                        } else {
                            pat
                        }
                    };
                if inner_verb == sh_has_a {
                    if let Some(has_vals) = active_has_val_by_stmt.get(&node.id)
                        && !has_vals.is_empty()
                    {
                        let mut targets = Vec::new();
                        // Reason for fallback: usize fits in u128 on all 32- and 64-bit targets.
                        let max_prop_targets =
                            u128::try_from(nodes.len().max(4096))
                                .unwrap_or(u128::MAX);
                        for span in spans {
                            let _ = span.expand_bounded_into(
                                &mut targets,
                                max_prop_targets,
                            );
                        }
                        if inner_obj == sh_data_source {
                            provenance_stmt_ids.insert(node.id);
                            for &(has_val_id, val_tok) in has_vals {
                                provenance_stmt_ids.insert(has_val_id);
                                for &elem in &targets {
                                    let subj =
                                        resolve_iter_tok(inner_subj, elem);
                                    if let DcShorthand::Long(target_node_id) =
                                        subj
                                    {
                                        node_provenance_assertions
                                            .entry(target_node_id)
                                            .or_default()
                                            .push((
                                                node.id, has_val_id, val_tok,
                                            ));
                                        node_data_source
                                            .insert(target_node_id, val_tok);
                                    }
                                }
                            }
                        } else {
                            let pref_ids =
                                active_pref_qual_by_stmt.get(&node.id);
                            let preferred_id =
                                pref_ids.and_then(|ids| ids.last().copied());
                            if preferred_id.is_some() {
                                consumed_pref_qual_has_a_ids.insert(node.id);
                            }
                            for &(has_val_id, val_tok) in has_vals {
                                for &elem in &targets {
                                    let subj =
                                        resolve_iter_tok(inner_subj, elem);
                                    let obj = resolve_iter_tok(inner_obj, elem);
                                    if single_valued_props.contains(&obj) {
                                        single_props_by_subj_prop
                                            .entry((subj, obj))
                                            .or_default()
                                            .push((
                                                node.id, has_val_id, val_tok,
                                            ));
                                        active_single_props.insert(
                                            (subj, obj),
                                            (node.id, has_val_id, val_tok),
                                        );
                                    } else {
                                        if let Some(pref_id) = preferred_id {
                                            active_multi_preferred.insert(
                                                (subj, obj, val_tok),
                                                pref_id,
                                            );
                                        }
                                        active_multi_props.insert(
                                            (subj, obj, val_tok),
                                            (node.id, has_val_id),
                                        );
                                        multi_props_by_subj_prop
                                            .entry((subj, obj))
                                            .or_default()
                                            .push(ActivePropertyValue {
                                                has_a_id: node.id,
                                                has_val_id,
                                                value: val_tok,
                                                preferred_id,
                                            });
                                    }
                                }
                            }
                        }
                    } else {
                        orphaned_stmt_ids.push(node.id);
                    }
                } else if inner_verb != sh_has_value
                    && inner_verb != sh_supersedes
                    && inner_verb != sh_retracts
                {
                    let fe_key = (
                        inner_verb,
                        inner_subj,
                        inner_obj,
                        list_type,
                        spans.clone(),
                    );
                    for_each_stmts_all
                        .entry(fe_key.clone())
                        .or_default()
                        .push(node.id);
                    active_for_each_stmts.insert(fe_key, node.id);
                }
                continue;
            }

            let &ParsedNodeForm::Statement(verb, subj, obj) = form else {
                continue;
            };

            // Self-referential entity declaration: `586 615 <class_tok>`.
            // Note: `Dc 615` ("Enclosing document") itself also has CSV classification
            // statements `586 615 l<gen_cat_or_script_id>` whose `obj` is an already-defined
            // BidiClass/GeneralCategory/Script seed entity; those are direct statements
            // about `Dc 615`, whereas all other `586 615 <class_tok>` nodes declare entities.
            let is_dc_615_classification_stmt = matches!(obj, DcShorthand::Long(obj_id) if matches!(
                seed_entity_by_id.get(&obj_id),
                Some(
                    SeedEntityKey::BidiClass(_)
                        | SeedEntityKey::GeneralCategory(_)
                        | SeedEntityKey::Script(_)
                )
            ));
            if verb == sh_is_instance_of
                && subj == sh_enclosing_doc
                && !is_dc_615_classification_stmt
            {
                if obj == sh_bidi_class
                    || obj == sh_char_gen_cat
                    || obj == sh_dc_gen_cat
                    || obj == sh_char_script
                    || obj == sh_uni_script
                    || obj == sh_entity_type
                    || obj == sh_unicode
                {
                    seed_candidate_class.insert(node.id, obj);
                } else {
                    entity_class_by_id.insert(node.id, obj);
                }
                continue;
            }

            if verb == sh_has_value
                || verb == sh_supersedes
                || verb == sh_retracts
            {
                continue;
            }
            if verb == sh_has_a && obj == sh_preferred {
                if let DcShorthand::Long(target_id) = subj {
                    if node_index_by_id
                        .get(&target_id)
                        .and_then(|&idx| parsed_forms.get(idx))
                        .is_some_and(|f| {
                            matches!(
                                f,
                                ParsedNodeForm::Statement(v, _, _)
                                    if *v == sh_has_a
                            )
                        })
                    {
                        continue;
                    }
                }
            }

            if verb == sh_has_a {
                if let Some(has_vals) = active_has_val_by_stmt.get(&node.id)
                    && !has_vals.is_empty()
                {
                    if obj == sh_data_source {
                        if let DcShorthand::Long(target_node_id) = subj {
                            provenance_stmt_ids.insert(node.id);
                            for &(has_val_id, val_tok) in has_vals {
                                provenance_stmt_ids.insert(has_val_id);
                                node_provenance_assertions
                                    .entry(target_node_id)
                                    .or_default()
                                    .push((node.id, has_val_id, val_tok));
                                node_data_source
                                    .insert(target_node_id, val_tok);
                            }
                            continue;
                        }
                    }
                    let pref_ids = active_pref_qual_by_stmt.get(&node.id);
                    let first_pref_id =
                        pref_ids.and_then(|ids| ids.last().copied());
                    if let Some(ids) = pref_ids {
                        for &extra_pref_id in ids
                            .get(..ids.len().saturating_sub(1))
                            .into_iter()
                            .flatten()
                        {
                            orphaned_stmt_ids.push(extra_pref_id);
                        }
                    }
                    for &(has_val_id, val_tok) in has_vals {
                        // Check if this names a seed entity (`584 l<seed_id> 572/574` -> `610 ... l<str_id>`).
                        if let (
                            DcShorthand::Long(seed_id),
                            DcShorthand::Long(str_id),
                        ) = (subj, val_tok)
                        {
                            if let (Some(&class_sh), Some(label)) = (
                                seed_candidate_class.get(&seed_id),
                                string_by_node_id.get(&str_id),
                            ) {
                                let key_opt = if class_sh == sh_bidi_class
                                    && obj == sh_prog_ident
                                {
                                    Some(SeedEntityKey::BidiClass(
                                        label.clone(),
                                    ))
                                } else if (class_sh == sh_char_gen_cat
                                    || class_sh == sh_dc_gen_cat)
                                    && obj == sh_prog_ident
                                {
                                    Some(SeedEntityKey::GeneralCategory(
                                        label.clone(),
                                    ))
                                } else if (class_sh == sh_char_script
                                    || class_sh == sh_uni_script)
                                    && obj == sh_canon_name
                                {
                                    Some(SeedEntityKey::Script(label.clone()))
                                } else if class_sh == sh_entity_type
                                    && obj == sh_canon_name
                                {
                                    Some(SeedEntityKey::NamedConstruct(
                                        label.clone(),
                                    ))
                                } else if class_sh == sh_unicode
                                    && obj == sh_prog_ident
                                {
                                    Some(SeedEntityKey::UnicodeVersion(
                                        label.clone(),
                                    ))
                                } else {
                                    None
                                };
                                if let Some(seed_key) = key_opt {
                                    if let Some(&existing_seed_id) =
                                        seed_entity_ids.get(&seed_key)
                                    {
                                        if existing_seed_id != seed_id {
                                            orphaned_stmt_ids.push(has_val_id);
                                            orphaned_stmt_ids.push(node.id);
                                            orphaned_stmt_ids.push(seed_id);
                                            continue;
                                        }
                                    } else {
                                        seed_entity_by_id
                                            .insert(seed_id, seed_key.clone());
                                        seed_entity_ids
                                            .insert(seed_key, seed_id);
                                    }
                                }
                            }
                        }

                        if obj == sh_replacement {
                            if let Some(pref_id) = first_pref_id {
                                consumed_pref_qual_has_a_ids.insert(node.id);
                                preferred_all_by_subj_val
                                    .entry((subj, val_tok))
                                    .or_default()
                                    .push((node.id, has_val_id, pref_id));
                                if let std::collections::btree_map::Entry::Vacant(e) = active_preferred.entry((subj, val_tok)) {
                                    e.insert((node.id, has_val_id, pref_id));
                                    preferred_by_subject
                                        .entry(subj)
                                        .or_default()
                                        .push(val_tok);
                                }
                                continue;
                            }
                        }

                        if single_valued_props.contains(&obj) {
                            single_props_by_subj_prop
                                .entry((subj, obj))
                                .or_default()
                                .push((node.id, has_val_id, val_tok));
                            active_single_props.insert(
                                (subj, obj),
                                (node.id, has_val_id, val_tok),
                            );
                        } else {
                            let preferred_id = first_pref_id;
                            if let Some(pref_id) = preferred_id {
                                consumed_pref_qual_has_a_ids.insert(node.id);
                                active_multi_preferred
                                    .insert((subj, obj, val_tok), pref_id);
                            }
                            active_multi_props.insert(
                                (subj, obj, val_tok),
                                (node.id, has_val_id),
                            );
                            multi_props_by_subj_prop
                                .entry((subj, obj))
                                .or_default()
                                .push(ActivePropertyValue {
                                    has_a_id: node.id,
                                    has_val_id,
                                    value: val_tok,
                                    preferred_id,
                                });
                        }
                    }
                } else {
                    orphaned_stmt_ids.push(node.id);
                }
            } else {
                direct_stmts_all
                    .entry((verb, subj, obj))
                    .or_default()
                    .push(node.id);
                if active_direct_stmts
                    .insert((verb, subj, obj), node.id)
                    .is_none()
                {
                    direct_objects_by_verb_subj
                        .entry((verb, subj))
                        .or_default()
                        .push(obj);
                    direct_subjects_by_verb_obj
                        .entry((verb, obj))
                        .or_default()
                        .push(subj);
                }
            }
        }

        for (&has_a_id, pref_ids) in &active_pref_qual_by_stmt {
            if !consumed_pref_qual_has_a_ids.contains(&has_a_id) {
                orphaned_stmt_ids.extend(pref_ids.iter().copied());
            }
        }
        for &seed_id in seed_candidate_class.keys() {
            if !seed_entity_by_id.contains_key(&seed_id) {
                orphaned_stmt_ids.push(seed_id);
            }
        }
        orphaned_stmt_ids.sort_unstable();
        orphaned_stmt_ids.dedup();
        orphaned_stmt_ids.shrink_to_fit();

        for list in multi_props_by_subj_prop.values_mut() {
            if list.iter().any(|e| e.preferred_id.is_some()) {
                list.sort_by_key(|e| e.preferred_id.is_none());
            }
            list.shrink_to_fit();
        }

        all_for_each_stmt_spans.shrink_to_fit();
        let mut nodes = nodes;
        nodes.shrink_to_fit();

        let system_block_most_recent_node_id = nodes.iter().map(|n| n.id).max();
        static NEXT_SEED_GRAPH_INSTANCE_ID: std::sync::atomic::AtomicU64 =
            std::sync::atomic::AtomicU64::new(1);
        let instance_id = NEXT_SEED_GRAPH_INSTANCE_ID
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        Self {
            instance_id,
            nodes,
            node_index_by_id,
            superseded_by,
            retracted_by,
            inactive_ids,
            string_by_node_id,
            integer_by_node_id,
            seed_entity_ids,
            seed_entity_by_id,
            active_single_props,
            single_props_by_subj_prop,
            active_multi_props,
            active_multi_preferred,
            multi_props_by_subj_prop,
            active_preferred,
            preferred_all_by_subj_val,
            preferred_by_subject,
            active_direct_stmts,
            direct_stmts_all,
            active_for_each_stmts,
            for_each_stmts_all,
            all_for_each_stmt_spans,
            direct_objects_by_verb_subj,
            direct_subjects_by_verb_obj,
            orphaned_stmt_ids,
            node_data_source,
            provenance_stmt_ids,
            bundled_origin_node_ids: HashSet::new(),
            from_asset_bundle: false,
            superseding_stmt_by_old_id,
            node_provenance_assertions,
            subject_all_stmt_ids,
            has_val_stmt_ids_by_has_a,
            system_block_most_recent_node_id,
            entity_class_by_id,
            raw_posting_index: std::sync::OnceLock::new(),
            pure_bundled_snapshot: std::sync::OnceLock::new(),
        }
    }

    /// Builds a canonical value-node token sequence -> first allocated `u128` node ID map
    /// across active pure value nodes in this snapshot.
    #[must_use]
    pub(crate) fn build_value_node_by_tokens(
        &self,
    ) -> HashMap<Vec<DcShorthand>, u128> {
        let mut map = HashMap::new();
        for node in &self.nodes {
            if self.inactive_ids.contains(&node.id) {
                continue;
            }
            if parse_statement_tokens(&node.tokens).is_none()
                && parse_for_each_statement_spans(&node.tokens).is_none()
                && parse_ambiguous_values_tokens(&node.tokens).is_none()
            {
                map.entry(node.tokens.clone()).or_insert(node.id);
            }
        }
        map
    }

    /// Collects semantic graph invariant anomalies (supersession cycles, or active
    /// `Dc 591` / `Dc 592` statements revising pure value nodes other than `Dc 348`
    /// disambiguation lists).
    #[must_use]
    pub fn collect_graph_invariant_anomalies(&self) -> Vec<String> {
        let sh_supersedes = sh(DC_SUPERSEDES);
        let sh_retracts = sh(DC_RETRACTS);
        let mut anomalies = Vec::new();

        for (&start_id, &first_next) in &self.superseded_by {
            let mut cur = first_next;
            let mut visited = HashSet::new();
            visited.insert(start_id);
            while let Some(&next) = self.superseded_by.get(&cur) {
                if !visited.insert(cur) {
                    if cur == start_id {
                        anomalies.push(format!(
                            "Graph supersession cycle detected starting at node l{start_id}"
                        ));
                    }
                    break;
                }
                cur = next;
            }
        }

        for node in &self.nodes {
            if self.inactive_ids.contains(&node.id) {
                continue;
            }
            let Some((verb, subj, obj)) = parse_statement_tokens(&node.tokens)
            else {
                continue;
            };
            if verb == sh_supersedes {
                let DcShorthand::Long(old_id) = obj else {
                    continue;
                };
                let is_ambiguous_disambiguation =
                    if let DcShorthand::Long(new_id) = subj
                        && let Some(new_node) = self.get_node(new_id)
                    {
                        parse_ambiguous_values_tokens(&new_node.tokens)
                            .is_some()
                    } else {
                        false
                    };
                if !is_ambiguous_disambiguation
                    && let Some(old_node) = self.get_node(old_id)
                    && parse_statement_tokens(&old_node.tokens).is_none()
                    && parse_for_each_statement_spans(&old_node.tokens)
                        .is_none()
                    && parse_ambiguous_values_tokens(&old_node.tokens).is_none()
                {
                    anomalies.push(format!(
                        "Dc 591 (Supersedes) statement l{} targets pure value node l{old_id}",
                        node.id
                    ));
                }
            } else if verb == sh_retracts
                && let DcShorthand::Long(old_id) = obj
                && let Some(old_node) = self.get_node(old_id)
                && parse_statement_tokens(&old_node.tokens).is_none()
                && parse_for_each_statement_spans(&old_node.tokens).is_none()
                && parse_ambiguous_values_tokens(&old_node.tokens).is_none()
            {
                anomalies.push(format!(
                    "Dc 592 (Retracts) statement l{} targets pure value node l{old_id}",
                    node.id
                ));
            }
        }

        anomalies
    }

    /// Validates semantic graph invariants: errors strictly when `recover_graph` is `false`
    /// (the default), or logs warnings and continues when `recover_graph` is `true` (`--recover-graph`).
    pub fn validate_or_warn_graph_invariants(
        &self,
        recover_graph: bool,
    ) -> Result<()> {
        let anomalies = self.collect_graph_invariant_anomalies();
        if anomalies.is_empty() {
            return Ok(());
        }
        if recover_graph {
            for anomaly in &anomalies {
                warn_fmt!(
                    "Graph recovery (--recover-graph) continuing past invariant violation: {anomaly}"
                );
            }
            return Ok(());
        }
        if let Some(first) = anomalies.first() {
            bail!(
                "Graph invariant violation ({} total; pass --recover-graph to warn and recover): {first}",
                anomalies.len()
            );
        }
        Ok(())
    }

    /// Returns the highest allocated node ID in the System block at the time the graph bundle
    /// was created (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`).
    #[must_use]
    pub fn system_block_most_recent_node_id(&self) -> Option<u128> {
        self.system_block_most_recent_node_id
    }

    /// Returns `true` if this `SeedGraphIndex` was loaded from the runtime
    /// asset bundle (`ctoolbox.rsrc` / `system_graph_history.rsrc`), meaning
    /// historical `Dc 641` pins must be reconstructed via the asset bundle
    /// (merging `data/graph/` and `data/graph/system/`) rather than slicing
    /// active-only nodes in memory.
    #[must_use]
    pub const fn is_from_asset_bundle(&self) -> bool {
        self.from_asset_bundle
    }

    /// Returns the declared `Dc 635` (`"Collective Toolbox seed graph data source"`) token
    /// for `node_id` in the seed graph, if present.
    #[must_use]
    pub fn node_data_source(&self, node_id: u128) -> Option<DcShorthand> {
        self.node_data_source.get(&node_id).copied()
    }

    /// Returns `true` if the seed graph contains any `Dc 635` (`"Collective Toolbox seed graph data source"`)
    /// provenance declarations.
    #[must_use]
    pub fn has_in_graph_provenance(&self) -> bool {
        !self.node_data_source.is_empty()
    }

    /// Returns the total number of nodes in the loaded seed graph.
    #[must_use]
    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    /// Returns a slice of all loaded `GraphNode`s.
    #[must_use]
    pub fn nodes(&self) -> &[GraphNode] {
        &self.nodes
    }

    /// Looks up a `GraphNode` by its global node ID (`u128`).
    #[must_use]
    pub fn get_node(&self, id: u128) -> Option<&GraphNode> {
        let &idx = self.node_index_by_id.get(&id)?;
        self.nodes.get(idx)
    }

    /// Returns `true` if `id` exists in the seed graph and has not been superseded or retracted.
    #[must_use]
    pub fn is_node_active(&self, id: u128) -> bool {
        self.node_index_by_id.contains_key(&id)
            && !self.inactive_ids.contains(&id)
    }

    /// Returns the total number of inactive (superseded or retracted) nodes in the seed graph.
    #[must_use]
    pub fn inactive_count(&self) -> usize {
        self.inactive_ids.len()
    }

    /// Returns the number of superseded nodes (`Dc 591`) in the seed graph.
    #[must_use]
    pub fn superseded_count(&self) -> usize {
        self.superseded_by.len()
    }

    /// Returns the number of retracted nodes (`Dc 592`) in the seed graph.
    #[must_use]
    pub fn retracted_count(&self) -> usize {
        self.retracted_by.len()
    }

    /// Follows any `Dc 591 "Supersedes"` chain from `id` to its terminal replacement node,
    /// and if that node (or `id` itself) is a `Dc 348 "Ambiguous values"` list (`348 310 ... 311`),
    /// returns the ordered candidate node IDs.
    #[must_use]
    pub fn get_ambiguous_candidates(&self, id: u128) -> Option<Vec<u128>> {
        let mut cur = id;
        let mut visited = HashSet::new();
        while let Some(&next) = self.superseded_by.get(&cur) {
            if !visited.insert(cur) {
                break;
            }
            cur = next;
        }
        let target_node = self.get_node(cur)?;
        parse_ambiguous_values_tokens(&target_node.tokens)
    }

    /// Returns the node ID that directly superseded `id` via `Dc 591` (`Supersedes`), if any.
    #[must_use]
    pub fn superseded_by(&self, id: u128) -> Option<u128> {
        self.superseded_by.get(&id).copied()
    }

    /// Returns the statement node ID that retracted `id` via `Dc 592` (`Retracts`), if any.
    #[must_use]
    pub fn retracted_by(&self, id: u128) -> Option<u128> {
        self.retracted_by.get(&id).copied()
    }

    /// Follows any `Dc 591` (`Supersedes`) chain starting from `id` to its latest active node ID,
    /// returning `None` if `id` is unknown, if the terminal revision was retracted (`Dc 592`),
    /// or if a supersession cycle is encountered.
    #[must_use]
    pub fn resolve_latest_node_id(&self, id: u128) -> Option<u128> {
        if !self.node_index_by_id.contains_key(&id) {
            return None;
        }
        let mut current = id;
        let mut steps = 0usize;
        while let Some(&next) = self.superseded_by.get(&current) {
            current = next;
            steps = steps.saturating_add(1);
            if steps > self.nodes.len() {
                return None;
            }
        }
        if self.inactive_ids.contains(&current) {
            None
        } else {
            Some(current)
        }
    }

    /// Resolves `id` through any active `Dc 591` (`Supersedes`) chain within this snapshot
    /// and returns the active terminal `GraphNode`, or `None` if `id` is unknown, retracted
    /// (`Dc 592`), or outside the snapshot.
    #[must_use]
    pub fn get_active_node(&self, id: u128) -> Option<&GraphNode> {
        let resolved_id = self.resolve_latest_node_id(id)?;
        self.get_node(resolved_id)
    }

    fn raw_posting_index(&self) -> &RawNodePostingIndex {
        self.raw_posting_index
            .get_or_init(|| RawNodePostingIndex::build(&self.nodes))
    }

    fn effective_raw_max_pin(&self, max_pin: Option<u128>) -> Option<u128> {
        match (self.system_block_most_recent_node_id, max_pin) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(a), None) => Some(a),
            (None, Some(b)) => Some(b),
            (None, None) => None,
        }
    }

    /// Returns the raw snapshot watermark bounded by optional `max_pin`.
    #[must_use]
    pub fn raw_watermark_at(&self, max_pin: Option<u128>) -> Option<u128> {
        self.effective_raw_max_pin(max_pin)
    }

    /// Returns the exact verbatim Dc token slice stored in raw node `id`
    /// (bounded by `self.system_block_most_recent_node_id` and `max_pin`),
    /// without interpreting `Dc 591` (`Supersedes`) or `Dc 592` (`Retracts`).
    #[must_use]
    pub fn query_raw_node_verbatim_at(
        &self,
        id: u128,
        max_pin: Option<u128>,
    ) -> Option<&[DcShorthand]> {
        if let Some(pin_id) = self.effective_raw_max_pin(max_pin)
            && id > pin_id
        {
            return None;
        }
        self.get_node(id).map(|n| n.tokens.as_slice())
    }

    /// Returns the exact verbatim Dc token slice stored in raw node `id`.
    #[must_use]
    pub fn query_raw_node_verbatim(&self, id: u128) -> Option<&[DcShorthand]> {
        self.query_raw_node_verbatim_at(id, None)
    }

    /// Returns all raw node IDs (sorted ascending, `<= max_pin`) whose verbatim
    /// token slice equals `tokens` exactly, without active/inactive filtering.
    #[must_use]
    pub fn query_raw_nodes_by_exact_tokens_at(
        &self,
        tokens: &[DcShorthand],
        max_pin: Option<u128>,
    ) -> &[u128] {
        let h = hash_dc_shorthand_slice_u64(tokens);
        let Some(bucket) = self.raw_posting_index().by_token_hash.get(&h)
        else {
            return &[];
        };
        let Some((_, ids)) = bucket.iter().find(|&&(rep_idx, _)| {
            usize::try_from(rep_idx)
                .ok()
                .and_then(|i| self.nodes.get(i))
                .is_some_and(|n| n.tokens.as_slice() == tokens)
        }) else {
            return &[];
        };
        if let Some(pin_id) = self.effective_raw_max_pin(max_pin) {
            let cutoff = ids.partition_point(|&id| id <= pin_id);
            // Reason for fallback: partition_point always returns an index in 0..=ids.len().
            return ids.get(..cutoff).unwrap_or(ids);
        }
        ids
    }

    /// Returns all raw node IDs (sorted ascending) whose verbatim token slice equals `tokens`.
    #[must_use]
    pub fn query_raw_nodes_by_exact_tokens(
        &self,
        tokens: &[DcShorthand],
    ) -> &[u128] {
        self.query_raw_nodes_by_exact_tokens_at(tokens, None)
    }

    /// Returns up to `limit` raw nodes `(node_id, verbatim_tokens)` in strictly
    /// ascending `node_id` order (`node_id > after_id`, `node_id <= max_pin`)
    /// whose verbatim token slice contains all tokens in `required` (when
    /// `required` is empty, scans raw nodes sequentially).
    #[must_use]
    pub fn query_raw_nodes_containing_all_tokens_at(
        &self,
        required: &[DcShorthand],
        after_id: Option<u128>,
        limit: usize,
        max_pin: Option<u128>,
    ) -> Vec<(u128, &[DcShorthand])> {
        if limit == 0 {
            return Vec::new();
        }
        let start_idx = match after_id {
            Some(aid) => self.nodes.partition_point(|n| n.id <= aid),
            None => 0,
        };
        let end_idx = match self.effective_raw_max_pin(max_pin) {
            Some(pin_id) => self.nodes.partition_point(|n| n.id <= pin_id),
            None => self.nodes.len(),
        };
        if start_idx >= end_idx {
            return Vec::new();
        }
        if required.is_empty() {
            // Reason for fallback: start_idx < end_idx <= self.nodes.len() is checked above.
            return self
                .nodes
                .get(start_idx..end_idx)
                .unwrap_or(&[])
                .iter()
                .take(limit)
                .map(|n| (n.id, n.tokens.as_slice()))
                .collect();
        }

        let raw_idx = self.raw_posting_index();
        let mut unique_req: Vec<DcShorthand> =
            Vec::with_capacity(required.len());
        for &tok in required {
            if !unique_req.contains(&tok) {
                unique_req.push(tok);
            }
        }
        let mut posting_lists: Vec<&[u32]> =
            Vec::with_capacity(unique_req.len());
        for tok in unique_req {
            let Some(list) = raw_idx.by_token.get(&tok) else {
                return Vec::new();
            };
            posting_lists.push(list);
        }
        posting_lists.sort_by_key(|list| list.len());
        let Some((&shortest, others)) = posting_lists.split_first() else {
            return Vec::new();
        };
        let lo = shortest.partition_point(|&pos| {
            // Reason for fallback: u32 always fits in usize on 32-bit and 64-bit targets.
            usize::try_from(pos).unwrap_or(usize::MAX) < start_idx
        });
        let hi = shortest.partition_point(|&pos| {
            // Reason for fallback: u32 always fits in usize on 32-bit and 64-bit targets.
            usize::try_from(pos).unwrap_or(usize::MAX) < end_idx
        });
        // Reason for fallback: lo <= hi <= shortest.len() because start_idx < end_idx.
        let candidates = shortest.get(lo..hi).unwrap_or(&[]);
        let mut out = Vec::with_capacity(candidates.len().min(limit));
        for &cand_u32 in candidates {
            if others
                .iter()
                .all(|other| other.binary_search(&cand_u32).is_ok())
                && let Ok(cand_idx) = usize::try_from(cand_u32)
                && let Some(node) = self.nodes.get(cand_idx)
            {
                out.push((node.id, node.tokens.as_slice()));
                if out.len() >= limit {
                    break;
                }
            }
        }
        out
    }

    /// Returns up to `limit` raw nodes `(node_id, verbatim_tokens)` containing all tokens in `required`.
    #[must_use]
    pub fn query_raw_nodes_containing_all_tokens(
        &self,
        required: &[DcShorthand],
        after_id: Option<u128>,
        limit: usize,
    ) -> Vec<(u128, &[DcShorthand])> {
        self.query_raw_nodes_containing_all_tokens_at(
            required, after_id, limit, None,
        )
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
    fn test_supersession_chains_and_retractions_in_seed_graph_index()
    -> Result<()> {
        let mut defn = make_test_defn(900, "Name v1", "Desc v1");
        defn.combining_class = 230;
        defn.casing_partner = Some(901);
        defn.is_deprecated = true;
        defn.decompositions = vec![
            "<prefer> 310".to_string(),
            "<equiv> 311".to_string(),
            "<approx> 312".to_string(),
            "<semantic> 313".to_string(),
            "<compat> 314".to_string(),
        ];
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        // Revision 1
        let (nodes1, _) = update_graph_in_memory(
            Vec::new(),
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let idx1 = SeedGraphIndex::from_nodes(nodes1.clone());
        let subj = DcShorthand::Short(900);
        let v1_name_entry = idx1
            .get_single_property_entry(subj, sh(DC_CANONICAL_NAME))
            .unwrap();
        assert_eq!(
            idx1.get_single_property_string(subj, sh(DC_CANONICAL_NAME)),
            Some("Name v1")
        );
        assert_eq!(
            idx1.get_single_property_integer(
                subj,
                sh(DC_CANONICAL_COMBINING_CLASS)
            ),
            Some(230)
        );
        assert_eq!(
            idx1.get_single_property(subj, sh(DC_CASE_MAPPING_PARTNER)),
            Some(DcShorthand::Short(901))
        );
        assert!(idx1.has_direct_statement(
            sh(DC_IS_DEPRECATED),
            subj,
            sh(crate::dc::DC_BOOLEAN_TRUE)
        ));
        assert_eq!(
            idx1.get_preferred_replacements(subj),
            &[DcShorthand::Short(310)]
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_CANONICAL_DECOMPOSITION))
                .len(),
            1
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_APPROXIMATE_DECOMPOSITION))
                .len(),
            1
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_SEMANTIC_DECOMPOSITION))
                .len(),
            1
        );
        assert_eq!(
            idx1.get_multi_properties(subj, sh(DC_COMPATIBILITY_DECOMPOSITION))
                .len(),
            1
        );

        // Revision 2: update name to v2 (supersedes v1)
        defn.name = "Name v2".to_string();
        let (nodes2, _) = update_graph_in_memory(
            nodes1,
            &[defn.clone()],
            &[],
            &scripts,
            None,
        )?;
        let idx2 = SeedGraphIndex::from_nodes(nodes2.clone());
        let v2_name_entry = idx2
            .get_single_property_entry(subj, sh(DC_CANONICAL_NAME))
            .unwrap();
        assert_eq!(v2_name_entry.has_a_id, v1_name_entry.has_a_id);
        assert_ne!(v2_name_entry.has_val_id, v1_name_entry.has_val_id);

        // Revision 3: update name to v3 (chained supersession: v3 -> v2 -> v1) and retract alias, implies, deprecation, and <prefer>
        defn.name = "Name v3".to_string();
        defn.aliases.clear();
        defn.implies.clear();
        defn.is_deprecated = false;
        defn.decompositions.clear();
        let (nodes3, _) =
            update_graph_in_memory(nodes2, &[defn], &[], &scripts, None)?;

        // Roundtrip through `.ctbnbdl` binary encoding and load via `from_ctbnbdl_bytes`
        let bundle_bytes = encode_nodes_to_ctbnbdl_bytes(&nodes3)?;
        let idx3 = SeedGraphIndex::from_ctbnbdl_bytes(&bundle_bytes)?;
        let v3_name_entry = idx3
            .get_single_property_entry(subj, sh(DC_CANONICAL_NAME))
            .unwrap();

        assert_eq!(
            idx3.get_single_property_string(subj, sh(DC_CANONICAL_NAME)),
            Some("Name v3")
        );
        assert!(!idx3.is_node_active(v1_name_entry.has_val_id));
        assert!(!idx3.is_node_active(v2_name_entry.has_val_id));
        assert!(idx3.is_node_active(v3_name_entry.has_val_id));
        assert_eq!(
            idx3.superseded_by(v1_name_entry.has_val_id),
            Some(v2_name_entry.has_val_id)
        );
        assert_eq!(
            idx3.superseded_by(v2_name_entry.has_val_id),
            Some(v3_name_entry.has_val_id)
        );
        assert_eq!(
            idx3.resolve_latest_node_id(v1_name_entry.has_val_id),
            Some(v3_name_entry.has_val_id)
        );

        // Verify retractions removed the alias, subtype statement, deprecation, and preferred replacement
        assert!(
            idx3.get_multi_properties(subj, sh(DC_INFORMAL_ALIAS))
                .is_empty()
        );
        assert!(
            idx3.get_direct_objects(sh(DC_IS_SUBTYPE_OF), subj)
                .is_empty()
        );
        assert!(!idx3.has_direct_statement(
            sh(DC_IS_DEPRECATED),
            subj,
            sh(crate::dc::DC_BOOLEAN_TRUE)
        ));
        assert!(idx3.get_preferred_replacements(subj).is_empty());
        assert!(idx3.retracted_count() > 0);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_retracted_retraction_restores_statement() {
        // Node 0: string "test"
        let id0 = SYSTEM_REGION_START;
        // Node 1: `587 900 571` (`Is a subtype of (900, 571)`)
        let id1 = SYSTEM_REGION_START + 1;
        // Node 2: `592 615 l<id1>` (retracts Node 1)
        let id2 = SYSTEM_REGION_START + 2;
        // Node 3: `592 615 l<id2>` (retracts the retraction in Node 2!)
        let id3 = SYSTEM_REGION_START + 3;

        let nodes = vec![
            GraphNode {
                id: id0,
                tokens: encode_string_value_tokens("test"),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: id1,
                tokens: encode_statement_tokens(
                    sh(DC_IS_SUBTYPE_OF),
                    DcShorthand::Short(900),
                    DcShorthand::Short(571),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: id2,
                tokens: encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(id1),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: id3,
                tokens: encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(id2),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];

        let index = SeedGraphIndex::from_nodes(nodes);
        assert!(!index.is_node_active(id2));
        assert!(index.is_node_active(id1));
        assert!(index.has_direct_statement(
            sh(DC_IS_SUBTYPE_OF),
            DcShorthand::Short(900),
            DcShorthand::Short(571)
        ));
    }


    #[crate::ctb_test]
    fn test_ambiguity_candidates_require_explicit_revisions() -> Result<()> {
        let original_id = 8_589_934_592_u128;
        let candidate_one = original_id.saturating_add(1);
        let candidate_two = original_id.saturating_add(2);
        let ambiguity_id = original_id.saturating_add(3);
        let supersession_id = original_id.saturating_add(4);
        let reference_id = original_id.saturating_add(5);
        let retraction_id = original_id.saturating_add(6);
        for (first, second) in [
            (candidate_one, candidate_two),
            (candidate_two, candidate_one),
        ] {
            let mut nodes = crate::graph_store::load_graph_nodes_from_str(
                &format!(
                    "l{original_id}: u78\nl{candidate_one}: 587 900 901\nl{candidate_two}: 587 900 902\nl{ambiguity_id}: 348 310 275 l{first} 312 l{second} 311\nl{supersession_id}: 591 l{ambiguity_id} l{original_id}\nl{reference_id}: 588 900 l{candidate_one}\n"
                ),
                "ambiguity-test",
            )?;
            let index = SeedGraphIndex::from_nodes(nodes.clone());
            assert_eq!(
                index.get_ambiguous_candidates(original_id),
                Some(vec![first, second])
            );
            assert!(index.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(901)
            ));
            assert!(index.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(902)
            ));
            assert!(index.has_direct_statement(
                DcShorthand::Short(588),
                DcShorthand::Short(900),
                DcShorthand::Long(candidate_one)
            ));

            nodes.extend(crate::graph_store::load_graph_nodes_from_str(
                &format!("l{retraction_id}: 592 615 l{candidate_one}\n"),
                "ambiguity-test",
            )?);
            let revised = SeedGraphIndex::from_nodes(nodes);
            assert!(!revised.is_node_active(candidate_one));
            assert!(revised.is_node_active(candidate_two));
            assert!(!revised.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(901)
            ));
            assert!(revised.has_direct_statement(
                DcShorthand::Short(587),
                DcShorthand::Short(900),
                DcShorthand::Short(902)
            ));
            assert_eq!(
                revised.get_ambiguous_candidates(original_id),
                Some(vec![first, second])
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_ambiguity_recovery_prefix_invariants() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let full_index = SeedGraphIndex::load_with_history_from_asset_bundle()?;
        let full_index = SeedGraphIndex::from_nodes(
            full_index
                .nodes
                .into_iter()
                .filter(|node| node.id <= 8_589_958_343)
                .collect(),
        );
        let (active_nodes, _) =
            crate::ctbnbdl::partition_active_and_inactive_nodes_with(
                &full_index.nodes,
                crate::graph_store::default_ctbnbdl_framing_dcs(),
            );
        let active_index = SeedGraphIndex::from_nodes(active_nodes);

        // 1. Exact node counts after Step 2a (2,465), Step 2b (2,838), and Step 3 (616 retractions):
        // Only the immutable recovery prefix is checked; later allocations and revisions are excluded.
        assert_eq!(active_index.node_count(), 17_147);
        assert_eq!(active_index.inactive_count(), 0);
        assert_eq!(full_index.node_count(), 23_752);
        assert_eq!(full_index.inactive_count(), 2_931);

        // 2. Verify all 24 unambiguous overwritten IDs have no Dc 348 "Ambiguous values" candidates
        let unambiguous_ids: Vec<u128> = (8_589_951_799..=8_589_951_801)
            .chain(8_589_951_803..=8_589_951_812)
            .chain(8_589_951_814..=8_589_951_824)
            .collect();
        assert_eq!(unambiguous_ids.len(), 24);
        for &id in &unambiguous_ids {
            assert_eq!(
                full_index.get_ambiguous_candidates(id),
                None,
                "Unambiguous ID l{id} must not resolve to a Dc 348 'Ambiguous values' list"
            );
        }

        // 3. Verify all 602 dependency-ambiguous overwritten IDs resolve to `[r1_eff(N), r2_eff(N)]`,
        // where `r2_eff(N)` is active for all 602 IDs and `r1_eff(N)` is retracted for all 559 statements
        // (and active for the 43 value nodes).
        let ambiguous_ids: Vec<u128> = std::iter::once(8_589_951_802)
            .chain(std::iter::once(8_589_951_813))
            .chain(8_589_951_825..=8_589_952_424)
            .collect();
        assert_eq!(ambiguous_ids.len(), 602);
        let mut r1_retracted_stmts = 0usize;
        let mut r1_active_values = 0usize;
        for &orig_id in &ambiguous_ids {
            assert!(
                !full_index.is_node_active(orig_id),
                "Overwritten ID l{orig_id} must be superseded"
            );
            let cands = full_index
                .get_ambiguous_candidates(orig_id)
                .with_context(|| {
                    format!(
                        "Ambiguous ID l{orig_id} is missing Dc 348 'Ambiguous values' candidates"
                    )
                })?;
            assert_eq!(
                cands.len(),
                2,
                "Expected 2 Dc 348 candidates for l{orig_id}"
            );
            let r1_eff = cands[0];
            let r2_eff = cands[1];
            assert!(
                full_index.is_node_active(r2_eff),
                "Run 2 candidate l{r2_eff} (for l{orig_id}) must be active"
            );
            assert!(
                active_index.get_node(r2_eff).is_some(),
                "Run 2 candidate l{r2_eff} must be present in active recovery prefix"
            );
            if full_index.is_node_active(r1_eff) {
                r1_active_values += 1;
            } else {
                r1_retracted_stmts += 1;
                assert!(
                    active_index.get_node(r1_eff).is_none(),
                    "Retracted Run 1 statement candidate l{r1_eff} must be excluded from active recovery prefix"
                );
            }
        }
        assert_eq!(r1_retracted_stmts, 559);
        assert_eq!(r1_active_values, 43);

        // 4. Verify all 57 restored Run 1 tail nodes (`l8589952425`..`l8589952481`) are inactive in the
        // live index (54 superseded by `l8589957620`..`l8589957727` and retracted in Step 3, plus 3 directly retracted in Step 3).
        for tail_id in 8_589_952_425..=8_589_952_481 {
            assert!(
                full_index.get_node(tail_id).is_some(),
                "Restored Run 1 tail node l{tail_id} must exist in historical index"
            );
            assert!(
                !full_index.is_node_active(tail_id),
                "Restored Run 1 tail node l{tail_id} must be inactive after Step 3"
            );
            assert!(
                active_index.get_node(tail_id).is_none(),
                "Restored Run 1 tail node l{tail_id} must not be in active recovery prefix"
            );
        }

        // 5. Verify committed journal provenance and allocated .ctbnode-incoming files across the repository.
        let repo_root = crate::updater::find_repository_root()?;
        let prov_map =
            crate::graph_store::inbox::verify_repo_committed_node_provenance(
                &repo_root,
            )?;
        for node_id in 8_589_952_425..=8_589_958_343 {
            assert_eq!(
                prov_map.owner(node_id),
                crate::graph_store::inbox::NodeProvenance::Csv,
                "Expected recovered/reconciled node l{node_id} to have Csv provenance"
            );
        }

        Ok(())
    }


    #[crate::ctb_test]
    fn test_query_api_verbatim_reverse_triples_and_pins() -> Result<()> {
        let base = 8_589_990_000u128;
        let val_a = base;
        let has_a = base + 1;
        let has_val_old = base + 2;
        let val_b = base + 3;
        let has_val_new = base + 4;
        let sup_stmt = base + 5;
        let extra_stmt = base + 6;
        let ret_stmt = base + 7;
        let for_each_stmt = base + 8;

        let tok_a = vec![
            DcShorthand::Short(260),
            DcShorthand::Unicode(0x41),
            DcShorthand::Short(261),
        ];
        let tok_b = vec![
            DcShorthand::Short(260),
            DcShorthand::Unicode(0x42),
            DcShorthand::Short(261),
        ];
        let subj = DcShorthand::Short(901);
        let subj2 = DcShorthand::Short(902);

        let nodes = vec![
            GraphNode {
                id: val_a,
                tokens: tok_a.clone(),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: has_a,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    subj,
                    sh(DC_CANONICAL_NAME),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: has_val_old,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(has_a),
                    DcShorthand::Long(val_a),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: val_b,
                tokens: tok_b.clone(),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: has_val_new,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(has_a),
                    DcShorthand::Long(val_b),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: sup_stmt,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(has_val_new),
                    DcShorthand::Long(has_val_old),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: extra_stmt,
                tokens: encode_statement_tokens(
                    sh(DC_IS_BASED_ON),
                    subj,
                    subj2,
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: ret_stmt,
                tokens: encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(extra_stmt),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: for_each_stmt,
                tokens: crate::graph_store::encode_for_each_statement_tokens(
                    sh(DC_IS_STABLE),
                    sh(DC_THIS_ELEMENT),
                    sh(DC_BOOLEAN_TRUE),
                    sh(DC_TYPE_ATOM_DC),
                    &[subj, subj2],
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];

        // 1. Raw queries bounded at `has_val_old` return only nodes `<= has_val_old`.
        let pin_early = SeedGraphIndex::from_nodes_at_most_recent(
            nodes.clone(),
            has_val_old,
        );
        assert_eq!(
            pin_early.query_raw_node_verbatim(val_a),
            Some(tok_a.as_slice())
        );
        assert_eq!(pin_early.query_raw_node_verbatim(val_b), None);
        assert_eq!(
            pin_early.query_raw_nodes_by_exact_tokens(&tok_a),
            &[val_a]
        );
        assert_eq!(
            pin_early
                .query_raw_nodes_containing_all_tokens(
                    &[sh(DC_HAS_VALUE), DcShorthand::Long(has_a)],
                    None,
                    16,
                )
                .into_iter()
                .map(|(id, _)| id)
                .collect::<Vec<_>>(),
            vec![has_val_old]
        );

        // 2. Full raw snapshot retains superseded `has_val_old`, retracted `extra_stmt`,
        //    and their `Dc 591` / `Dc 592` statements without folding, while supporting
        //    `after_id` cursor pagination and `max_pin` bounds.
        let full = SeedGraphIndex::from_nodes(nodes);
        assert!(full.query_raw_node_verbatim(has_val_old).is_some());
        assert!(full.query_raw_node_verbatim(extra_stmt).is_some());
        assert!(full.query_raw_node_verbatim(val_b).is_some());
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens_at(
                &[sh(DC_HAS_VALUE), DcShorthand::Long(has_a)],
                None,
                16,
                Some(has_val_old),
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![has_val_old]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[sh(DC_HAS_VALUE), DcShorthand::Long(has_a)],
                Some(has_val_old),
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![has_val_new]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[sh(DC_SUPERSEDES), DcShorthand::Long(has_val_old)],
                None,
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![sup_stmt]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[sh(DC_RETRACTS), DcShorthand::Long(extra_stmt)],
                None,
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![ret_stmt]
        );
        assert_eq!(
            full.query_raw_nodes_containing_all_tokens(
                &[DcShorthand::Short(638), sh(DC_IS_STABLE)],
                None,
                16,
            )
            .into_iter()
            .map(|(id, _)| id)
            .collect::<Vec<_>>(),
            vec![for_each_stmt]
        );

        Ok(())
    }
}
