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

//! Compiles `DcDefn`, Format metadata, and `SyntaxPattern` definitions into `DesiredDatasetState`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Returns the canonical set of single-valued property Document Characters.
#[must_use]
pub fn single_valued_property_set() -> HashSet<DcShorthand> {
    HashSet::from([
        sh(DC_CANONICAL_NAME),
        sh(DC_DESCRIPTION),
        sh(DC_PROGRAMMATIC_IDENTIFIER),
        sh(DC_CANONICAL_COMBINING_CLASS),
        sh(DC_BIDIRECTIONAL_CLASS),
        sh(DC_CASE_MAPPING_PARTNER),
        sh(DC_SYNTAX_RULE),
        sh(DC_DATA_FORMAT_DESCRIPTION),
        sh(DC_IMPLEMENTATION_SUPPORT_LEVEL),
        sh(DC_DEFAULT_FORMAT_VARIANT),
        sh(DC_DC_FORMAT_VARIATION_NICKNAME),
        sh(DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE),
    ])
}

/// Returns the default mapping from `@vary_as` nicknames to `.Formats:format_variant` shorthands.
#[must_use]
pub fn default_vary_as_to_format_variant() -> HashMap<String, DcShorthand> {
    HashMap::from([
        ("radix".to_string(), DcShorthand::Format(354)),
        ("lineEndings".to_string(), DcShorthand::Format(609)),
        ("unicodePua".to_string(), DcShorthand::Format(610)),
        ("case".to_string(), DcShorthand::Format(611)),
        ("padding".to_string(), DcShorthand::Format(612)),
        ("alphabet".to_string(), DcShorthand::Format(613)),
        ("encoding".to_string(), DcShorthand::Format(650)),
        ("licenseVariations".to_string(), DcShorthand::Format(2192)),
    ])
}

fn push_atom_dc(out: &mut Vec<DcShorthand>, tok: DcShorthand) {
    push_atom_dc_with(out, tok, default_ctbnbdl_framing_dcs());
}

/// Returns `true` if `tok` is a `.Semantic:Pattern` meta-token or framing delimiter
/// that must be escaped with `Dc 255 "Ignore following Dc"` (`255 <tok>`) whenever it
/// appears as a literal `CharTarget` operand in a `.Semantic:Pattern` value node.
#[must_use]
pub(crate) fn is_pattern_escaped_target_dc(tok: DcShorthand) -> bool {
    tok == sh(DC_START_ENCAPSULATION_BINARY)
        || tok == sh(DC_ESCAPE)
        || tok == sh(DC_BEGIN_ASSOCIATIVITY_GROUP)
        || tok == sh(DC_END_ASSOCIATIVITY_GROUP)
        || tok == sh(DC_TYPE_UNION)
        || tok == sh(DC_RANGE)
        || tok == sh(DC_SELF_REFERENCE)
        || tok == sh(DC_PATTERN_ALTERNATION)
        || tok == sh(DC_PATTERN_REPETITION)
        || tok == sh(DC_NEGATED_PATTERN)
        || tok == sh(DC_SUBPATTERN_MATCH)
        || tok == sh(DC_PATTERN_CAPTURE)
        || tok == sh(DC_PATTERN_REPLACEMENT)
        || tok == sh(DC_VALUE_RANGE)
}

pub(super) fn push_pattern_char_target(out: &mut Vec<DcShorthand>, target: &CharTarget) {
    let tok = DcShorthand::from_global_id(target.to_u128());
    if is_pattern_escaped_target_dc(tok) {
        out.push(sh(DC_ESCAPE));
    }
    out.push(tok);
}

/// Encodes a relationship statement `<verb> [atom_dc] [atom_dc]`, escaping
/// `Dc 255` (`Ignore following Dc`) and `Dc 616` (`Evaluate value as atom`) with `Dc 255`.
#[must_use]
pub fn encode_statement_tokens(
    verb: DcShorthand,
    subj: DcShorthand,
    obj: DcShorthand,
) -> Vec<DcShorthand> {
    let mut out = Vec::with_capacity(5);
    out.push(verb);
    push_atom_dc(&mut out, subj);
    push_atom_dc(&mut out, obj);
    out
}

/// Parses a relationship statement `<verb> [atom_dc] [atom_dc]` back into `(verb, subj, obj)`.
#[must_use]
pub fn parse_statement_tokens(
    tokens: &[DcShorthand],
) -> Option<(DcShorthand, DcShorthand, DcShorthand)> {
    parse_statement_tokens_with(tokens, default_ctbnbdl_framing_dcs())
}

/// Encodes a `Dc 638` (`For each`) statement over a typed `[atom_dc]` list:
/// `638 <inner_verb> [atom_dc: inner_subj] [atom_dc: inner_obj] 310 <list_type> <elem_1> 312 <elem_2> ... 311`.
#[must_use]
pub fn encode_for_each_statement_tokens(
    inner_verb: DcShorthand,
    inner_subj: DcShorthand,
    inner_obj: DcShorthand,
    list_type: DcShorthand,
    elements: &[DcShorthand],
) -> Vec<DcShorthand> {
    encode_for_each_statement_tokens_with(
        inner_verb,
        inner_subj,
        inner_obj,
        list_type,
        elements,
        default_ctbnbdl_framing_dcs(),
    )
}

/// Encodes a `Dc 638 "Distribute statement over each element"` statement from pre-coalesced
/// [`ForEachTargetSpan`] items using [`default_ctbnbdl_framing_dcs`].
#[must_use]
pub fn encode_for_each_statement_spans(
    inner_verb: DcShorthand,
    inner_subj: DcShorthand,
    inner_obj: DcShorthand,
    list_type: DcShorthand,
    spans: &[ForEachTargetSpan],
) -> Vec<DcShorthand> {
    encode_for_each_statement_spans_with(
        inner_verb,
        inner_subj,
        inner_obj,
        list_type,
        spans,
        default_ctbnbdl_framing_dcs(),
    )
}

/// Parses a `Dc 638 "Distribute statement over each element"` statement into compact
/// [`ForEachTargetSpan`] items without eagerly materializing large ranges.
#[must_use]
pub fn parse_for_each_statement_spans(
    tokens: &[DcShorthand],
) -> Option<(
    DcShorthand,
    DcShorthand,
    DcShorthand,
    DcShorthand,
    Vec<ForEachTargetSpan>,
)> {
    parse_for_each_statement_spans_with(tokens, default_ctbnbdl_framing_dcs())
}

/// Parses a `Dc 638` (`For each`) statement over a typed `[atom_dc]` list back into
/// `(inner_verb, inner_subj, inner_obj, list_type, elements)`.
#[must_use]
pub fn parse_for_each_statement_tokens(
    tokens: &[DcShorthand],
) -> Option<(
    DcShorthand,
    DcShorthand,
    DcShorthand,
    DcShorthand,
    Vec<DcShorthand>,
)> {
    parse_for_each_statement_tokens_with(tokens, default_ctbnbdl_framing_dcs())
}

/// Compiles `dc_defns`, `format_defns`, `scripts`, and `named_types_bytes` into a
/// deterministic `DesiredDatasetState`.
pub(super) fn compile_desired_dataset_state(
    dc_defns: &[DcDefn],
    format_defns: &[DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<DesiredDatasetState> {
    let mut state = DesiredDatasetState::default();

    // 1. Seed scripts from `README.scripts.csv` (and parent scripts).
    for script in known_scripts {
        insert_script_and_parents(&mut state.seed_entities, script);
    }

    // 2. Seed named syntax constructs from `README-named-types.csv`.
    if let Some(bytes) = named_types_bytes {
        let vec_bytes = bytes.to_vec();
        let table = csv_tools::parse_csv_reader(
            &vec_bytes,
            csv_tools::CsvParseOptions {
                has_header: true,
                flexible: true,
                ..Default::default()
            },
        )
        .context("Failed to parse README-named-types.csv")?;
        for row_idx in 0..table.row_count() {
            let line_no = row_idx.saturating_add(2);
            let Some(row) = table.row(row_idx) else {
                continue;
            };
            if row.iter().all(|c| c.trim().is_empty()) {
                continue;
            }
            // Reason for fallback: missing first column defaults to empty string and triggers ensure! error below.
            let name = row.first().map_or("", |s| s.trim());
            // Reason for fallback: missing second column defaults to empty string and triggers ensure! error below.
            let raw_syntax = row.get(1).map_or("", |s| s.trim());
            // Reason for fallback: optional notes column in README-named-types.csv defaults to empty string when omitted.
            let notes = row.get(2).map_or("", |s| s.trim());
            ensure!(
                !name.is_empty(),
                "README-named-types.csv row {line_no} is missing named type"
            );
            ensure!(
                !raw_syntax.is_empty(),
                "README-named-types.csv row {line_no} ('{name}') has no syntax"
            );
            let parsed = parse_dc_syntax(raw_syntax).with_context(|| {
                format!(
                    "README-named-types.csv row {line_no} ('{name}') has invalid syntax '{raw_syntax}'"
                )
            })?;
            collect_named_constructs_from_pattern(
                &parsed.pattern,
                &mut state.seed_entities,
            );
            state
                .seed_entities
                .insert(SeedEntityKey::NamedConstruct(name.to_string()));
            state.named_construct_rules.insert(
                name.to_string(),
                (parsed.pattern, raw_syntax.to_string()),
            );
            if !notes.is_empty() {
                state
                    .named_construct_descriptions
                    .insert(name.to_string(), notes.to_string());
            }
        }
    }

    // 3. Compile all Dc and Format definitions in deterministic `dc_id` order.
    let mut all_defns: Vec<&DcDefn> =
        dc_defns.iter().chain(format_defns.iter()).collect();
    all_defns.sort_by_key(|d| d.dc_id);

    state.vary_as_to_format_variant = default_vary_as_to_format_variant();
    for defn in &all_defns {
        if defn.script == ".Formats:format_variant" {
            if let Some(fmt) = &defn.format {
                if let Some(vary_as) = &fmt.vary_as {
                    if !vary_as.is_empty() {
                        state.vary_as_to_format_variant.insert(
                            vary_as.clone(),
                            DcShorthand::from_global_id(defn.dc_id),
                        );
                    }
                }
            }
        }
    }

    for defn in all_defns {
        compile_defn_statements(&mut state, defn)?;
    }

    Ok(state)
}

fn insert_script_and_parents(
    seed_entities: &mut BTreeSet<SeedEntityKey>,
    script: &str,
) {
    if script.is_empty() {
        return;
    }
    seed_entities.insert(SeedEntityKey::Script(script.to_string()));
    if let Some((parent, _)) = script.rsplit_once(':') {
        if !parent.is_empty() {
            insert_script_and_parents(seed_entities, parent);
        }
    }
}

fn compile_defn_statements(
    state: &mut DesiredDatasetState,
    defn: &DcDefn,
) -> Result<()> {
    let subj = DcShorthand::from_global_id(defn.dc_id);

    // Canonical name (`572`)
    if !defn.name.is_empty() {
        state.single_properties.insert(
            (subj, sh(DC_CANONICAL_NAME)),
            (
                make_string_value_spec(&defn.name),
                format!("{subj} name {:?}", defn.name),
            ),
        );
    }

    // Description (`573`)
    if !defn.description.is_empty() {
        state.single_properties.insert(
            (subj, sh(DC_DESCRIPTION)),
            (
                make_string_value_spec(&defn.description),
                format!("{subj} description"),
            ),
        );
    }

    // Programmatic identifier (`574`) and `@stable_ident()` (`645` + `646`)
    if let Some(ident) = &defn.ident {
        if !ident.is_empty() {
            state.single_properties.insert(
                (subj, sh(DC_PROGRAMMATIC_IDENTIFIER)),
                (
                    make_string_value_spec(ident),
                    format!("{subj} ident {ident:?}"),
                ),
            );
            if defn.stable_ident {
                state.stable_programmatic_identifiers.insert(subj);
                state.stable_ident_to_shorthand.insert(ident.clone(), subj);
            }
        }
    }

    // Character-specific properties (combining class `580`, bidi class `581`, general category `583`/`608`)
    if !matches!(subj, DcShorthand::Format(_)) {
        if defn.combining_class != 0 {
            let cc_u128 = u128::from(defn.combining_class);
            state.single_properties.insert(
                (subj, sh(DC_CANONICAL_COMBINING_CLASS)),
                (
                    make_integer_value_spec(cc_u128),
                    format!("{subj} combining class {cc_u128}"),
                ),
            );
        }

        let bidi_code = defn.bidi_class.as_str().to_string();
        let bidi_key = SeedEntityKey::BidiClass(bidi_code.clone());
        state.seed_entities.insert(bidi_key.clone());
        state.single_properties.insert(
            (subj, sh(DC_BIDIRECTIONAL_CLASS)),
            (
                ValueSpec::SeedEntity(bidi_key),
                format!("{subj} bidi {bidi_code}"),
            ),
        );

        let gc_code = defn.general_category.as_str().to_string();
        let gc_key = SeedEntityKey::GeneralCategory(gc_code.clone());
        state.seed_entities.insert(gc_key.clone());
        state.direct_statements.insert(
            (sh(DC_IS_INSTANCE_OF), subj, ValueSpec::SeedEntity(gc_key)),
            format!("Is an instance of ({subj}, {gc_code})"),
        );
    }

    // Script (`596` / `609`)
    if !defn.script.is_empty() {
        insert_script_and_parents(&mut state.seed_entities, &defn.script);
        let script_key = SeedEntityKey::Script(defn.script.clone());
        state.direct_statements.insert(
            (
                sh(DC_IS_INSTANCE_OF),
                subj,
                ValueSpec::SeedEntity(script_key),
            ),
            format!("Is an instance of ({subj}, {})", defn.script),
        );
    }

    // Case mapping partner (`582`)
    if let Some(partner_short) = defn.casing_partner {
        let partner_sh = DcShorthand::Short(partner_short);
        state.single_properties.insert(
            (subj, sh(DC_CASE_MAPPING_PARTNER)),
            (
                ValueSpec::Direct(partner_sh),
                format!("{subj} case partner {partner_sh}"),
            ),
        );
    }

    // Deprecation (`589 <subj> 517`)
    if defn.is_deprecated {
        state.direct_statements.insert(
            (
                sh(DC_IS_DEPRECATED),
                subj,
                ValueSpec::Direct(sh(DC_BOOLEAN_TRUE)),
            ),
            format!("Is deprecated ({subj})"),
        );
    }

    // Determinism (`2736 <subj> 517`)
    if defn.is_deterministic {
        state.direct_statements.insert(
            (
                sh(DC_IS_DETERMINISTIC),
                subj,
                ValueSpec::Direct(sh(DC_BOOLEAN_TRUE)),
            ),
            format!("Is deterministic ({subj})"),
        );
    }

    // Closing delimiter (`590 <subj> <opener>`)
    if let Some(opener) = defn.closes {
        state.direct_statements.insert(
            (
                sh(DC_IS_CLOSING_DELIMITER_FOR),
                subj,
                ValueSpec::Direct(opener),
            ),
            format!("Closes delimiter ({subj}, {opener})"),
        );
    }

    // `@implies(...)` -> `587 <subj> <target>`
    for imp in &defn.implies {
        let trimmed = imp.trim();
        if trimmed.is_empty() {
            continue;
        }
        let obj_spec = parse_relation_target_spec(trimmed)?;
        if let ValueSpec::PatternNode { rule, .. } = &obj_spec {
            collect_named_constructs_from_pattern(
                &rule.pattern,
                &mut state.seed_entities,
            );
        }
        state.direct_statements.insert(
            (sh(DC_IS_SUBTYPE_OF), subj, obj_spec),
            format!("Is a subtype of ({subj}, {trimmed})"),
        );
    }

    // `@based_on(...)` -> `588 <subj> <target>`
    for base in &defn.based_on {
        let trimmed = base.trim();
        if trimmed.is_empty() {
            continue;
        }
        let obj_spec = parse_relation_target_spec(trimmed)?;
        if let ValueSpec::PatternNode { rule, .. } = &obj_spec {
            collect_named_constructs_from_pattern(
                &rule.pattern,
                &mut state.seed_entities,
            );
        }
        state.direct_statements.insert(
            (sh(DC_IS_BASED_ON), subj, obj_spec),
            format!("Is based on ({subj}, {trimmed})"),
        );
    }

    // `@os(...)` -> `598 <subj> <os_format>`
    for os_raw in &defn.os_associations {
        let trimmed = os_raw.trim();
        if let Ok(os_sh) = DcShorthand::parse(trimmed) {
            state.direct_statements.insert(
                (sh(DC_IS_ASSOCIATED_WITH), subj, ValueSpec::Direct(os_sh)),
                format!("Is associated with OS ({subj}, {os_sh})"),
            );
        }
    }

    // Informal aliases (`576`) for Document Characters, or Nicknames (`575`) for Formats
    let alias_prop = if defn.format.is_some() {
        sh(DC_NICKNAME)
    } else {
        sh(DC_INFORMAL_ALIAS)
    };
    let non_empty_aliases: Vec<&str> = defn
        .aliases
        .iter()
        .map(String::as_str)
        .filter(|s| !s.is_empty())
        .collect();
    for (idx, &alias) in non_empty_aliases.iter().enumerate() {
        let spec = make_string_value_spec(alias);
        if defn.format.is_some() && non_empty_aliases.len() > 1 && idx == 0 {
            state.preferred_multi_properties.insert((
                subj,
                alias_prop,
                spec.clone(),
            ));
        }
        state.multi_properties.insert(
            (subj, alias_prop, spec),
            format!("{subj} alias {alias:?}"),
        );
    }

    // Formal aliases (`577`) + `@title(...)`
    if let Some(title) = &defn.title {
        if !title.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_FORMAL_ALIAS), make_string_value_spec(title)),
                format!("{subj} title {title:?}"),
            );
        }
    }
    for (_kind, alias) in &defn.formal_aliases {
        if !alias.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_FORMAL_ALIAS), make_string_value_spec(alias)),
                format!("{subj} formal alias {alias:?}"),
            );
        }
    }

    // Annotations (`578`)
    for ann in &defn.annotations {
        if !ann.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_ANNOTATION), make_string_value_spec(ann)),
                format!("{subj} annotation {ann:?}"),
            );
        }
    }

    // Magic signatures (`579`)
    for magic in &defn.magic_names {
        if !magic.is_empty() {
            state.multi_properties.insert(
                (subj, sh(DC_MAGIC_SIGNATURE), make_string_value_spec(magic)),
                format!("{subj} magic {magic:?}"),
            );
        }
    }

    // Cross-references (`593`)
    for xref in &defn.cross_references {
        // Reason for fallback: cross-reference without leading '>' prefix is used directly.
        let clean = xref.strip_prefix('>').unwrap_or(xref).trim();
        if clean.is_empty() {
            continue;
        }
        let val_spec = if let Ok(target_sh) = DcShorthand::parse(clean) {
            ValueSpec::Direct(target_sh)
        } else {
            make_string_value_spec(clean)
        };
        state.multi_properties.insert(
            (subj, sh(DC_CROSS_REFERENCE), val_spec),
            format!("{subj} xref {clean}"),
        );
    }

    // Decompositions (`611`..=`614` and `<prefer>` `569`+`570`)
    for decomp in &defn.decompositions {
        let Some((tag_raw, payload_raw)) = decomp.split_once('>') else {
            continue;
        };
        let tag_inner = tag_raw.trim_start_matches('<').trim();
        let (tag, ctx_raw_opt) = match tag_inner.split_once('@') {
            Some((t, c)) => (t.trim(), Some(c.trim())),
            None => (tag_inner, None),
        };
        let payload = payload_raw.trim();
        if payload.is_empty() {
            continue;
        }
        let mut payload_tokens = Vec::new();
        let mut all_shorthands = true;
        for tok_str in payload.split_whitespace() {
            if let Ok(shorthand) = DcShorthand::parse(tok_str) {
                payload_tokens.push(shorthand);
            } else {
                all_shorthands = false;
                break;
            }
        }
        let val_spec = if all_shorthands && payload_tokens.len() == 1 {
            #[expect(
                clippy::expect_used,
                reason = "payload_tokens.len() == 1 checked immediately above"
            )]
            ValueSpec::Direct(*payload_tokens.first().expect("single token"))
        } else if all_shorthands && !payload_tokens.is_empty() {
            ValueSpec::ValueNode {
                tokens: payload_tokens,
                comment: format!("<{tag_inner}> {payload}"),
            }
        } else if let Ok(expr) = parse_format_expr(payload)
            && !matches!(expr, FormatExpr::Dc(_) | FormatExpr::NamedType(_))
        {
            ValueSpec::FormatExprNode {
                expr: Box::new(expr),
                raw_comment: format!("<{tag_inner}> {payload}"),
            }
        } else {
            make_string_value_spec(payload)
        };

        if tag == "prefer" {
            state.preferred_replacements.insert(
                (subj, val_spec),
                format!("{subj} preferred replacement {payload}"),
            );
        } else {
            let decomp_dc = match tag {
                "equiv" => DC_CANONICAL_DECOMPOSITION,
                "approx" => DC_APPROXIMATE_DECOMPOSITION,
                "semantic" => DC_SEMANTIC_DECOMPOSITION,
                _ => DC_COMPATIBILITY_DECOMPOSITION,
            };
            if let Some(ctx_raw) = ctx_raw_opt
                && !ctx_raw.is_empty()
            {
                let mut ctx_tokens = Vec::new();
                let mut first_ctx_err = None;
                for tok_str in ctx_raw.split_whitespace() {
                    match DcShorthand::parse(tok_str) {
                        Ok(parsed) => ctx_tokens.push(parsed),
                        Err(e) => {
                            first_ctx_err = Some((tok_str, e));
                            break;
                        }
                    }
                }
                let ctx_spec = if first_ctx_err.is_none()
                    && ctx_tokens.len() == 1
                {
                    #[expect(
                        clippy::expect_used,
                        reason = "ctx_tokens.len() == 1 checked immediately above"
                    )]
                    ValueSpec::Direct(
                        *ctx_tokens.first().expect("single ctx token"),
                    )
                } else if first_ctx_err.is_none() {
                    ValueSpec::ValueNode {
                        tokens: ctx_tokens,
                        comment: format!("context {ctx_raw}"),
                    }
                } else if let Ok(expr) = parse_format_expr(ctx_raw)
                    && !matches!(
                        expr,
                        FormatExpr::Dc(_) | FormatExpr::NamedType(_)
                    )
                {
                    ValueSpec::FormatExprNode {
                        expr: Box::new(expr),
                        raw_comment: format!("context {ctx_raw}"),
                    }
                } else if let Some((tok_str, e)) = first_ctx_err {
                    return Err(anyhow::anyhow!(
                        "Invalid @context shorthand '{tok_str}' on {subj} <{tag_inner}>: {e}"
                    ));
                } else {
                    unreachable!(
                        "first_ctx_err is Some whenever shorthand parsing failed"
                    );
                };
                state.multi_property_contexts.insert(
                    ((subj, sh(decomp_dc), val_spec.clone()), ctx_spec),
                    format!("{subj} <{tag_inner}> context"),
                );
            }
            state.multi_properties.insert(
                (subj, sh(decomp_dc), val_spec),
                format!("{subj} <{tag_inner}> {payload}"),
            );
        }
    }

    // Syntax rule (`594`)
    if let Some(rule) = &defn.syntax {
        collect_named_constructs_from_pattern(
            &rule.pattern,
            &mut state.seed_entities,
        );
        state.single_properties.insert(
            (subj, sh(DC_SYNTAX_RULE)),
            (
                ValueSpec::PatternNode {
                    rule: Box::new(rule.clone()),
                    comment: format!("{subj} {}", rule.raw),
                },
                format!("Syntax rule ({subj}, {})", rule.raw),
            ),
        );
    }

    // Format-specific metadata (`595`, `f264`, `f636`, `f637`, `f638`)
    if let Some(fmt) = &defn.format {
        if let Some(expr) = &fmt.format_spec {
            state.single_properties.insert(
                (subj, sh(DC_DATA_FORMAT_DESCRIPTION)),
                (
                    ValueSpec::FormatExprNode {
                        expr: Box::new(expr.clone()),
                        raw_comment: format!("{subj} format spec"),
                    },
                    format!("Format spec ({subj})"),
                ),
            );
        }
        if let Some(exts) = &fmt.extensions {
            let ext_list: Vec<&str> = exts
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            for (idx, ext) in ext_list.iter().copied().enumerate() {
                let ext_spec = if crate::syntax::is_extension_regex(ext) {
                    let rule = crate::syntax::parse_extension_regex(ext)?;
                    ValueSpec::PatternNode {
                        rule: Box::new(rule),
                        comment: ext.to_string(),
                    }
                } else {
                    make_string_value_spec(ext)
                };
                if ext_list.len() > 1 && idx == 0 {
                    state.preferred_multi_properties.insert((
                        subj,
                        sh(DC_FILE_EXTENSION),
                        ext_spec.clone(),
                    ));
                }
                state.multi_properties.insert(
                    (subj, sh(DC_FILE_EXTENSION), ext_spec),
                    format!("{subj} ext {ext:?}"),
                );
            }
        }
        if let Some(mimes) = &fmt.mime {
            let mime_list: Vec<&str> = mimes
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            for (idx, mime) in mime_list.iter().copied().enumerate() {
                let spec = make_string_value_spec(mime);
                if mime_list.len() > 1 && idx == 0 {
                    state.preferred_multi_properties.insert((
                        subj,
                        sh(DC_MEDIA_TYPE),
                        spec.clone(),
                    ));
                }
                state.multi_properties.insert(
                    (subj, sh(DC_MEDIA_TYPE), spec),
                    format!("{subj} mime {mime:?}"),
                );
            }
        }
        if let Some(utis) = &fmt.uti {
            let uti_list: Vec<&str> = utis
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect();
            for (idx, uti) in uti_list.iter().copied().enumerate() {
                let spec = make_string_value_spec(uti);
                if uti_list.len() > 1 && idx == 0 {
                    state.preferred_multi_properties.insert((
                        subj,
                        sh(DC_UNIFORM_TYPE_IDENTIFIER),
                        spec.clone(),
                    ));
                }
                state.multi_properties.insert(
                    (subj, sh(DC_UNIFORM_TYPE_IDENTIFIER), spec),
                    format!("{subj} uti {uti:?}"),
                );
            }
        }
        if let Some(apple) = &fmt.apple_type {
            let trimmed = apple.trim();
            if !trimmed.is_empty() {
                state.multi_properties.insert(
                    (
                        subj,
                        sh(DC_APPLE_OS_TYPE),
                        make_string_value_spec(trimmed),
                    ),
                    format!("{subj} ostype {trimmed:?}"),
                );
            }
        }

        // Format support & test coverage on `f649` (`Collective Toolbox`)
        for (raw_opt, gen_cap_dc, dc_cap_dc) in [
            (
                fmt.import_support.as_deref(),
                DC_GENERAL_FORMAT_IMPORT_SUPPORT,
                DC_DC_FORMAT_IMPORT_SUPPORT,
            ),
            (
                fmt.export_support.as_deref(),
                DC_GENERAL_FORMAT_EXPORT_SUPPORT,
                DC_DC_FORMAT_EXPORT_SUPPORT,
            ),
            (
                fmt.tests.as_deref(),
                DC_GENERAL_FORMAT_TEST_COVERAGE,
                DC_DC_FORMAT_TEST_COVERAGE,
            ),
        ] {
            if let Some(raw) = raw_opt {
                let parsed = SupportLevel::parse(raw)?;
                for (cap_dc, lvl) in
                    [(gen_cap_dc, parsed.general), (dc_cap_dc, parsed.dc)]
                {
                    if let Some(lvl_dc) = support_level_to_dc(lvl) {
                        let ctb_subj = sh(DC_COLLECTIVE_TOOLBOX);
                        let cap_sh = sh(cap_dc);
                        let fmt_val = ValueSpec::Direct(subj);
                        state.multi_properties.insert(
                            (ctb_subj, cap_sh, fmt_val.clone()),
                            format!("{ctb_subj} {cap_sh} {subj}"),
                        );
                        state.multi_property_single_qualifiers.insert(
                                (
                                    (ctb_subj, cap_sh, fmt_val),
                                    sh(DC_IMPLEMENTATION_SUPPORT_LEVEL),
                                ),
                                (
                                    ValueSpec::Direct(sh(lvl_dc)),
                                    format!(
                                        "{ctb_subj} {cap_sh} {subj} support level {}",
                                        sh(lvl_dc)
                                    ),
                                ),
                            );
                    }
                }
            }
        }

        // Format variation nickname (`Dc 634`): `@vary_as`
        if let Some(vary_as) = &fmt.vary_as {
            if !vary_as.is_empty() {
                state.single_properties.insert(
                    (subj, sh(DC_DC_FORMAT_VARIATION_NICKNAME)),
                    (
                        make_string_value_spec(vary_as),
                        format!("{subj} vary_as {vary_as:?}"),
                    ),
                );
            }
        }

        // Format variation aspects (`Dc 632`): `@varies` and `Variant Types`
        for &target_sh in &fmt.varies {
            state.multi_properties.insert(
                (
                    subj,
                    sh(DC_FORMAT_VARIATION_ASPECT),
                    ValueSpec::Direct(target_sh),
                ),
                format!("{subj} varies {target_sh}"),
            );
        }
        if let Some(vtypes) = &fmt.variant_types {
            for vtype in
                vtypes.split(',').map(str::trim).filter(|s| !s.is_empty())
            {
                let &target_sh = state
                    .vary_as_to_format_variant
                    .get(vtype)
                    .with_context(|| {
                        format!(
                            "Unknown format variant type '{vtype}' on {subj}; no .Formats:format_variant defines @vary_as(\"{vtype}\")"
                        )
                    })?;
                state.multi_properties.insert(
                    (
                        subj,
                        sh(DC_FORMAT_VARIATION_ASPECT),
                        ValueSpec::Direct(target_sh),
                    ),
                    format!("{subj} variant_type {vtype} ({target_sh})"),
                );
            }
        }

        // Default format variant (`Dc 633`): `@default_line_ending`
        if let Some(dle) = &fmt.default_line_ending {
            let dle_sh = match dle.as_str() {
                "lf" => sh(DC_LINE_ENDING_LF),
                "cr" => sh(DC_LINE_ENDING_CR),
                "crlf" => sh(DC_LINE_ENDING_CR_LF),
                "lfcr" => sh(DC_LINE_ENDING_LF_CR),
                "rs" => sh(DC_LINE_ENDING_RS),
                "nl" => sh(DC_LINE_ENDING_NL),
                other => {
                    bail!("Unknown @default_line_ending({other:?}) on {subj}")
                }
            };
            state.single_properties.insert(
                (subj, sh(DC_DEFAULT_FORMAT_VARIANT)),
                (
                    ValueSpec::Direct(dle_sh),
                    format!("{subj} default variant {dle_sh}"),
                ),
            );
        }
    }

    Ok(())
}

fn support_level_to_dc(level: i32) -> Option<DcChar> {
    match level {
        -1 => Some(DC_SUPPORT_NOT_APPLICABLE),
        1 => Some(DC_SUPPORT_WORK_IN_PROGRESS),
        2 => Some(DC_SUPPORT_PARTIAL),
        3 => Some(DC_SUPPORT_COMPLETE),
        4 => Some(DC_SUPPORT_LOSSLESS_ROUNDTRIP),
        5 => Some(DC_SUPPORT_LOSSLESS_STRICT_VALIDATION),
        _ => None,
    }
}

fn collect_named_constructs_from_pattern(
    pattern: &SyntaxPattern,
    seed_entities: &mut BTreeSet<SeedEntityKey>,
) {
    match pattern {
        SyntaxPattern::Sequence(elements) => {
            for elem in elements {
                match &elem.term {
                    SyntaxTerm::NamedConstruct { name, subtype, .. } => {
                        if name == "script" {
                            if let Some(script_name) = subtype
                                .as_ref()
                                .and_then(SubtypeConstraint::as_target_str)
                            {
                                let normalized_script =
                                    if script_name.starts_with('.') {
                                        script_name.to_string()
                                    } else {
                                        format!(".{script_name}")
                                    };
                                insert_script_and_parents(
                                    seed_entities,
                                    &normalized_script,
                                );
                            }
                        } else {
                            seed_entities.insert(
                                SeedEntityKey::NamedConstruct(name.clone()),
                            );
                            match subtype {
                                Some(SubtypeConstraint::Pattern(
                                    nested_pat,
                                )) => {
                                    collect_named_constructs_from_pattern(
                                        nested_pat,
                                        seed_entities,
                                    );
                                }
                                Some(SubtypeConstraint::Target(trimmed)) => {
                                    if name == "list"
                                        || name.starts_with("list(")
                                    {
                                        if trimmed == "Semantic:fileflag" {
                                            insert_script_and_parents(
                                                seed_entities,
                                                ".Semantic:fileflag",
                                            );
                                        } else {
                                            seed_entities.insert(
                                                SeedEntityKey::NamedConstruct(
                                                    trimmed.clone(),
                                                ),
                                            );
                                        }
                                    } else if (name == "format"
                                        || name == "type"
                                        || name == "typed_data")
                                        && DcShorthand::parse(trimmed).is_err()
                                    {
                                        let script_name =
                                            if trimmed.starts_with('.') {
                                                trimmed.clone()
                                            } else if trimmed
                                                .starts_with("Formats:")
                                            {
                                                format!(".{trimmed}")
                                            } else {
                                                format!(".Formats:{trimmed}")
                                            };
                                        insert_script_and_parents(
                                            seed_entities,
                                            &script_name,
                                        );
                                    }
                                }
                                _ => {}
                            }
                        }
                    }
                    SyntaxTerm::Group(inner) => {
                        collect_named_constructs_from_pattern(
                            inner,
                            seed_entities,
                        );
                    }
                    _ => {}
                }
            }
        }
        SyntaxPattern::Alternation(branches) => {
            for branch in branches {
                collect_named_constructs_from_pattern(branch, seed_entities);
            }
        }
    }
}

fn parse_relation_target_spec(raw: &str) -> Result<ValueSpec> {
    if let Ok(shorthand) = DcShorthand::parse(raw) {
        return Ok(ValueSpec::Direct(shorthand));
    }
    if raw.starts_with('[') && raw.ends_with(']') {
        let rule = parse_dc_syntax(&format!(":{raw}"))?;
        return Ok(ValueSpec::PatternNode {
            rule: Box::new(rule),
            comment: raw.to_string(),
        });
    }
    if let Ok(expr) = parse_format_expr(&format!("@({raw})")) {
        return Ok(ValueSpec::FormatExprNode {
            expr: Box::new(expr),
            raw_comment: raw.to_string(),
        });
    }
    Ok(make_string_value_spec(raw))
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
    fn test_extension_regex_pattern_compilation_and_superseding() -> Result<()>
    {
        use crate::dc_def::FormatDetails;

        let mut fmt_defn =
            sample_dc_defn(192, "Internet Archive metadata XML", "IA XML");
        fmt_defn.dc_id = 2_228_416; // f192
        fmt_defn.script = ".Formats:database".to_string();
        fmt_defn.format = Some(FormatDetails {
            extensions: Some(".xml, ~_meta\\.xml$~".to_string()),
            ..FormatDetails::default()
        });
        let scripts = BTreeSet::from([".Formats:database".to_string()]);

        let (nodes1, _) = update_graph_in_memory(
            Vec::new(),
            &[],
            &[fmt_defn.clone()],
            &scripts,
            None,
        )?;

        // Verify that `~_meta\.xml$~` compiled to a pattern node starting with `600` (`Wildcard pattern`)
        let has_wildcard_pattern = nodes1
            .iter()
            .any(|n| n.tokens.first() == Some(&sh(DC_WILDCARD_PATTERN)));
        assert!(
            has_wildcard_pattern,
            "Expected ~_meta\\.xml$~ to compile into a pattern node starting with Dc 600 (Wildcard pattern)"
        );

        // Now modify the regex extension on `f192` and verify that it supersedes via `591` (`Supersedes`)
        // without retracting the `584 f192 f264` (`Has a`) statement node.
        fmt_defn.format.as_mut().unwrap().extensions =
            Some(".xml, ~^_meta\\.xml$~".to_string());
        let (nodes2, stats2) =
            update_graph_in_memory(nodes1, &[], &[fmt_defn], &scripts, None)?;
        assert_eq!(stats2.nodes_superseded, 1);
        assert_eq!(stats2.nodes_retracted, 0);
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
        Ok(())
    }


    #[crate::ctb_test]
    fn test_context_scoped_wasm_decompositions_roundtrip_and_query()
    -> Result<()> {
        let mut op = sample_dc_defn(2544, "Sequence index read", "Get");
        op.script = ".EM Routines".to_string();
        op.decompositions = vec![
            "<semantic@2576 f203>1927 260 262 280 f208 263 712 6 f199 128 7 261 1928".to_string(),
            "<semantic@2576 275>1927 260 262 280 f208 263 712 6 f199 131 7 261 1928".to_string(),
            "<semantic@f208>1927 260 262 280 f208 263 712 6 f199 135 7 261 1928".to_string(),
        ];
        let scripts = BTreeSet::from([".EM Routines".to_string()]);
        let (nodes, stats) = update_graph_in_memory(
            Vec::new(),
            std::slice::from_ref(&op),
            &[],
            &scripts,
            None,
        )?;
        assert!(stats.nodes_appended > 0);

        let index =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes.clone());
        // Unscoped lookup ignores `Dc 646 "In context of"` entries.
        assert!(
            index
                .get_wasm_definition_tokens(DcShorthand::Short(2544))
                .is_none()
        );
        // Single-token context (`f208`).
        assert!(
            index
                .get_wasm_definition_tokens_in_context(
                    DcShorthand::Short(2544),
                    &[DcShorthand::Format(208)]
                )
                .is_some()
        );
        // Exact multi-token context (`2576 f203`) beats wildcard (`2576 275`).
        let u8_toks = index
            .get_wasm_definition_tokens_in_context(
                DcShorthand::Short(2544),
                &[DcShorthand::Short(2576), DcShorthand::Format(203)],
            )
            .expect("exact u8 list context");
        let wild_toks = index
            .get_wasm_definition_tokens_in_context(
                DcShorthand::Short(2544),
                &[
                    DcShorthand::Short(2576),
                    DcShorthand::Short(2576),
                    DcShorthand::Format(203),
                ],
            )
            .expect("wildcard nested list context");
        assert_ne!(u8_toks, wild_toks);

        // Lossless reconstruction of `<semantic@...>` entries and idempotent reconciliation.
        let rec = index.reconstruct_dc_defns()?;
        let rec_op = rec
            .iter()
            .find(|d| d.short_id == Some(2544))
            .expect("reconstructed 2544");
        let expected_set: BTreeSet<String> =
            op.decompositions.iter().cloned().collect();
        let actual_set: BTreeSet<String> =
            rec_op.decompositions.iter().cloned().collect();
        assert_eq!(actual_set, expected_set);

        let (_, re_stats) = update_graph_in_memory(
            nodes,
            std::slice::from_ref(&op),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(re_stats.nodes_appended, 0);
        assert_eq!(re_stats.nodes_retracted, 0);
        Ok(())
    }


    #[crate::ctb_test]
    fn test_csv_reconciliation_cancels_retraction_and_guards_ownership_and_supersession()
    -> Result<()> {
        let mut defn =
            sample_dc_defn(900, "Test character", "Description text");
        let scripts = BTreeSet::from([".Semantic".to_string()]);

        let (nodes1, _) = update_graph_in_memory(
            Vec::new(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;

        // 1. Retract `@implies(571)` (direct `587`) and informal alias (`576` `Has a` + `Has value`),
        // then remove and re-add them -> must cancel prior `Dc 592` retractions rather than duplicating!
        let orig_implies_id = nodes1
            .iter()
            .find(|n| {
                n.tokens
                    == encode_statement_tokens(
                        sh(DC_IS_SUBTYPE_OF),
                        DcShorthand::Short(900),
                        DcShorthand::Short(571),
                    )
            })
            .context("Expected original 587 statement")?
            .id;
        let orig_alias_has_a_id = nodes1
            .iter()
            .find(|n| {
                n.tokens
                    == encode_statement_tokens(
                        sh(DC_HAS_A),
                        DcShorthand::Short(900),
                        sh(DC_INFORMAL_ALIAS),
                    )
            })
            .context("Expected original alias Has a statement")?
            .id;
        let orig_alias_val_str_id = nodes1
            .iter()
            .find(|n| n.tokens == encode_string_value_tokens("test-alias"))
            .context("Expected alias string node")?
            .id;

        let mut defn_removed = defn.clone();
        defn_removed.implies.clear();
        defn_removed.aliases.clear();
        let (nodes2, stats2) = update_graph_in_memory(
            nodes1,
            &[defn_removed],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats2.nodes_retracted, 3);

        let idx2 =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes2.clone());
        let retract_implies_id = idx2
            .retracted_by(orig_implies_id)
            .context("Expected orig_implies to be retracted")?;
        let retract_alias_has_a_id = idx2
            .retracted_by(orig_alias_has_a_id)
            .context("Expected alias Has a to be retracted")?;

        // Re-assert both `@implies(571)` and `"test-alias"`:
        let (nodes3, stats3) = update_graph_in_memory(
            nodes2.clone(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        // Must append 3 cancellation `592 615 l<retract_id>` nodes + 2 provenance nodes = 5 (zero duplicate 587/584/610 nodes!)
        assert_eq!(stats3.nodes_appended, 5);
        assert!(nodes3[nodes2.len()..nodes2.len() + 3].iter().all(|n| {
            n.tokens.first() == Some(&sh(DC_RETRACTS))
                && n.tokens.get(1) == Some(&sh(DC_ENCLOSING_DOCUMENT))
        }));
        assert!(nodes3.iter().any(|n| {
            n.tokens
                == encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(retract_implies_id),
                )
        }));
        assert!(nodes3.iter().any(|n| {
            n.tokens
                == encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(retract_alias_has_a_id),
                )
        }));
        let idx3 =
            crate::seed_graph::SeedGraphIndex::from_nodes(nodes3.clone());
        assert!(idx3.has_direct_statement(
            sh(DC_IS_SUBTYPE_OF),
            DcShorthand::Short(900),
            DcShorthand::Short(571),
        ));
        assert!(idx3.is_node_active(orig_implies_id));
        assert!(idx3.is_node_active(orig_alias_has_a_id));
        assert_eq!(
            idx3.get_multi_properties(
                DcShorthand::Short(900),
                sh(DC_INFORMAL_ALIAS),
            )
            .len(),
            1
        );
        assert_eq!(
            idx3.get_multi_properties(
                DcShorthand::Short(900),
                sh(DC_INFORMAL_ALIAS),
            )[0]
            .value,
            DcShorthand::Long(orig_alias_val_str_id)
        );
        // Subsequent reconciliation must be an exact idempotent no-op!
        let (nodes4, stats4) = update_graph_in_memory(
            nodes3.clone(),
            std::slice::from_ref(&defn),
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(stats4.nodes_appended, 0);
        assert_eq!(nodes4, nodes3);

        // 2. Retracted value node (`592 615 l<val_id>`) via CSV is un-retracted when needed again;
        // retracted via Manual is NEVER auto-cancelled by CSV reconciliation; superseded (`591`) is NOT un-retracted!
        let (mut base_nodes, _) =
            update_graph_in_memory(Vec::new(), &[], &[], &scripts, None)?;
        let manual_val_tokens =
            encode_string_value_tokens("manual-retractable-val");
        let manual_val_id =
            SYSTEM_REGION_START + u128::try_from(base_nodes.len())?;
        base_nodes.push(GraphNode {
            id: manual_val_id,
            tokens: manual_val_tokens.clone(),
            comment: "\"manual-retractable-val\"".to_string(),
            created_ns: None,
        });
        let manual_ret_id = manual_val_id + 1;
        base_nodes.push(GraphNode {
            id: manual_ret_id,
            tokens: encode_statement_tokens(
                sh(DC_RETRACTS),
                sh(DC_ENCLOSING_DOCUMENT),
                DcShorthand::Long(manual_val_id),
            ),
            comment: "Manual retract".to_string(),
            created_ns: None,
        });
        let mut prov_map = NodeProvenanceMap::default();
        prov_map.insert(NodeProvenanceEntry {
            node_id: manual_val_id,
            provenance: NodeProvenance::Manual,
            rationale: Some("Manual value".to_string()),
            allocated_file: None,
        });
        prov_map.insert(NodeProvenanceEntry {
            node_id: manual_ret_id,
            provenance: NodeProvenance::Manual,
            rationale: Some("Manual withdrawal".to_string()),
            allocated_file: None,
        });
        let mut ws = SystemGraphWriteState::from_nodes_and_provenance(
            &base_nodes,
            prov_map,
        );
        // CSV must NOT cancel the Manual retraction!
        assert!(
            ws.try_unretract_matching_node(
                &manual_val_tokens,
                NodeProvenance::Csv,
            )?
            .is_none()
        );
        // Manual actor CAN cancel a historical retraction (`592 615 l<retract_stmt_id>` targets a statement, not a value)!
        let res = ws.try_unretract_matching_node(
            &manual_val_tokens,
            NodeProvenance::Manual,
        )?;
        assert_eq!(res, Some((manual_val_id, manual_ret_id)));
        assert!(!ws.inactive_ids.contains(&manual_val_id));

        // Approach A: Writer layer MUST reject `Dc 592 "Retracts"` and `Dc 591 "Supersedes"` targeting pure value nodes!
        let csv_val_tokens = encode_string_value_tokens("csv-immutable-val");
        let csv_val_id = ws.validate_and_append_node(
            csv_val_tokens,
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let ret_val_err = ws
            .validate_and_append_node(
                encode_statement_tokens(
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(csv_val_id),
                ),
                NodeProvenance::Csv,
                None,
                None,
                DuplicatePolicy::AllowDistinctInstance,
                "test",
            )
            .unwrap_err();
        assert!(
            ret_val_err.to_string().contains("pure value node"),
            "Unexpected error: {ret_val_err}"
        );
        let sup_other_val_id = ws.validate_and_append_node(
            encode_string_value_tokens("replacement-val"),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let sup_val_err = ws
            .validate_and_append_node(
                encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(sup_other_val_id),
                    DcShorthand::Long(csv_val_id),
                ),
                NodeProvenance::Csv,
                None,
                None,
                DuplicatePolicy::AllowDistinctInstance,
                "test",
            )
            .unwrap_err();
        assert!(
            sup_val_err.to_string().contains("pure value node"),
            "Unexpected error: {sup_val_err}"
        );

        // Relationship statements CAN still be retracted, un-retracted, and superseded (and superseded statements are NOT un-retracted)!
        let csv_stmt_tokens = encode_statement_tokens(
            sh(DC_IS_BASED_ON),
            DcShorthand::Short(900),
            DcShorthand::Short(571),
        );
        let csv_stmt_id = ws.validate_and_append_node(
            csv_stmt_tokens.clone(),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let csv_ret_id = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_RETRACTS),
                sh(DC_ENCLOSING_DOCUMENT),
                DcShorthand::Long(csv_stmt_id),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::AllowDistinctInstance,
            "test",
        )?;
        assert_eq!(
            ws.try_unretract_matching_node(
                &csv_stmt_tokens,
                NodeProvenance::Csv,
            )?,
            Some((csv_stmt_id, csv_ret_id))
        );
        assert!(!ws.inactive_ids.contains(&csv_stmt_id));

        let sup_new_stmt_id = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_IS_BASED_ON),
                DcShorthand::Short(900),
                DcShorthand::Short(572),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::ForbidActiveDuplicate,
            "test",
        )?;
        let _ = ws.validate_and_append_node(
            encode_statement_tokens(
                sh(DC_SUPERSEDES),
                DcShorthand::Long(sup_new_stmt_id),
                DcShorthand::Long(csv_stmt_id),
            ),
            NodeProvenance::Csv,
            None,
            None,
            DuplicatePolicy::AllowDistinctInstance,
            "test",
        )?;
        assert!(
            ws.try_unretract_matching_node(
                &csv_stmt_tokens,
                NodeProvenance::Csv,
            )?
            .is_none()
        );
        let _ = &defn.name;
        Ok(())
    }
}
