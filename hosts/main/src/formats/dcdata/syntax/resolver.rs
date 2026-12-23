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

//! Rule and named type resolution trait and dataset implementation.
//!
//! Resolves character syntax rules, macro references (e.g. `:[310:]`),
//! named type patterns (e.g. `string`, `identifier`), and script categorizations
//! (e.g. `[script:EL Types]`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::ast::{
    CharTarget, DcSyntaxRule, FramingShape, NumberSubtypeConstraint,
    Quantifier, SubtypeConstraint, SyntaxElement, SyntaxPattern, SyntaxTerm,
    classify_rule_framing_shape_with, is_unary_prefix_rule,
};
#[cfg(test)]
use super::parser::parse_dc_syntax;
use super::role::DcRole;
use crate::dc::{
    DC_EQUIVALENT_REPRESENTATIONS, DC_FILE_PATH_DELIMITER, DC_IS_SUBTYPE_OF,
    DC_OPTIONAL_ABSENT, DC_OPTIONAL_PRESENT,
    DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS,
};
use ctb_utilities::format_id::FormatId;
use std::collections::{HashMap, HashSet};

mod dataset_builder;
pub use dataset_builder::*;

/// Precomputed starter token set for a named syntactic construct, derived
/// recursively from the CSV syntax patterns in `README-named-types.csv` and
/// `categories/*.csv`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StarterSet {
    /// Exact starter token values (global graph `u128` IDs).
    pub exact_tokens: HashSet<u128>,
    /// Contiguous inclusive token ranges `(start, end)`.
    pub ranges: Vec<(u128, u128)>,
    /// Script categories whose members can start this construct.
    pub scripts: Vec<String>,
}

/// Extracts the negated delimiter/operator exclusion list from the single-token
/// branch of the `atom_dc` syntax pattern, peeling any outer `( ... )` group wrapper.
fn extract_atom_dc_excluded_members(
    mut pat: &SyntaxPattern,
) -> Option<&[CharTarget]> {
    while let SyntaxPattern::Sequence(elems) = pat
        && elems.len() == 1
        && let Some(SyntaxElement {
            quantifier: Quantifier::ExactOne,
            term: SyntaxTerm::Group(inner),
            ..
        }) = elems.first()
    {
        pat = inner;
    }
    let SyntaxPattern::Alternation(branches) = pat else {
        return None;
    };
    for branch in branches {
        if let SyntaxPattern::Sequence(elems) = branch
            && elems.len() == 1
            && let Some(SyntaxElement {
                term:
                    SyntaxTerm::CharSet {
                        negated: true,
                        members,
                    },
                ..
            }) = elems.first()
        {
            return Some(members.as_slice());
        }
    }
    None
}

/// Trait providing resolution of syntax rules, named types, and script sets.
pub trait SyntaxRuleResolver {
    /// Returns the underlying `SeedGraphIndex` when backed by the System-block seed graph.
    fn seed_graph(&self) -> Option<&crate::seed_graph::SeedGraphIndex> {
        None
    }
    /// Resolves the raw `.Semantic:Pattern` token sequence (`Dc 594 "Syntax rule"`) for `target`
    /// directly from the seed graph without constructing a Rust `SyntaxPattern` AST.
    fn resolve_rule_tokens(
        &self,
        target: &CharTarget,
    ) -> Option<&[ctb_storage_minimal::shorthand::DcShorthand]> {
        let sg = self.seed_graph()?;
        let subj = match target {
            CharTarget::Dc(id) => {
                ctb_storage_minimal::shorthand::DcShorthand::Short(*id)
            }
            CharTarget::Format(fid) => {
                ctb_storage_minimal::shorthand::DcShorthand::parse(
                    fid.shorthand(),
                )
                .ok()?
            }
            CharTarget::Unicode(cp) => {
                ctb_storage_minimal::shorthand::DcShorthand::Unicode(*cp)
            }
            CharTarget::FormatRegionEnd => return None,
        };
        if let Some(tokens) = sg.get_syntax_rule_tokens(subj) {
            return Some(tokens);
        }
        let canon = self.canonical_token(target.to_u128());
        if canon != target.to_u128() {
            let canon_sh =
                ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                    canon,
                );
            return sg.get_syntax_rule_tokens(canon_sh);
        }
        None
    }
    /// Resolves the raw `.Semantic:Pattern` token sequence (`Dc 594 "Syntax rule"`) for a named
    /// construct directly from the seed graph without constructing a Rust `SyntaxPattern` AST.
    fn resolve_named_type_tokens(
        &self,
        name: &str,
    ) -> Option<&[ctb_storage_minimal::shorthand::DcShorthand]> {
        self.seed_graph()?.get_named_construct_tokens(name)
    }
    /// Resolves any active `.WASM` program (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`)
    /// or `wasm_routine` definition attached to `token` (or its canonical equivalent) in the seed graph.
    fn resolve_wasm_definition_tokens(
        &self,
        token: u128,
    ) -> Option<&[ctb_storage_minimal::shorthand::DcShorthand]> {
        let sg = self.seed_graph()?;
        let sh_tok =
            ctb_storage_minimal::shorthand::DcShorthand::from_global_id(token);
        if let Some(tokens) = sg.get_wasm_definition_tokens(sh_tok) {
            return Some(tokens);
        }
        let canon = self.canonical_token(token);
        if canon != token {
            let canon_sh =
                ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                    canon,
                );
            return sg.get_wasm_definition_tokens(canon_sh);
        }
        None
    }
    /// Resolves any active context-scoped (`Dc 646 "In context of"`) `.WASM` program attached to
    /// `token` (or its canonical equivalent) matching `context_tokens` in the seed graph.
    fn resolve_wasm_definition_tokens_in_context(
        &self,
        token: u128,
        context_tokens: &[ctb_storage_minimal::shorthand::DcShorthand],
    ) -> Option<&[ctb_storage_minimal::shorthand::DcShorthand]> {
        let sg = self.seed_graph()?;
        let sh_tok =
            ctb_storage_minimal::shorthand::DcShorthand::from_global_id(token);
        if let Some(tokens) =
            sg.get_wasm_definition_tokens_in_context(sh_tok, context_tokens)
        {
            return Some(tokens);
        }
        let canon = self.canonical_token(token);
        if canon != token {
            let canon_sh =
                ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                    canon,
                );
            return sg.get_wasm_definition_tokens_in_context(
                canon_sh,
                context_tokens,
            );
        }
        None
    }
    /// Resolves the syntax rule associated with a character or format target.
    fn resolve_rule(&self, target: &CharTarget) -> Option<&DcSyntaxRule>;
    /// Returns the number of payload elements (excluding `~`) in a format's sequence syntax rule.
    fn format_rule_payload_arity(&self, fid: FormatId) -> Option<usize> {
        let rule = self.resolve_rule(&CharTarget::Format(fid))?;
        match &rule.pattern {
            SyntaxPattern::Sequence(items) => Some(
                items
                    .iter()
                    .filter(|el| !matches!(el.term, SyntaxTerm::SelfChar))
                    .count(),
            ),
            SyntaxPattern::Alternation(_) => None,
        }
    }
    /// Resolves the pattern definition for a named syntactic construct.
    fn resolve_named_type(&self, name: &str) -> Option<&SyntaxPattern>;
    /// Resolves the pattern definition for a named construct with macro arguments substituted.
    fn resolve_named_type_with_arg(
        &self,
        name: &str,
        arg: Option<&SubtypeConstraint>,
    ) -> Option<SyntaxPattern> {
        let pattern = self.resolve_named_type(name)?;
        if let Some(arg_val) = arg {
            Some(substitute_pattern_param(pattern, "type", arg_val))
        } else {
            Some(pattern.clone())
        }
    }
    /// Checks whether a character token belongs to a designated script.
    fn matches_script(&self, script_name: &str, token: u128) -> bool;
    /// Fast filter returning false when `token` is known not to belong to any script.
    fn may_match_any_script(&self, _token: u128) -> bool {
        true
    }
    /// Checks whether a designated script name exists in the dataset.
    fn has_script(&self, _script_name: &str) -> bool {
        false
    }
    /// Returns true if `token` can appear as the leading token of the named construct `name`.
    fn matches_named_type_starter(&self, _name: &str, _token: u128) -> bool {
        false
    }
    /// Returns the canonical token in this token's equivalence class,
    /// or `token` itself if no `<equiv>` alias is defined.
    fn canonical_token(&self, token: u128) -> u128 {
        token
    }
    /// Returns Unicode text derived from declared equivalences and, when
    /// requested, approximations. Unresolved or cyclic mappings return None.
    fn unicode_text_mapping(
        &self,
        _token: u128,
        _approximate: bool,
    ) -> Option<&str> {
        None
    }
    /// Matches the longest prefix of `tokens` that has an exact (`<equiv>`)
    /// mapping from an already-assigned short Dc (`< 641`), returning
    /// `(short_dc_global_id, consumed_token_count)`.
    fn equivalent_short_dc_for_unicode(
        &self,
        _tokens: &[u128],
    ) -> Option<(u128, usize)> {
        None
    }
    /// Checks semantic token equivalence, independently of grammar types.
    fn is_equivalent_to(&self, token: u128, canonical: u128) -> bool {
        if token == canonical {
            true
        } else {
            self.canonical_token(token) == self.canonical_token(canonical)
        }
    }
    /// Checks whether `token` fills the designated syntactic or semantic role.
    fn token_fills_role(&self, token: u128, role: DcRole) -> bool {
        if matches!(
            role,
            DcRole::DeterministicWasmToken | DcRole::AllowedWasmDocumentToken
        ) && let Some(sg) = self.seed_graph()
            && sg.has_any_is_deterministic_statements()
        {
            let canonical = self.canonical_token(token);
            let is_det_wasm = sg.is_deterministic_wasm_subject(
                ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                    canonical,
                ),
            );
            if role == DcRole::DeterministicWasmToken {
                return is_det_wasm;
            }
            return is_det_wasm
                || (DcRole::AllowedWasmDocumentToken
                    .matches_canonical(canonical)
                    && !DcRole::DeterministicWasmToken
                        .matches_canonical(canonical));
        }
        if role.matches_canonical(token) {
            return true;
        }
        let canonical = self.canonical_token(token);
        if canonical != token && role.matches_canonical(canonical) {
            return true;
        }
        if role == DcRole::TypeToken
            && (self.matches_script(".EM Types", token)
                || self.matches_script(".EL Types", token))
        {
            return true;
        }
        if role == DcRole::EvaluableExpressionStarter
            && (self.matches_script(".EM Routines", token)
                || self.matches_script(".EM Builtins", token)
                || self.matches_script(".EL Routines", token)
                || self.matches_script(".EL Builtins", token)
                || self.is_splice_trigger_token(token))
        {
            return true;
        }
        false
    }
    /// Returns the Base64 numeral digit value (`0..=63`) or padding sentinel (`64`)
    /// if `token` (or its canonical equivalent) represents a Base64 encapsulation character.
    fn base64_digit_value(&self, token: u128) -> Option<u8> {
        if let Some(digit) = DcRole::base64_digit_value(token) {
            return Some(digit);
        }
        let canonical = self.canonical_token(token);
        if canonical != token {
            return DcRole::base64_digit_value(canonical);
        }
        None
    }
    /// Classifies full and partial alternative-representation wrappers.
    fn is_representation_set(&self, token: u128) -> bool {
        self.is_equivalent_to(token, DC_EQUIVALENT_REPRESENTATIONS.to_u128())
            || self.is_equivalent_to(
                token,
                DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS.to_u128(),
            )
    }
    /// Classifies list headers and separators in alternative representations.
    fn is_representation_header_or_separator(&self, token: u128) -> bool {
        self.is_equivalent_to(
            token,
            crate::dc::DC_LIST_ELEMENT_SEPARATOR.to_u128(),
        ) || self.is_equivalent_to(token, crate::dc::DC_TYPE_ANY.to_u128())
    }
    /// Returns the opener target if this character token is a closing delimiter.
    fn closing_opener_for(&self, _token: u128) -> Option<&CharTarget> {
        None
    }
    /// Returns the closing token for an opener target if known.
    fn closer_for_opener(&self, _opener: &CharTarget) -> Option<u128> {
        None
    }
    /// Returns true if the given character or format target is marked deprecated in the dataset.
    fn is_deprecated(&self, _target: &CharTarget) -> bool {
        false
    }
    /// Returns the preferred replacement target (`<prefer>...`) for a deprecated target, if any.
    fn preferred_replacement(
        &self,
        _target: &CharTarget,
    ) -> Option<&CharTarget> {
        None
    }
    /// Returns the leading header syntax elements between `~` and the container body/closer
    /// (for example, `[number $length]? [type]` for `310`, or `[format]` for `511`).
    fn container_header_elements(
        &self,
        _opener: &CharTarget,
    ) -> &[SyntaxElement] {
        &[]
    }
    /// Returns any syntax elements required immediately after a container's closing delimiter
    /// (for example, `[545:]` after `544` in `543`'s rule `:~ [^544]+ 544 [545:]`).
    fn trailing_after_closer(&self, _opener: &CharTarget) -> &[SyntaxElement] {
        &[]
    }
    /// Resolves an infix operator rule `(lhs_elements, rhs_elements)` where `~` is preceded
    /// by a left-hand operand (for example, `Dc 269`: `:[identifier $ident] ~ [value $val]`).
    fn resolve_infix_rule(
        &self,
        _op_token: u128,
    ) -> Option<(&[SyntaxElement], &[SyntaxElement])> {
        None
    }
    /// Returns true if the container opened by `opener_token` is a lexical/opaque payload
    /// container (such as numbers, binary encapsulation, comments, literals, type definitions,
    /// or identifiers) whose interior tokens are not recursively parsed as child statements.
    fn is_opaque_container(&self, _opener_token: u128) -> bool {
        false
    }
    /// Returns true if `sub_token` is equivalent to or a transitive subtype (`Dc 587`) of `super_token`.
    fn is_subtype_of(&self, sub_token: u128, super_token: u128) -> bool {
        self.is_equivalent_to(sub_token, super_token)
    }
    /// Returns the physical framing shape classification for `token`.
    fn framing_shape(&self, token: u128) -> FramingShape {
        let Some(target) = CharTarget::from_u128(token) else {
            return FramingShape::Atom;
        };
        let closer = self.closer_for_opener(&target);
        let has_trailing = !self.trailing_after_closer(&target).is_empty();
        let closing_opener = self.closing_opener_for(token).cloned();
        let rule = self.resolve_rule(&target);
        // Reason for fallback: Tokens without a recognized compound framing shape act as atomic tokens.
        classify_rule_framing_shape_with(
            &target,
            rule,
            closer,
            has_trailing,
            closing_opener,
            |o| self.closer_for_opener(o),
            |t| self.resolve_rule(t).is_some_and(is_unary_prefix_rule),
        )
        .unwrap_or(FramingShape::Atom)
    }
    /// Returns true if `token` is a wrapper construct (`OptionalPresent`,
    /// `OptionalAbsent`, or `is_representation_set`) handled transparently by pattern evaluation.
    fn is_special_wrapper_token(&self, token: u128) -> bool {
        self.token_fills_role(token, DcRole::OptionalPresent)
            || self.token_fills_role(token, DcRole::OptionalAbsent)
            || self.is_representation_set(token)
    }
    /// Returns true if `token` emits into the evaluated stream.
    fn is_splice_trigger_token(&self, token: u128) -> bool {
        self.token_fills_role(token, DcRole::LangSay)
            || self.token_fills_role(token, DcRole::ResolveToPin)
            || self.token_fills_role(token, DcRole::ConvertDcStringToWasm)
            || self.resolve_wasm_definition_tokens(token).is_some()
    }
    /// Returns true if `token` matches the single-token branch of `[atom_dc]`
    /// (i.e. is not in the negated delimiter/operator exclusion set of `atom_dc`).
    fn is_plain_atom_dc(&self, token: u128) -> bool {
        if let Some(pat) = self.resolve_named_type("atom_dc")
            && let Some(members) = extract_atom_dc_excluded_members(pat)
        {
            return !members
                .iter()
                .any(|m| self.is_equivalent_to(token, m.to_u128()));
        }
        false
    }
    /// Returns true if `token` is an assignment construct (`DcRole::LangAssign`, an infix assignment
    /// operator, or a syntax rule whose action is `lang.assign`).
    fn is_assignment_construct(&self, token: u128) -> bool {
        self.token_fills_role(token, DcRole::LangAssign)
            || self.resolve_infix_rule(token).is_some()
            || CharTarget::from_u128(token)
                .and_then(|t| self.resolve_rule(&t))
                .and_then(|r| r.action.as_ref())
                .is_some_and(|a| a.method == "lang.assign")
    }
    /// Checks whether a single type/format token `tok` satisfies the type requirement `(req_name, req_subtype)`.
    fn token_satisfies_type(
        &self,
        tok: u128,
        req_name: &str,
        req_subtype: Option<&SubtypeConstraint>,
    ) -> bool {
        if !matches!(req_name, "format" | "script")
            && !(req_name == "type" && req_subtype.is_some())
            && self.token_fills_role(tok, DcRole::TypeAny)
        {
            return true;
        }
        let is_format = || -> bool {
            (ctb_storage_minimal::global_graph_layout::FORMAT_REGION_START
                ..=ctb_storage_minimal::global_graph_layout::FORMAT_REGION_END)
                .contains(&tok)
                || self.matches_script("Formats", tok)
        };
        let matches_format_sub =
            |sub: &str, pre_fmt: Option<FormatId>| -> bool {
                if self.may_match_any_script(tok) {
                    if self.matches_script(sub, tok) {
                        return true;
                    }
                    let script_name = format!("Formats:{sub}");
                    if self.matches_script(&script_name, tok) {
                        return true;
                    }
                }
                pre_fmt
                    .or_else(|| {
                        FormatId::from_shorthand(sub)
                            .or_else(|| FormatId::from_ident(sub))
                    })
                    .and_then(|f| f.dc_id())
                    .is_some_and(|exp| self.is_subtype_of(tok, exp))
            };
        match req_name {
            "script" => req_subtype
                .and_then(SubtypeConstraint::as_target_str)
                .is_some_and(|sub| self.matches_script(sub, tok)),
            "string" | "String" => {
                let is_str = self.token_fills_role(tok, DcRole::TypeString)
                    || self.matches_script("Formats:string", tok)
                    || self.matches_script("string", tok);
                is_str
                    && req_subtype.is_none_or(|sub| match sub {
                        SubtypeConstraint::Pattern(_) => true,
                        other => other.as_target_str().is_some_and(|s| {
                            matches_format_sub(s, other.resolved_format_id())
                        }),
                    })
            }
            "number" | "Number" => {
                let is_num = self.token_fills_role(tok, DcRole::TypeNumber)
                    || self.is_subtype_of(tok, DC_INTEGER.to_u128())
                    || self.matches_script("Formats:number", tok)
                    || self.matches_script("number", tok);
                if !is_num {
                    return false;
                }
                if let Some(sub) = req_subtype {
                    match sub {
                        SubtypeConstraint::Number(num) => {
                            num.format.as_deref().is_none_or(|fmt| {
                                matches_format_sub(fmt, num.format_id)
                                    || self.token_fills_role(
                                        tok,
                                        DcRole::TypeNumber,
                                    )
                                    || self.is_subtype_of(
                                        tok,
                                        DC_INTEGER.to_u128(),
                                    )
                            })
                        }
                        other => other.as_target_str().is_some_and(|s| {
                            matches_format_sub(s, other.resolved_format_id())
                                || self
                                    .token_fills_role(tok, DcRole::TypeNumber)
                                || self.is_subtype_of(tok, DC_INTEGER.to_u128())
                        }),
                    }
                } else {
                    true
                }
            }
            "data" | "typed_data" => {
                if let Some(sub) = req_subtype {
                    match sub {
                        SubtypeConstraint::Data {
                            format, format_id, ..
                        } => {
                            if let Some(fid) = format_id.or_else(|| {
                                format.as_deref().and_then(|efmt| {
                                    FormatId::from_shorthand(efmt)
                                        .or_else(|| FormatId::from_ident(efmt))
                                })
                            }) {
                                fid.dc_id().is_some_and(|exp| {
                                    self.is_subtype_of(tok, exp)
                                })
                            } else if format.is_some() {
                                false
                            } else {
                                is_format()
                            }
                        }
                        SubtypeConstraint::Target(s) => {
                            matches_format_sub(s, sub.resolved_format_id())
                        }
                        _ => false,
                    }
                } else {
                    is_format()
                }
            }
            "type" => {
                let is_type = self.token_fills_role(tok, DcRole::TypeToken)
                    || is_format();
                is_type
                    && req_subtype.is_none_or(|sub| {
                        sub.as_target_str().is_some_and(|s| {
                            matches_format_sub(s, sub.resolved_format_id())
                        })
                    })
            }
            "format" => {
                is_format()
                    && req_subtype.is_none_or(|sub| {
                        sub.as_target_str().is_some_and(|s| {
                            matches_format_sub(s, sub.resolved_format_id())
                        })
                    })
            }
            "Routine" => self.token_fills_role(tok, DcRole::TypeRoutine),
            "Routine name" | "RoutineName" => {
                self.token_fills_role(tok, DcRole::TypeRoutineName)
                    || self.token_fills_role(tok, DcRole::TypeRoutine)
            }
            "identifier" => req_subtype.is_none_or(|sub| {
                sub.as_target_str()
                    .is_some_and(|s| self.token_satisfies_type(tok, s, None))
            }),
            _ => matches_format_sub(req_name, None),
        }
    }
    /// Resolves the element [`SyntaxTerm`] for a `[list:<subtype>]` constraint.
    fn resolve_list_element_term(
        &self,
        subtype: Option<&SubtypeConstraint>,
    ) -> Option<SyntaxTerm> {
        let Some(sub) = subtype else {
            return Some(SyntaxTerm::NamedConstruct {
                name: "value".to_owned(),
                subtype: None,
                capture_var: None,
            });
        };
        let is_known_construct = |name: &str| -> bool {
            self.resolve_named_type(name).is_some()
                || matches!(
                    name,
                    "data"
                        | "typed_data"
                        | "script"
                        | "format"
                        | "type"
                        | "string"
                        | "identifier"
                        | "number"
                        | "list"
                )
                || name.starts_with("list(")
        };
        match sub {
            SubtypeConstraint::Pattern(pat) => match pat.as_ref() {
                SyntaxPattern::Sequence(elems)
                    if elems.len() == 1
                        && elems.first().is_some_and(|e| {
                            e.quantifier == Quantifier::ExactOne
                        }) =>
                {
                    elems.first().map(|e| e.term.clone())
                }
                other => Some(SyntaxTerm::Group(other.clone())),
            },
            SubtypeConstraint::Number(num) => {
                Some(SyntaxTerm::NamedConstruct {
                    name: "number".to_owned(),
                    subtype: Some(SubtypeConstraint::Number(num.clone())),
                    capture_var: None,
                })
            }
            SubtypeConstraint::Target(trimmed) => {
                if let Some((base, inner_sub)) = trimmed.split_once(':') {
                    if is_known_construct(base) {
                        let parsed_inner =
                            SubtypeConstraint::parse(base, inner_sub).ok()?;
                        Some(SyntaxTerm::NamedConstruct {
                            name: base.to_owned(),
                            subtype: Some(parsed_inner),
                            capture_var: None,
                        })
                    } else if self.has_script(trimmed) {
                        Some(SyntaxTerm::NamedConstruct {
                            name: "script".to_owned(),
                            subtype: Some(SubtypeConstraint::Target(
                                trimmed.to_owned(),
                            )),
                            capture_var: None,
                        })
                    } else {
                        None
                    }
                } else if is_known_construct(trimmed) {
                    Some(SyntaxTerm::NamedConstruct {
                        name: trimmed.to_owned(),
                        subtype: None,
                        capture_var: None,
                    })
                } else if self.has_script(trimmed) {
                    Some(SyntaxTerm::NamedConstruct {
                        name: "script".to_owned(),
                        subtype: Some(SubtypeConstraint::Target(
                            trimmed.to_owned(),
                        )),
                        capture_var: None,
                    })
                } else if sub.resolved_format_id().is_some()
                    || trimmed.starts_with("<=")
                    || trimmed.starts_with('<')
                    || trimmed.starts_with(">=")
                    || trimmed.starts_with('>')
                    || trimmed.contains('&')
                {
                    let parsed_num =
                        NumberSubtypeConstraint::parse(trimmed).ok()?;
                    Some(SyntaxTerm::NamedConstruct {
                        name: "number".to_owned(),
                        subtype: Some(SubtypeConstraint::Number(parsed_num)),
                        capture_var: None,
                    })
                } else {
                    None
                }
            }
            _ => None,
        }
    }
}

fn substitute_term_param(
    term: &SyntaxTerm,
    param: &str,
    value: &SubtypeConstraint,
) -> SyntaxTerm {
    match term {
        SyntaxTerm::NamedConstruct {
            name,
            subtype,
            capture_var,
        } => {
            let new_sub = subtype.as_ref().map(|s| match s {
                SubtypeConstraint::BoundVar(var) if var == param => {
                    value.clone()
                }
                other => other.clone(),
            });
            SyntaxTerm::NamedConstruct {
                name: name.clone(),
                subtype: new_sub,
                capture_var: capture_var.clone(),
            }
        }
        SyntaxTerm::Group(nested) => {
            SyntaxTerm::Group(substitute_pattern_param(nested, param, value))
        }
        other => other.clone(),
    }
}

fn substitute_pattern_param(
    pat: &SyntaxPattern,
    param: &str,
    value: &SubtypeConstraint,
) -> SyntaxPattern {
    match pat {
        SyntaxPattern::Sequence(elements) => SyntaxPattern::Sequence(
            elements
                .iter()
                .map(|el| SyntaxElement {
                    term: substitute_term_param(&el.term, param, value),
                    quantifier: el.quantifier,
                })
                .collect(),
        ),
        SyntaxPattern::Alternation(patterns) => SyntaxPattern::Alternation(
            patterns
                .iter()
                .map(|p| substitute_pattern_param(p, param, value))
                .collect(),
        ),
    }
}

pub fn detect_container_closer(pattern: &SyntaxPattern) -> Option<u128> {
    let SyntaxPattern::Sequence(elements) = pattern else {
        return None;
    };
    if elements.len() < 2 {
        return None;
    }
    let last = elements.last()?;
    if last.quantifier != Quantifier::ExactOne {
        return None;
    }
    match &last.term {
        SyntaxTerm::CharRef(target) => Some(target.to_u128()),
        _ => None,
    }
}

fn propagate_char_target_table<V: Clone>(
    table: &mut HashMap<CharTarget, V>,
    members: &HashSet<u128>,
) {
    let val = members
        .iter()
        .find_map(|m| {
            CharTarget::from_u128(*m).and_then(|target| table.get(&target))
        })
        .cloned();
    if let Some(val) = val {
        for &m in members {
            if let Some(target) = CharTarget::from_u128(m) {
                table.entry(target).or_insert_with(|| val.clone());
            }
        }
    }
}

fn strip_em_or_el(s: &str) -> Option<&str> {
    if let Some(rest) = s.strip_prefix("EM ") {
        Some(rest)
    } else if let Some(rest) = s.strip_prefix("EL ") {
        Some(rest)
    } else if s == "EM" || s == "EL" {
        Some("")
    } else {
        None
    }
}

fn script_name_matches_query(name: &str, script_name: &str) -> bool {
    if name == script_name {
        return true;
    }
    let clean_target = script_name.trim_start_matches('.');
    let clean_name = name.trim_start_matches('.');
    if clean_name == clean_target
        || clean_name.starts_with(clean_target)
        || clean_name.split(':').next_back() == Some(clean_target)
    {
        return true;
    }
    // Support legacy `.EL *` snapshots alongside current `.EM *` scripts.
    if let (Some(n_rest), Some(t_rest)) =
        (strip_em_or_el(clean_name), strip_em_or_el(clean_target))
    {
        return n_rest == t_rest
            || t_rest.is_empty()
            || n_rest.starts_with(t_rest);
    }
    false
}

fn element_matches_closer(el: &SyntaxElement, closer_token: u128) -> bool {
    match &el.term {
        SyntaxTerm::CharRef(t) => {
            el.quantifier == Quantifier::ExactOne && t.to_u128() == closer_token
        }
        SyntaxTerm::CharSet {
            negated: false,
            members,
        } => {
            members.len() == 1
                && members.first().is_some_and(|t| t.to_u128() == closer_token)
        }
        _ => false,
    }
}

fn term_contains_negated_charset(term: &SyntaxTerm) -> bool {
    match term {
        SyntaxTerm::CharSet { negated: true, .. } => true,
        SyntaxTerm::Group(SyntaxPattern::Sequence(elems)) => elems
            .iter()
            .any(|e| term_contains_negated_charset(&e.term)),
        SyntaxTerm::Group(SyntaxPattern::Alternation(branches)) => branches.iter().any(|b| {
            matches!(b, SyntaxPattern::Sequence(elems) if elems.iter().any(|e| term_contains_negated_charset(&e.term)))
        }),
        _ => false,
    }
}

fn term_is_lexical_payload(term: &SyntaxTerm) -> bool {
    match term {
        SyntaxTerm::CharRange { .. } => true,
        SyntaxTerm::NamedConstruct { name, .. } if name == "script" => true,
        SyntaxTerm::CharSet {
            negated: true,
            members,
        } => members
            .iter()
            .any(|m| m.to_u128() == crate::dc::DC_ESCAPE.to_u128()),
        SyntaxTerm::Group(SyntaxPattern::Sequence(elems)) => {
            elems.iter().any(|e| term_is_lexical_payload(&e.term))
        }
        SyntaxTerm::Group(SyntaxPattern::Alternation(branches)) => branches.iter().any(|b| {
            matches!(b, SyntaxPattern::Sequence(elems) if elems.iter().any(|e| term_is_lexical_payload(&e.term)))
        }),
        _ => false,
    }
}

fn pattern_is_opaque_container(
    pattern: &SyntaxPattern,
    closer_token: u128,
) -> bool {
    let SyntaxPattern::Sequence(elements) = pattern else {
        return false;
    };
    if !elements
        .first()
        .is_some_and(|el| matches!(el.term, SyntaxTerm::SelfChar))
    {
        return true;
    }
    let Some(closer_idx) = elements
        .iter()
        .rposition(|el| element_matches_closer(el, closer_token))
    else {
        return false;
    };
    if closer_idx <= 1 {
        return false;
    }
    if closer_idx == 3
        && elements.get(1).is_some_and(|el| {
            el.quantifier == Quantifier::Optional
                && matches!(
                    &el.term,
                    SyntaxTerm::NamedConstruct { name, .. } if name == "type"
                )
        })
        && elements
            .get(2)
            .is_some_and(|el| term_contains_negated_charset(&el.term))
    {
        return true;
    }
    elements
        .get(closer_idx.saturating_sub(1))
        .is_some_and(|body_el| term_is_lexical_payload(&body_el.term))
}

pub fn extract_container_header_elements(
    pattern: &SyntaxPattern,
    closer_token: u128,
) -> Vec<SyntaxElement> {
    let SyntaxPattern::Sequence(elements) = pattern else {
        return Vec::new();
    };
    if !elements
        .first()
        .is_some_and(|el| matches!(el.term, SyntaxTerm::SelfChar))
    {
        return Vec::new();
    }
    let Some(closer_idx) = elements
        .iter()
        .rposition(|el| element_matches_closer(el, closer_token))
    else {
        return Vec::new();
    };
    let Some(middle) = elements.get(1..closer_idx) else {
        return Vec::new();
    };
    if middle.len() <= 1 {
        return Vec::new();
    }
    if middle
        .first()
        .is_some_and(|el| term_contains_negated_charset(&el.term))
    {
        return Vec::new();
    }
    let header_end = middle.len().saturating_sub(1);
    #[expect(
        clippy::expect_used,
        reason = "header_end is middle.len() - 1 which is strictly less than middle.len()"
    )]
    middle
        .get(..header_end)
        .expect("header_end is within middle bounds")
        .to_vec()
}

pub fn extract_trailing_after_closer(
    pattern: &SyntaxPattern,
    closer_token: u128,
) -> Vec<SyntaxElement> {
    let SyntaxPattern::Sequence(elements) = pattern else {
        return Vec::new();
    };
    let Some(closer_idx) = elements
        .iter()
        .rposition(|el| element_matches_closer(el, closer_token))
    else {
        return Vec::new();
    };
    let next_idx = closer_idx.saturating_add(1);
    #[expect(
        clippy::expect_used,
        reason = "closer_idx < elements.len() so closer_idx + 1 <= elements.len()"
    )]
    elements
        .get(next_idx..)
        .expect("next_idx is at most elements.len()")
        .to_vec()
}

fn pattern_is_pure_type_constructor(pattern: &SyntaxPattern) -> bool {
    let SyntaxPattern::Sequence(elements) = pattern else {
        return false;
    };
    if elements.len() < 2
        || !elements
            .first()
            .is_some_and(|el| matches!(el.term, SyntaxTerm::SelfChar))
    {
        return false;
    }
    let Some(tail) = elements.get(1..) else {
        return false;
    };
    tail.iter().all(|el| match &el.term {
        SyntaxTerm::NamedConstruct { name, subtype, .. } => {
            name == "type"
                || (name == "list"
                    && subtype.as_ref().and_then(SubtypeConstraint::as_target_str)
                        == Some("type"))
        }
        SyntaxTerm::Group(SyntaxPattern::Alternation(branches)) => branches.iter().all(|b| {
            let SyntaxPattern::Sequence(sub_elems) = b else {
                return false;
            };
            !sub_elems.is_empty()
                && sub_elems.iter().all(|se| {
                    matches!(
                        &se.term,
                        SyntaxTerm::NamedConstruct { name, subtype, .. }
                            if name == "type"
                                || (name == "list"
                                    && subtype
                                        .as_ref()
                                        .and_then(SubtypeConstraint::as_target_str)
                                        == Some("type"))
                    )
                })
        }),
        _ => false,
    })
}

/// Exclusive upper bound on already-assigned short Dcs eligible for
/// reverse `<equiv>` Unicode-to-short-Dc mapping (`0..641`).
pub const MAX_ASSIGNED_SHORT_DC_EXCLUSIVE: u32 = 641;

impl SyntaxRuleResolver for DatasetRuleResolver {
    fn seed_graph(&self) -> Option<&crate::seed_graph::SeedGraphIndex> {
        self.seed_graph.as_deref()
    }

    fn is_subtype_of(&self, sub_token: u128, super_token: u128) -> bool {
        if self.is_equivalent_to(sub_token, super_token) {
            return true;
        }
        let canon_sub = self.canonical_token(sub_token);
        let canon_super = self.canonical_token(super_token);
        self.subtypes
            .get(&canon_sub)
            .is_some_and(|supers| supers.contains(&canon_super))
    }

    #[inline]
    fn canonical_token(&self, token: u128) -> u128 {
        let Some((min_k, max_k)) = self.non_identity_canonical_bounds else {
            return token;
        };
        if token < min_k || token > max_k {
            return token;
        }
        if let Some(short_off) = token.checked_sub(0x0011_0000)
            && let Ok(off_u16) = u16::try_from(short_off)
            && off_u16 < 4096
        {
            let half = usize::from(off_u16.wrapping_shr(11));
            let word = usize::from(off_u16.wrapping_shr(6) & 31);
            let mask = 1u64.wrapping_shl(u32::from(off_u16 & 63));
            if self
                .short_dc_non_identity_canonical_bits
                .get(half)
                .and_then(|arr| arr.get(word))
                .is_some_and(|&bits| (bits & mask) == 0)
            {
                return token;
            }
        }
        // Reason for fallback: tokens not present in canonical_map are self-canonical.
        self.canonical_map.get(&token).copied().unwrap_or(token)
    }

    fn unicode_text_mapping(
        &self,
        token: u128,
        approximate: bool,
    ) -> Option<&str> {
        let (text, lossy) =
            self.unicode_text_mappings.get(&token).or_else(|| {
                self.unicode_text_mappings.get(&self.canonical_token(token))
            })?;
        if *lossy && !approximate {
            None
        } else {
            Some(text)
        }
    }

    fn equivalent_short_dc_for_unicode(
        &self,
        tokens: &[u128],
    ) -> Option<(u128, usize)> {
        let &first = tokens.first()?;
        let candidates = self.unicode_to_short_dc_by_first_cp.get(&first)?;
        for (seq, short_dc_gid) in candidates {
            if tokens.starts_with(seq.as_slice()) {
                return Some((*short_dc_gid, seq.len()));
            }
        }
        None
    }

    #[inline]
    fn is_equivalent_to(&self, token: u128, canonical: u128) -> bool {
        if token == canonical {
            return true;
        }
        let c1 = self.canonical_token(token);
        let c2 = self.canonical_token(canonical);
        if c1 == c2 {
            return true;
        }
        let Some((min_k, max_k)) = self.semantic_equiv_key_bounds else {
            return false;
        };
        if canonical < min_k
            || canonical > max_k
            || token < min_k
            || token > max_k
        {
            return false;
        }
        self.semantic_equivalents
            .get(&canonical)
            .is_some_and(|members| members.contains(&token))
    }

    fn resolve_rule(&self, target: &CharTarget) -> Option<&DcSyntaxRule> {
        self.rules.get(target)
    }

    fn resolve_named_type(&self, name: &str) -> Option<&SyntaxPattern> {
        self.named_types.get(name)
    }

    fn matches_script(&self, script_name: &str, token: u128) -> bool {
        if !self.all_script_tokens.contains(&token) {
            return false;
        }
        if let Some(set) = self.script_query_index.get(script_name) {
            return set.contains(&token);
        }
        if self
            .script_chars
            .get(script_name)
            .is_some_and(|set| set.contains(&token))
        {
            return true;
        }
        self.script_chars.iter().any(|(name, set)| {
            script_name_matches_query(name, script_name) && set.contains(&token)
        })
    }

    fn may_match_any_script(&self, token: u128) -> bool {
        self.all_script_tokens.contains(&token)
    }

    fn has_script(&self, script_name: &str) -> bool {
        self.script_query_index.contains_key(script_name)
            || self.script_chars.contains_key(script_name)
            || self
                .script_chars
                .keys()
                .any(|name| script_name_matches_query(name, script_name))
    }

    fn matches_named_type_starter(&self, name: &str, token: u128) -> bool {
        let Some(starters) = self.named_type_starters.get(name) else {
            return false;
        };
        if starters.exact_tokens.contains(&token) {
            return true;
        }
        if starters
            .ranges
            .iter()
            .any(|&(s, e)| (s..=e).contains(&token))
        {
            return true;
        }
        if !self.all_script_tokens.contains(&token) {
            return false;
        }
        starters
            .scripts
            .iter()
            .any(|script| self.matches_script(script, token))
    }

    fn closing_opener_for(&self, token: u128) -> Option<&CharTarget> {
        self.closing_delimiters.get(&token)
    }

    fn closer_for_opener(&self, opener: &CharTarget) -> Option<u128> {
        self.opener_to_closer.get(opener).copied()
    }

    fn is_deprecated(&self, target: &CharTarget) -> bool {
        self.deprecated_targets.contains_key(target)
    }

    fn preferred_replacement(
        &self,
        target: &CharTarget,
    ) -> Option<&CharTarget> {
        self.deprecated_targets.get(target).and_then(Option::as_ref)
    }

    fn container_header_elements(
        &self,
        opener: &CharTarget,
    ) -> &[SyntaxElement] {
        // Reason for fallback: Openers without container headers fall back to an empty slice.
        self.container_headers
            .get(opener)
            .map_or(&[], Vec::as_slice)
    }

    fn trailing_after_closer(&self, opener: &CharTarget) -> &[SyntaxElement] {
        // Reason for fallback: Openers without registered trailing tokens default to empty slice.
        self.trailing_after_closer
            .get(opener)
            .map_or(&[], Vec::as_slice)
    }

    fn resolve_infix_rule(
        &self,
        op_token: u128,
    ) -> Option<(&[SyntaxElement], &[SyntaxElement])> {
        self.infix_rules
            .get(&op_token)
            .map(|(lhs, rhs)| (lhs.as_slice(), rhs.as_slice()))
    }

    fn is_opaque_container(&self, opener_token: u128) -> bool {
        self.opaque_containers.contains(&opener_token)
    }

    fn framing_shape(&self, token: u128) -> FramingShape {
        if let Some(shape) = self.framing_shapes.get(&token) {
            return shape.clone();
        }
        if self.framing_shapes.is_empty()
            && (!self.rules.is_empty()
                || !self.opener_to_closer.is_empty()
                || !self.closing_delimiters.is_empty())
        {
            if let Some(target) = CharTarget::from_u128(token) {
                let closer = self.closer_for_opener(&target);
                let has_trailing =
                    !self.trailing_after_closer(&target).is_empty();
                let closing_opener = self.closing_opener_for(token).cloned();
                let rule = self.resolve_rule(&target);
                // Reason for fallback: Tokens without a recognized compound framing shape act as atomic tokens.
                return classify_rule_framing_shape_with(
                    &target,
                    rule,
                    closer,
                    has_trailing,
                    closing_opener,
                    |o| self.closer_for_opener(o),
                    |t| self.resolve_rule(t).is_some_and(is_unary_prefix_rule),
                )
                .unwrap_or(FramingShape::Atom);
            }
        }
        FramingShape::Atom
    }

    fn is_special_wrapper_token(&self, token: u128) -> bool {
        if !self.special_wrapper_tokens.is_empty() {
            return self.special_wrapper_tokens.contains(&token);
        }
        self.token_fills_role(token, DcRole::OptionalPresent)
            || self.token_fills_role(token, DcRole::OptionalAbsent)
            || self.is_representation_set(token)
    }

    fn is_splice_trigger_token(&self, token: u128) -> bool {
        if self.has_built_splice_triggers {
            return self.splice_trigger_tokens.contains(&token);
        }
        if self.token_fills_role(token, DcRole::LangSay)
            || self.token_fills_role(token, DcRole::ResolveToPin)
            || self.token_fills_role(token, DcRole::ConvertDcStringToWasm)
        {
            return true;
        }
        self.is_wasm_routine_splice_candidate(token)
            && self.resolve_wasm_definition_tokens(token).is_some()
    }

    fn is_plain_atom_dc(&self, token: u128) -> bool {
        if ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(token)
            .is_some()
        {
            return false;
        }
        if !self.excluded_atom_dc_tokens.is_empty() {
            return !self.excluded_atom_dc_tokens.contains(&token);
        }
        if let Some(pat) = self.resolve_named_type("atom_dc")
            && let Some(members) = extract_atom_dc_excluded_members(pat)
        {
            return !members
                .iter()
                .any(|m| self.is_equivalent_to(token, m.to_u128()));
        }
        false
    }

    fn token_fills_role(&self, token: u128, role: DcRole) -> bool {
        if role == DcRole::TypeToken && !self.type_tokens.is_empty() {
            if (ctb_storage_minimal::global_graph_layout::FORMAT_REGION_START
                ..=ctb_storage_minimal::global_graph_layout::FORMAT_REGION_END)
                .contains(&token)
                || self.type_tokens.contains(&token)
            {
                return true;
            }
            if !self.script_query_index.is_empty() {
                return role.matches_canonical(self.canonical_token(token));
            }
            return self.matches_script("Formats", token)
                || self.matches_script(".EM Types", token)
                || self.matches_script(".EL Types", token)
                || self.matches_script(".Semantic:Ontological", token)
                || role.matches_canonical(self.canonical_token(token));
        }
        if role == DcRole::EvaluableExpressionStarter
            && !self.evaluable_expression_starters.is_empty()
        {
            if self.evaluable_expression_starters.contains(&token) {
                return true;
            }
            if !self.script_query_index.is_empty() {
                return self.is_splice_trigger_token(token)
                    || role.matches_canonical(self.canonical_token(token));
            }
            return self.matches_script(".EM Routines", token)
                || self.matches_script(".EM Builtins", token)
                || self.matches_script(".EL Routines", token)
                || self.matches_script(".EL Builtins", token)
                || self.is_splice_trigger_token(token)
                || role.matches_canonical(self.canonical_token(token));
        }
        if matches!(
            role,
            DcRole::DeterministicWasmToken | DcRole::AllowedWasmDocumentToken
        ) && let Some(sg) = self.seed_graph()
            && sg.has_any_is_deterministic_statements()
        {
            let canonical = self.canonical_token(token);
            let is_det_wasm = sg.is_deterministic_wasm_subject(
                ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                    canonical,
                ),
            );
            if role == DcRole::DeterministicWasmToken {
                return is_det_wasm;
            }
            return is_det_wasm
                || (DcRole::AllowedWasmDocumentToken
                    .matches_canonical(canonical)
                    && !DcRole::DeterministicWasmToken
                        .matches_canonical(canonical));
        }
        if role.matches_canonical(token) {
            return true;
        }
        let canonical = self.canonical_token(token);
        if canonical != token && role.matches_canonical(canonical) {
            return true;
        }
        if role == DcRole::TypeToken
            && (self.matches_script(".EM Types", token)
                || self.matches_script(".EL Types", token)
                || self.matches_script(".Semantic:Ontological", token))
        {
            return true;
        }
        if role == DcRole::EvaluableExpressionStarter
            && (self.matches_script(".EM Routines", token)
                || self.matches_script(".EM Builtins", token)
                || self.matches_script(".EL Routines", token)
                || self.matches_script(".EL Builtins", token)
                || self.is_splice_trigger_token(token))
        {
            return true;
        }
        false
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


    /// Spot-checks that the default resolver exposes core derived facts used by
    /// the navigator and projector layers.
    #[crate::ctb_test]
    fn test_static_syntax_table_sanity() {
        let resolver = DatasetRuleResolver::load();
        assert!(resolver.resolve_named_type("number").is_some());
        assert!(resolver.resolve_named_type("string").is_some());
        assert!(resolver.resolve_named_type("value").is_some());
        assert!(resolver.resolve_rule(&CharTarget::Dc(310)).is_some());
        assert!(resolver.closer_for_opener(&CharTarget::Dc(310)).is_some());
        assert!(resolver.matches_named_type_starter(
            "value",
            DC_OPTIONAL_PRESENT.to_u128()
        ));
    }


    #[crate::ctb_test]
    fn test_seed_graph_resolver_matches_csv_dataset() -> Result<()> {
        let from_graph = DatasetRuleResolver::load();
        let from_csv = DatasetRuleResolver::load_from_embedded_dataset()?;

        assert_eq!(from_graph.named_types, from_csv.named_types);
        assert_eq!(from_graph.script_chars, from_csv.script_chars);
        assert_eq!(from_graph.closing_delimiters, from_csv.closing_delimiters);
        assert_eq!(from_graph.opener_to_closer, from_csv.opener_to_closer);
        assert_eq!(from_graph.deprecated_targets, from_csv.deprecated_targets);
        assert_eq!(from_graph.container_headers, from_csv.container_headers);
        assert_eq!(
            from_graph.trailing_after_closer,
            from_csv.trailing_after_closer
        );
        assert_eq!(from_graph.infix_rules, from_csv.infix_rules);
        assert_eq!(
            from_graph.named_type_starters,
            from_csv.named_type_starters
        );
        assert_eq!(
            from_graph.semantic_equivalents,
            from_csv.semantic_equivalents
        );
        assert_eq!(from_graph.opaque_containers, from_csv.opaque_containers);
        assert_eq!(from_graph.canonical_map, from_csv.canonical_map);
        for token in from_graph
            .unicode_text_mappings
            .keys()
            .chain(from_csv.unicode_text_mappings.keys())
        {
            assert_eq!(
                from_graph.unicode_text_mapping(*token, true),
                from_csv.unicode_text_mapping(*token, true),
                "Unicode text mapping mismatch for {}",
                DcChar::from_u128(*token),
            );
        }
        assert_eq!(from_graph.framing_shapes, from_csv.framing_shapes);
        assert_eq!(
            from_graph.special_wrapper_tokens,
            from_csv.special_wrapper_tokens
        );
        assert!(!from_graph.excluded_atom_dc_tokens.is_empty());
        assert_eq!(
            from_graph.excluded_atom_dc_tokens,
            from_csv.excluded_atom_dc_tokens
        );
        assert!(
            from_graph.is_plain_atom_dc(crate::dc::DC_BEGIN_LIST.to_u128())
        );
        assert!(!from_graph.is_plain_atom_dc(crate::dc::DC_ESCAPE.to_u128()));
        assert!(!from_graph.is_plain_atom_dc(
            crate::dc::DC_QUOTE_FOLLOWING_DC_AS_ATOM.to_u128()
        ));
        assert_eq!(from_graph.type_tokens, from_csv.type_tokens);
        assert_eq!(
            from_graph.evaluable_expression_starters,
            from_csv.evaluable_expression_starters
        );

        assert_eq!(from_graph.rules.len(), from_csv.rules.len());
        for (target, csv_rule) in &from_csv.rules {
            let graph_rule =
                from_graph.rules.get(target).with_context(|| {
                    format!("Missing rule for {target} in seed graph resolver")
                })?;
            assert_eq!(
                graph_rule.pattern, csv_rule.pattern,
                "Pattern mismatch for {target}"
            );
            assert_eq!(
                graph_rule.action, csv_rule.action,
                "Action mismatch for {target}"
            );
            assert!(
                !graph_rule.raw.is_empty(),
                "Expected non-empty canonical raw DSL for {target}"
            );
        }

        Ok(())
    }

    #[crate::ctb_test]
    fn test_authoritative_grammar_rejects_invalid_named_types() -> Result<()> {
        for (csv, expected) in [
            ("Named type,Syntax\nbroken,:[\n", "invalid syntax"),
            (
                "Named type,Syntax\nbroken,:(260){1..bad}\n",
                "invalid syntax",
            ),
            ("Named type,Syntax\nbroken\n", "has no syntax"),
            ("Named type,Syntax\nbroken,\n", "has no syntax"),
            ("Named type,Syntax\n,:(260)\n", "missing named type"),
        ] {
            let error = DatasetRuleResolver::load_from_dataset(
                &[],
                &[],
                Some(csv.as_bytes()),
            )
            .err()
            .context("Invalid named grammar was accepted")?;
            let message = format!("{error:#}");
            assert!(
                message.contains("README-named-types.csv row 2"),
                "{message}"
            );
            assert!(message.contains(expected), "{message}");
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_authoritative_grammar_rejects_invalid_quantifiers() -> Result<()> {
        for bounds in [
            "bad..3",
            "1..bad",
            "3..1",
            "bad,3",
            "1,bad",
            "3,1",
            "1..2..3",
            "1,2,3",
            "",
            "bad",
            "-1..3",
            "999999999999999999999999999999999999999999..3",
            "1..999999999999999999999999999999999999999999",
        ] {
            let raw = format!(":(260){{{bounds}}}");
            assert!(parse_dc_syntax(&raw).is_err(), "accepted {raw}");
        }
        parse_dc_syntax(":(260){1..3").unwrap_err();
        for bounds in ["2", "0..3", "..3", "1..", "..", ",3", "1,", ","] {
            parse_dc_syntax(&format!(":(260){{{bounds}}}"))?;
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_script_query_index_matches_linear_scan_across_all_queries()
    -> Result<()> {
        let resolver = DatasetRuleResolver::load_from_seed_graph()?;
        assert!(!resolver.script_query_index.is_empty());
        assert!(!resolver.all_script_tokens.is_empty());

        let queries = [
            "Formats",
            ".Formats",
            "Formats:document",
            ".Formats:document",
            "Formats:number",
            "number",
            "document",
            ".EM Types",
            ".EL Types",
            "EM Types",
            "EL Types",
            ".EM Routines",
            ".EL Routines",
            ".EM Builtins",
            ".EL Builtins",
            ".Semantic:Ontological",
            "Ontological",
            ".Styling",
            "nonexistent_script_xyz",
        ];
        let mut sample_tokens: Vec<u128> = resolver
            .all_script_tokens
            .iter()
            .copied()
            .take(64)
            .collect();
        sample_tokens.extend([0, 65, 97, 1_114_112, 2_228_224, u128::MAX]);

        for query in queries {
            let expected_has = resolver
                .script_chars
                .keys()
                .any(|name| script_name_matches_query(name, query));
            assert_eq!(
                resolver.has_script(query),
                expected_has,
                "has_script mismatch for {query:?}"
            );
            for &tok in &sample_tokens {
                let expected =
                    resolver.script_chars.iter().any(|(name, set)| {
                        script_name_matches_query(name, query)
                            && set.contains(&tok)
                    });
                assert_eq!(
                    resolver.matches_script(query, tok),
                    expected,
                    "matches_script mismatch for ({query:?}, {tok})"
                );
            }
        }
        Ok(())
    }
}
