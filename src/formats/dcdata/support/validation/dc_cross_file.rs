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

//! Cross-file Document Character equivalence, delimiter pairing, framing shape, and staged-implementation attachment validators.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Validates a sequence of Dc category files.
pub fn validate_dc_files_data<'a, I>(
    files: I,
    category_dir_label: &str,
    known_format_ids: &HashSet<usize>,
    known_decomp_tags: Option<&HashSet<String>>,
    known_named_types: Option<&HashSet<String>>,
    known_scripts: Option<&HashSet<String>>,
    known_format_with_syntax: Option<&HashSet<usize>>,
    format_registry: Option<&FormatValidationRegistry>,
    report: &mut ValidationReport,
) -> Vec<DcDefn>
where
    I: IntoIterator<Item = (&'a str, &'a [u8])>,
{
    let mut all_rows = Vec::new();
    let mut short_id_map: HashMap<usize, (String, usize)> = HashMap::new();
    let mut dc_id_map: HashMap<u128, (String, usize)> = HashMap::new();

    for (path_str, contents) in files {
        if !path_str.ends_with(".csv")
            || path_str.ends_with("schema.csv")
            || path_str.ends_with(".generated.csv")
        {
            continue;
        }

        let rows = validate_dc_category_file(contents, path_str, report);

        for row in rows {
            if let Some(scripts) = known_scripts {
                let is_valid = if row.short_id.is_some() {
                    scripts.contains(&row.script)
                } else if row.script.starts_with('.') {
                    scripts.contains(&row.script)
                } else {
                    ctb_formats_unicode::is_valid_unicode_script(&row.script)
                };
                if !is_valid {
                    report.add_error(
                        &row.source_file,
                        Some(row.line_number),
                        Some("Script"),
                        format!("Unknown script '{}'", row.script),
                        Some(
                            "Ensure script is registered in README.scripts.csv",
                        ),
                    );
                }
            }

            if let Some(short_id) = row.short_id {
                if let Some((prev_file, prev_line)) =
                    short_id_map.get(&short_id)
                {
                    report.add_error(
                        &row.source_file,
                        Some(row.line_number),
                        Some("Short"),
                        format!(
                            "Duplicate Short Dc ID {short_id} already defined in {prev_file}:{prev_line}",
                        ),
                        Some("Assign a unique Short ID to each Document Character"),
                    );
                } else {
                    short_id_map.insert(
                        short_id,
                        (row.source_file.clone(), row.line_number),
                    );
                }
            }

            if let Some((prev_file, prev_line)) = dc_id_map.get(&row.dc_id) {
                report.add_error(
                    &row.source_file,
                    Some(row.line_number),
                    Some("Dc"),
                    format!(
                        "Duplicate Dc ID {} already defined in {prev_file}:{prev_line}",
                        row.dc_id
                    ),
                    Some("Ensure each character has a unique Dc ID"),
                );
            } else {
                dc_id_map.insert(
                    row.dc_id,
                    (row.source_file.clone(), row.line_number),
                );
            }

            all_rows.push(row);
        }
    }

    let known_dc_ids: HashSet<u32> = all_rows
        .iter()
        .filter_map(|r| r.short_id)
        .filter_map(|id| u32::try_from(id).ok())
        .collect();

    let deprecated_dc_ids: HashSet<u32> = all_rows
        .iter()
        .filter(|r| r.is_deprecated)
        .filter_map(|r| r.short_id)
        .filter_map(|id| u32::try_from(id).ok())
        .collect();

    // Reason for fallback: when format_registry is not provided, no formats are considered deprecated.
    let deprecated_format_ids: HashSet<usize> = format_registry
        .map(|reg| {
            reg.formats_by_id
                .values()
                .filter(|f| f.is_deprecated)
                .map(|f| f.short_id)
                .collect()
        })
        .unwrap_or_default();

    let mut known_syntax_targets: HashSet<CharTarget> = all_rows
        .iter()
        .filter(|r| r.syntax.is_some())
        .filter_map(|r| r.short_id)
        .filter_map(|id| u32::try_from(id).ok())
        .map(CharTarget::Dc)
        .collect();
    if let Some(fmts_with_syntax) = known_format_with_syntax {
        for &fid in fmts_with_syntax {
            if let Some(format_id) =
                ctb_utilities::format_id::FormatId::from_shorthand(&format!(
                    "f{fid}"
                ))
            {
                known_syntax_targets.insert(CharTarget::Format(format_id));
            }
        }
    }

    // Validate that Short Dc IDs in the legacy contiguous region form a contiguous sequence starting from 0 with no gaps/holes
    if let Some(&max_id) = known_dc_ids.iter().max() {
        let legacy_limit =
            max_id.min(crate::updater::PREEXISTING_CONTIGUOUS_DC_MAX);
        let mut missing_ids = Vec::new();
        for id in 0..=legacy_limit {
            if !known_dc_ids.contains(&id) {
                missing_ids.push(id);
            }
        }
        if !missing_ids.is_empty() {
            let missing_str = if missing_ids.len() <= 10 {
                missing_ids
                    .iter()
                    .map(std::string::ToString::to_string)
                    .collect::<Vec<_>>()
                    .join(", ")
            } else {
                format!(
                    "{} (and {} more)",
                    missing_ids
                        .iter()
                        .take(10)
                        .map(std::string::ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", "),
                    missing_ids.len().saturating_sub(10)
                )
            };
            report.add_error(
                category_dir_label,
                None,
                Some("Short"),
                format!(
                    "Document Character Short IDs have gaps/holes. Missing {} ID(s): [{missing_str}] in range 0..={legacy_limit}",
                    missing_ids.len()
                ),
                Some("Ensure Short Dc IDs are contiguous with no missing numbers"),
            );
        }
    }

    let dc_lookup_by_short: HashMap<
        usize,
        (
            &Option<DcSyntaxRule>,
            &Option<ctb_storage_minimal::shorthand::DcShorthand>,
            &str,
            usize,
        ),
    > = all_rows
        .iter()
        .filter_map(|r| {
            r.short_id.map(|sid| {
                (
                    sid,
                    (
                        &r.syntax,
                        &r.closes,
                        r.source_file.as_str(),
                        r.line_number,
                    ),
                )
            })
        })
        .collect();

    // Build equivalence connected components for normalizing equivalent opener targets
    let mut equiv_graph: HashMap<u128, HashSet<u128>> = HashMap::new();
    let mut equiv_sources: HashSet<u128> = HashSet::new();
    let mut equiv_targets: HashSet<u128> = HashSet::new();
    for r in &all_rows {
        for decomp in &r.decompositions {
            if let Some((tag_raw, payload)) = decomp.split_once('>') {
                if tag_raw.trim_start_matches('<').trim() == "equiv" {
                    let tokens: Vec<&str> =
                        payload.split_whitespace().collect();
                    if tokens.len() == 1 {
                        if let Some(&target_tok) = tokens.first() {
                            if let Ok(sh) = ctb_storage_minimal::shorthand::DcShorthand::parse(target_tok) {
                                if let Ok(target_gid) = sh.to_global_id() {
                                    equiv_graph.entry(r.dc_id).or_default().insert(target_gid);
                                    equiv_graph.entry(target_gid).or_default().insert(r.dc_id);
                                    equiv_sources.insert(r.dc_id);
                                    equiv_targets.insert(target_gid);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(reg) = format_registry {
        for fmt_info in reg.formats_by_id.values() {
            if let Ok(fmt_sh) =
                ctb_storage_minimal::shorthand::DcShorthand::Format(
                    fmt_info.short_id,
                )
                .to_global_id()
            {
                for decomp in &fmt_info.decompositions {
                    if let Some((tag_raw, payload)) = decomp.split_once('>') {
                        if tag_raw.trim_start_matches('<').trim() == "equiv" {
                            let tokens: Vec<&str> =
                                payload.split_whitespace().collect();
                            if tokens.len() == 1 {
                                if let Some(&target_tok) = tokens.first() {
                                    if let Ok(sh) = ctb_storage_minimal::shorthand::DcShorthand::parse(target_tok) {
                                        if let Ok(target_gid) = sh.to_global_id() {
                                            equiv_graph.entry(fmt_sh).or_default().insert(target_gid);
                                            equiv_graph.entry(target_gid).or_default().insert(fmt_sh);
                                            equiv_sources.insert(fmt_sh);
                                            equiv_targets.insert(target_gid);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let is_dep = |token: u128| -> bool {
        let dc = DcChar::from_u128(token);
        if let Some(sid) = dc.to_short_dc() {
            deprecated_dc_ids.contains(&sid)
        } else if let Some(fid) =
            ctb_utilities::format_id::FormatId::from_dc_id(token)
        {
            fid.shorthand()
                .trim_start_matches('f')
                .parse::<usize>()
                .ok()
                .is_some_and(|id| deprecated_format_ids.contains(&id))
        } else {
            false
        }
    };

    let mut canonical_map: HashMap<u128, u128> = HashMap::new();
    let mut visited_equiv: HashSet<u128> = HashSet::new();
    for &node in equiv_graph.keys() {
        if visited_equiv.contains(&node) {
            continue;
        }
        let mut component: Vec<u128> = Vec::new();
        let mut queue: Vec<u128> = vec![node];
        visited_equiv.insert(node);
        while let Some(curr) = queue.pop() {
            component.push(curr);
            if let Some(neighbors) = equiv_graph.get(&curr) {
                for &neighbor in neighbors {
                    if visited_equiv.insert(neighbor) {
                        queue.push(neighbor);
                    }
                }
            }
        }

        let terminal_targets: Vec<u128> = component
            .iter()
            .copied()
            .filter(|m| {
                equiv_targets.contains(m)
                    && !equiv_sources.contains(m)
                    && !is_dep(*m)
            })
            .collect();
        let non_dep_targets: Vec<u128> = component
            .iter()
            .copied()
            .filter(|m| equiv_targets.contains(m) && !is_dep(*m))
            .collect();
        let non_dep_members: Vec<u128> =
            component.iter().copied().filter(|m| !is_dep(*m)).collect();
        let any_targets: Vec<u128> = component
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
            .or_else(|| component.iter().copied().min());

        if let Some(canonical) = canonical {
            for member in component {
                canonical_map.insert(member, canonical);
            }
        }
    }

    let are_openers_equivalent =
        |s: &ctb_storage_minimal::shorthand::DcShorthand,
         t: &ctb_storage_minimal::shorthand::DcShorthand|
         -> bool {
            if s == t {
                return true;
            }
            match (s.to_global_id(), t.to_global_id()) {
                (Ok(s_gid), Ok(t_gid)) => {
                    // Reason for fallback: tokens not in canonical_map are self-canonical.
                    let s_canon =
                        canonical_map.get(&s_gid).copied().unwrap_or(s_gid);
                    // Reason for fallback: token not in canonical_map is self-canonical.
                    let t_canon =
                        canonical_map.get(&t_gid).copied().unwrap_or(t_gid);
                    s_canon == t_canon
                }
                _ => false,
            }
        };

    let mut opener_to_closer: HashMap<u32, u128> = HashMap::new();
    let mut closing_delimiters: HashMap<u32, crate::syntax::CharTarget> =
        HashMap::new();
    for row in &all_rows {
        let Some(short_id) = row.short_id.and_then(|id| u32::try_from(id).ok())
        else {
            continue;
        };
        let Some(closes) = &row.closes else {
            continue;
        };
        let closer_u128 = DcChar::from_short(short_id).to_u128();
        let opener_target = match closes {
            ctb_storage_minimal::shorthand::DcShorthand::Short(id) => {
                u32::try_from(*id).ok().map(|sid| {
                    opener_to_closer.insert(sid, closer_u128);
                    crate::syntax::CharTarget::Dc(sid)
                })
            }
            ctb_storage_minimal::shorthand::DcShorthand::Format(id) => {
                ctb_utilities::format_id::FormatId::from_shorthand(&format!(
                    "f{id}"
                ))
                .map(crate::syntax::CharTarget::Format)
            }
            ctb_storage_minimal::shorthand::DcShorthand::Unicode(cp) => {
                Some(crate::syntax::CharTarget::Unicode(*cp))
            }
            _ => None,
        };
        if let Some(target) = opener_target {
            closing_delimiters.insert(short_id, target);
        }
    }
    for row in &all_rows {
        if matches!(row.script.as_str(), ".EM Routines" | ".EL Routines") {
            continue;
        }
        let Some(short_id) = row.short_id.and_then(|id| u32::try_from(id).ok())
        else {
            continue;
        };
        let Some(rule) = &row.syntax else {
            continue;
        };
        if let Some(closer_u128) =
            crate::syntax::detect_container_closer(&rule.pattern)
        {
            if !opener_to_closer.contains_key(&short_id) {
                opener_to_closer.insert(short_id, closer_u128);
            }
            if let Some(closer_sid) =
                DcChar::from_u128(closer_u128).to_short_dc()
            {
                closing_delimiters
                    .entry(closer_sid)
                    .or_insert(crate::syntax::CharTarget::Dc(short_id));
            }
        }
    }

    // Second pass: Validate cross-references, decompositions, and syntax rules
    for row in &all_rows {
        for xref in &row.cross_references {
            let target = if let Some(stripped) = xref.strip_prefix('>') {
                stripped
            } else {
                xref
            };
            validate_target_token(
                target,
                &row.source_file,
                row.line_number,
                "Aliases (cross-reference)",
                &known_dc_ids,
                None,
                None,
                known_format_ids,
                None,
                report,
            );
        }

        for decomp in &row.decompositions {
            let Some((tag_raw, payload)) = decomp.split_once('>') else {
                continue;
            };
            let tag_inner = tag_raw.trim_start_matches('<').trim();
            let (tag_name, ctx_raw_opt) = match tag_inner.split_once('@') {
                Some((t, c)) => (t.trim(), Some(c.trim())),
                None => (tag_inner, None),
            };
            if let Some(tags) = known_decomp_tags {
                if !tags.contains(tag_name) {
                    report.add_error(
                        &row.source_file,
                        Some(row.line_number),
                        Some("Aliases (decomposition)"),
                        format!("Unknown decomposition tag '<{tag_name}>'"),
                        Some("Ensure decomposition tag is defined in README-decompositions.csv"),
                    );
                }
            }
            if let Some(ctx_raw) = ctx_raw_opt {
                if ctx_raw.is_empty() {
                    report.add_error(
                        &row.source_file,
                        Some(row.line_number),
                        Some("Aliases (decomposition)"),
                        format!("Empty @context qualifier in decomposition '<{tag_inner}>'"),
                        Some("Provide one or more Dc or Format shorthands after '@'"),
                    );
                } else {
                    for ctx_tok in ctx_raw.split_whitespace() {
                        validate_target_token(
                            ctx_tok,
                            &row.source_file,
                            row.line_number,
                            "Aliases (decomposition)",
                            &known_dc_ids,
                            None,
                            None,
                            known_format_ids,
                            None,
                            report,
                        );
                    }
                }
            }
            let enforce_deprecation = ctx_raw_opt.is_none()
                && (tag_name == "equiv" || tag_name == "approx");
            let tag_opt = if enforce_deprecation {
                Some(tag_name)
            } else {
                None
            };
            let dep_opt = if enforce_deprecation {
                Some(&deprecated_dc_ids)
            } else {
                None
            };
            let dep_fmt_opt = if enforce_deprecation {
                Some(&deprecated_format_ids)
            } else {
                None
            };

            for token in payload.split_whitespace() {
                validate_target_token(
                    token,
                    &row.source_file,
                    row.line_number,
                    "Aliases (decomposition)",
                    &known_dc_ids,
                    dep_opt,
                    tag_opt,
                    known_format_ids,
                    dep_fmt_opt,
                    report,
                );
            }

            if tag_name == "equiv" {
                let tokens: Vec<&str> = payload.split_whitespace().collect();
                if tokens.len() > 1 {
                    if row.syntax.is_some() || row.closes.is_some() {
                        report.add_error(
                            &row.source_file,
                            Some(row.line_number),
                            Some("Aliases (decomposition)"),
                            format!(
                                "Document Character has multi-token <equiv> decomposition '{payload}' but defines a syntax rule or @closes"
                            ),
                            Some("Multi-token decompositions cannot define single-token syntax rules or @closes"),
                        );
                    }
                } else if let Some(&target_token) = tokens.first() {
                    if let Ok(shorthand) =
                        ctb_storage_minimal::shorthand::DcShorthand::parse(
                            target_token,
                        )
                    {
                        match shorthand {
                            ctb_storage_minimal::shorthand::DcShorthand::Short(target_sid) => {
                                let sid_usize = usize::try_from(target_sid).ok();
                                if let Some((target_syntax, target_closes, _target_file, _target_line)) =
                                    sid_usize.and_then(|sid| dc_lookup_by_short.get(&sid))
                                {
                                    let s_has_syntax = row.syntax.is_some();
                                    let t_has_syntax = target_syntax.is_some();
                                    if s_has_syntax != t_has_syntax {
                                        report.add_error(
                                            &row.source_file,
                                            Some(row.line_number),
                                            Some("Aliases (decomposition)"),
                                            format!(
                                                "Document Character has <equiv> relationship with '{target_token}' but their syntax rules do not match: one defines a syntax rule and the other does not"
                                            ),
                                            Some("Ensure equivalent characters define identical syntax rules or omit them consistently"),
                                        );
                                    } else if let (Some(s_rule), Some(t_rule)) = (&row.syntax, target_syntax.as_ref()) {
                                        let s_self = row.short_id.and_then(|id| u32::try_from(id).ok());
                                        let t_self = u32::try_from(target_sid).ok();
                                        let s_norm = normalize_syntax_pattern(&s_rule.pattern, s_self, &canonical_map);
                                        let t_norm = normalize_syntax_pattern(&t_rule.pattern, t_self, &canonical_map);
                                        if s_norm != t_norm || s_rule.action != t_rule.action {
                                            report.add_error(
                                                &row.source_file,
                                                Some(row.line_number),
                                                Some("Aliases (decomposition)"),
                                                format!(
                                                    "Document Character has <equiv> relationship with '{target_token}' but their syntax rules differ: '{}' vs '{}'",
                                                    s_rule.raw, t_rule.raw
                                                ),
                                                Some("Ensure equivalent characters define identical syntax rules"),
                                            );
                                        }
                                    }

                                    let s_has_closes = row.closes.is_some();
                                    let t_has_closes = target_closes.is_some();
                                    if s_has_closes != t_has_closes {
                                        report.add_error(
                                            &row.source_file,
                                            Some(row.line_number),
                                            Some("Aliases (decomposition)"),
                                            format!(
                                                "Document Character has <equiv> relationship with '{target_token}' but their @closes declarations do not match"
                                            ),
                                            Some("Ensure equivalent characters define identical @closes targets or omit them consistently"),
                                        );
                                    } else if let (Some(s_c), Some(t_c)) = (&row.closes, target_closes.as_ref()) {
                                        if !are_openers_equivalent(s_c, t_c) {
                                            report.add_error(
                                                &row.source_file,
                                                Some(row.line_number),
                                                Some("Aliases (decomposition)"),
                                                format!(
                                                    "Document Character has <equiv> relationship with '{target_token}' but their @closes targets differ: {s_c:?} vs {t_c:?}"
                                                ),
                                                Some("Ensure equivalent characters close the same construct"),
                                            );
                                        }
                                    }
                                }
                            }
                            ctb_storage_minimal::shorthand::DcShorthand::Unicode(_) => {
                                if row.syntax.is_some() || row.closes.is_some() {
                                    report.add_error(
                                        &row.source_file,
                                        Some(row.line_number),
                                        Some("Aliases (decomposition)"),
                                        format!(
                                            "Document Character has <equiv> relationship with Unicode codepoint '{target_token}' but defines a syntax rule or @closes"
                                        ),
                                        Some("Unicode codepoints cannot define syntax rules or @closes"),
                                    );
                                }
                            }
                            ctb_storage_minimal::shorthand::DcShorthand::Format(fmt_id) => {
                                if let Some(fmt_info) = format_registry.and_then(|r| r.formats_by_id.get(&fmt_id)) {
                                    if fmt_info.is_deprecated {
                                        let already_flagged = report.diagnostics.iter().any(|d| {
                                            d.file_path == row.source_file
                                                && d.row_number == Some(row.line_number)
                                                && d.message.contains("references deprecated Format ID")
                                        });
                                        if !already_flagged {
                                            report.add_error(
                                                &row.source_file,
                                                Some(row.line_number),
                                                Some("Aliases (decomposition)"),
                                                format!(
                                                    "Canonical equivalency relationship '<equiv>' references deprecated Format ID 'f{fmt_id}'"
                                                ),
                                                Some("Canonical equivalencies must target active, non-deprecated Formats"),
                                            );
                                        }
                                    }

                                    let s_has_syntax = row.syntax.is_some();
                                    let t_has_syntax = fmt_info.syntax.is_some();
                                    if s_has_syntax != t_has_syntax {
                                        report.add_error(
                                            &row.source_file,
                                            Some(row.line_number),
                                            Some("Aliases (decomposition)"),
                                            format!(
                                                "Document Character has <equiv> relationship with Format '{target_token}' but their syntax rules do not match: one defines a syntax rule and the other does not"
                                            ),
                                            Some("Ensure equivalent characters define identical syntax rules or omit them consistently"),
                                        );
                                    } else if let (Some(s_rule), Some(t_rule)) = (&row.syntax, fmt_info.syntax.as_ref()) {
                                        let s_self = row.short_id.and_then(|id| u32::try_from(id).ok());
                                        let s_norm = normalize_syntax_pattern(&s_rule.pattern, s_self, &canonical_map);
                                        let t_norm = normalize_syntax_pattern(&t_rule.pattern, None, &canonical_map);
                                        if s_norm != t_norm || s_rule.action != t_rule.action {
                                            report.add_error(
                                                &row.source_file,
                                                Some(row.line_number),
                                                Some("Aliases (decomposition)"),
                                                format!(
                                                    "Document Character has <equiv> relationship with Format '{target_token}' but their syntax rules differ: '{}' vs '{}'",
                                                    s_rule.raw, t_rule.raw
                                                ),
                                                Some("Ensure equivalent characters define identical syntax rules"),
                                            );
                                        }
                                    }

                                    let s_has_closes = row.closes.is_some();
                                    let t_has_closes = fmt_info.closes.is_some();
                                    if s_has_closes != t_has_closes {
                                        report.add_error(
                                            &row.source_file,
                                            Some(row.line_number),
                                            Some("Aliases (decomposition)"),
                                            format!(
                                                "Document Character has <equiv> relationship with Format '{target_token}' but their @closes declarations do not match"
                                            ),
                                            Some("Ensure equivalent characters define identical @closes targets or omit them consistently"),
                                        );
                                    } else if let (Some(s_c), Some(t_c)) = (&row.closes, fmt_info.closes.as_ref()) {
                                        if !are_openers_equivalent(s_c, t_c) {
                                            report.add_error(
                                                &row.source_file,
                                                Some(row.line_number),
                                                Some("Aliases (decomposition)"),
                                                format!(
                                                    "Document Character has <equiv> relationship with Format '{target_token}' but their @closes targets differ: {s_c:?} vs {t_c:?}"
                                                ),
                                                Some("Ensure equivalent characters close the same construct"),
                                            );
                                        }
                                    }
                                } else {
                                    let target_has_syntax = known_format_with_syntax
                                        .is_some_and(|set| set.contains(&fmt_id));
                                    if row.syntax.is_some() != target_has_syntax {
                                        report.add_error(
                                            &row.source_file,
                                            Some(row.line_number),
                                            Some("Aliases (decomposition)"),
                                            format!(
                                                "Document Character has <equiv> relationship with Format '{target_token}' but their syntax rules do not match: one defines a syntax rule and the other does not"
                                            ),
                                            Some("Ensure equivalent characters define identical syntax rules or omit them consistently"),
                                        );
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }

        if let Some(syntax_rule) = &row.syntax {
            let Some(short_id) = row.short_id else {
                report.add_error(
                    &row.source_file,
                    Some(row.line_number),
                    Some("Aliases"),
                    "Document Character syntax rule defined on an entry without a valid Short ID",
                    Some("Assign a Short ID to characters that define syntax rules"),
                );
                continue;
            };

            let Ok(short_id_u32) = u32::try_from(short_id) else {
                report.add_error(
                    &row.source_file,
                    Some(row.line_number),
                    Some("Short"),
                    format!("Short ID {short_id} exceeds u32 limits for syntax rule validation"),
                    Some("Ensure Short ID fits in u32"),
                );
                continue;
            };

            // Reason for fallback: when optional known_named_types set is None, start with empty set.
            let combined_named_types =
                known_named_types.cloned().unwrap_or_default();

            validate_dc_syntax(
                syntax_rule,
                short_id_u32,
                &known_dc_ids,
                known_format_ids,
                &combined_named_types,
                known_scripts,
                &known_syntax_targets,
                format_registry,
                report,
                &row.source_file,
                row.line_number,
            );

            let target = crate::syntax::CharTarget::Dc(short_id_u32);
            let closer = opener_to_closer.get(&short_id_u32).copied();
            let has_trailing = closer.is_some_and(|c| {
                !crate::syntax::extract_trailing_after_closer(
                    &syntax_rule.pattern,
                    c,
                )
                .is_empty()
            });
            let closing_opener = closing_delimiters.get(&short_id_u32).cloned();
            let shape = crate::syntax::classify_rule_framing_shape_with(
                &target,
                Some(syntax_rule),
                closer,
                has_trailing,
                closing_opener,
                |o| match o {
                    crate::syntax::CharTarget::Dc(sid) => {
                        opener_to_closer.get(sid).copied()
                    }
                    _ => None,
                },
                |t| match t {
                    crate::syntax::CharTarget::Dc(sid) => usize::try_from(*sid)
                        .ok()
                        .and_then(|s| dc_lookup_by_short.get(&s))
                        .and_then(|(syn, _, _, _)| syn.as_ref())
                        .is_some_and(crate::syntax::is_unary_prefix_rule),
                    _ => false,
                },
            );
            match shape {
                None | Some(crate::syntax::FramingShape::ValueConstraint) => {
                    report.add_error(
                        &row.source_file,
                        Some(row.line_number),
                        Some("Syntax"),
                        format!(
                            "Document Character Dc {short_id_u32} syntax rule '{}' does not conform to a valid framing shape (Paired, Closer, PrefixArity, PrefixAtomArity, PrefixVariableArity, or Infix)",
                            syntax_rule.raw
                        ),
                        Some("Ensure syntax rule starts with '~' (or defines a paired delimiter with @closes)"),
                    );
                }
                Some(ref valid_shape) => {
                    let is_equiv_alias = equiv_sources.contains(&row.dc_id);
                    if short_id_u32
                        > crate::syntax::MAX_LEGACY_FRAMING_SHORT_DC_ID
                        && !is_equiv_alias
                        && !valid_shape.is_allowed_for_new_dc()
                    {
                        report.add_error(
                            &row.source_file,
                            Some(row.line_number),
                            Some("Syntax"),
                            format!(
                                "New Document Character Dc {short_id_u32} (> {}) uses legacy non-deterministic framing shape {valid_shape:?} in syntax rule '{}'",
                                crate::syntax::MAX_LEGACY_FRAMING_SHORT_DC_ID,
                                syntax_rule.raw
                            ),
                            Some("New Document Characters with syntax rules must use deterministic Paired (@closes) or fixed-arity prefix (':~ <arg1> ... <argN>') framing"),
                        );
                    }
                }
            }
        }

        for imp in &row.implies {
            let trimmed = imp.trim();
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                if let (Some(short_id), Ok(imp_rule)) =
                    (row.short_id, parse_dc_syntax(&format!(":{trimmed}")))
                {
                    if let Ok(short_id_u32) = u32::try_from(short_id) {
                        // Reason for fallback: when optional known_named_types set is None, start with empty set.
                        let combined_named_types =
                            known_named_types.cloned().unwrap_or_default();
                        validate_dc_syntax(
                            &imp_rule,
                            short_id_u32,
                            &known_dc_ids,
                            known_format_ids,
                            &combined_named_types,
                            known_scripts,
                            &known_syntax_targets,
                            format_registry,
                            report,
                            &row.source_file,
                            row.line_number,
                        );
                    }
                }
            }
        }
    }

    all_rows
}

/// Discovers and validates all Dc category files from an embedded directory.
pub fn validate_all_dc_files(
    dc_dir: &Dir,
    known_format_ids: &HashSet<usize>,
    known_decomp_tags: Option<&HashSet<String>>,
    known_named_types: Option<&HashSet<String>>,
    known_scripts: Option<&HashSet<String>>,
    known_format_with_syntax: Option<&HashSet<usize>>,
    format_registry: Option<&FormatValidationRegistry>,
    report: &mut ValidationReport,
) -> Vec<DcDefn> {
    let mut files = Vec::new();
    for f in dc_dir.files() {
        if let Some(path_str) = f.path().to_str() {
            files.push((path_str, f.contents()));
        }
    }
    validate_dc_files_data(
        files,
        "src/formats/dcdata/data-src/categories/",
        known_format_ids,
        known_decomp_tags,
        known_named_types,
        known_scripts,
        known_format_with_syntax,
        format_registry,
        report,
    )
}

/// Discovers and validates all Dc category files from an on-disk directory.
pub fn validate_all_dc_files_from_disk(
    dc_dir: &std::path::Path,
    known_format_ids: &HashSet<usize>,
    known_decomp_tags: Option<&HashSet<String>>,
    known_named_types: Option<&HashSet<String>>,
    known_scripts: Option<&HashSet<String>>,
    known_format_with_syntax: Option<&HashSet<usize>>,
    format_registry: Option<&FormatValidationRegistry>,
    report: &mut ValidationReport,
) -> Vec<DcDefn> {
    let Ok(entries) = std::fs::read_dir(dc_dir) else {
        report.add_error(
            &dc_dir.display().to_string(),
            None,
            None,
            format!(
                "Could not read Dc categories directory at {}",
                dc_dir.display()
            ),
            None,
        );
        return Vec::new();
    };

    let mut paths = Vec::new();
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() {
            let Some(file_name) = p.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if file_name.ends_with(".csv")
                && file_name != "schema.csv"
                && !file_name.ends_with(".generated.csv")
            {
                paths.push(p);
            }
        }
    }
    paths.sort();

    let mut file_data = Vec::new();
    for p in &paths {
        let Some(file_name) = p.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if let Ok(bytes) = std::fs::read(p) {
            file_data.push((file_name.to_string(), bytes));
        } else {
            report.add_error(
                &p.display().to_string(),
                None,
                None,
                format!("Failed to read file {}", p.display()),
                None,
            );
        }
    }

    let files_iter: Vec<(&str, &[u8])> = file_data
        .iter()
        .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
        .collect();

    let mut defns = validate_dc_files_data(
        files_iter,
        &dc_dir.display().to_string(),
        known_format_ids,
        known_decomp_tags,
        known_named_types,
        known_scripts,
        known_format_with_syntax,
        format_registry,
        report,
    );
    if let Some(data_src_dir) = dc_dir.parent() {
        attach_staged_dc_impls_from_data_dir_with_known_formats(
            data_src_dir,
            &mut defns,
            Some(known_format_ids),
            format_registry,
            report,
        );
    }
    defns
}

/// Attaches already-loaded [`crate::wat::StagedDcImpl`] entries to `dc_defns` and optional
/// `format_defns` (or validates format targets against `known_format_ids` when `format_defns` is
/// not supplied).
pub fn attach_staged_dc_impls_to_defns(
    staged_impls: &[crate::wat::StagedDcImpl],
    dc_defns: &mut [DcDefn],
    format_defns: Option<&mut [DcDefn]>,
    known_format_ids: Option<&HashSet<usize>>,
    report: &mut ValidationReport,
) {
    attach_staged_dc_impls_to_defns_with_registry(
        staged_impls,
        dc_defns,
        format_defns,
        known_format_ids,
        None,
        report,
    );
}

/// Attaches already-loaded [`crate::wat::StagedDcImpl`] entries to `dc_defns` and optional
/// `format_defns`, enforcing that any `DcShorthand::Format(fid)` target belongs to
/// `.Formats:transformation`.
pub fn attach_staged_dc_impls_to_defns_with_registry(
    staged_impls: &[crate::wat::StagedDcImpl],
    dc_defns: &mut [DcDefn],
    mut format_defns: Option<&mut [DcDefn]>,
    known_format_ids: Option<&HashSet<usize>>,
    format_registry: Option<&FormatValidationRegistry>,
    report: &mut ValidationReport,
) {
    use ctb_storage_minimal::global_graph_layout::{
        SYSTEM_REGION_END, SYSTEM_REGION_START,
    };
    use ctb_storage_minimal::shorthand::DcShorthand;

    let check_endpoint = |sh: DcShorthand,
                          role_label: &str,
                          rel_path: &str,
                          dc_slice: &[DcDefn],
                          fmt_slice: Option<&[DcDefn]>,
                          known_fids: Option<&HashSet<usize>>,
                          rep: &mut ValidationReport| {
        match sh {
            DcShorthand::Short(sid) => {
                let sid_usize = usize::try_from(sid).ok();
                if !dc_slice
                    .iter()
                    .any(|d| d.format.is_none() && d.short_id == sid_usize)
                {
                    rep.add_error(
                        rel_path,
                        None,
                        Some("@converts"),
                        format!(
                            "Standalone '@converts' {role_label} targets unknown Short Dc ID {sid}"
                        ),
                        Some("Ensure the Short Dc ID is defined in categories/*.csv"),
                    );
                }
            }
            DcShorthand::Format(fid) => {
                let exists = if let Some(fdefs) = fmt_slice {
                    fdefs
                        .iter()
                        .any(|d| d.format.is_some() && d.short_id == Some(fid))
                } else if let Some(fset) = known_fids {
                    fset.contains(&fid)
                } else {
                    true
                };
                if !exists {
                    rep.add_error(
                        rel_path,
                        None,
                        Some("@converts"),
                        format!(
                            "Standalone '@converts' {role_label} targets unknown Format Dc f{fid}"
                        ),
                        Some("Ensure the Format Dc is defined in categories/formats/*.csv"),
                    );
                }
            }
            DcShorthand::Long(nid) => {
                if !(SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&nid) {
                    rep.add_error(
                        rel_path,
                        None,
                        Some("@converts"),
                        format!(
                            "Standalone '@converts' {role_label} l{nid} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
                        ),
                        None,
                    );
                }
            }
            other => {
                rep.add_error(
                    rel_path,
                    None,
                    Some("@converts"),
                    format!(
                        "Unsupported '@converts' {role_label} shorthand '{other}'"
                    ),
                    Some("Use a Short, Format, or System-block Long Dc shorthand"),
                );
            }
        }
    };

    for staged in staged_impls {
        match staged.target {
            DcShorthand::Short(short_u32) => {
                let target_short = usize::try_from(short_u32).ok();
                if let Some(defn) = dc_defns
                    .iter_mut()
                    .find(|d| d.format.is_none() && d.short_id == target_short)
                {
                    let entry = staged.to_decomposition_entry();
                    if !defn.decompositions.contains(&entry) {
                        defn.decompositions.push(entry);
                    }
                } else {
                    report.add_error(
                        &staged.rel_path,
                        None,
                        Some("Short"),
                        format!(
                            "Staged implementation targets unknown Short Dc ID {short_u32}"
                        ),
                        Some("Ensure the target Short Dc ID is defined in a category CSV"),
                    );
                }
            }
            DcShorthand::Format(fid) => {
                if let Some(fmt_slice) = format_defns.as_deref_mut() {
                    if let Some(fdefn) = fmt_slice
                        .iter_mut()
                        .find(|d| d.format.is_some() && d.short_id == Some(fid))
                    {
                        if !crate::syntax::is_transformation_format_category(
                            &fdefn.category,
                        )
                            && !crate::syntax::is_transformation_format_category(
                                &fdefn.script,
                            )
                        {
                            report.add_error(
                                &staged.rel_path,
                                None,
                                Some("Format"),
                                format!(
                                    "Staged implementation '{}' cannot be attached directly to non-transformation format f{fid} ('{}', category '{}')",
                                    staged.rel_path, fdefn.name, fdefn.category
                                ),
                                Some(
                                    "Only document transformations (.Formats:transformation) may own direct implementations; implement format converters as verbs/transformations referencing the format instead",
                                ),
                            );
                        } else {
                            let entry = staged.to_decomposition_entry();
                            if !fdefn.decompositions.contains(&entry) {
                                fdefn.decompositions.push(entry);
                            }
                        }
                    } else {
                        report.add_error(
                            &staged.rel_path,
                            None,
                            Some("Short"),
                            format!(
                                "Staged implementation targets unknown Format Dc f{fid}"
                            ),
                            Some("Ensure the target Format Dc is defined in categories/formats/*.csv"),
                        );
                    }
                } else {
                    let exists =
                        known_format_ids.is_none_or(|fids| fids.contains(&fid));
                    if !exists {
                        report.add_error(
                            &staged.rel_path,
                            None,
                            Some("Short"),
                            format!(
                                "Staged implementation targets unknown Format Dc f{fid}"
                            ),
                            Some("Ensure the target Format Dc is defined in categories/formats/*.csv"),
                        );
                    } else if let Some(reg) = format_registry
                        && !reg.is_transformation_format(fid)
                    {
                        report.add_error(
                            &staged.rel_path,
                            None,
                            Some("Format"),
                            format!(
                                "Staged implementation '{}' cannot be attached directly to non-transformation format f{fid}",
                                staged.rel_path
                            ),
                            Some(
                                "Only document transformations (.Formats:transformation) may own direct implementations; implement format converters as verbs/transformations referencing the format instead",
                            ),
                        );
                    }
                }
            }
            DcShorthand::Long(entity_id) if staged.converts.is_some() => {
                if !(SYSTEM_REGION_START..=SYSTEM_REGION_END)
                    .contains(&entity_id)
                {
                    report.add_error(
                        &staged.rel_path,
                        None,
                        Some("@dc"),
                        format!(
                            "Standalone converter '@dc l{entity_id}' is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
                        ),
                        None,
                    );
                }
                if let Some((src_sh, dst_sh)) = staged.converts {
                    let fmt_ref = format_defns.as_deref().map(|s| &*s);
                    check_endpoint(
                        src_sh,
                        "source",
                        &staged.rel_path,
                        dc_defns,
                        fmt_ref,
                        known_format_ids,
                        report,
                    );
                    check_endpoint(
                        dst_sh,
                        "destination",
                        &staged.rel_path,
                        dc_defns,
                        fmt_ref,
                        known_format_ids,
                        report,
                    );
                }
            }
            other => {
                report.add_error(
                    &staged.rel_path,
                    None,
                    Some("wat"),
                    format!("Unsupported staged implementation target '{other}'"),
                    Some("Use a Short Dc stem (e.g. 1936_...), transformation Format stem (e.g. f1680_...), or '@dc l<id>' + '@converts(<src> <dst>)'"),
                );
            }
        }
    }
}

/// Loads staged implementations from `data_src_dir` (`stage_0_impls/`, `stage_1_impls/`,
/// and `impls/`), validates each target Short Dc ID in `dc_defns`, and attaches its
/// `<semantic>...` / `<equiv>...` decomposition entry to the matching [`DcDefn`].
pub fn attach_staged_dc_impls_from_data_dir(
    data_src_dir: &Path,
    dc_defns: &mut [DcDefn],
    report: &mut ValidationReport,
) {
    attach_staged_dc_impls_from_data_dir_with_known_formats(
        data_src_dir,
        dc_defns,
        None,
        None,
        report,
    );
}

fn attach_staged_dc_impls_from_data_dir_with_known_formats(
    data_src_dir: &Path,
    dc_defns: &mut [DcDefn],
    known_format_ids: Option<&HashSet<usize>>,
    format_registry: Option<&FormatValidationRegistry>,
    report: &mut ValidationReport,
) {
    match crate::wat::load_staged_dc_impls(data_src_dir) {
        Ok((staged_impls, _raw_files)) => {
            attach_staged_dc_impls_to_defns_with_registry(
                &staged_impls,
                dc_defns,
                None,
                known_format_ids,
                format_registry,
                report,
            );
        }
        Err(err) => {
            report.add_error(
                &data_src_dir.display().to_string(),
                None,
                Some("wat"),
                format!("Failed to load staged implementations: {err:#}"),
                Some("Fix syntax or filename errors in stage_0_impls/, stage_1_impls/, or impls/"),
            );
        }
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
    use crate::format::validate_formats_category_file;
    use crate::shared::{
        SupportLevel, validate_extension_entry, validate_rust_identifier,
        validate_support_level,
    };
    use crate::syntax::{
        ActionArg, Quantifier, SubtypeConstraint, SyntaxPattern, SyntaxTerm,
    };
    use crate::updater::{
        UNIFIED_SCHEMA_HEADER, assign_and_update_dc_categories,
        assign_and_update_format_categories, generate_merged_csvs,
        read_csv_file, write_csv_file,
    };


    #[crate::ctb_test]
    fn test_equiv_and_approx_deprecated_target_validation() {
        let known_formats: HashSet<usize> = HashSet::new();

        // 1. <equiv> referencing deprecated Dc (Short ID 0 is !Null)
        let mut report_equiv_dc = ValidationReport::default();
        let csv_equiv_dc = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,!Null,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<equiv>0,\n";
        validate_dc_files_data(
            [("test.csv", &csv_equiv_dc[..])],
            "test",
            &known_formats,
            None,
            None,
            None,
            None,
            None,
            &mut report_equiv_dc,
        );
        assert!(report_equiv_dc.has_errors());
        assert!(
            report_equiv_dc
                .format_report()
                .contains("references deprecated Dc ID '0'")
        );

        // 2. <approx> referencing deprecated Dc (Short ID 0 is !Null)
        let mut report_approx_dc = ValidationReport::default();
        let csv_approx_dc = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,!Null,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<approx>0,\n";
        validate_dc_files_data(
            [("test.csv", &csv_approx_dc[..])],
            "test",
            &known_formats,
            None,
            None,
            None,
            None,
            None,
            &mut report_approx_dc,
        );
        assert!(report_approx_dc.has_errors());
        assert!(
            report_approx_dc
                .format_report()
                .contains("references deprecated Dc ID '0'")
        );

        // 3. <equiv> referencing deprecated Unicode codepoint (u17a3)
        let mut report_equiv_uni = ValidationReport::default();
        let csv_equiv_uni = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<equiv>u17a3,\n";
        validate_dc_files_data(
            [("test.csv", &csv_equiv_uni[..])],
            "test",
            &known_formats,
            None,
            None,
            None,
            None,
            None,
            &mut report_equiv_uni,
        );
        assert!(report_equiv_uni.has_errors());
        assert!(report_equiv_uni.format_report().contains(
            "references deprecated Unicode character 'u17a3' (U+17A3)"
        ));

        // 4. <approx> referencing deprecated Unicode codepoint (u0149)
        let mut report_approx_uni = ValidationReport::default();
        let csv_approx_uni = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<approx>u0149,\n";
        validate_dc_files_data(
            [("test.csv", &csv_approx_uni[..])],
            "test",
            &known_formats,
            None,
            None,
            None,
            None,
            None,
            &mut report_approx_uni,
        );
        assert!(report_approx_uni.has_errors());
        assert!(report_approx_uni.format_report().contains(
            "references deprecated Unicode character 'u0149' (U+0149)"
        ));

        // 5. Cross references and <ambiguous> may reference deprecated Dcs without error
        let mut report_allowed = ValidationReport::default();
        let csv_allowed = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,!Null,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,\">0, <ambiguous>0\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_allowed[..])],
            "test",
            &known_formats,
            None,
            None,
            None,
            None,
            None,
            &mut report_allowed,
        );
        assert!(!report_allowed.has_errors());

        // 6. Valid non-deprecated <equiv> and <approx> targets pass
        let mut report_valid = ValidationReport::default();
        let csv_valid = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,\"<equiv>u0020, <approx>0\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_valid[..])],
            "test",
            &known_formats,
            None,
            None,
            None,
            None,
            None,
            &mut report_valid,
        );
        assert!(!report_valid.has_errors());

        // 7. <equiv> referencing deprecated Format ID
        let mut report_equiv_fmt = ValidationReport::default();
        let mut fmt_registry = FormatValidationRegistry::new();
        fmt_registry.add_format(crate::syntax::FormatValidationInfo {
            short_id: 20,
            ident: Some("DeprecatedFormat".to_string()),
            category: "archive".to_string(),
            is_deprecated: true,
            ..Default::default()
        });
        let mut known_formats_with_20 = HashSet::new();
        known_formats_with_20.insert(20);
        let csv_equiv_fmt = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<equiv>f20,\n";
        validate_dc_files_data(
            [("test.csv", &csv_equiv_fmt[..])],
            "test",
            &known_formats_with_20,
            None,
            None,
            None,
            None,
            Some(&fmt_registry),
            &mut report_equiv_fmt,
        );
        assert!(report_equiv_fmt.has_errors());
        assert!(
            report_equiv_fmt
                .format_report()
                .contains("references deprecated Format ID 'f20'")
        );

        // 8. <approx> referencing deprecated Format ID
        let mut report_approx_fmt = ValidationReport::default();
        let csv_approx_fmt = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<approx>f20,\n";
        validate_dc_files_data(
            [("test.csv", &csv_approx_fmt[..])],
            "test",
            &known_formats_with_20,
            None,
            None,
            None,
            None,
            Some(&fmt_registry),
            &mut report_approx_fmt,
        );
        assert!(report_approx_fmt.has_errors());
        assert!(
            report_approx_fmt
                .format_report()
                .contains("references deprecated Format ID 'f20'")
        );
    }


    #[crate::ctb_test]
    fn test_equiv_syntax_parity_validation() {
        let known_formats: HashSet<usize> = HashSet::new();
        let mut known_named_types: HashSet<String> = HashSet::new();
        known_named_types.insert("string".to_string());

        // 1. Matching syntax passes validation
        let mut report_ok = ValidationReport::default();
        let csv_ok = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Base,0,BN,,Cc,Controls,:~ [string],\n1114113,1,Equiv,0,BN,,Po,Controls,\"<equiv>0, :~ [string]\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_ok[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_ok,
        );
        assert!(
            !report_ok.has_errors(),
            "Expected success but got: {}",
            report_ok.format_report()
        );

        // 2. Mismatched syntax (one has rule, one has None) fails validation
        let mut report_missing = ValidationReport::default();
        let csv_missing = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Base,0,BN,,Cc,Controls,:~ [string],\n1114113,1,Equiv,0,BN,,Po,Controls,<equiv>0,\n";
        validate_dc_files_data(
            [("test.csv", &csv_missing[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_missing,
        );
        assert!(report_missing.has_errors());
        assert!(
            report_missing
                .format_report()
                .contains("their syntax rules do not match")
        );

        // 3. Incompatible syntax rules fail validation
        let mut report_diff = ValidationReport::default();
        let csv_diff = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Base,0,BN,,Cc,Controls,:~ [string],\n1114113,1,Equiv,0,BN,,Po,Controls,\"<equiv>0, :~ 0\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_diff[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_diff,
        );
        assert!(report_diff.has_errors());
        assert!(
            report_diff
                .format_report()
                .contains("their syntax rules differ")
        );

        // 4. Mismatched @closes declarations fail validation
        let mut report_closes = ValidationReport::default();
        let csv_closes = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Opener,0,BN,,Cc,Controls,,\n1114113,1,CloserA,0,BN,,Po,Controls,@closes(0),\n1114114,2,CloserB,0,BN,,Po,Controls,<equiv>1,\n";
        validate_dc_files_data(
            [("test.csv", &csv_closes[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_closes,
        );
        assert!(report_closes.has_errors());
        assert!(
            report_closes
                .format_report()
                .contains("their @closes declarations do not match")
        );

        // 5. Normalized equivalent opener targets in @closes succeed
        let mut report_norm_closes = ValidationReport::default();
        let csv_norm_closes = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,OpenerA,0,BN,,Cc,Controls,,\n1114113,1,OpenerAEquiv,0,BN,,Cc,Controls,<equiv>0,\n1114114,2,CloserA,0,BN,,Po,Controls,@closes(0),\n1114115,3,CloserB,0,BN,,Po,Controls,\"<equiv>2, @closes(1)\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_norm_closes[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_norm_closes,
        );
        assert!(
            !report_norm_closes.has_errors(),
            "Expected normalized @closes to pass: {}",
            report_norm_closes.format_report()
        );

        // 6. Truly mismatched @closes targets still fail validation
        let mut report_mismatched_target = ValidationReport::default();
        let csv_mismatched_target = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,OpenerA,0,BN,,Cc,Controls,,\n1114113,1,OpenerB,0,BN,,Cc,Controls,,\n1114114,2,CloserA,0,BN,,Po,Controls,@closes(0),\n1114115,3,CloserB,0,BN,,Po,Controls,\"<equiv>2, @closes(1)\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_mismatched_target[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_mismatched_target,
        );
        assert!(report_mismatched_target.has_errors());
        assert!(
            report_mismatched_target
                .format_report()
                .contains("their @closes targets differ")
        );

        // 7. Format ID <equiv> with matching syntax passes
        let mut report_fmt_ok = ValidationReport::default();
        let mut fmt_registry_syntax = FormatValidationRegistry::new();
        let string_syntax = parse_dc_syntax(":~ [string]").unwrap();
        fmt_registry_syntax.add_format(crate::syntax::FormatValidationInfo {
            short_id: 10,
            ident: Some("TestFormat".to_string()),
            category: "text".to_string(),
            syntax: Some(string_syntax.clone()),
            ..Default::default()
        });
        let known_formats_10 = HashSet::from([10]);
        let known_fmts_syntax_10 = HashSet::from([10]);
        let csv_fmt_ok = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,\"<equiv>f10, :~ [string]\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_fmt_ok[..])],
            "test",
            &known_formats_10,
            None,
            Some(&known_named_types),
            None,
            Some(&known_fmts_syntax_10),
            Some(&fmt_registry_syntax),
            &mut report_fmt_ok,
        );
        assert!(
            !report_fmt_ok.has_errors(),
            "Expected format equiv to pass: {}",
            report_fmt_ok.format_report()
        );

        // 8. Format ID <equiv> with mismatched syntax rules fails
        let mut report_fmt_diff = ValidationReport::default();
        let csv_fmt_diff = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,\"<equiv>f10, :~ 0\",\n";
        validate_dc_files_data(
            [("test.csv", &csv_fmt_diff[..])],
            "test",
            &known_formats_10,
            None,
            Some(&known_named_types),
            None,
            Some(&known_fmts_syntax_10),
            Some(&fmt_registry_syntax),
            &mut report_fmt_diff,
        );
        assert!(report_fmt_diff.has_errors());
        assert!(
            report_fmt_diff
                .format_report()
                .contains("their syntax rules differ")
        );

        // 11. Redundant explicit syntax rule on .EM Routines fails validation
        let mut report_redundant_routine_syn = ValidationReport::default();
        let csv_redundant_routine_syn = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114368,256,void lang.say([string] text),0,BN,,!Cx,.EM Routines,\"@ident(\"\"LangSay\"\"), :~ 258 [string $text] 259\",\n";
        validate_dc_files_data(
            [("em.csv", &csv_redundant_routine_syn[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_redundant_routine_syn,
        );
        assert!(report_redundant_routine_syn.has_errors());
        assert!(
            report_redundant_routine_syn
                .format_report()
                .contains("Redundant explicit syntax rule on '.EM Routines'")
        );

        // 12. Derived syntax rule on .EM Routines from parameter declaration in Name
        let say_rule = derive_el_routine_syntax("void lang.say([string] text)")
            .unwrap()
            .unwrap();
        assert_eq!(say_rule.raw, ":~ 258 [string $text] 259");
        let assign_rule = derive_el_routine_syntax(
            "void lang.assign([identifier] identifier, [value] value)",
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            assign_rule.raw,
            ":~ 258 [identifier $identifier] 259 258 [value $value] 259"
        );
        let invoke_rule = derive_el_routine_syntax(
            "void lang.invoke([Routine] routine | [Routine name] routineName)",
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            invoke_rule.raw,
            ":~ 258 ([Routine $routine] | [Routine name $routineName]) 259"
        );
    }

    #[crate::ctb_test]
    fn test_new_dc_framing_shape_validation() {
        let known_formats: HashSet<usize> = HashSet::new();
        let known_named_types: HashSet<String> = [
            "string".to_string(),
            "number".to_string(),
            "identifier".to_string(),
            "value".to_string(),
            "atom_dc".to_string(),
        ]
        .into_iter()
        .collect();

        // 1. New Dc (> 634) with deterministic fixed-arity prefix rule passes
        let mut report_ok_prefix = ValidationReport::default();
        let csv_ok_prefix = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114747,635,NewFixedPrefix,0,BN,,!Cx,.Semantic,:~ [string] [number],\n";
        validate_dc_files_data(
            [("semantic.csv", &csv_ok_prefix[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_ok_prefix,
        );
        assert!(
            !report_ok_prefix
                .diagnostics
                .iter()
                .any(|d| d.column_name.as_deref() == Some("Syntax")),
            "Expected new fixed-arity prefix Dc to have no syntax/framing errors: {}",
            report_ok_prefix.format_report()
        );

        // 2. New Dc (> 634) with Paired (@closes) delimiter passes
        let mut report_ok_paired = ValidationReport::default();
        let csv_ok_paired = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114747,635,NewBeginBlock,0,BN,,Ps,.Semantic,:~ [^636]* 636,\n1114748,636,NewEndBlock,0,BN,,Pe,.Semantic,@closes(635),\n";
        validate_dc_files_data(
            [("semantic.csv", &csv_ok_paired[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_ok_paired,
        );
        assert!(
            !report_ok_paired
                .diagnostics
                .iter()
                .any(|d| d.column_name.as_deref() == Some("Syntax")),
            "Expected new paired Dc with @closes to have no syntax/framing errors: {}",
            report_ok_paired.format_report()
        );

        // 3. New Dc (> 634) with infix rule is rejected
        let mut report_err_infix = ValidationReport::default();
        let csv_err_infix = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114747,635,NewInfixOp,0,BN,,!Cx,.Semantic,:[identifier] ~ [value],\n";
        validate_dc_files_data(
            [("semantic.csv", &csv_err_infix[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_err_infix,
        );
        assert!(report_err_infix.has_errors());
        assert!(
            report_err_infix
                .format_report()
                .contains("uses legacy non-deterministic framing shape Infix"),
            "Got: {}",
            report_err_infix.format_report()
        );

        // 4. New Dc (> 634) with variable-arity prefix rule (without @closes) is rejected
        let mut report_err_var = ValidationReport::default();
        let csv_err_var = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114747,635,NewVarPrefix,0,BN,,!Cx,.Semantic,:~ [string]+,\n";
        validate_dc_files_data(
            [("semantic.csv", &csv_err_var[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_err_var,
        );
        assert!(report_err_var.has_errors());
        assert!(
            report_err_var
                .format_report()
                .contains("uses legacy non-deterministic framing shape PrefixVariableArity"),
            "Got: {}",
            report_err_var.format_report()
        );

        // 5. Dc with self-less rule is rejected
        let mut report_err_selfless = ValidationReport::default();
        let csv_err_selfless = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114747,635,NewSelfless,0,BN,,!Cx,.Semantic,:[string],\n";
        validate_dc_files_data(
            [("semantic.csv", &csv_err_selfless[..])],
            "test",
            &known_formats,
            None,
            Some(&known_named_types),
            None,
            None,
            None,
            &mut report_err_selfless,
        );
        assert!(report_err_selfless.has_errors());
        assert!(
            report_err_selfless
                .format_report()
                .contains("does not conform to a valid framing shape"),
            "Got: {}",
            report_err_selfless.format_report()
        );
    }


    #[crate::ctb_test]
    fn test_staged_and_csv_impl_linter_rejects_non_transformation_formats() {
        use crate::syntax::build_format_validation_registry;
        use crate::wat::{ImplStage, StagedDcImpl};

        let repo_root = crate::find_repository_root().unwrap();
        let mut fmt_report = ValidationReport::default();
        let mut format_rows =
            crate::format::validate_all_format_files_from_disk(
                &repo_root
                    .join("src/formats/dcdata/data-src/categories/formats"),
                None,
                &mut fmt_report,
            );
        let registry = build_format_validation_registry(&format_rows);
        assert!(!registry.is_transformation_format(656));
        assert!(registry.is_transformation_format(1680));

        let known_fids: HashSet<usize> =
            format_rows.iter().filter_map(|r| r.short_id).collect();
        let mut dc_defns = crate::validation::validate_all_dc_files_from_disk(
            &repo_root.join("src/formats/dcdata/data-src/categories"),
            &known_fids,
            None,
            None,
            None,
            None,
            Some(&registry),
            &mut fmt_report,
        );

        let ok_impl = StagedDcImpl {
            stage: ImplStage::Stage0,
            target: crate::DcShorthand::Format(1680),
            rel_path: "stage_0_impls/f1680_stagel3_to_wasm.wat".to_owned(),
            converts: Some((
                crate::DcShorthand::Short(2192),
                crate::DcShorthand::Short(1927),
            )),
            context_tokens: Vec::new(),
            decomp_tag: "semantic".to_owned(),
            tokens: vec![
                crate::DcShorthand::Short(1927),
                crate::DcShorthand::Short(1928),
            ],
        };
        let mut ok_report = ValidationReport::default();
        attach_staged_dc_impls_to_defns_with_registry(
            std::slice::from_ref(&ok_impl),
            &mut dc_defns,
            Some(&mut format_rows),
            Some(&known_fids),
            Some(&registry),
            &mut ok_report,
        );
        assert!(
            !ok_report.has_errors(),
            "Unexpected error: {}",
            ok_report.format_report()
        );

        let bad_impl = StagedDcImpl {
            stage: ImplStage::Stage0,
            target: crate::DcShorthand::Format(656),
            rel_path: "stage_0_impls/f656_stagel3.wat".to_owned(),
            converts: None,
            context_tokens: Vec::new(),
            decomp_tag: "semantic".to_owned(),
            tokens: vec![
                crate::DcShorthand::Short(1927),
                crate::DcShorthand::Short(1928),
            ],
        };
        let mut bad_report = ValidationReport::default();
        attach_staged_dc_impls_to_defns_with_registry(
            &[bad_impl],
            &mut dc_defns,
            Some(&mut format_rows),
            Some(&known_fids),
            Some(&registry),
            &mut bad_report,
        );
        assert!(bad_report.has_errors());
        assert!(
            bad_report
                .format_report()
                .contains("non-transformation format f656"),
            "Got: {}",
            bad_report.format_report()
        );
    }
}
