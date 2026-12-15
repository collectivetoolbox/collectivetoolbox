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

//! Build-time index over the `.ctbnodes` system graph ledger in `assets/data/graph/`.
//!
//! Self-bootstraps its core ontology predicates from the `"ProgrammaticIdentifier"`
//! string value node so build-time codegen (`dc_codegen`, `format_id_codegen`,
//! `extension_codegen`, `encoding_codegen`, `format_support_codegen`) can query
//! active statements, properties, qualifiers, and seed entities directly from the
//! graph without reading CSV files or hardcoding Document Character IDs.

use crate::ctbnbdl::{
    CtbnbdlFramingDcs, LedgerNode, load_ledger_nodes_from_dir,
    parse_statement_tokens_with, retain_active_nodes_in_place,
};
use crate::shorthand::DcShorthand;
use anyhow::{Context, Result, bail, ensure};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

/// Classification of a System-block seed entity node (`586 615 <class_dc>`).
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum BuildSeedEntity {
    /// Unicode Bidirectional Class code (e.g. `"BN"`, `"L"`).
    BidiClass(String),
    /// Character or Dc General Category code (e.g. `"!Cx"`, `"Cc"`, `"Zl"`).
    GeneralCategory(String),
    /// Script classification name (e.g. `".EM Types"`, `".Formats:compression"`).
    Script(String),
    /// Named syntax construct (e.g. `"value"`, `"boolean"`, `"number"`).
    NamedConstruct(String),
}

/// An active `Has a` (`Dc 584`) + `Has value` (`Dc 610`) property assignment on a subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildPropertyEntry {
    /// Node ID of the `Has a` statement (`584 <subj> <prop>`).
    pub has_a_id: u128,
    /// Node ID of the `Has value` statement (`610 l<has_a_id> <value>`).
    pub has_value_id: u128,
    /// Value operand token (`<value>`).
    pub value: DcShorthand,
    /// Whether this property claim is marked with `Preferred` (`584 l<has_a_id> 570`).
    pub is_preferred: bool,
}

/// Indexed view of active statements and value nodes in the system graph.
#[derive(Debug, Clone)]
pub struct BuildGraphIndex {
    framing: CtbnbdlFramingDcs,
    active_nodes: Vec<LedgerNode>,
    strings_by_id: HashMap<u128, String>,
    ident_to_shorthand: HashMap<String, DcShorthand>,
    shorthand_to_ident: HashMap<DcShorthand, String>,
    seed_entity_by_id: HashMap<u128, BuildSeedEntity>,
    seed_id_by_entity: HashMap<BuildSeedEntity, u128>,
    properties_by_subj_prop:
        HashMap<(DcShorthand, DcShorthand), Vec<BuildPropertyEntry>>,
    qualifiers_by_claim_prop: HashMap<(u128, DcShorthand), Vec<DcShorthand>>,
    direct_objects_by_verb_subj:
        HashMap<(DcShorthand, DcShorthand), Vec<DcShorthand>>,
}

pub use crate::ctbnbdl::{
    decode_unicode_string_tokens, resolve_ctbnbdl_framing_dcs_from_nodes,
};

/// Resolves the 16 `CtbnbdlFramingDcs` from the `.ctbnodes` files in `graph_dir`.
///
/// # Errors
/// Returns an error if `graph_dir` cannot be read or any required framing Dc is missing.
pub fn resolve_ctbnbdl_framing_dcs_from_graph_dir(
    graph_dir: &Path,
) -> Result<CtbnbdlFramingDcs> {
    let nodes = load_ledger_nodes_from_dir(graph_dir)?;
    resolve_ctbnbdl_framing_dcs_from_nodes(&nodes)
}

impl BuildGraphIndex {
    /// Loads and indexes the system graph from `.ctbnodes` files in `graph_dir`.
    ///
    /// # Errors
    /// Returns an error if `graph_dir` cannot be read or graph bootstrapping fails.
    pub fn from_graph_dir(graph_dir: &Path) -> Result<Self> {
        let nodes = load_ledger_nodes_from_dir(graph_dir)?;
        Self::from_owned_nodes(nodes)
    }

    /// Loads and indexes the system graph from `repo_root/assets/data/graph`.
    ///
    /// # Errors
    /// Returns an error if `assets/data/graph` cannot be read or graph bootstrapping fails.
    pub fn from_repo_root(repo_root: &Path) -> Result<Self> {
        let graph_dir = repo_root.join("assets").join("data").join("graph");
        ensure!(
            graph_dir.is_dir(),
            "Could not locate system graph directory at {}",
            graph_dir.display()
        );
        Self::from_graph_dir(&graph_dir)
    }

    /// Builds a [`BuildGraphIndex`] from an in-memory slice of [`LedgerNode`]s.
    ///
    /// # Errors
    /// Returns an error if framing Dc resolution fails.
    pub fn from_nodes(nodes: &[LedgerNode]) -> Result<Self> {
        Self::from_owned_nodes(nodes.to_vec())
    }

    /// Builds a [`BuildGraphIndex`] by filtering an owned `Vec<LedgerNode>` in place
    /// without duplicating token vectors.
    ///
    /// # Errors
    /// Returns an error if framing Dc resolution fails.
    pub fn from_owned_nodes(mut active_nodes: Vec<LedgerNode>) -> Result<Self> {
        let framing = resolve_ctbnbdl_framing_dcs_from_nodes(&active_nodes)?;
        retain_active_nodes_in_place(&mut active_nodes, framing);

        let sh_has_a = framing.has_a;
        let sh_has_value = framing.has_value;
        let sh_preferred = framing.preferred;
        let sh_enclosing_doc = framing.enclosing_document;
        let sh_is_instance_of = framing.is_instance_of;

        let mut strings_by_id: HashMap<u128, String> = HashMap::new();
        let mut has_a_claims: HashMap<u128, (DcShorthand, DcShorthand)> =
            HashMap::new();
        let mut preferred_claims: HashSet<u128> = HashSet::new();
        let mut seed_candidate_class: HashMap<u128, DcShorthand> =
            HashMap::new();

        for node in &active_nodes {
            if let Some(s) = decode_unicode_string_tokens(&node.tokens) {
                strings_by_id.insert(node.id, s);
            }
            if let Some((verb, subj, obj)) =
                parse_statement_tokens_with(&node.tokens, framing)
            {
                if verb == sh_is_instance_of
                    && subj == sh_enclosing_doc
                    && matches!(obj, DcShorthand::Short(_))
                {
                    seed_candidate_class.insert(node.id, obj);
                } else if verb == sh_has_a {
                    has_a_claims.insert(node.id, (subj, obj));
                    if obj == sh_preferred {
                        if let DcShorthand::Long(claim_id) = subj {
                            preferred_claims.insert(claim_id);
                        }
                    }
                }
            }
        }

        let mut properties_by_subj_prop: HashMap<
            (DcShorthand, DcShorthand),
            Vec<BuildPropertyEntry>,
        > = HashMap::new();
        let mut qualifiers_by_claim_prop: HashMap<
            (u128, DcShorthand),
            Vec<DcShorthand>,
        > = HashMap::new();
        let mut direct_objects_by_verb_subj: HashMap<
            (DcShorthand, DcShorthand),
            Vec<DcShorthand>,
        > = HashMap::new();

        for node in &active_nodes {
            let Some((verb, subj, obj)) =
                parse_statement_tokens_with(&node.tokens, framing)
            else {
                continue;
            };
            if verb == sh_is_instance_of
                && subj == sh_enclosing_doc
                && matches!(obj, DcShorthand::Short(_))
            {
                continue;
            }
            if verb == sh_has_value {
                if let DcShorthand::Long(claim_id) = subj {
                    if let Some(&(claim_subj, claim_prop)) =
                        has_a_claims.get(&claim_id)
                    {
                        let entry = BuildPropertyEntry {
                            has_a_id: claim_id,
                            has_value_id: node.id,
                            value: obj,
                            is_preferred: preferred_claims.contains(&claim_id),
                        };
                        properties_by_subj_prop
                            .entry((claim_subj, claim_prop))
                            .or_default()
                            .push(entry);
                        if let DcShorthand::Long(parent_claim_id) = claim_subj {
                            qualifiers_by_claim_prop
                                .entry((parent_claim_id, claim_prop))
                                .or_default()
                                .push(obj);
                        }
                    }
                }
            } else if verb != sh_has_a {
                direct_objects_by_verb_subj
                    .entry((verb, subj))
                    .or_default()
                    .push(obj);
            }
        }

        // Locate ProgrammaticIdentifier Dc via its self-referential property entry.
        let mut prog_ident_dc_opt: Option<DcShorthand> = None;
        for (&(subj, prop), entries) in &properties_by_subj_prop {
            if subj == prop && matches!(subj, DcShorthand::Short(_)) {
                if let Some(last) = entries.last() {
                    if let DcShorthand::Long(str_id) = last.value {
                        if strings_by_id
                            .get(&str_id)
                            .is_some_and(|s| s == "ProgrammaticIdentifier")
                        {
                            prog_ident_dc_opt = Some(prop);
                            break;
                        }
                    }
                }
            }
        }
        let sh_prog_ident = prog_ident_dc_opt.context(
            "Failed to locate ProgrammaticIdentifier property in active graph nodes",
        )?;

        let mut ident_to_shorthand: HashMap<String, DcShorthand> =
            HashMap::new();
        let mut shorthand_to_ident: HashMap<DcShorthand, String> =
            HashMap::new();

        // Sort subjects deterministically so Short Dcs and Format Dcs register their identifiers cleanly.
        let mut ident_pairs: Vec<(DcShorthand, String)> = Vec::new();
        for (&(subj, prop), entries) in &properties_by_subj_prop {
            if prop == sh_prog_ident
                && matches!(
                    subj,
                    DcShorthand::Short(_) | DcShorthand::Format(_)
                )
            {
                if let Some(last) = entries.last() {
                    if let DcShorthand::Long(str_id) = last.value {
                        if let Some(ident) = strings_by_id.get(&str_id) {
                            ident_pairs.push((subj, ident.clone()));
                        }
                    }
                }
            }
        }
        ident_pairs.sort_by_key(|(subj, _)| {
            // Reason for fallback: Short and Format shorthands always have valid global IDs.
            subj.to_global_id().unwrap_or(0)
        });
        for (subj, ident) in ident_pairs {
            shorthand_to_ident.insert(subj, ident.clone());
            ident_to_shorthand.entry(ident).or_insert(subj);
        }

        // Decode empty string literal `260 262 264 263 261` if present.
        if let (
            Some(&begin_lit),
            Some(&begin_type),
            Some(&type_str),
            Some(&end_type),
            Some(&end_lit),
        ) = (
            ident_to_shorthand.get("BeginLiteral"),
            ident_to_shorthand.get("BeginTypeDef"),
            ident_to_shorthand.get("TypeString"),
            ident_to_shorthand.get("EndTypeDef"),
            ident_to_shorthand.get("EndLiteral"),
        ) {
            let empty_lit =
                [begin_lit, begin_type, type_str, end_type, end_lit];
            for node in &active_nodes {
                if node.tokens.as_slice() == empty_lit {
                    strings_by_id.insert(node.id, String::new());
                }
            }
        }

        // Index seed entities (`BidiClass`, `GeneralCategory`, `Script`, `NamedConstruct`).
        let sh_canon_name = ident_to_shorthand
            .get("CanonicalName")
            .copied()
            .context("Missing CanonicalName in system graph")?;
        let sh_bidi_class =
            ident_to_shorthand.get("BidirectionalClass").copied();
        let sh_char_gen_cat =
            ident_to_shorthand.get("CharacterGeneralCategory").copied();
        let sh_dc_gen_cat =
            ident_to_shorthand.get("DcGeneralCategory").copied();
        let sh_char_script = ident_to_shorthand.get("CharacterScript").copied();
        let sh_uni_script = ident_to_shorthand.get("UnicodeScript").copied();
        let sh_entity_type = ident_to_shorthand.get("EntityType").copied();

        let mut seed_entity_by_id: HashMap<u128, BuildSeedEntity> =
            HashMap::new();
        let mut seed_id_by_entity: HashMap<BuildSeedEntity, u128> =
            HashMap::new();

        let mut sorted_seed_candidates: Vec<(u128, DcShorthand)> =
            seed_candidate_class.into_iter().collect();
        sorted_seed_candidates.sort_by_key(|&(seed_id, _)| seed_id);

        for (seed_id, class_sh) in sorted_seed_candidates {
            let seed_subj = DcShorthand::Long(seed_id);
            let get_str_prop = |prop: DcShorthand| -> Option<String> {
                let entries =
                    properties_by_subj_prop.get(&(seed_subj, prop))?;
                let last = entries.last()?;
                let DcShorthand::Long(str_id) = last.value else {
                    return None;
                };
                strings_by_id.get(&str_id).cloned()
            };

            let seed_opt = if Some(class_sh) == sh_bidi_class {
                get_str_prop(sh_prog_ident).map(BuildSeedEntity::BidiClass)
            } else if Some(class_sh) == sh_char_gen_cat
                || Some(class_sh) == sh_dc_gen_cat
            {
                get_str_prop(sh_prog_ident)
                    .map(BuildSeedEntity::GeneralCategory)
            } else if Some(class_sh) == sh_char_script
                || Some(class_sh) == sh_uni_script
            {
                get_str_prop(sh_canon_name).map(BuildSeedEntity::Script)
            } else if Some(class_sh) == sh_entity_type {
                get_str_prop(sh_canon_name).map(BuildSeedEntity::NamedConstruct)
            } else {
                None
            };

            if let Some(seed_entity) = seed_opt {
                seed_entity_by_id.insert(seed_id, seed_entity.clone());
                seed_id_by_entity.insert(seed_entity, seed_id);
            }
        }

        Ok(Self {
            framing,
            active_nodes,
            strings_by_id,
            ident_to_shorthand,
            shorthand_to_ident,
            seed_entity_by_id,
            seed_id_by_entity,
            properties_by_subj_prop,
            qualifiers_by_claim_prop,
            direct_objects_by_verb_subj,
        })
    }

    /// Returns the resolved [`CtbnbdlFramingDcs`] for this graph.
    #[must_use]
    pub const fn framing(&self) -> CtbnbdlFramingDcs {
        self.framing
    }

    /// Returns all active [`LedgerNode`]s in ascending node ID order.
    #[must_use]
    pub fn active_nodes(&self) -> &[LedgerNode] {
        &self.active_nodes
    }

    /// Returns the raw shorthand tokens of an active node by its node ID.
    #[must_use]
    pub fn node_tokens(&self, node_id: u128) -> Option<&[DcShorthand]> {
        let idx = self
            .active_nodes
            .binary_search_by_key(&node_id, |n| n.id)
            .ok()?;
        self.active_nodes.get(idx).map(|n| n.tokens.as_slice())
    }

    /// Returns the decoded UTF-8 string for a string value node ID.
    #[must_use]
    pub fn get_string(&self, node_id: u128) -> Option<&str> {
        self.strings_by_id.get(&node_id).map(String::as_str)
    }

    /// Returns the decoded UTF-8 string for a `DcShorthand::Long(node_id)` token.
    #[must_use]
    pub fn get_shorthand_string(&self, tok: DcShorthand) -> Option<&str> {
        let DcShorthand::Long(node_id) = tok else {
            return None;
        };
        self.get_string(node_id)
    }

    /// Looks up a Short Dc or Format Dc by its `ProgrammaticIdentifier` (`@ident`).
    #[must_use]
    pub fn shorthand_by_ident(&self, ident: &str) -> Option<DcShorthand> {
        self.ident_to_shorthand.get(ident).copied()
    }

    /// Looks up a required Short Dc or Format Dc by its `ProgrammaticIdentifier` (`@ident`).
    ///
    /// # Errors
    /// Returns an error if no entity in the graph has `@ident(ident)`.
    pub fn require_ident(&self, ident: &str) -> Result<DcShorthand> {
        self.shorthand_by_ident(ident).with_context(|| {
            format!("Required @ident(\"{ident}\") not found in system graph")
        })
    }

    /// Returns the `ProgrammaticIdentifier` (`@ident`) for a subject if defined.
    #[must_use]
    pub fn ident_for_shorthand(&self, subj: DcShorthand) -> Option<&str> {
        self.shorthand_to_ident.get(&subj).map(String::as_str)
    }

    /// Returns the [`BuildSeedEntity`] for a System-block seed node ID.
    #[must_use]
    pub fn seed_entity(&self, node_id: u128) -> Option<&BuildSeedEntity> {
        self.seed_entity_by_id.get(&node_id)
    }

    /// Returns the System-block seed node ID for a [`BuildSeedEntity`].
    #[must_use]
    pub fn seed_node_id(&self, entity: &BuildSeedEntity) -> Option<u128> {
        self.seed_id_by_entity.get(entity).copied()
    }

    /// Returns all active property entries for `(subject, property)` in ascending `has_a_id` order.
    #[must_use]
    pub fn property_entries(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> &[BuildPropertyEntry] {
        self.properties_by_subj_prop
            .get(&(subj, prop))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns all active property entries for `(subject, property)` ordered with
    /// `Preferred` (`Dc 570`) entries first, followed by ascending `has_a_id` order.
    #[must_use]
    pub fn property_entries_preferred_first(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Vec<BuildPropertyEntry> {
        let mut entries = self.property_entries(subj, prop).to_vec();
        entries.sort_by_key(|e| (!e.is_preferred, e.has_a_id));
        entries
    }

    /// Returns the latest active property value token for a single-valued property `(subject, property)`.
    #[must_use]
    pub fn single_property(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<DcShorthand> {
        self.property_entries(subj, prop).last().map(|e| e.value)
    }

    /// Returns the latest active UTF-8 string value for `(subject, property)`.
    #[must_use]
    pub fn single_property_string(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<&str> {
        let val = self.single_property(subj, prop)?;
        self.get_shorthand_string(val)
    }

    /// Returns all active UTF-8 string values for `(subject, property)` with `Preferred` entries first.
    #[must_use]
    pub fn multi_property_strings_preferred_first(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Vec<String> {
        self.property_entries_preferred_first(subj, prop)
            .into_iter()
            .filter_map(|e| {
                self.get_shorthand_string(e.value).map(str::to_owned)
            })
            .collect()
    }

    /// Returns all qualifier value tokens attached to `claim_id` via `qual_prop`.
    #[must_use]
    pub fn claim_qualifiers(
        &self,
        claim_id: u128,
        qual_prop: DcShorthand,
    ) -> &[DcShorthand] {
        self.qualifiers_by_claim_prop
            .get(&(claim_id, qual_prop))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns all direct binary statement objects `obj` for `(verb, subj)` in ascending node ID order.
    #[must_use]
    pub fn direct_objects(
        &self,
        verb: DcShorthand,
        subj: DcShorthand,
    ) -> &[DcShorthand] {
        self.direct_objects_by_verb_subj
            .get(&(verb, subj))
            .map_or(&[], Vec::as_slice)
    }

    /// Returns the script name (e.g. `".EM Types"`, `".Formats:compression"`) for `subj` if declared via `IsInstanceOf`.
    #[must_use]
    pub fn subject_script(&self, subj: DcShorthand) -> Option<&str> {
        let sh_inst = self.framing.is_instance_of;
        for &obj in self.direct_objects(sh_inst, subj) {
            if let DcShorthand::Long(seed_id) = obj {
                if let Some(BuildSeedEntity::Script(s)) =
                    self.seed_entity(seed_id)
                {
                    return Some(s.as_str());
                }
            }
        }
        None
    }

    /// Returns the general category code (e.g. `"!Cx"`, `"Cc"`, `"Zl"`) for `subj` if declared via `IsInstanceOf`.
    #[must_use]
    pub fn subject_general_category(&self, subj: DcShorthand) -> Option<&str> {
        let sh_inst = self.framing.is_instance_of;
        for &obj in self.direct_objects(sh_inst, subj) {
            if let DcShorthand::Long(seed_id) = obj {
                if let Some(BuildSeedEntity::GeneralCategory(gc)) =
                    self.seed_entity(seed_id)
                {
                    return Some(gc.as_str());
                }
            }
        }
        None
    }

    /// Returns all Short Dc IDs (`DcShorthand::Short(id)`) that have an active `CanonicalName` in the graph,
    /// in ascending `short_id` order.
    ///
    /// # Errors
    /// Returns an error if `CanonicalName` is missing from the graph.
    pub fn all_short_dc_ids(&self) -> Result<Vec<u32>> {
        let sh_name = self.require_ident("CanonicalName")?;
        let mut ids: Vec<u32> = self
            .properties_by_subj_prop
            .keys()
            .filter_map(|&(subj, prop)| {
                if prop == sh_name {
                    if let DcShorthand::Short(sid) = subj {
                        return Some(sid);
                    }
                }
                None
            })
            .collect();
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }

    /// Returns all Format short IDs (`DcShorthand::Format(id)`) that have an active `CanonicalName` in the graph,
    /// in ascending `short_id` order.
    ///
    /// # Errors
    /// Returns an error if `CanonicalName` is missing from the graph.
    pub fn all_format_short_ids(&self) -> Result<Vec<u32>> {
        let sh_name = self.require_ident("CanonicalName")?;
        let mut ids: Vec<u32> = Vec::new();
        for &(subj, prop) in self.properties_by_subj_prop.keys() {
            if prop == sh_name {
                if let DcShorthand::Format(fid) = subj {
                    let sid = u32::try_from(fid).with_context(|| {
                        format!("Format short ID {fid} exceeds u32::MAX")
                    })?;
                    ids.push(sid);
                }
            }
        }
        ids.sort_unstable();
        ids.dedup();
        Ok(ids)
    }

    /// Extracts `(general, dc)` support levels for every format supported by `CollectiveToolbox` (`f649`),
    /// returning `(import_support_by_format, export_support_by_format)`.
    ///
    /// # Errors
    /// Returns an error if any required support vocabulary Dc is missing from the graph.
    pub fn collective_toolbox_format_support(
        &self,
    ) -> Result<(
        BTreeMap<DcShorthand, (i8, i8)>,
        BTreeMap<DcShorthand, (i8, i8)>,
    )> {
        let sh_ctb = self.require_ident("CollectiveToolbox")?;
        let sh_gen_in = self.require_ident("GeneralFormatImportSupport")?;
        let sh_dc_in = self.require_ident("DcFormatImportSupport")?;
        let sh_gen_out = self.require_ident("GeneralFormatExportSupport")?;
        let sh_dc_out = self.require_ident("DcFormatExportSupport")?;
        let sh_level_prop = self.require_ident("ImplementationSupportLevel")?;

        let sh_na = self.require_ident("SupportNotApplicable")?;
        let sh_wip = self.require_ident("SupportWorkInProgress")?;
        let sh_partial = self.require_ident("SupportPartial")?;
        let sh_complete = self.require_ident("SupportComplete")?;
        let sh_lossless = self.require_ident("SupportLosslessRoundtrip")?;
        let sh_strict =
            self.require_ident("SupportLosslessStrictValidation")?;

        let decode_level = |claim_id: u128| -> Result<i8> {
            let Some(&level_tok) =
                self.claim_qualifiers(claim_id, sh_level_prop).last()
            else {
                bail!(
                    "Support claim l{claim_id} on CollectiveToolbox is missing ImplementationSupportLevel qualifier"
                );
            };
            if level_tok == sh_na {
                Ok(-1)
            } else if level_tok == sh_wip {
                Ok(1)
            } else if level_tok == sh_partial {
                Ok(2)
            } else if level_tok == sh_complete {
                Ok(3)
            } else if level_tok == sh_lossless {
                Ok(4)
            } else if level_tok == sh_strict {
                Ok(5)
            } else {
                bail!(
                    "Unrecognized ImplementationSupportLevel token {level_tok} on claim l{claim_id}"
                )
            }
        };

        let mut import_support: BTreeMap<DcShorthand, (i8, i8)> =
            BTreeMap::new();
        let mut export_support: BTreeMap<DcShorthand, (i8, i8)> =
            BTreeMap::new();

        for entry in self.property_entries(sh_ctb, sh_gen_in) {
            let lvl = decode_level(entry.has_a_id)?;
            import_support.entry(entry.value).or_insert((0, 0)).0 = lvl;
        }
        for entry in self.property_entries(sh_ctb, sh_dc_in) {
            let lvl = decode_level(entry.has_a_id)?;
            import_support.entry(entry.value).or_insert((0, 0)).1 = lvl;
        }
        for entry in self.property_entries(sh_ctb, sh_gen_out) {
            let lvl = decode_level(entry.has_a_id)?;
            export_support.entry(entry.value).or_insert((0, 0)).0 = lvl;
        }
        for entry in self.property_entries(sh_ctb, sh_dc_out) {
            let lvl = decode_level(entry.has_a_id)?;
            export_support.entry(entry.value).or_insert((0, 0)).1 = lvl;
        }

        Ok((import_support, export_support))
    }

    fn decode_string_payload_tokens(
        &self,
        payload: &[DcShorthand],
        sh_begin_lit: DcShorthand,
        sh_end_lit: DcShorthand,
        sh_begin_type_def: DcShorthand,
        sh_end_type_def: DcShorthand,
        sh_type_string: DcShorthand,
    ) -> Option<String> {
        let inner = if payload.len() >= 5
            && payload.first().copied() == Some(sh_begin_lit)
            && payload.get(1).copied() == Some(sh_begin_type_def)
            && payload.get(2).copied() == Some(sh_type_string)
            && payload.get(3).copied() == Some(sh_end_type_def)
            && payload.last().copied() == Some(sh_end_lit)
        {
            payload.get(4..payload.len().saturating_sub(1))?
        } else {
            payload
        };
        let mut out = String::new();
        for &tok in inner {
            if let Some(s) = self.get_shorthand_string(tok) {
                out.push_str(s);
            } else if let DcShorthand::Unicode(cp) = tok
                && let Some(ch) = char::from_u32(cp)
            {
                out.push(ch);
            } else {
                return None;
            }
        }
        Some(out)
    }

    #[allow(
        clippy::too_many_arguments,
        reason = "Ontology framing tokens are resolved once per query and passed in without allocating a struct"
    )]
    fn decode_module_path_node_segments(
        &self,
        tokens: &[DcShorthand],
        sh_em3_mod_path: Option<DcShorthand>,
        sh_em3_mod_name: Option<DcShorthand>,
        sh_list_sep: DcShorthand,
        sh_type_any: DcShorthand,
        sh_begin_fmt_rep: DcShorthand,
        sh_end_fmt_rep: DcShorthand,
        sh_filepath_fmt: DcShorthand,
        sh_filename_fmt: DcShorthand,
        sh_begin_list: DcShorthand,
        sh_end_list: DcShorthand,
        sh_type_inter: DcShorthand,
        sh_fp_delim: DcShorthand,
        sh_begin_lit: DcShorthand,
        sh_end_lit: DcShorthand,
        sh_begin_type_def: DcShorthand,
        sh_end_type_def: DcShorthand,
        sh_type_string: DcShorthand,
    ) -> Option<Vec<String>> {
        if let (Some(mod_path), Some(mod_name)) =
            (sh_em3_mod_path, sh_em3_mod_name)
            && tokens.len() >= 4
            && tokens.first().copied() == Some(mod_path)
            && tokens.get(1).copied() == Some(sh_begin_list)
            && tokens.last().copied() == Some(sh_end_list)
        {
            let inner = tokens.get(2..tokens.len().saturating_sub(1))?;
            let mut pos = 0usize;
            if inner.first().copied() == Some(sh_begin_type_def)
                && inner.get(2).copied() == Some(sh_end_type_def)
            {
                pos = 3;
            } else if inner.first().copied() == Some(sh_type_any) {
                pos = 1;
            }
            let mut segments = Vec::new();
            while pos < inner.len() {
                if inner.get(pos).copied() != Some(mod_name) {
                    return None;
                }
                let lit_start = pos.saturating_add(1);
                let mut cursor = lit_start;
                let mut found_end = None;
                while let Some(&tok) = inner.get(cursor) {
                    if tok == sh_end_lit {
                        found_end = Some(cursor.saturating_add(1));
                        break;
                    }
                    cursor = cursor.saturating_add(1);
                }
                let lit_end = found_end?;
                let payload = inner.get(lit_start..lit_end)?;
                let seg = self.decode_string_payload_tokens(
                    payload,
                    sh_begin_lit,
                    sh_end_lit,
                    sh_begin_type_def,
                    sh_end_type_def,
                    sh_type_string,
                )?;
                segments.push(seg);
                pos = lit_end;
                if inner.get(pos).copied() == Some(sh_list_sep) {
                    pos = pos.saturating_add(1);
                }
            }
            return if segments.is_empty() {
                None
            } else {
                Some(segments)
            };
        }

        if tokens.len() < 5
            || tokens.first().copied() != Some(sh_begin_fmt_rep)
            || tokens.get(1).copied() != Some(sh_filepath_fmt)
            || tokens.get(2).copied() != Some(sh_begin_list)
            || tokens
                .get(tokens.len().saturating_sub(2))
                .copied()
                != Some(sh_end_list)
            || tokens.last().copied() != Some(sh_end_fmt_rep)
        {
            return None;
        }
        let inner = tokens.get(3..tokens.len().saturating_sub(2))?;
        let mut pos = 0usize;
        if inner.first().copied() == Some(sh_type_inter) {
            if inner.get(1).copied() != Some(sh_filename_fmt) {
                return None;
            }
            pos = 2;
            if inner.get(pos).copied() == Some(sh_fp_delim) {
                pos = pos.saturating_add(1);
            }
        }
        let mut segments = Vec::new();
        while pos < inner.len() {
            if inner.get(pos).copied() != Some(sh_begin_fmt_rep)
                || inner.get(pos.saturating_add(1)).copied()
                    != Some(sh_filename_fmt)
            {
                return None;
            }
            let payload_start = pos.saturating_add(2);
            let mut cursor = payload_start;
            let mut found_end = None;
            while let Some(&tok) = inner.get(cursor) {
                if tok == sh_end_fmt_rep {
                    found_end = Some(cursor);
                    break;
                }
                cursor = cursor.saturating_add(1);
            }
            let payload_end = found_end?;
            let payload = inner.get(payload_start..payload_end)?;
            let seg = self.decode_string_payload_tokens(
                payload,
                sh_begin_lit,
                sh_end_lit,
                sh_begin_type_def,
                sh_end_type_def,
                sh_type_string,
            )?;
            segments.push(seg);
            pos = payload_end.saturating_add(1);
            if inner.get(pos).copied() == Some(sh_fp_delim) {
                pos = pos.saturating_add(1);
            }
        }
        if segments.is_empty() {
            None
        } else {
            Some(segments)
        }
    }

    /// Returns a sorted map of `export_name -> entity_node_id` for all active StageL/StageR
    /// `pub` entities whose `ProgrammaticIdentifier` is qualified `InContextOf` the module path
    /// `ns_segments` (e.g. `&["std", "dc"]`).
    ///
    /// # Errors
    /// Returns an error if required ontology Document Characters are missing from the graph.
    pub fn stagel_namespace_export_ids(
        &self,
        ns_segments: &[&str],
    ) -> Result<BTreeMap<String, u128>> {
        let sh_prog_ident = self.require_ident("ProgrammaticIdentifier")?;
        let sh_in_ctx = self.require_ident("InContextOf")?;
        let sh_em3_mod_path =
            self.ident_to_shorthand.get("Em3ModulePath").copied();
        let sh_em3_mod_name =
            self.ident_to_shorthand.get("Em3ModuleName").copied();
        let sh_list_sep = self.require_ident("ListElementSeparator")?;
        let sh_type_any = self.require_ident("TypeAny")?;
        let sh_begin_fmt_rep =
            self.require_ident("BeginFormatRepresentation")?;
        let sh_end_fmt_rep = self.require_ident("EndFormatRepresentation")?;
        let sh_filepath_fmt = self.require_ident("FilePath")?;
        let sh_filename_fmt = self.require_ident("FileName")?;
        let sh_begin_list = self.require_ident("BeginList")?;
        let sh_end_list = self.require_ident("EndList")?;
        let sh_type_inter = self.require_ident("TypeIntersection")?;
        let sh_fp_delim = self.require_ident("FilePathDelimiter")?;
        let sh_begin_lit = self.require_ident("BeginLiteral")?;
        let sh_end_lit = self.require_ident("EndLiteral")?;
        let sh_begin_type_def = self.require_ident("BeginTypeDef")?;
        let sh_end_type_def = self.require_ident("EndTypeDef")?;
        let sh_type_string = self.require_ident("TypeString")?;

        let mut matching_ctx_ids: HashSet<u128> = HashSet::new();
        for node in &self.active_nodes {
            if let Some(segs) = self.decode_module_path_node_segments(
                &node.tokens,
                sh_em3_mod_path,
                sh_em3_mod_name,
                sh_list_sep,
                sh_type_any,
                sh_begin_fmt_rep,
                sh_end_fmt_rep,
                sh_filepath_fmt,
                sh_filename_fmt,
                sh_begin_list,
                sh_end_list,
                sh_type_inter,
                sh_fp_delim,
                sh_begin_lit,
                sh_end_lit,
                sh_begin_type_def,
                sh_end_type_def,
                sh_type_string,
            ) && segs.len() == ns_segments.len()
                && segs.iter().zip(ns_segments.iter()).all(|(a, b)| a == b)
            {
                matching_ctx_ids.insert(node.id);
            }
        }

        let mut exports: BTreeMap<String, u128> = BTreeMap::new();
        if matching_ctx_ids.is_empty() {
            return Ok(exports);
        }

        for (&(subj, prop), entries) in &self.properties_by_subj_prop {
            if prop != sh_prog_ident {
                continue;
            }
            let DcShorthand::Long(entity_id) = subj else {
                continue;
            };
            let Some(last) = entries.last() else {
                continue;
            };
            let Some(export_name) = self.get_shorthand_string(last.value)
            else {
                continue;
            };
            let in_ns = self
                .direct_objects(sh_in_ctx, DcShorthand::Long(last.has_a_id))
                .iter()
                .any(|&obj| {
                    matches!(obj, DcShorthand::Long(cid) if matching_ctx_ids.contains(&cid))
                });
            if in_ns {
                exports
                    .entry(export_name.to_owned())
                    .and_modify(|prev| *prev = (*prev).min(entity_id))
                    .or_insert(entity_id);
            }
        }
        Ok(exports)
    }
}
