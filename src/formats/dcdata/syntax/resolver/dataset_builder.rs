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

//! `DatasetRuleResolver` construction, multi-character equivalence closure, framing tables, and script bitmap indexing.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;
use crate::syntax::ast;

/// In-memory resolver caching syntax rules, named types, and script mappings.
#[derive(Debug, Clone, Default)]
pub struct DatasetRuleResolver {
    pub(crate) seed_graph:
        Option<std::sync::Arc<crate::seed_graph::SeedGraphIndex>>,
    pub(crate) rules: HashMap<CharTarget, DcSyntaxRule>,
    pub(crate) named_types: HashMap<String, SyntaxPattern>,
    pub(crate) script_chars: HashMap<String, std::sync::Arc<HashSet<u128>>>,
    pub(crate) all_script_tokens: HashSet<u128>,
    pub(crate) script_query_index:
        HashMap<String, std::sync::Arc<HashSet<u128>>>,
    pub(crate) closing_delimiters: HashMap<u128, CharTarget>,
    pub(crate) opener_to_closer: HashMap<CharTarget, u128>,
    pub(crate) deprecated_targets: HashMap<CharTarget, Option<CharTarget>>,
    pub(crate) container_headers: HashMap<CharTarget, Vec<SyntaxElement>>,
    pub(crate) trailing_after_closer: HashMap<CharTarget, Vec<SyntaxElement>>,
    pub(crate) infix_rules:
        HashMap<u128, (Vec<SyntaxElement>, Vec<SyntaxElement>)>,
    pub(crate) named_type_starters: HashMap<String, StarterSet>,
    pub(crate) semantic_equivalents: HashMap<u128, HashSet<u128>>,
    pub(crate) opaque_containers: HashSet<u128>,
    pub(crate) canonical_map: HashMap<u128, u128>,
    pub(crate) non_identity_canonical_bounds: Option<(u128, u128)>,
    pub(crate) short_dc_non_identity_canonical_bits: [[u64; 32]; 2],
    pub(crate) semantic_equiv_key_bounds: Option<(u128, u128)>,
    pub(crate) unicode_text_mappings: HashMap<u128, (String, bool)>,
    pub(crate) unicode_to_short_dc_by_first_cp:
        HashMap<u128, Vec<(Vec<u128>, u128)>>,
    pub(crate) subtypes: HashMap<u128, HashSet<u128>>,
    pub(crate) framing_shapes: HashMap<u128, FramingShape>,
    pub(crate) special_wrapper_tokens: HashSet<u128>,
    pub(crate) splice_trigger_tokens: HashSet<u128>,
    pub(crate) has_built_splice_triggers: bool,
    pub(crate) excluded_atom_dc_tokens: HashSet<u128>,
    pub(crate) type_tokens: HashSet<u128>,
    pub(crate) evaluable_expression_starters: HashSet<u128>,
}

impl DatasetRuleResolver {
    /// Creates an empty resolver instance.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Binds a [`crate::seed_graph::SeedGraphIndex`] snapshot to this resolver.
    pub fn set_seed_graph(
        &mut self,
        seed_graph: std::sync::Arc<crate::seed_graph::SeedGraphIndex>,
    ) {
        self.seed_graph = Some(seed_graph);
        self.populate_seed_graph_splice_triggers();
    }

    pub(super) fn is_wasm_routine_splice_candidate(&self, token: u128) -> bool {
        if self.token_fills_role(token, DcRole::LangSay) {
            return true;
        }
        let canon = self.canonical_token(token);
        if canon == crate::dc::DC_DC_DOCUMENT_EXECUTION_KERNEL.to_u128()
            || canon == crate::dc::DC_COLLECTIVE_TOOLBOX_WORKSPACE.to_u128()
        {
            return false;
        }
        for role in [
            DcRole::BeginLiteral,
            DcRole::LangAssign,
            DcRole::ReferenceBoundValue,
            DcRole::EnterIdentifierScope,
            DcRole::DistributeStatementOverEach,
            DcRole::ForEach,
            DcRole::ReferenceNamedObject,
            DcRole::RoutineInvocation,
            DcRole::HasA,
            DcRole::IsEqualTo,
            DcRole::HasValue,
            DcRole::EvaluateValueAsAtom,
            DcRole::QuoteFollowingDcAsAtom,
        ] {
            if self.token_fills_role(token, role) {
                return false;
            }
        }
        if self.closing_delimiters.contains_key(&token)
            || self.closing_delimiters.contains_key(&canon)
        {
            return false;
        }
        if let Some(target) = CharTarget::from_u128(token)
            && self.opener_to_closer.contains_key(&target)
        {
            return false;
        }
        if let Some(target) = CharTarget::from_u128(canon)
            && self.opener_to_closer.contains_key(&target)
        {
            return false;
        }
        true
    }

    fn populate_seed_graph_splice_triggers(&mut self) {
        use ctb_storage_minimal::shorthand::DcShorthand;

        self.splice_trigger_tokens.clear();
        let base_triggers = [
            crate::dc::DC_LANG_SAY.to_u128(),
            crate::dc::DC_RESOLVE_TO_PIN.to_u128(),
            crate::dc::DC_CONVERT_DC_STRING_TO_WASM.to_u128(),
        ];
        for base in base_triggers {
            self.splice_trigger_tokens.insert(base);
            let canon = self.canonical_token(base);
            self.splice_trigger_tokens.insert(canon);
            if let Some(equivs) = self.semantic_equivalents.get(&base) {
                self.splice_trigger_tokens.extend(equivs.iter().copied());
            }
            if let Some(equivs) = self.semantic_equivalents.get(&canon) {
                self.splice_trigger_tokens.extend(equivs.iter().copied());
            }
        }
        if let Some(sg) = self.seed_graph.as_deref() {
            let mut wasm_triggers = Vec::new();
            for &(subj, prop, _) in sg.active_multi_props().keys() {
                if matches!(prop, DcShorthand::Short(611 | 571 | 614))
                    && sg.get_wasm_definition_tokens(subj).is_some()
                    && let Ok(gid) = subj.to_global_id()
                    && self.is_wasm_routine_splice_candidate(gid)
                {
                    wasm_triggers.push(gid);
                }
            }
            for &(subj, prop) in sg.active_single_props().keys() {
                if prop == DcShorthand::Short(594)
                    && sg.get_wasm_definition_tokens(subj).is_some()
                    && let Ok(gid) = subj.to_global_id()
                    && self.is_wasm_routine_splice_candidate(gid)
                {
                    wasm_triggers.push(gid);
                }
            }
            for tok in wasm_triggers {
                self.splice_trigger_tokens.insert(tok);
                let canon = self.canonical_token(tok);
                self.splice_trigger_tokens.insert(canon);
                if let Some(equivs) = self.semantic_equivalents.get(&canon) {
                    self.splice_trigger_tokens.extend(equivs.iter().copied());
                }
                if let Some(equivs) = self.semantic_equivalents.get(&tok) {
                    self.splice_trigger_tokens.extend(equivs.iter().copied());
                }
            }
        }
        for (&alias, &canon) in &self.canonical_map {
            if self.splice_trigger_tokens.contains(&canon) {
                self.splice_trigger_tokens.insert(alias);
            }
        }
        self.has_built_splice_triggers = true;
    }

    pub(crate) fn build_unicode_text_mappings(
        &mut self,
        decompositions: &[(u128, Vec<u128>, bool)],
    ) {
        loop {
            let mut changed = false;
            for (source, targets, approximate) in decompositions {
                if self
                    .unicode_text_mappings
                    .get(source)
                    .is_some_and(|(_, lossy)| !lossy)
                {
                    continue;
                }
                let mut text = String::new();
                let mut lossy = *approximate;
                let mut resolved = true;
                for &target in targets {
                    let canonical = self.canonical_token(target);
                    if let Ok(codepoint) = u32::try_from(canonical)
                        && let Some(ch) = char::from_u32(codepoint)
                    {
                        text.push(ch);
                    } else if let Some((mapped, target_lossy)) =
                        self.unicode_text_mappings.get(&target)
                    {
                        text.push_str(mapped);
                        lossy |= target_lossy;
                    } else {
                        resolved = false;
                        break;
                    }
                }
                if resolved
                    && (!lossy
                        || !self.unicode_text_mappings.contains_key(source))
                {
                    self.unicode_text_mappings.insert(*source, (text, lossy));
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        self.unicode_to_short_dc_by_first_cp.clear();
        for short_id in 0..MAX_ASSIGNED_SHORT_DC_EXCLUSIVE {
            let gid = DcChar::from_short(short_id).to_u128();
            if let Some((text, false)) = self.unicode_text_mappings.get(&gid) {
                let codepoints: Vec<u128> =
                    text.chars().map(|c| u128::from(u32::from(c))).collect();
                if let Some(&first_cp) = codepoints.first() {
                    self.unicode_to_short_dc_by_first_cp
                        .entry(first_cp)
                        .or_default()
                        .push((codepoints, gid));
                }
            }
        }
        for candidates in self.unicode_to_short_dc_by_first_cp.values_mut() {
            candidates.sort_by(|a, b| {
                b.0.len().cmp(&a.0.len()).then_with(|| a.1.cmp(&b.1))
            });
        }
    }

    /// Registers a direct subtype relationship (`sub_token` is a subtype of `super_token`).
    pub fn add_subtype(&mut self, sub_token: u128, super_token: u128) {
        self.subtypes
            .entry(sub_token)
            .or_default()
            .insert(super_token);
    }

    /// Registers a syntax rule for a character target.
    pub fn add_rule(&mut self, target: CharTarget, rule: DcSyntaxRule) {
        self.rules.insert(target, rule);
    }

    /// Registers a pattern definition for a named type.
    pub fn add_named_type(&mut self, name: String, pattern: SyntaxPattern) {
        self.named_types.insert(name, pattern);
    }

    /// Registers a character token under a script name.
    pub fn add_script_char(&mut self, script: String, token: u128) {
        self.all_script_tokens.insert(token);
        self.script_query_index.clear();
        std::sync::Arc::make_mut(self.script_chars.entry(script).or_default())
            .insert(token);
    }

    pub(crate) fn record_canonical_mapping_fast_index(
        &mut self,
        member: u128,
        canonical: u128,
    ) {
        if member == canonical {
            return;
        }
        self.non_identity_canonical_bounds =
            Some(match self.non_identity_canonical_bounds {
                Some((lo, hi)) => (lo.min(member), hi.max(member)),
                None => (member, member),
            });
        if let Some(short_off) = member.checked_sub(0x0011_0000)
            && let Ok(off_u16) = u16::try_from(short_off)
            && off_u16 < 4096
        {
            let half = usize::from(off_u16.wrapping_shr(11));
            let word = usize::from(off_u16.wrapping_shr(6) & 31);
            let mask = 1u64.wrapping_shl(u32::from(off_u16 & 63));
            if let Some(slot) = self
                .short_dc_non_identity_canonical_bits
                .get_mut(half)
                .and_then(|arr| arr.get_mut(word))
            {
                *slot |= mask;
            }
        }
    }

    pub(crate) fn record_semantic_equiv_key(&mut self, key: u128) {
        self.semantic_equiv_key_bounds =
            Some(match self.semantic_equiv_key_bounds {
                Some((lo, hi)) => (lo.min(key), hi.max(key)),
                None => (key, key),
            });
    }

    pub(crate) fn rebuild_script_index(&mut self) {
        self.all_script_tokens.clear();
        self.script_query_index.clear();
        if self.script_chars.is_empty() {
            return;
        }
        let mut candidate_queries = HashSet::new();
        for (name, set) in &self.script_chars {
            self.all_script_tokens.extend(set.iter().copied());
            candidate_queries.insert(name.clone());
            let clean = name.trim_start_matches('.');
            if !clean.is_empty() {
                candidate_queries.insert(clean.to_owned());
                candidate_queries.insert(format!(".{clean}"));
            }
            if let Some(last_seg) = clean.split(':').next_back()
                && !last_seg.is_empty()
            {
                candidate_queries.insert(last_seg.to_owned());
                candidate_queries.insert(format!("Formats:{last_seg}"));
                candidate_queries.insert(format!(".Formats:{last_seg}"));
            }
            for (byte_idx, ch) in clean.char_indices() {
                if ch == ':'
                    && let Some(prefix) = clean.get(..byte_idx)
                    && !prefix.is_empty()
                {
                    candidate_queries.insert(prefix.to_owned());
                    candidate_queries.insert(format!(".{prefix}"));
                }
            }
            if let Some(rest) = strip_em_or_el(clean) {
                for base in ["EM", ".EM", "EL", ".EL"] {
                    candidate_queries.insert(base.to_owned());
                }
                if !rest.is_empty() {
                    candidate_queries.insert(format!("EM {rest}"));
                    candidate_queries.insert(format!(".EM {rest}"));
                    candidate_queries.insert(format!("EL {rest}"));
                    candidate_queries.insert(format!(".EL {rest}"));
                }
            }
        }
        for query in candidate_queries {
            let mut single_match: Option<&std::sync::Arc<HashSet<u128>>> = None;
            let mut multi_union: Option<HashSet<u128>> = None;
            for (name, set) in &self.script_chars {
                if !script_name_matches_query(name, &query) {
                    continue;
                }
                if let Some(ref mut union_set) = multi_union {
                    union_set.extend(set.iter().copied());
                } else if let Some(first_set) = single_match.take() {
                    let mut union_set = HashSet::with_capacity(
                        first_set.len().saturating_add(set.len()),
                    );
                    union_set.extend(first_set.iter().copied());
                    union_set.extend(set.iter().copied());
                    multi_union = Some(union_set);
                } else {
                    single_match = Some(set);
                }
            }
            if let Some(union_set) = multi_union {
                self.script_query_index
                    .insert(query, std::sync::Arc::new(union_set));
            } else if let Some(shared_set) = single_match {
                self.script_query_index
                    .insert(query, std::sync::Arc::clone(shared_set));
            }
        }
    }

    /// Registers a delimiter token as closing an opener target.
    pub fn register_closing_delimiter(
        &mut self,
        closer_token: u128,
        opener: CharTarget,
    ) {
        self.opener_to_closer.insert(opener.clone(), closer_token);
        self.closing_delimiters.insert(closer_token, opener);
    }

    /// Registers a semantic equivalence mapping `alias_token` to `canonical_token`.
    pub fn register_equivalence(
        &mut self,
        alias_token: u128,
        canonical_token: u128,
    ) {
        self.has_built_splice_triggers = false;
        self.canonical_map.insert(alias_token, canonical_token);
        self.record_canonical_mapping_fast_index(alias_token, canonical_token);
        let canon_entry = *self
            .canonical_map
            .entry(canonical_token)
            .or_insert(canonical_token);
        self.record_canonical_mapping_fast_index(canonical_token, canon_entry);
        // Reason for fallback: when canonical_token has no prior equivalence group, initialize a singleton set containing canonical_token.
        let mut group = self
            .semantic_equivalents
            .get(&canonical_token)
            .cloned()
            .unwrap_or_else(|| HashSet::from([canonical_token]));
        group.insert(alias_token);
        for &member in &group {
            self.record_semantic_equiv_key(member);
            self.semantic_equivalents.insert(member, group.clone());
        }
    }

    /// Registers a deprecated target and its optional preferred replacement.
    pub fn register_deprecated(
        &mut self,
        target: CharTarget,
        preferred: Option<CharTarget>,
    ) {
        self.deprecated_targets.insert(target, preferred);
    }

    fn collect_pattern_starters(
        &self,
        pattern: &SyntaxPattern,
        self_dc: Option<u128>,
        out: &mut StarterSet,
        visited_rules: &mut HashSet<CharTarget>,
        visited_named: &mut HashSet<String>,
    ) {
        match pattern {
            SyntaxPattern::Alternation(branches) => {
                for branch in branches {
                    self.collect_pattern_starters(
                        branch,
                        self_dc,
                        out,
                        visited_rules,
                        visited_named,
                    );
                }
            }
            SyntaxPattern::Sequence(elements) => {
                for elem in elements {
                    self.collect_term_starters(
                        &elem.term,
                        self_dc,
                        out,
                        visited_rules,
                        visited_named,
                    );
                    if !elem.quantifier.allows_zero() {
                        break;
                    }
                }
            }
        }
    }

    fn collect_term_starters(
        &self,
        term: &SyntaxTerm,
        self_dc: Option<u128>,
        out: &mut StarterSet,
        visited_rules: &mut HashSet<CharTarget>,
        visited_named: &mut HashSet<String>,
    ) {
        match term {
            SyntaxTerm::SelfChar => {
                if let Some(tok) = self_dc {
                    out.exact_tokens.insert(tok);
                }
            }
            SyntaxTerm::CharRef(target) => {
                out.exact_tokens.insert(target.to_u128());
            }
            SyntaxTerm::CharSet {
                negated: false,
                members,
            } => {
                for member in members {
                    out.exact_tokens.insert(member.to_u128());
                }
            }
            SyntaxTerm::CharSet { negated: true, .. } => {}
            SyntaxTerm::CharRange { start, end } => {
                out.ranges.push((start.to_u128(), end.to_u128()));
            }
            SyntaxTerm::Group(nested) => {
                self.collect_pattern_starters(
                    nested,
                    self_dc,
                    out,
                    visited_rules,
                    visited_named,
                );
            }
            SyntaxTerm::RuleRef { target } => {
                if matches!(target, CharTarget::Format(_)) {
                    out.exact_tokens.insert(target.to_u128());
                }
                if visited_rules.insert(target.clone()) {
                    if let Some(rule) = self.rules.get(target) {
                        self.collect_pattern_starters(
                            &rule.pattern,
                            Some(target.to_u128()),
                            out,
                            visited_rules,
                            visited_named,
                        );
                    }
                    visited_rules.remove(target);
                }
            }
            SyntaxTerm::NamedConstruct { name, subtype, .. } => {
                if name == "script" {
                    if let Some(sub) = subtype
                        .as_ref()
                        .and_then(SubtypeConstraint::as_target_str)
                    {
                        out.scripts.push(sub.to_string());
                    }
                    return;
                }
                if name == "format" && subtype.is_some() {
                    if let Some(sub) = subtype
                        .as_ref()
                        .and_then(SubtypeConstraint::as_target_str)
                    {
                        out.scripts.push(format!("Formats:{sub}"));
                        out.scripts.push(sub.to_string());
                    }
                } else if name == "format" && subtype.is_none() {
                    out.scripts.push("Formats".to_string());
                    out.ranges.push((
                        ctb_storage_minimal::global_graph_layout::FORMAT_REGION_START,
                        ctb_storage_minimal::global_graph_layout::FORMAT_REGION_END,
                    ));
                }
                if name == "type" && subtype.is_none() {
                    out.scripts.push(".EM Types".to_string());
                    out.scripts.push(".EL Types".to_string());
                    out.exact_tokens.insert(DC_FILE_PATH_DELIMITER.to_u128());
                    for (target, rule) in &self.rules {
                        if pattern_is_pure_type_constructor(&rule.pattern) {
                            out.exact_tokens.insert(target.to_u128());
                        }
                    }
                }
                if name == "value" {
                    out.exact_tokens
                        .insert(DC_EQUIVALENT_REPRESENTATIONS.to_u128());
                    out.exact_tokens.insert(
                        DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS.to_u128(),
                    );
                    out.exact_tokens.insert(DC_OPTIONAL_PRESENT.to_u128());
                    out.exact_tokens.insert(DC_OPTIONAL_ABSENT.to_u128());
                }
                if visited_named.insert(name.clone()) {
                    if let Some(pat) =
                        self.resolve_named_type_with_arg(name, subtype.as_ref())
                    {
                        self.collect_pattern_starters(
                            &pat,
                            self_dc,
                            out,
                            visited_rules,
                            visited_named,
                        );
                    }
                    visited_named.remove(name);
                }
            }
        }
    }

    pub(super) fn precompute_derived_tables(&mut self) {
        // 1. Container headers, trailing elements after container closers, and opaque containers
        let opener_closers: Vec<(CharTarget, u128)> = self
            .opener_to_closer
            .iter()
            .map(|(k, &v)| (k.clone(), v))
            .collect();
        for (opener, closer_tok) in opener_closers {
            if let Some(rule) = self.rules.get(&opener) {
                let header = extract_container_header_elements(
                    &rule.pattern,
                    closer_tok,
                );
                if !header.is_empty() {
                    self.container_headers.insert(opener.clone(), header);
                }
                let trailing =
                    extract_trailing_after_closer(&rule.pattern, closer_tok);
                if !trailing.is_empty() {
                    self.trailing_after_closer.insert(opener.clone(), trailing);
                }
                if pattern_is_opaque_container(&rule.pattern, closer_tok) {
                    self.opaque_containers.insert(opener.to_u128());
                }
            } else if !self.matches_script(".Styling", opener.to_u128()) {
                self.opaque_containers.insert(opener.to_u128());
            }
        }
        for lexical_name in ["identifier", "string", "number", "data"] {
            if let Some(SyntaxPattern::Sequence(elems)) =
                self.named_types.get(lexical_name)
                && let Some(SyntaxElement {
                    term: SyntaxTerm::RuleRef { target },
                    ..
                }) = elems.first()
            {
                self.opaque_containers.insert(target.to_u128());
            }
        }

        // 2. Infix operator rules where `~` is preceded by a left-hand construct
        for (target, rule) in &self.rules {
            let tok = target.to_u128();
            if self.closing_delimiters.contains_key(&tok) {
                continue;
            }
            if let SyntaxPattern::Sequence(elements) = &rule.pattern {
                if let Some(self_idx) = elements
                    .iter()
                    .position(|el| matches!(el.term, SyntaxTerm::SelfChar))
                {
                    if self_idx > 0
                        && self_idx.saturating_add(1) < elements.len()
                    {
                        if let (Some(lhs), Some(rhs)) = (
                            elements.get(..self_idx),
                            elements.get(self_idx.saturating_add(1)..),
                        ) {
                            self.infix_rules
                                .insert(tok, (lhs.to_vec(), rhs.to_vec()));
                        }
                    }
                }
            }
        }

        // 3. Starter sets for all named constructs in README-named-types.csv
        let names: Vec<String> = self.named_types.keys().cloned().collect();
        for name in names {
            let mut starters = StarterSet::default();
            let mut visited_rules = HashSet::new();
            let mut visited_named = HashSet::new();
            let term = SyntaxTerm::NamedConstruct {
                name: name.clone(),
                subtype: None,
                capture_var: None,
            };
            self.collect_term_starters(
                &term,
                None,
                &mut starters,
                &mut visited_rules,
                &mut visited_named,
            );
            self.named_type_starters.insert(name, starters);
        }

        self.rebuild_framing_and_wrapper_tables();
    }

    /// Rebuilds the cached framing-shape and special-wrapper lookup tables
    /// from the currently registered rules, delimiters, and equivalences.
    pub fn rebuild_framing_and_wrapper_tables(&mut self) {
        self.rebuild_script_index();
        self.framing_shapes.clear();
        self.special_wrapper_tokens.clear();
        self.splice_trigger_tokens.clear();
        self.has_built_splice_triggers = false;
        self.excluded_atom_dc_tokens.clear();
        self.type_tokens.clear();
        self.evaluable_expression_starters.clear();

        let mut candidate_targets: HashSet<CharTarget> =
            self.rules.keys().cloned().collect();
        candidate_targets.extend(self.opener_to_closer.keys().cloned());
        for &closer_tok in self.closing_delimiters.keys() {
            if let Some(target) = CharTarget::from_u128(closer_tok) {
                candidate_targets.insert(target);
            }
        }
        for &alias_tok in self.canonical_map.keys() {
            if let Some(target) = CharTarget::from_u128(alias_tok) {
                candidate_targets.insert(target);
            }
        }

        for target in candidate_targets {
            let tok = target.to_u128();
            let closer = self.opener_to_closer.get(&target).copied();
            let has_trailing = self
                .trailing_after_closer
                .get(&target)
                .is_some_and(|t| !t.is_empty());
            let closing_opener = self.closing_delimiters.get(&tok).cloned();
            let rule = self.rules.get(&target);
            if let Some(shape) = classify_rule_framing_shape_with(
                &target,
                rule,
                closer,
                has_trailing,
                closing_opener,
                |o| self.opener_to_closer.get(o).copied(),
                |t| self.rules.get(t).is_some_and(is_unary_prefix_rule),
            ) {
                if shape != FramingShape::Atom {
                    self.framing_shapes.insert(tok, shape);
                }
            }
        }

        let base_wrappers = [
            DC_OPTIONAL_PRESENT.to_u128(),
            DC_OPTIONAL_ABSENT.to_u128(),
            DC_EQUIVALENT_REPRESENTATIONS.to_u128(),
            DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS.to_u128(),
        ];
        for base in base_wrappers {
            self.special_wrapper_tokens.insert(base);
            if let Some(equivs) = self.semantic_equivalents.get(&base) {
                self.special_wrapper_tokens.extend(equivs.iter().copied());
            }
        }
        for (&alias, &canon) in &self.canonical_map {
            if self.special_wrapper_tokens.contains(&canon) {
                self.special_wrapper_tokens.insert(alias);
            }
        }

        self.populate_seed_graph_splice_triggers();

        if let Some(pat) = self.named_types.get("atom_dc")
            && let Some(members) = extract_atom_dc_excluded_members(pat)
        {
            for member in members {
                let m_tok = member.to_u128();
                self.excluded_atom_dc_tokens.insert(m_tok);
                let canon = self.canonical_token(m_tok);
                self.excluded_atom_dc_tokens.insert(canon);
                if let Some(equivs) = self.semantic_equivalents.get(&canon) {
                    self.excluded_atom_dc_tokens.extend(equivs.iter().copied());
                }
            }
            for (&alias, &canon) in &self.canonical_map {
                if self.excluded_atom_dc_tokens.contains(&canon) {
                    self.excluded_atom_dc_tokens.insert(alias);
                }
            }
        }

        // 4. Populate graph-derived `type_tokens` and `evaluable_expression_starters`
        for script_name in
            ["Formats", ".EM Types", ".EL Types", ".Semantic:Ontological"]
        {
            if let Some(tokens) = self
                .script_query_index
                .get(script_name)
                .or_else(|| self.script_chars.get(script_name))
            {
                self.type_tokens.extend(tokens.iter().copied());
            }
        }
        if !self.script_chars.is_empty() || !self.rules.is_empty() {
            self.type_tokens.insert(DC_FILE_PATH_DELIMITER.to_u128());
            for (target, rule) in &self.rules {
                if pattern_is_pure_type_constructor(&rule.pattern) {
                    self.type_tokens.insert(target.to_u128());
                } else if !self.opener_to_closer.contains_key(target)
                    && let SyntaxPattern::Sequence(elems) = &rule.pattern
                    && elems
                        .first()
                        .is_some_and(|el| matches!(el.term, SyntaxTerm::SelfChar))
                    && elems.get(1).is_some_and(|el| {
                        el.quantifier == Quantifier::ExactOne
                            && matches!(
                                &el.term,
                                SyntaxTerm::NamedConstruct { name, .. } if name == "type"
                            )
                    })
                {
                    self.type_tokens.insert(target.to_u128());
                }
            }
            let base_type_vec: Vec<u128> =
                self.type_tokens.iter().copied().collect();
            for tok in base_type_vec {
                let canon = self.canonical_token(tok);
                self.type_tokens.insert(canon);
                if let Some(equivs) = self.semantic_equivalents.get(&canon) {
                    self.type_tokens.extend(equivs.iter().copied());
                }
            }
            for (&alias, &canon) in &self.canonical_map {
                if self.type_tokens.contains(&canon) {
                    self.type_tokens.insert(alias);
                }
            }
        }

        for script in [
            ".EM Routines",
            ".EM Builtins",
            ".EL Routines",
            ".EL Builtins",
        ] {
            if let Some(tokens) = self
                .script_query_index
                .get(script)
                .or_else(|| self.script_chars.get(script))
            {
                self.evaluable_expression_starters
                    .extend(tokens.iter().copied());
            }
        }
        for starters in self.named_type_starters.values_mut() {
            for script in &starters.scripts {
                if let Some(tokens) = self
                    .script_query_index
                    .get(script.as_str())
                    .or_else(|| self.script_chars.get(script.as_str()))
                {
                    starters.exact_tokens.extend(tokens.iter().copied());
                }
            }
        }
        if let Some(SyntaxPattern::Alternation(branches)) =
            self.named_types.get("value")
        {
            for branch in branches {
                if let SyntaxPattern::Sequence(elems) = branch
                    && let Some(SyntaxElement {
                        term: SyntaxTerm::RuleRef { target },
                        ..
                    }) = elems.first()
                {
                    self.evaluable_expression_starters.insert(target.to_u128());
                }
            }
        }
        if !self.script_chars.is_empty() || !self.named_types.is_empty() {
            self.evaluable_expression_starters
                .insert(DC_EQUIVALENT_REPRESENTATIONS.to_u128());
            self.evaluable_expression_starters
                .insert(DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS.to_u128());
            let base_eval_vec: Vec<u128> =
                self.evaluable_expression_starters.iter().copied().collect();
            for tok in base_eval_vec {
                let canon = self.canonical_token(tok);
                self.evaluable_expression_starters.insert(canon);
                if let Some(equivs) = self.semantic_equivalents.get(&canon) {
                    self.evaluable_expression_starters
                        .extend(equivs.iter().copied());
                }
            }
            for (&alias, &canon) in &self.canonical_map {
                if self.evaluable_expression_starters.contains(&canon) {
                    self.evaluable_expression_starters.insert(alias);
                }
            }
        }
    }

    /// Builds a resolver directly from a shared runtime `SeedGraphIndex`
    /// (`data/graph/85899_34592.ctbnbdl`) without cloning it.
    pub fn from_seed_graph_arc(
        index: std::sync::Arc<crate::seed_graph::SeedGraphIndex>,
    ) -> Result<Self> {
        crate::seed_graph::SeedGraphIndex::register_arc(&index);
        let dc_defns = index.reconstruct_dc_defns_for_resolver()?;
        let format_defns = index.reconstruct_format_defns_for_resolver()?;
        let named_types = index
            .reconstruct_named_types()?
            .into_iter()
            .map(|nt| (nt.name, nt.syntax.pattern))
            .collect();
        let mut resolver =
            Self::load_from_definitions(&dc_defns, &format_defns, named_types)?;
        resolver.set_seed_graph(index);
        Ok(resolver)
    }

    /// Builds a resolver directly from the runtime `SeedGraphIndex` (`data/graph/85899_34592.ctbnbdl`),
    /// reusing its registered `Arc` when available instead of deep-cloning the graph.
    pub fn from_seed_graph(
        index: &crate::seed_graph::SeedGraphIndex,
    ) -> Result<Self> {
        if let Some(arc) = index.try_upgrade_arc() {
            return Self::from_seed_graph_arc(arc);
        }
        Self::from_seed_graph_arc(std::sync::Arc::new(index.clone()))
    }

    /// Loads a `DatasetRuleResolver` from the process-wide shared `SeedGraphIndex`
    /// (`data/graph/85899_34592.ctbnbdl`).
    pub fn load_from_seed_graph() -> Result<Self> {
        let index = crate::seed_graph::SeedGraphIndex::shared()?;
        Self::from_seed_graph_arc(std::sync::Arc::clone(index))
    }

    /// Loads a `DatasetRuleResolver` reflecting the System-block graph state as of
    /// `most_recent_node_id` (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`).
    pub fn load_at_most_recent(most_recent_node_id: u128) -> Result<Self> {
        let index =
            crate::seed_graph::SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                most_recent_node_id,
            )?;
        Self::from_seed_graph_arc(index)
    }

    pub(crate) fn finalize_equivalences_and_derived_tables(
        &mut self,
        equivalents: &[(u128, CharTarget)],
        explicit_closes_pairs: &[(u128, CharTarget)],
        closes_by_id: &HashMap<
            u128,
            ctb_storage_minimal::shorthand::DcShorthand,
        >,
        non_routine_short_ids: &[u32],
    ) -> Result<()> {
        let mut graph: HashMap<u128, HashSet<u128>> = HashMap::new();
        for (source, target) in equivalents {
            graph.entry(*source).or_default().insert(target.to_u128());
            graph.entry(target.to_u128()).or_default().insert(*source);
        }
        let equiv_sources: HashSet<u128> =
            equivalents.iter().map(|(s, _)| *s).collect();
        let equiv_targets: HashSet<u128> =
            equivalents.iter().map(|(_, t)| t.to_u128()).collect();

        // Find connected equivalence components
        let mut visited = HashSet::new();
        let mut components: Vec<HashSet<u128>> = Vec::new();
        for &node in graph.keys() {
            if visited.contains(&node) {
                continue;
            }
            let mut members = HashSet::new();
            let mut pending = vec![node];
            while let Some(token) = pending.pop() {
                if members.insert(token) {
                    visited.insert(token);
                    if let Some(neighbors) = graph.get(&token) {
                        pending.extend(neighbors);
                    }
                }
            }
            components.push(members);
        }

        for members in &components {
            let is_dep = |token: u128| -> bool {
                CharTarget::from_u128(token)
                    .is_some_and(|ct| self.is_deprecated(&ct))
            };

            let terminal_targets: Vec<u128> = members
                .iter()
                .copied()
                .filter(|m| {
                    equiv_targets.contains(m)
                        && !equiv_sources.contains(m)
                        && !is_dep(*m)
                })
                .collect();
            let non_dep_targets: Vec<u128> = members
                .iter()
                .copied()
                .filter(|m| equiv_targets.contains(m) && !is_dep(*m))
                .collect();
            let non_dep_members: Vec<u128> =
                members.iter().copied().filter(|m| !is_dep(*m)).collect();
            let any_targets: Vec<u128> = members
                .iter()
                .copied()
                .filter(|m| equiv_targets.contains(m))
                .collect();

            let canonical = terminal_targets
                .into_iter()
                .min()
                .or_else(|| non_dep_targets.into_iter().min())
                .or_else(|| non_dep_members.into_iter().min())
                .or_else(|| any_targets.into_iter().min())
                .or_else(|| members.iter().copied().min())
                .context("Equivalence component cannot be empty")?;

            for &member in members {
                self.canonical_map.insert(member, canonical);
                self.record_canonical_mapping_fast_index(member, canonical);
                self.record_semantic_equiv_key(member);
                self.semantic_equivalents.insert(member, members.clone());
            }
        }

        // Validate syntax rule and @closes parity across equivalent tokens
        for (source, target) in equivalents {
            let target_u128 = target.to_u128();

            // 1. Verify syntax rule parity with pattern normalization
            let source_rule = CharTarget::from_u128(*source)
                .and_then(|key| self.rules.get(&key));
            let target_rule = self.rules.get(target);

            let s_self = DcChar::from_u128(*source).to_short_dc();
            let t_self = DcChar::from_u128(target_u128).to_short_dc();

            let s_norm_pattern = source_rule.map(|r| {
                ast::normalize_syntax_pattern(
                    &r.pattern,
                    s_self,
                    &self.canonical_map,
                )
            });
            let t_norm_pattern = target_rule.map(|r| {
                ast::normalize_syntax_pattern(
                    &r.pattern,
                    t_self,
                    &self.canonical_map,
                )
            });
            let s_action = source_rule.map(|r| &r.action);
            let t_action = target_rule.map(|r| &r.action);

            ensure!(
                s_norm_pattern == t_norm_pattern && s_action == t_action,
                "Equivalent tokens {source} and {target:?} have incompatible syntax"
            );

            // 2. Verify @closes parity
            let s_closes = closes_by_id.get(source);
            let t_closes = closes_by_id.get(&target_u128);
            match (s_closes, t_closes) {
                (None, None) => {}
                (Some(s_c), Some(t_c)) => {
                    let s_gid: u128 = s_c
                        .to_global_id()
                        .map_err(|e| anyhow::anyhow!("{e}"))?;
                    let t_gid: u128 = t_c
                        .to_global_id()
                        .map_err(|e| anyhow::anyhow!("{e}"))?;
                    // Reason for fallback: token not in canonical_map is self-canonical.
                    let s_canon = self
                        .canonical_map
                        .get(&s_gid)
                        .copied()
                        .unwrap_or(s_gid);
                    // Reason for fallback: token not in canonical_map is self-canonical.
                    let t_canon = self
                        .canonical_map
                        .get(&t_gid)
                        .copied()
                        .unwrap_or(t_gid);
                    ensure!(
                        s_canon == t_canon,
                        "Equivalent tokens {source} and {target:?} have incompatible @closes: {s_c:?} vs {t_c:?}"
                    );
                }
                _ => {
                    bail!(
                        "Equivalent tokens {source} and {target:?} have incompatible @closes: one declares @closes and the other does not"
                    );
                }
            }
        }

        // Validate that non-equivalent closers do not claim @closes for the same canonical opener,
        // and that an opener's syntax rule does not end with a closer that conflicts with @closes.
        let mut canonical_opener_to_closer: HashMap<u128, u128> =
            HashMap::new();
        for (closer_tok, opener_target) in explicit_closes_pairs {
            let canon_opener = self.canonical_token(opener_target.to_u128());
            let canon_closer = self.canonical_token(*closer_tok);
            if let Some(&existing_closer) =
                canonical_opener_to_closer.get(&canon_opener)
            {
                ensure!(
                    existing_closer == canon_closer,
                    "Ambiguous @closes declarations for opener {opener_target}: non-equivalent closers {existing_closer:#X} and {canon_closer:#X}"
                );
            } else {
                canonical_opener_to_closer.insert(canon_opener, canon_closer);
            }
        }
        for &id in non_routine_short_ids {
            let target = CharTarget::Dc(id);
            if let Some(detected_closer) = self
                .rules
                .get(&target)
                .and_then(|rule| detect_container_closer(&rule.pattern))
            {
                let canon_opener = self.canonical_token(target.to_u128());
                if let Some(&declared_closer) =
                    canonical_opener_to_closer.get(&canon_opener)
                {
                    let canon_detected = self.canonical_token(detected_closer);
                    ensure!(
                        canon_detected == declared_closer,
                        "Opener {target} syntax rule ends with closer {detected_closer:#X}, conflicting with @closes closer {declared_closer:#X}"
                    );
                }
            }
        }

        // Expand rules across equivalent tokens
        for members in &components {
            propagate_char_target_table(&mut self.rules, members);
        }

        // Expand closing delimiters and opener_to_closer across equivalent tokens
        let mut delimiter_pairs: Vec<(CharTarget, u128)> = Vec::new();
        for (opener, &closer) in &self.opener_to_closer {
            delimiter_pairs.push((opener.clone(), closer));
        }
        for (&closer, opener) in &self.closing_delimiters {
            delimiter_pairs.push((opener.clone(), closer));
        }

        let empty_set = HashSet::new();
        for (opener, closer) in delimiter_pairs {
            let opener_u128 = opener.to_u128();
            let canonical_opener_u128 = self.canonical_token(opener_u128);
            // Reason for fallback: unrepresentable canonical GID defaults to original opener.
            let canonical_opener_target =
                CharTarget::from_u128(canonical_opener_u128).unwrap_or(opener);
            let canonical_closer = self.canonical_token(closer);

            // Reason for fallback: tokens without equivalents use empty set.
            let opener_members = self
                .semantic_equivalents
                .get(&opener_u128)
                .unwrap_or(&empty_set);
            // Reason for fallback: tokens without equivalents use empty set.
            let closer_members =
                self.semantic_equivalents.get(&closer).unwrap_or(&empty_set);

            self.opener_to_closer
                .insert(canonical_opener_target.clone(), canonical_closer);
            for &o in opener_members {
                if let Some(target) = CharTarget::from_u128(o) {
                    self.opener_to_closer.insert(target, canonical_closer);
                }
            }

            self.closing_delimiters
                .entry(canonical_closer)
                .or_insert_with(|| canonical_opener_target.clone());
            for &c in closer_members {
                self.closing_delimiters
                    .entry(c)
                    .or_insert_with(|| canonical_opener_target.clone());
            }
        }

        // Expand script_chars across equivalent tokens
        for members in &components {
            for set in self.script_chars.values_mut() {
                if members.iter().any(|m| set.contains(m)) {
                    let mutable_set = std::sync::Arc::make_mut(set);
                    for &m in members {
                        mutable_set.insert(m);
                    }
                }
            }
        }

        self.precompute_derived_tables();

        // Ensure derived tables are fully closed across equivalent tokens
        for members in &components {
            propagate_char_target_table(&mut self.container_headers, members);
            propagate_char_target_table(
                &mut self.trailing_after_closer,
                members,
            );

            let infix = members
                .iter()
                .find_map(|m| self.infix_rules.get(m))
                .cloned();
            if let Some(infix) = infix {
                for &m in members {
                    self.infix_rules.entry(m).or_insert_with(|| infix.clone());
                }
            }

            if members.iter().any(|m| self.opaque_containers.contains(m)) {
                for &m in members {
                    self.opaque_containers.insert(m);
                }
            }
        }

        for starters in self.named_type_starters.values_mut() {
            loop {
                let mut changed = false;
                for (source, target) in equivalents {
                    let target = target.to_u128();
                    for (alias, equivalent) in
                        [(*source, target), (target, *source)]
                    {
                        if starters.exact_tokens.contains(&equivalent)
                            || starters.ranges.iter().any(|(start, end)| {
                                (*start..=*end).contains(&equivalent)
                            })
                        {
                            changed |= starters.exact_tokens.insert(alias);
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
        }

        // Canonicalize and close `subtypes` transitively
        let raw_subtypes: Vec<(u128, HashSet<u128>)> =
            std::mem::take(&mut self.subtypes).into_iter().collect();
        for (sub_tok, supers) in raw_subtypes {
            let canon_sub = self.canonical_token(sub_tok);
            for super_tok in supers {
                let canon_super = self.canonical_token(super_tok);
                if canon_sub != canon_super {
                    self.subtypes
                        .entry(canon_sub)
                        .or_default()
                        .insert(canon_super);
                }
            }
        }
        loop {
            let mut changed = false;
            let snapshot: Vec<(u128, Vec<u128>)> = self
                .subtypes
                .iter()
                .map(|(&k, v)| (k, v.iter().copied().collect()))
                .collect();
            for (sub_tok, direct_supers) in snapshot {
                let mut transitive = Vec::new();
                for sup in &direct_supers {
                    if let Some(grand_supers) = self.subtypes.get(sup) {
                        transitive.extend(grand_supers.iter().copied());
                    }
                }
                if let Some(set) = self.subtypes.get_mut(&sub_tok) {
                    for g in transitive {
                        if g != sub_tok {
                            changed |= set.insert(g);
                        }
                    }
                }
            }
            if !changed {
                break;
            }
        }
        self.rebuild_framing_and_wrapper_tables();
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
use crate::syntax::ast;

    #[crate::ctb_test]
    fn test_unicode_text_mapping_decompositions() -> Result<()> {
        let original = crate::lookup::get_all_dc_defns()
            .first()
            .context("Missing character definitions")?;
        let mut definitions = Vec::new();
        for (short_id, decompositions) in [
            (9001, vec!["<equiv>9000"]),
            (9000, vec!["<equiv>u0041 u0042"]),
            (9002, vec!["<approx>u002e"]),
            (9003, vec!["<equiv>9002 u0021"]),
            (9004, vec!["<equiv>9005"]),
            (9005, vec!["<equiv>9004"]),
            (9006, vec!["<approx>u003f", "<equiv>u0058 u0059"]),
            (9007, vec!["<equiv>(f80)"]),
        ] {
            let mut definition = original.clone();
            definition.short_id = Some(short_id);
            definition.dc_id =
                DcChar::from_short(u32::try_from(short_id)?).to_u128();
            definition.decompositions =
                decompositions.into_iter().map(str::to_owned).collect();
            definitions.push(definition);
        }
        let resolver =
            DatasetRuleResolver::load_from_dataset(&definitions, &[], None)?;
        for (short_id, exact, approximate) in [
            (9000, Some("AB"), Some("AB")),
            (9001, Some("AB"), Some("AB")),
            (9002, None, Some(".")),
            (9003, None, Some(".!")),
            (9004, None, None),
            (9005, None, None),
            (9006, Some("XY"), Some("XY")),
            (9007, None, None),
        ] {
            let token = DcChar::from_short(short_id).to_u128();
            assert_eq!(resolver.unicode_text_mapping(token, false), exact);
            assert_eq!(resolver.unicode_text_mapping(token, true), approximate);
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_representation_starters_include_equivalent_spellings() -> Result<()>
    {
        let original = crate::lookup::get_all_dc_defns()
            .iter()
            .find(|defn| defn.dc_id == DC_EQUIVALENT_REPRESENTATIONS.to_u128())
            .context("Missing equivalent-representations definition")?;
        let mut alias = original.clone();
        alias.short_id = Some(9000);
        alias.dc_id = DcChar::from_short(9000).to_u128();
        alias.decompositions = vec!["<equiv>397".to_owned()];
        let mut chained = alias.clone();
        chained.short_id = Some(9001);
        chained.dc_id = DcChar::from_short(9001).to_u128();
        chained.decompositions = vec!["<equiv>9000".to_owned()];
        let named = crate::get_dc_data_file("README-named-types.csv")
            .context("Missing named types")?;
        let resolver = DatasetRuleResolver::load_from_dataset(
            &[chained, alias, original.clone()],
            &[],
            Some(&named),
        )?;
        for token in [
            DC_EQUIVALENT_REPRESENTATIONS,
            DcChar::from_short(9000),
            DcChar::from_short(9001),
        ] {
            assert!(resolver.is_representation_set(token.to_u128()));
            assert!(resolver.is_equivalent_to(
                DC_EQUIVALENT_REPRESENTATIONS.to_u128(),
                token.to_u128()
            ));
        }
        assert!(
            !resolver.is_representation_set(crate::dc::DC_BEGIN_LIST.to_u128())
        );
        assert!(resolver.resolve_rule(&CharTarget::Dc(9001)).is_some());
        let mut incompatible = original.clone();
        incompatible.short_id = Some(9002);
        incompatible.dc_id = DcChar::from_short(9002).to_u128();
        incompatible.syntax = None;
        incompatible.decompositions = vec!["<equiv>397".to_owned()];
        DatasetRuleResolver::load_from_dataset(
            &[incompatible, original.clone()],
            &[],
            Some(&named),
        )
        .unwrap_err();
        Ok(())
    }

    #[crate::ctb_test]
    fn test_load_from_dataset_multi_character_equivalence_expansion()
    -> Result<()> {
        let defns = crate::lookup::get_all_dc_defns();
        let list_open = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_BEGIN_LIST.to_u128())
            .context("Missing DC_BEGIN_LIST definition")?;
        let list_close = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_END_LIST.to_u128())
            .context("Missing DC_END_LIST definition")?;

        let mut alias_open = list_open.clone();
        alias_open.short_id = Some(9100);
        alias_open.dc_id = DcChar::from_short(9100).to_u128();
        alias_open.decompositions = vec!["<equiv>310".to_owned()];

        let mut chained_open = alias_open.clone();
        chained_open.short_id = Some(9101);
        chained_open.dc_id = DcChar::from_short(9101).to_u128();
        chained_open.decompositions = vec!["<equiv>9100".to_owned()];

        let mut alias_close = list_close.clone();
        alias_close.short_id = Some(9110);
        alias_close.dc_id = DcChar::from_short(9110).to_u128();
        alias_close.decompositions = vec!["<equiv>311".to_owned()];

        let named = crate::get_dc_data_file("README-named-types.csv")
            .context("Missing named types")?;

        let resolver = DatasetRuleResolver::load_from_dataset(
            &[
                chained_open,
                alias_open,
                list_open.clone(),
                alias_close,
                list_close.clone(),
            ],
            &[],
            Some(&named),
        )?;

        let open_canonical = crate::dc::DC_BEGIN_LIST.to_u128();
        let close_canonical = crate::dc::DC_END_LIST.to_u128();
        let tok_9100 = DcChar::from_short(9100).to_u128();
        let tok_9101 = DcChar::from_short(9101).to_u128();
        let tok_9110 = DcChar::from_short(9110).to_u128();

        // 1. Canonical map resolution
        assert_eq!(resolver.canonical_token(tok_9100), open_canonical);
        assert_eq!(resolver.canonical_token(tok_9101), open_canonical);
        assert_eq!(resolver.canonical_token(tok_9110), close_canonical);

        // 2. Pairwise and transitive equivalence
        assert!(resolver.is_equivalent_to(open_canonical, tok_9100));
        assert!(resolver.is_equivalent_to(tok_9100, tok_9101));
        assert!(resolver.is_equivalent_to(open_canonical, tok_9101));
        assert!(resolver.is_equivalent_to(close_canonical, tok_9110));

        // 3. Opener-to-closer propagation across equivalence chain
        assert_eq!(
            resolver.closer_for_opener(&CharTarget::Dc(9100)),
            Some(close_canonical)
        );
        assert_eq!(
            resolver.closer_for_opener(&CharTarget::Dc(9101)),
            Some(close_canonical)
        );

        // 4. Closing delimiter propagation
        assert_eq!(
            resolver.closing_opener_for(tok_9110),
            Some(&CharTarget::Dc(310))
        );

        // 5. Container headers propagation
        let expected_headers =
            resolver.container_header_elements(&CharTarget::Dc(310));
        assert_eq!(
            resolver.container_header_elements(&CharTarget::Dc(9100)),
            expected_headers
        );
        assert_eq!(
            resolver.container_header_elements(&CharTarget::Dc(9101)),
            expected_headers
        );

        // 6. Syntax rules propagation
        assert!(resolver.resolve_rule(&CharTarget::Dc(9100)).is_some());
        assert!(resolver.resolve_rule(&CharTarget::Dc(9101)).is_some());

        Ok(())
    }


    #[crate::ctb_test]
    fn test_canonical_selection_prefers_nondeprecated_target_over_lower_id()
    -> Result<()> {
        let defns = crate::lookup::get_all_dc_defns();
        let original = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_BEGIN_LIST.to_u128())
            .context("Missing DC_BEGIN_LIST")?;

        // Target with higher short ID (950) that is non-deprecated
        let mut target_open = original.clone();
        target_open.short_id = Some(950);
        target_open.dc_id = DcChar::from_short(950).to_u128();
        target_open.is_deprecated = false;
        target_open.decompositions.clear();

        // Alias with lower short ID (100) that is deprecated and points to 950
        let mut alias_open = original.clone();
        alias_open.short_id = Some(100);
        alias_open.dc_id = DcChar::from_short(100).to_u128();
        alias_open.is_deprecated = true;
        alias_open.decompositions = vec!["<equiv>950".to_owned()];

        let resolver = DatasetRuleResolver::load_from_dataset(
            &[alias_open, target_open],
            &[],
            None,
        )?;

        let tok_100 = DcChar::from_short(100).to_u128();
        let tok_950 = DcChar::from_short(950).to_u128();

        // Canonical token must be the non-deprecated target (950), NOT min(100, 950)
        assert_eq!(resolver.canonical_token(tok_100), tok_950);
        assert_eq!(resolver.canonical_token(tok_950), tok_950);
        assert!(resolver.is_equivalent_to(tok_100, tok_950));
        assert!(resolver.is_equivalent_to(tok_950, tok_100));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_rule_and_delimiter_pairing_when_non_canonical_or_target_owns_rule()
    -> Result<()> {
        let defns = crate::lookup::get_all_dc_defns();
        let list_open = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_BEGIN_LIST.to_u128())
            .context("Missing DC_BEGIN_LIST")?;
        let list_close = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_END_LIST.to_u128())
            .context("Missing DC_END_LIST")?;

        // Target opener 950 owns the rule and @closes closer 960
        let mut target_open = list_open.clone();
        target_open.short_id = Some(950);
        target_open.dc_id = DcChar::from_short(950).to_u128();
        target_open.syntax = Some(parse_dc_syntax(
            ":[950:] [type] [element] (312 [element])* 960",
        )?);
        target_open.decompositions.clear();

        // Alias opener 100 has lower ID, identical syntax rule, points to 950
        let mut alias_open = list_open.clone();
        alias_open.short_id = Some(100);
        alias_open.dc_id = DcChar::from_short(100).to_u128();
        alias_open.is_deprecated = true;
        alias_open.syntax = target_open.syntax.clone();
        alias_open.decompositions = vec!["<equiv>950".to_owned()];

        // Target closer 960 closes 950
        let mut target_close = list_close.clone();
        target_close.short_id = Some(960);
        target_close.dc_id = DcChar::from_short(960).to_u128();
        target_close.is_deprecated = false;
        target_close.closes =
            Some(ctb_storage_minimal::shorthand::DcShorthand::Short(950));
        target_close.decompositions.clear();

        // Alias closer 110 has lower ID, points to 960
        let mut alias_close = list_close.clone();
        alias_close.short_id = Some(110);
        alias_close.dc_id = DcChar::from_short(110).to_u128();
        alias_close.is_deprecated = true;
        alias_close.closes =
            Some(ctb_storage_minimal::shorthand::DcShorthand::Short(950));
        alias_close.decompositions = vec!["<equiv>960".to_owned()];

        let resolver = DatasetRuleResolver::load_from_dataset(
            &[alias_open, target_open, alias_close, target_close],
            &[],
            None,
        )?;

        let _tok_100 = DcChar::from_short(100).to_u128();
        let _tok_950 = DcChar::from_short(950).to_u128();
        let tok_110 = DcChar::from_short(110).to_u128();
        let tok_960 = DcChar::from_short(960).to_u128();

        // 1. Syntax rule propagated to alias opener 100 even though 100 owned no rule
        assert!(resolver.resolve_rule(&CharTarget::Dc(100)).is_some());
        assert!(resolver.resolve_rule(&CharTarget::Dc(950)).is_some());

        // 2. Both openers map to canonical closer 960
        assert_eq!(
            resolver.closer_for_opener(&CharTarget::Dc(100)),
            Some(tok_960)
        );
        assert_eq!(
            resolver.closer_for_opener(&CharTarget::Dc(950)),
            Some(tok_960)
        );

        // 3. Both closers map to canonical opener 950 in closing_delimiters
        assert_eq!(
            resolver.closing_opener_for(tok_110),
            Some(&CharTarget::Dc(950))
        );
        assert_eq!(
            resolver.closing_opener_for(tok_960),
            Some(&CharTarget::Dc(950))
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_script_chars_expanded_for_equivalent_tokens() -> Result<()> {
        let defns = crate::lookup::get_all_dc_defns();
        let list_open = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_BEGIN_LIST.to_u128())
            .context("Missing DC_BEGIN_LIST")?;

        let mut target = list_open.clone();
        target.short_id = Some(950);
        target.dc_id = DcChar::from_short(950).to_u128();
        target.script = ".CustomTestScript".to_string();
        target.decompositions.clear();

        let mut alias = list_open.clone();
        alias.short_id = Some(100);
        alias.dc_id = DcChar::from_short(100).to_u128();
        alias.script.clear();
        alias.decompositions = vec!["<equiv>950".to_owned()];

        let resolver = DatasetRuleResolver::load_from_dataset(
            &[alias, target],
            &[],
            None,
        )?;

        let tok_100 = DcChar::from_short(100).to_u128();
        let tok_950 = DcChar::from_short(950).to_u128();

        // Both target and alias must match the script
        assert!(resolver.matches_script("CustomTestScript", tok_950));
        assert!(resolver.matches_script("CustomTestScript", tok_100));

        // Dataset check: ASCII exclamation (33) matches Punctuation via <equiv> from Dc 19
        let default_resolver = DatasetRuleResolver::load();
        assert!(default_resolver.matches_script("Punctuation", 33));

        Ok(())
    }

    #[crate::ctb_test]
    fn test_rejects_conflicting_closes_and_rule_delimiter_mismatches()
    -> Result<()> {
        let defns = crate::lookup::get_all_dc_defns();
        let list_open = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_BEGIN_LIST.to_u128())
            .context("Missing DC_BEGIN_LIST")?;
        let list_close = defns
            .iter()
            .find(|d| d.dc_id == crate::dc::DC_END_LIST.to_u128())
            .context("Missing DC_END_LIST")?;

        // 1. Two non-equivalent closers claiming @closes on the same opener (310)
        let mut rival_close = list_close.clone();
        rival_close.short_id = Some(9700);
        rival_close.dc_id = DcChar::from_short(9700).to_u128();
        rival_close.closes =
            Some(ctb_storage_minimal::shorthand::DcShorthand::Short(310));
        rival_close.decompositions.clear();

        DatasetRuleResolver::load_from_dataset(
            &[list_open.clone(), list_close.clone(), rival_close],
            &[],
            None,
        )
        .unwrap_err();

        // 2. Opener's syntax rule ending with a closer (9701) that conflicts with its declared @closes closer (311)
        let mut mismatched_open = list_open.clone();
        mismatched_open.syntax = Some(parse_dc_syntax(
            ":~ [type] [element] (312 [element])* 9701",
        )?);
        DatasetRuleResolver::load_from_dataset(
            &[mismatched_open, list_close.clone()],
            &[],
            None,
        )
        .unwrap_err();

        Ok(())
    }
}
