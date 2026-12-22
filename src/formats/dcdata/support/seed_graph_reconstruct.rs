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

//! Offline CSV definition and `SyntaxPattern` AST reconstruction from `SeedGraphIndex`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::HashMap;

use ctb_storage_minimal::shorthand::DcShorthand;
use ctb_utilities::format_id::{
    DC_APPLE_OS_TYPE, DC_COLLECTIVE_TOOLBOX, DC_FILE_EXTENSION,
    DC_LINE_ENDING_CR, DC_LINE_ENDING_CR_LF, DC_LINE_ENDING_LF,
    DC_LINE_ENDING_LF_CR, DC_LINE_ENDING_NL, DC_LINE_ENDING_RS, DC_MEDIA_TYPE,
    DC_UNIFORM_TYPE_IDENTIFIER,
};

use crate::dc::{
    DC_ANNOTATION, DC_APPROXIMATE_DECOMPOSITION, DC_BEGIN_ASSOCIATIVITY_GROUP,
    DC_BEGIN_PARAMETER, DC_BIDIRECTIONAL_CLASS, DC_BOOLEAN_TRUE,
    DC_CANONICAL_COMBINING_CLASS, DC_CANONICAL_DECOMPOSITION,
    DC_CANONICAL_NAME, DC_CASE_MAPPING_PARTNER, DC_COMPATIBILITY_DECOMPOSITION,
    DC_CROSS_REFERENCE, DC_DATA_BYTE_LENGTH, DC_DATA_FORMAT_DESCRIPTION,
    DC_DC_FORMAT_EXPORT_SUPPORT, DC_DC_FORMAT_IMPORT_SUPPORT,
    DC_DC_FORMAT_TEST_COVERAGE, DC_DC_FORMAT_VARIATION_NICKNAME,
    DC_DEFAULT_FORMAT_VARIANT, DC_DESCRIPTION, DC_END_ASSOCIATIVITY_GROUP,
    DC_ESCAPE, DC_EXCLUSIVE_RANGE_ENDPOINT, DC_FORMAL_ALIAS,
    DC_FORMAT_PARAM_APPLICATION, DC_FORMAT_VARIATION_ASPECT,
    DC_GENERAL_FORMAT_EXPORT_SUPPORT, DC_GENERAL_FORMAT_IMPORT_SUPPORT,
    DC_GENERAL_FORMAT_TEST_COVERAGE, DC_HAS_A, DC_IMPLEMENTATION_SUPPORT_LEVEL,
    DC_IN_CONTEXT_OF, DC_INFORMAL_ALIAS, DC_IS_ASSOCIATED_WITH, DC_IS_BASED_ON,
    DC_IS_CLOSING_DELIMITER_FOR, DC_IS_DEPRECATED, DC_IS_DETERMINISTIC,
    DC_IS_INSTANCE_OF,
    DC_IS_SUBTYPE_OF, DC_LANG_ASSIGN, DC_MAGIC_SIGNATURE, DC_NEGATED_PATTERN,
    DC_NICKNAME,
    DC_OPTIONAL_ABSENT, DC_PATTERN_ALTERNATION, DC_PATTERN_CAPTURE,
    DC_PATTERN_REPETITION, DC_PATTERN_REPLACEMENT, DC_PROGRAMMATIC_IDENTIFIER,
    DC_RANGE, DC_REFERENCE_BOUND_VALUE, DC_REFERENCE_NAMED_OBJECT,
    DC_ROUTINE_INVOCATION, DC_SELF_REFERENCE, DC_SEMANTIC_DECOMPOSITION,
    DC_START_ENCAPSULATION_BINARY, DC_SUBPATTERN_MATCH, DC_SUPPORT_COMPLETE,
    DC_SUPPORT_LOSSLESS_ROUNDTRIP, DC_SUPPORT_LOSSLESS_STRICT_VALIDATION,
    DC_SUPPORT_NOT_APPLICABLE, DC_SUPPORT_PARTIAL, DC_SUPPORT_WORK_IN_PROGRESS,
    DC_SYNTAX_RULE, DC_TYPE_ATOM_DC, DC_TYPE_CONVERSION, DC_TYPE_INTERSECTION,
    DC_TYPE_NUMBER, DC_TYPE_ROUTINE, DC_TYPE_TRANSFORMATION,
    DC_TYPE_TRANSMUTATION, DC_TYPE_UNION, DC_VALUE_RANGE, DcChar,
};
use crate::dc_def::{BidiClass, DcDefn, FormatDetails, GeneralCategory};
use crate::format_spec::{DcToken, FormatExpr, decode_dc_stream};
use crate::graph_ledger::{NumericBoundValue, SeedEntityKey};
use crate::seed_graph::SeedGraphIndex;
use crate::support::syntax_ast::{
    ActionArg, CharTarget, DcSyntaxRule, NumberSubtypeConstraint, Quantifier,
    SubtypeConstraint, SyntaxAction, SyntaxElement, SyntaxPattern, SyntaxTerm,
};
use crate::support::syntax_parser::format_extension_regex_pattern;

mod syntax_decode;
#[allow(
    unused_imports,
    reason = "Re-exports syntax_decode helpers for sibling support modules"
)]
pub(crate) use syntax_decode::*;

#[must_use]
fn sh(dc: DcChar) -> DcShorthand {
    DcShorthand::from_global_id(dc.to_u128())
}

/// A single stepped element from a `.Semantic:Pattern` `&[DcShorthand]` token slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PatternTokenStep<'a> {
    /// A leaf term (character ref, range, set, named construct, or rule ref).
    Term(SyntaxTerm),
    /// A nested pattern group slice (`298 ... 299`) evaluated recursively as tokens.
    Group(&'a [DcShorthand]),
}

/// Named syntax construct reconstructed from the System-block seed graph (`README-named-types.csv`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReconstructedNamedType {
    /// System-block seed entity node ID (`586 615 565`).
    pub seed_id: u128,
    /// Canonical construct name (`Dc 572` `"Canonical name"`).
    pub name: String,
    /// Decoded syntax rule (`Dc 594` `"Syntax rule"`).
    pub syntax: DcSyntaxRule,
    /// Optional notes / description (`Dc 573` `"Description"`), or empty string if absent.
    pub description: String,
}

struct CommonSubjectDefn {
    dc_id: u128,
    name: String,
    description: String,
    ident: Option<String>,
    stable_ident: bool,
    general_category: GeneralCategory,
    script: String,
    category: String,
    is_deprecated: bool,
    is_deterministic: bool,
    closes: Option<DcShorthand>,
    syntax: Option<DcSyntaxRule>,
    annotations: Vec<String>,
    magic_names: Vec<String>,
    cross_references: Vec<String>,
    decompositions: Vec<String>,
    implies: Vec<String>,
    based_on: Vec<String>,
    os_associations: Vec<String>,
}

impl SeedGraphIndex {
    fn get_multi_property_strings(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Vec<String> {
        self.get_multi_properties(subj, prop)
            .iter()
            .filter_map(|e| self.get_string(e.value).map(str::to_string))
            .collect()
    }

    fn get_joined_multi_property_strings(
        &self,
        subj: DcShorthand,
        prop: DcShorthand,
    ) -> Option<String> {
        let items = self.get_multi_property_strings(subj, prop);
        (!items.is_empty()).then(|| items.join(", "))
    }

    fn reconstruct_common_subject_defn(
        &self,
        subj: DcShorthand,
        skip_format_expr: bool,
    ) -> Result<CommonSubjectDefn> {
        let dc_id = subj.to_global_id()?;
        // Reason for fallback: subjects were selected from active_single_props by DC_CANONICAL_NAME.
        let name = self
            .get_single_property_string(subj, sh(DC_CANONICAL_NAME))
            .unwrap_or_default()
            .to_string();
        // Reason for fallback: subjects without an explicit description default to empty string.
        let description = self
            .get_single_property_string(subj, sh(DC_DESCRIPTION))
            .unwrap_or_default()
            .to_string();
        let ident = self
            .get_single_property_string(subj, sh(DC_PROGRAMMATIC_IDENTIFIER))
            .map(str::to_string);
        let stable_ident = self.has_stable_programmatic_identifier(subj);

        let mut general_category = GeneralCategory::NonUnicodeControl;
        let mut script = String::new();
        for &obj in self.get_direct_objects(sh(DC_IS_INSTANCE_OF), subj) {
            if let DcShorthand::Long(seed_id) = obj {
                match self.get_seed_entity(seed_id) {
                    Some(SeedEntityKey::GeneralCategory(code)) => {
                        general_category = code.parse::<GeneralCategory>()?;
                    }
                    Some(SeedEntityKey::Script(s)) => {
                        script.clone_from(s);
                    }
                    _ => {}
                }
            }
        }

        let category = category_for_dc_subject(subj, &script);
        let is_deprecated = self.has_direct_statement(
            sh(DC_IS_DEPRECATED),
            subj,
            sh(DC_BOOLEAN_TRUE),
        );
        let is_deterministic = self.has_direct_statement(
            sh(DC_IS_DETERMINISTIC),
            subj,
            sh(DC_BOOLEAN_TRUE),
        );
        let closes = self
            .get_direct_objects(sh(DC_IS_CLOSING_DELIMITER_FOR), subj)
            .first()
            .copied();
        let syntax = self.decode_syntax_rule_for_subject(subj)?;
        let annotations =
            self.get_multi_property_strings(subj, sh(DC_ANNOTATION));
        let magic_names =
            self.get_multi_property_strings(subj, sh(DC_MAGIC_SIGNATURE));
        let cross_references = self
            .get_multi_properties(subj, sh(DC_CROSS_REFERENCE))
            .iter()
            .map(|e| {
                // Reason for fallback: cross-reference targets that have no string literal in the seed graph are formatted as their DcShorthand token.
                self.get_string(e.value)
                    .map_or_else(|| e.value.to_string(), str::to_string)
            })
            .collect();

        let mut decompositions = Vec::new();
        for (decomp_dc, tag) in [
            (DC_CANONICAL_DECOMPOSITION, "equiv"),
            (DC_APPROXIMATE_DECOMPOSITION, "approx"),
            (DC_SEMANTIC_DECOMPOSITION, "semantic"),
            (DC_COMPATIBILITY_DECOMPOSITION, "compat"),
        ] {
            for entry in self.get_multi_properties(subj, sh(decomp_dc)) {
                if let Some(payload) = self
                    .decode_decomposition_payload(entry.value, skip_format_expr)
                {
                    let ctx_objs = self.get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    );
                    if ctx_objs.is_empty() {
                        decompositions.push(format!("<{tag}>{payload}"));
                    } else {
                        for &ctx_obj in ctx_objs {
                            if let Some(ctx_str) = self
                                .decode_decomposition_payload(
                                    ctx_obj,
                                    skip_format_expr,
                                )
                            {
                                decompositions.push(format!(
                                    "<{tag}@{ctx_str}>{payload}"
                                ));
                            }
                        }
                    }
                }
            }
        }
        for &pref_val in self.get_preferred_replacements(subj) {
            if let Some(payload) =
                self.decode_decomposition_payload(pref_val, skip_format_expr)
            {
                decompositions.push(format!("<prefer>{payload}"));
            }
        }

        let implies = self
            .get_direct_objects(sh(DC_IS_SUBTYPE_OF), subj)
            .iter()
            .filter_map(|&obj| {
                self.decode_relation_target_string(obj, skip_format_expr)
            })
            .collect();
        let based_on = if skip_format_expr {
            Vec::new()
        } else {
            self.get_direct_objects(sh(DC_IS_BASED_ON), subj)
                .iter()
                .filter_map(|&obj| {
                    self.decode_relation_target_string(obj, false)
                })
                .collect()
        };
        let os_associations = self
            .get_direct_objects(sh(DC_IS_ASSOCIATED_WITH), subj)
            .iter()
            .map(ToString::to_string)
            .collect();

        Ok(CommonSubjectDefn {
            dc_id,
            name,
            description,
            ident,
            stable_ident,
            general_category,
            script,
            category,
            is_deprecated,
            is_deterministic,
            closes,
            syntax,
            annotations,
            magic_names,
            cross_references,
            decompositions,
            implies,
            based_on,
            os_associations,
        })
    }

    /// Reconstructs all Document Character definitions (`DcDefn` for Unicode clarifications and Short Dcs)
    /// directly from the indexed seed graph, sorted in ascending `dc_id` order.
    pub fn reconstruct_dc_defns(&self) -> Result<Vec<DcDefn>> {
        self.reconstruct_dc_defns_inner(false)
    }

    pub(crate) fn reconstruct_dc_defns_for_resolver(
        &self,
    ) -> Result<Vec<DcDefn>> {
        self.reconstruct_dc_defns_inner(true)
    }

    fn reconstruct_dc_defns_inner(
        &self,
        skip_format_expr: bool,
    ) -> Result<Vec<DcDefn>> {
        let sh_name = sh(DC_CANONICAL_NAME);
        let sh_cc = sh(DC_CANONICAL_COMBINING_CLASS);
        let sh_bidi = sh(DC_BIDIRECTIONAL_CLASS);
        let sh_case = sh(DC_CASE_MAPPING_PARTNER);

        let mut subjects: Vec<DcShorthand> = self
            .active_single_props
            .keys()
            .filter_map(|&(subj, prop)| {
                if prop == sh_name
                    && matches!(
                        subj,
                        DcShorthand::Unicode(_) | DcShorthand::Short(_)
                    )
                {
                    Some(subj)
                } else {
                    None
                }
            })
            .collect();
        subjects.sort_by_key(|s| {
            // Reason for fallback: Unicode and Short shorthands always have valid global IDs.
            s.to_global_id().unwrap_or(0)
        });
        subjects.dedup();

        let mut defns = Vec::with_capacity(subjects.len());
        for subj in subjects {
            let common =
                self.reconstruct_common_subject_defn(subj, skip_format_expr)?;
            let short_id = match subj {
                DcShorthand::Short(sid) => usize::try_from(sid).ok(),
                _ => None,
            };
            // Reason for fallback: characters without a combining class statement have combining class 0.
            let combining_class = self
                .get_single_property_integer(subj, sh_cc)
                .and_then(|v| u8::try_from(v).ok())
                .unwrap_or(0);

            let bidi_class = if let Some(DcShorthand::Long(seed_id)) =
                self.get_single_property(subj, sh_bidi)
            {
                if let Some(SeedEntityKey::BidiClass(code)) =
                    self.get_seed_entity(seed_id)
                {
                    code.parse::<BidiClass>()?
                } else {
                    BidiClass::BN
                }
            } else {
                BidiClass::BN
            };

            let casing_partner = match self.get_single_property(subj, sh_case) {
                Some(DcShorthand::Short(partner)) => Some(partner),
                _ => None,
            };

            let aliases =
                self.get_multi_property_strings(subj, sh(DC_INFORMAL_ALIAS));
            let formal_aliases: Vec<(String, String)> = self
                .get_multi_property_strings(subj, sh(DC_FORMAL_ALIAS))
                .into_iter()
                .map(|s| (String::new(), s))
                .collect();

            let format_details = if common.script.starts_with(".Formats:")
                || common.script.starts_with("Formats:")
            {
                Some(FormatDetails::default())
            } else {
                None
            };

            let source_file = format!("{}.csv", common.category);
            defns.push(DcDefn {
                dc_id: common.dc_id,
                short_id,
                ident: common.ident,
                stable_ident: common.stable_ident,
                title: None,
                name: common.name,
                category: common.category,
                combining_class,
                bidi_class,
                casing_partner,
                general_category: common.general_category,
                script: common.script,
                is_deprecated: common.is_deprecated,
                is_deterministic: common.is_deterministic,
                decompositions: common.decompositions,
                aliases,
                formal_aliases,
                cross_references: common.cross_references,
                annotations: common.annotations,
                implies: common.implies,
                based_on: common.based_on,
                os_associations: common.os_associations,
                magic_names: common.magic_names,
                syntax: common.syntax,
                closes: common.closes,
                description: common.description,
                format: format_details,
                source_file,
                line_number: 0,
            });
        }

        Ok(defns)
    }

    /// Reconstructs all Format definitions (`DcShorthand::Format(_)`) from the active seed graph
    /// statements, sorted by ascending `dc_id`.
    pub fn reconstruct_format_defns(&self) -> Result<Vec<DcDefn>> {
        self.reconstruct_format_defns_inner(false)
    }

    pub(crate) fn reconstruct_format_defns_for_resolver(
        &self,
    ) -> Result<Vec<DcDefn>> {
        self.reconstruct_format_defns_inner(true)
    }

    fn reconstruct_format_defns_inner(
        &self,
        skip_format_expr: bool,
    ) -> Result<Vec<DcDefn>> {
        let sh_name = sh(DC_CANONICAL_NAME);
        let sh_fmt_desc = sh(DC_DATA_FORMAT_DESCRIPTION);
        let sh_ext = sh(DC_FILE_EXTENSION);
        let sh_var_aspect = sh(DC_FORMAT_VARIATION_ASPECT);
        let sh_var_nick = sh(DC_DC_FORMAT_VARIATION_NICKNAME);
        let sh_def_variant = sh(DC_DEFAULT_FORMAT_VARIANT);
        let sh_ctb = sh(DC_COLLECTIVE_TOOLBOX);
        let sh_supp_level = sh(DC_IMPLEMENTATION_SUPPORT_LEVEL);

        let mut support_by_cap_and_fmt: HashMap<
            (DcShorthand, DcShorthand),
            i8,
        > = HashMap::new();
        for cap_dc in [
            DC_GENERAL_FORMAT_IMPORT_SUPPORT,
            DC_DC_FORMAT_IMPORT_SUPPORT,
            DC_GENERAL_FORMAT_EXPORT_SUPPORT,
            DC_DC_FORMAT_EXPORT_SUPPORT,
            DC_GENERAL_FORMAT_TEST_COVERAGE,
            DC_DC_FORMAT_TEST_COVERAGE,
        ] {
            let cap_sh = sh(cap_dc);
            for entry in self.get_multi_properties(sh_ctb, cap_sh) {
                if let Some(level_tok) = self.get_single_property(
                    DcShorthand::Long(entry.has_a_id),
                    sh_supp_level,
                ) {
                    if let Some(level) = dc_to_support_level(level_tok) {
                        support_by_cap_and_fmt
                            .insert((cap_sh, entry.value), level);
                    }
                }
            }
        }

        let mut subjects: Vec<DcShorthand> = self
            .active_single_props
            .keys()
            .filter_map(|&(subj, prop)| {
                if prop == sh_name && matches!(subj, DcShorthand::Format(_)) {
                    Some(subj)
                } else {
                    None
                }
            })
            .collect();
        subjects.sort_by_key(|s| {
            // Reason for fallback: Format shorthands always have valid global IDs.
            s.to_global_id().unwrap_or(0)
        });
        subjects.dedup();

        let mut defns = Vec::with_capacity(subjects.len());
        for subj in subjects {
            let common =
                self.reconstruct_common_subject_defn(subj, skip_format_expr)?;
            let short_id = match subj {
                DcShorthand::Format(sid) => usize::try_from(sid).ok(),
                _ => None,
            };

            let aliases =
                self.get_multi_property_strings(subj, sh(DC_NICKNAME));
            let title = self
                .get_multi_property_strings(subj, sh(DC_FORMAL_ALIAS))
                .into_iter()
                .next();

            let format_spec = if skip_format_expr {
                None
            } else if let Some(DcShorthand::Long(expr_node_id)) =
                self.get_single_property(subj, sh_fmt_desc)
            {
                Some(self.decode_format_expr_node(expr_node_id)?)
            } else {
                None
            };

            let ext_items: Vec<String> = self
                .get_multi_properties(subj, sh_ext)
                .iter()
                .filter_map(|e| {
                    if let Some(s) = self.get_string(e.value) {
                        Some(s.to_string())
                    } else if let DcShorthand::Long(pat_id) = e.value {
                        self.decode_pattern_node(pat_id).ok().and_then(|r| {
                            format_extension_regex_pattern(&r.pattern)
                        })
                    } else {
                        None
                    }
                })
                .collect();
            let extensions =
                (!ext_items.is_empty()).then(|| ext_items.join(", "));
            let mime =
                self.get_joined_multi_property_strings(subj, sh(DC_MEDIA_TYPE));
            let uti = self.get_joined_multi_property_strings(
                subj,
                sh(DC_UNIFORM_TYPE_IDENTIFIER),
            );
            let apple_type = self
                .get_joined_multi_property_strings(subj, sh(DC_APPLE_OS_TYPE));
            let nicknames = (!aliases.is_empty()).then(|| aliases.join(", "));

            let format_support_pair =
                |gen_dc: DcChar, dc_dc: DcChar| -> Option<String> {
                    // Reason for fallback: unannotated capability defaults to support level 0.
                    let gen_lvl = support_by_cap_and_fmt
                        .get(&(sh(gen_dc), subj))
                        .copied()
                        .unwrap_or(0);
                    // Reason for fallback: unannotated capability defaults to support level 0.
                    let dc_lvl = support_by_cap_and_fmt
                        .get(&(sh(dc_dc), subj))
                        .copied()
                        .unwrap_or(0);
                    if gen_lvl == 0 && dc_lvl == 0 {
                        None
                    } else {
                        Some(format!("{gen_lvl} {dc_lvl}"))
                    }
                };
            let import_support = format_support_pair(
                DC_GENERAL_FORMAT_IMPORT_SUPPORT,
                DC_DC_FORMAT_IMPORT_SUPPORT,
            );
            let export_support = format_support_pair(
                DC_GENERAL_FORMAT_EXPORT_SUPPORT,
                DC_DC_FORMAT_EXPORT_SUPPORT,
            );
            let tests = format_support_pair(
                DC_GENERAL_FORMAT_TEST_COVERAGE,
                DC_DC_FORMAT_TEST_COVERAGE,
            );

            let mut varies = Vec::new();
            let mut variant_type_items = Vec::new();
            let vary_as = self
                .get_single_property_string(subj, sh_var_nick)
                .map(str::to_string);
            for entry in self.get_multi_properties(subj, sh_var_aspect) {
                if let DcShorthand::Format(_) = entry.value {
                    if let Some(nick) = self
                        .get_single_property_string(entry.value, sh_var_nick)
                    {
                        let v_script = format!(".Formats:v:{nick}");
                        let direct_script = format!(".Formats:{nick}");
                        if self
                            .seed_entity_ids
                            .contains_key(&SeedEntityKey::Script(v_script))
                            || self.seed_entity_ids.contains_key(
                                &SeedEntityKey::Script(direct_script),
                            )
                        {
                            variant_type_items.push(nick.to_string());
                        } else {
                            varies.push(entry.value);
                        }
                    } else {
                        varies.push(entry.value);
                    }
                }
            }
            let variant_types = (!variant_type_items.is_empty())
                .then(|| variant_type_items.join(", "));

            let default_line_ending =
                match self.get_single_property(subj, sh_def_variant) {
                    Some(tok) if tok == sh(DC_LINE_ENDING_LF) => {
                        Some("lf".to_string())
                    }
                    Some(tok) if tok == sh(DC_LINE_ENDING_CR) => {
                        Some("cr".to_string())
                    }
                    Some(tok) if tok == sh(DC_LINE_ENDING_CR_LF) => {
                        Some("crlf".to_string())
                    }
                    Some(tok) if tok == sh(DC_LINE_ENDING_LF_CR) => {
                        Some("lfcr".to_string())
                    }
                    Some(tok) if tok == sh(DC_LINE_ENDING_RS) => {
                        Some("rs".to_string())
                    }
                    Some(tok) if tok == sh(DC_LINE_ENDING_NL) => {
                        Some("nl".to_string())
                    }
                    _ => None,
                };

            let fmt_implies =
                (!common.implies.is_empty()).then(|| common.implies.join(", "));
            let fmt_based_on = (!common.based_on.is_empty())
                .then(|| common.based_on.join(", "));

            let format_details = FormatDetails {
                implies: fmt_implies,
                based_on: fmt_based_on,
                chain: None,
                format_spec,
                extensions,
                mime,
                uti,
                apple_type,
                nicknames,
                import_support,
                export_support,
                tests,
                variant_types,
                title: title.clone(),
                default_line_ending,
                vary_as,
                varies,
            };

            let source_file = format!("{}.csv", common.category);
            defns.push(DcDefn {
                dc_id: common.dc_id,
                short_id,
                ident: common.ident,
                stable_ident: common.stable_ident,
                title,
                name: common.name,
                category: common.category,
                combining_class: 0,
                bidi_class: BidiClass::BN,
                casing_partner: None,
                general_category: GeneralCategory::NonUnicodeControl,
                script: common.script,
                is_deprecated: common.is_deprecated,
                is_deterministic: common.is_deterministic,
                decompositions: common.decompositions,
                aliases,
                formal_aliases: Vec::new(),
                cross_references: common.cross_references,
                annotations: common.annotations,
                implies: common.implies,
                based_on: common.based_on,
                os_associations: common.os_associations,
                magic_names: common.magic_names,
                syntax: common.syntax,
                closes: common.closes,
                description: common.description,
                format: Some(format_details),
                source_file,
                line_number: 0,
            });
        }

        Ok(defns)
    }

    /// Reconstructs all active named syntax constructs (`SeedEntityKey::NamedConstruct`)
    /// that define a `Dc 594` (`Syntax rule`) in the seed graph, ordered by ascending
    /// entity node ID.
    pub fn reconstruct_named_types(
        &self,
    ) -> Result<Vec<ReconstructedNamedType>> {
        let sh_desc = sh(DC_DESCRIPTION);
        let mut constructs: Vec<(u128, String)> = self
            .seed_entity_ids
            .iter()
            .filter_map(|(key, &seed_id)| match key {
                SeedEntityKey::NamedConstruct(name) => {
                    Some((seed_id, name.clone()))
                }
                _ => None,
            })
            .collect();
        constructs.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

        let mut out = Vec::with_capacity(constructs.len());
        for (seed_id, name) in constructs {
            let subj = DcShorthand::Long(seed_id);
            let Some(syntax) = self.decode_syntax_rule_for_subject(subj)?
            else {
                continue;
            };
            // Reason for fallback: named constructs without an explicit Dc 573 description default to empty string.
            let description = self
                .get_single_property_string(subj, sh_desc)
                .unwrap_or_default()
                .to_string();
            out.push(ReconstructedNamedType {
                seed_id,
                name,
                syntax,
                description,
            });
        }
        Ok(out)
    }

    /// Decodes a `FormatExpr` value node by its `node_id`.
    pub fn decode_format_expr_node(&self, node_id: u128) -> Result<FormatExpr> {
        let node = self.get_active_node(node_id).with_context(|| {
            format!("FormatExpr value node l{node_id} not found or inactive in seed graph")
        })?;
        let sh_var_nick = sh(DC_DC_FORMAT_VARIATION_NICKNAME);
        let sh_begin_param = sh(DC_BEGIN_PARAMETER);
        let mut dc_tokens = Vec::with_capacity(node.tokens.len());
        let mut prev_tok = None;
        for &tok in &node.tokens {
            if prev_tok == Some(sh_begin_param) {
                if let Some(nick) =
                    self.get_single_property_string(tok, sh_var_nick)
                {
                    dc_tokens.push(DcToken::NamedType(nick.to_string()));
                    prev_tok = Some(tok);
                    continue;
                }
            }
            if let DcShorthand::Long(id) = tok {
                if let Some(SeedEntityKey::NamedConstruct(name)) =
                    self.get_seed_entity(id)
                {
                    dc_tokens.push(DcToken::NamedType(name.clone()));
                } else if let Some(int_val) = self.get_integer(tok) {
                    dc_tokens.push(DcToken::NamedType(int_val.to_string()));
                } else if let Some(str_val) = self.get_string(tok) {
                    dc_tokens.push(DcToken::NamedType(str_val.to_string()));
                } else {
                    dc_tokens.push(DcToken::Dc(tok));
                }
            } else {
                dc_tokens.push(DcToken::Dc(tok));
            }
            prev_tok = Some(tok);
        }
        decode_dc_stream(&dc_tokens).with_context(|| {
            format!("Failed to decode FormatExpr tokens in node l{node_id}")
        })
    }

    fn node_starts_format_expr(tokens: &[DcShorthand]) -> bool {
        let is_format_op = |tok: DcShorthand| -> bool {
            tok == sh(DC_TYPE_UNION)
                || tok == sh(DC_TYPE_TRANSFORMATION)
                || tok == sh(DC_TYPE_CONVERSION)
                || tok == sh(DC_TYPE_TRANSMUTATION)
                || tok == sh(DC_TYPE_INTERSECTION)
                || tok == sh(DC_FORMAT_PARAM_APPLICATION)
        };
        tokens.first().is_some_and(|&t| {
            is_format_op(t)
                || (t == sh(DC_BEGIN_ASSOCIATIVITY_GROUP)
                    && tokens.get(1).copied().is_some_and(is_format_op))
        })
    }

    fn decode_decomposition_payload(
        &self,
        val_tok: DcShorthand,
        skip_format_expr: bool,
    ) -> Option<String> {
        if let Some(s) = self.get_string(val_tok) {
            if skip_format_expr {
                if s.trim_start().starts_with('(') {
                    return None;
                }
                if !s
                    .split_whitespace()
                    .all(|tok| DcShorthand::parse(tok).is_ok())
                {
                    let u_tokens: Vec<String> = s
                        .chars()
                        .map(|ch| {
                            DcShorthand::Unicode(u32::from(ch)).to_string()
                        })
                        .collect();
                    return Some(u_tokens.join(" "));
                }
            }
            return Some(s.to_string());
        }
        if let DcShorthand::Long(node_id) = val_tok {
            if let Some(node) = self.get_active_node(node_id) {
                if Self::node_starts_format_expr(&node.tokens) {
                    if skip_format_expr {
                        return None;
                    }
                    if let Ok(expr) = self.decode_format_expr_node(node_id) {
                        return Some(crate::format_spec::format_expr(&expr));
                    }
                }
                let expanded = self.expand_interned_string_nodes(&node.tokens);
                let parts: Vec<String> =
                    expanded.iter().map(ToString::to_string).collect();
                return Some(parts.join(" "));
            }
        }
        Some(val_tok.to_string())
    }

    fn decode_relation_target_string(
        &self,
        obj: DcShorthand,
        skip_format_expr: bool,
    ) -> Option<String> {
        if let Some(s) = self.get_string(obj) {
            return Some(s.to_string());
        }
        if let DcShorthand::Long(node_id) = obj {
            if let Some(node) = self.get_active_node(node_id)
                && Self::node_starts_format_expr(&node.tokens)
            {
                if skip_format_expr {
                    return None;
                }
                if let Ok(expr) = self.decode_format_expr_node(node_id) {
                    return Some(crate::format_spec::format_expr(&expr));
                }
            }
            if skip_format_expr {
                return None;
            }
            if let Ok(rule) = self.decode_pattern_node(node_id) {
                return Some(rule.pattern.format_dsl());
            }
        }
        Some(obj.to_string())
    }
}

fn dc_to_support_level(shorthand: DcShorthand) -> Option<i8> {
    if shorthand == sh(DC_SUPPORT_NOT_APPLICABLE) {
        Some(-1)
    } else if shorthand == sh(DC_SUPPORT_WORK_IN_PROGRESS) {
        Some(1)
    } else if shorthand == sh(DC_SUPPORT_PARTIAL) {
        Some(2)
    } else if shorthand == sh(DC_SUPPORT_COMPLETE) {
        Some(3)
    } else if shorthand == sh(DC_SUPPORT_LOSSLESS_ROUNDTRIP) {
        Some(4)
    } else if shorthand == sh(DC_SUPPORT_LOSSLESS_STRICT_VALIDATION) {
        Some(5)
    } else {
        None
    }
}

fn category_for_dc_subject(subj: DcShorthand, script: &str) -> String {
    if matches!(subj, DcShorthand::Unicode(_)) {
        return "unicode-clarifications".to_string();
    }
    if let Some(fmt_cat) = script
        .strip_prefix(".Formats:")
        .or_else(|| script.strip_prefix("Formats:"))
    {
        let cat_trimmed = fmt_cat.trim();
        if cat_trimmed.starts_with("format_") {
            return cat_trimmed.to_string();
        }
        return format!("format_{cat_trimmed}");
    }
    if script == ".Semantic" || script.starts_with(".Semantic:") {
        return "semantic".to_string();
    }
    if script == ".EM" || script.starts_with(".EM ") {
        return "em".to_string();
    }
    // Historical snapshot pins use legacy `.EL*` script names mapped to `el.csv`.
    if script == ".EL" || script.starts_with(".EL ") {
        return "el".to_string();
    }
    if script == ".DCE" || script.starts_with(".DCE ") {
        return "dce".to_string();
    }
    if script == ".WASM" || script.starts_with(".WASM ") {
        return "wasm".to_string();
    }
    let static_cat = match script {
        ".Colors" => "colors",
        ".Controls" => "controls",
        ".Encapsulation" => "encapsulation",
        ".Financial" => "financial",
        "Latin" => "latin",
        ".Mathematics" => "mathematics",
        ".Miscellaneous" => "miscellaneous",
        ".Noncharacters" => "noncharacters",
        ".Punctuation" => "punctuation",
        ".Styling" => "styling",
        ".Symbols" | ".Emoji" => "symbols",
        ".Variant selectors" => "variant_selectors",
        _ => "controls",
    };
    static_cat.to_string()
}
