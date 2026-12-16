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

//! Single-table Document Character category CSV row and target-token validation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Parses and validates a single Dc category CSV file.
pub fn validate_dc_category_file(
    csv_bytes: &[u8],
    file_path: &str,
    report: &mut ValidationReport,
) -> Vec<DcDefn> {
    let vec_bytes = csv_bytes.to_vec();
    let table = match csv_tools::parse_csv_reader(
        &vec_bytes,
        csv_tools::CsvParseOptions {
            has_header: true,
            flexible: true,
            ..Default::default()
        },
    ) {
        Ok(t) => t,
        Err(e) => {
            report.add_error(
                file_path,
                None,
                None,
                format!("Failed to parse CSV: {e}"),
                Some("Verify CSV syntax and formatting"),
            );
            return Vec::new();
        }
    };

    let mut rows = Vec::new();
    let is_generated_csv = file_path.ends_with(".generated.csv");
    let expected_cols = if is_generated_csv { 19 } else { 10 };

    if let Some(header) = table.header() {
        if header.len() != expected_cols {
            report.add_error(
                file_path,
                Some(1),
                None,
                format!(
                    "CSV header has {} columns, expected {} columns",
                    header.len(),
                    expected_cols
                ),
                Some("Ensure CSV header matches schema"),
            );
        }
    }

    let Some(category) = std::path::Path::new(file_path)
        .file_stem()
        .and_then(|s| s.to_str())
    else {
        report.add_error(
            file_path,
            None,
            None,
            format!("Invalid category file path: unable to determine category name from '{file_path}'"),
            Some("Ensure category files have a valid filename stem (e.g. 'latin.csv')"),
        );
        return Vec::new();
    };
    let category = category.to_string();

    for i in 0..table.row_count() {
        let line_no = i.saturating_add(2);
        let row_opt = table.row(i);
        let Some(row) = row_opt else {
            continue;
        };

        if row.len() != expected_cols {
            report.add_error(
                file_path,
                Some(line_no),
                None,
                format!("Row has {} columns, expected {}", row.len(), expected_cols),
                Some("Each row in Dc categories must have columns matching schema"),
            );
        }

        // Reason for fallback: out-of-bounds column indices on malformed rows default to empty string so schema validation can report all diagnostics without indexing panics
        let get_str = |idx: usize| -> String {
            row.get(idx).map_or(String::new(), |s| s.trim().to_string())
        };

        let dc_str = get_str(0);
        let short_str = get_str(1);
        let raw_name = get_str(2);
        let combining_str = get_str(3);
        let bidi_str = get_str(4);
        let casing_str = get_str(5);
        let general_cat_str = get_str(6);
        let script = get_str(7);
        let raw_aliases_untrimmed = get_str(8);
        let description = get_str(9);

        if dc_str.is_empty() && short_str.is_empty() && raw_name.is_empty() {
            continue;
        }

        let is_generated_csv = file_path.ends_with(".generated.csv");
        let (dc_id, is_unicode_char) = if dc_str.starts_with('u') {
            match parse_unicode_shorthand(&dc_str) {
                Ok(cp) => (u128::from(cp), true),
                Err(err) => {
                    let err_msg = err.to_string();
                    if err_msg.contains("exceeds maximum") {
                        // Reason for fallback: starts_with('u') confirmed above, strip 'u' prefix for error message
                        let hex_part = dc_str.strip_prefix('u').unwrap_or("");
                        report.add_error(
                            file_path,
                            Some(line_no),
                            Some("Dc"),
                            format!("Unicode codepoint 'u{hex_part}' exceeds maximum Unicode 0x10FFFF"),
                            Some("Ensure codepoint is within 0x0..=0x10FFFF"),
                        );
                    } else if dc_str.strip_prefix('u').is_some_and(|h| {
                        !h.is_empty()
                            && h.chars().all(|c| c.is_ascii_hexdigit())
                    }) {
                        report.add_error(
                            file_path,
                            Some(line_no),
                            Some("Dc"),
                            format!(
                                "Invalid hex in Unicode reference: '{dc_str}'"
                            ),
                            Some("Must be 'u' followed by valid lowercase hex"),
                        );
                    } else {
                        report.add_error(
                            file_path,
                            Some(line_no),
                            Some("Dc"),
                            format!("Invalid Unicode notation '{dc_str}': must be 'u' followed by 1..=6 lowercase hex digits (e.g. u0020, u0b)"),
                            Some("Only lowercase u<hex> is permitted for Unicode characters in category tables"),
                        );
                    }
                    continue;
                }
            }
        } else if let Ok(v) = dc_str.parse::<u128>() {
            if v <= 1_114_111 {
                if is_generated_csv {
                    (v, true)
                } else {
                    report.add_error(
                        file_path,
                        Some(line_no),
                        Some("Dc"),
                        format!("Unicode character must use 'u<hex>' format in category tables, found decimal integer: '{dc_str}'"),
                        Some("Use 'u<hex>' (e.g. u0a, u85) for Unicode characters in category CSVs"),
                    );
                    continue;
                }
            } else {
                (v, false)
            }
        } else {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Dc"),
                format!("Invalid Global Dc ID integer or Unicode reference: '{dc_str}'"),
                Some("Must be an integer within Document Character region or 'u<hex>' for Unicode characters"),
            );
            continue;
        };

        let short_id = if is_unicode_char {
            if short_str.is_empty()
                || short_str.starts_with("308")
                || parse_unicode_shorthand(&short_str).is_ok()
            {
                None
            } else {
                report.add_error(
                    file_path,
                    Some(line_no),
                    Some("Short"),
                    format!("Invalid Short ID for Unicode character: '{short_str}'"),
                    Some("Short ID for Unicode characters must be blank, lowercase 'u<hex>', or start with 308 (case-sensitive per README.shorthand.md)"),
                );
                None
            }
        } else {
            let parsed_short = if let Ok(v) = short_str.parse::<u32>() {
                v
            } else {
                report.add_error(
                    file_path,
                    Some(line_no),
                    Some("Short"),
                    format!("Invalid Short Dc ID integer: '{short_str}'"),
                    Some("Must be a non-negative integer"),
                );
                continue;
            };

            let expected_dc =
                SHORT_DC_REGION_START.saturating_add(u128::from(parsed_short));
            if dc_id != expected_dc {
                report.add_error(
                    file_path,
                    Some(line_no),
                    Some("Dc"),
                    format!(
                        "Global Dc ID ({dc_id}) does not match SHORT_DC_REGION_START + Short ID ({expected_dc})"
                    ),
                    Some("Ensure Dc ID is offset from Short ID by 1114112"),
                );
            }

            if !(SHORT_DC_REGION_START..=SHORT_DC_REGION_END).contains(&dc_id) {
                report.add_error(
                    file_path,
                    Some(line_no),
                    Some("Dc"),
                    format!(
                        "Dc ID {dc_id} is out of the Document Characters region bounds ({SHORT_DC_REGION_START}..={SHORT_DC_REGION_END})"
                    ),
                    Some("Verify region boundaries"),
                );
            }

            let Ok(short_id_usize) = usize::try_from(parsed_short) else {
                report.add_error(
                    file_path,
                    Some(line_no),
                    Some("Short"),
                    format!("Short ID {parsed_short} exceeds usize limits"),
                    Some("Ensure Short ID fits in machine usize"),
                );
                continue;
            };

            Some(short_id_usize)
        };

        let (name, is_deprecated) = if is_unicode_char {
            #[expect(
                clippy::expect_used,
                reason = "is_unicode_char guarantees dc_id was constructed from a u32 <= 0x10_FFFF"
            )]
            let cp = u32::try_from(dc_id)
                .expect("dc_id fits in u32 for unicode chars");
            // Reason for fallback: characters without standard Unicode names use raw name from CSV category definition
            let uni_name = ctb_formats_unicode::get_unicode_name(cp)
                .unwrap_or_else(|| {
                    if let Some(stripped) = raw_name.strip_prefix('!') {
                        stripped.trim().to_string()
                    } else {
                        raw_name.trim().to_string()
                    }
                });
            let dep = ctb_formats_unicode::is_deprecated_unicode(cp);
            (uni_name, dep)
        } else {
            let dep = raw_name.starts_with('!');
            let n = if let Some(stripped) = raw_name.strip_prefix('!') {
                stripped.trim().to_string()
            } else {
                raw_name.trim().to_string()
            };
            (n, dep)
        };

        let (combining_class, bidi_class, general_category, script) =
            if is_unicode_char {
                #[expect(
                    clippy::expect_used,
                    reason = "is_unicode_char guarantees dc_id was constructed from a u32 <= 0x10_FFFF"
                )]
                let cp = u32::try_from(dc_id)
                    .expect("dc_id fits in u32 for unicode chars");
                let cc = ctb_formats_unicode::combining_class(cp);
                // Reason for fallback: unassigned Unicode codepoints default to Boundary Neutral bidi class
                let bc = validate_bidi_class(
                    ctb_formats_unicode::bidi_class_code(cp),
                )
                .unwrap_or(BidiClass::BN);
                // Reason for fallback: unassigned Unicode codepoints default to NonUnicodeControl general category
                let gc = validate_general_category(
                    ctb_formats_unicode::general_category_code(cp),
                )
                .unwrap_or(GeneralCategory::NonUnicodeControl);
                // Reason for fallback: unassigned Unicode codepoints default to Common script
                let sc = ctb_formats_unicode::script_name(cp)
                    .unwrap_or("Common")
                    .to_string();
                (cc, bc, gc, sc)
            } else {
                let cc = match validate_combining_class(&combining_str) {
                    Ok(val) => val,
                    Err(e) => {
                        report.add_error(
                            file_path,
                            Some(line_no),
                            Some("◌"),
                            format!("Invalid combining class: {e}"),
                            Some("Must be integer 0..=254"),
                        );
                        0
                    }
                };
                let bc = match validate_bidi_class(&bidi_str) {
                    Ok(b) => b,
                    Err(e) => {
                        report.add_error(
                        file_path,
                        Some(line_no),
                        Some("⇆"),
                        format!("Invalid Bidi Class: {e}"),
                        Some("Use standard Unicode Bidi class abbreviation (e.g. BN, L, ON)"),
                    );
                        BidiClass::BN
                    }
                };
                let gc = match validate_general_category(&general_cat_str) {
                    Ok(cat) => cat,
                    Err(e) => {
                        report.add_error(
                            file_path,
                            Some(line_no),
                            Some("Type"),
                            format!("Invalid General Category: {e}"),
                            Some("Use standard Unicode category or '!Cx'"),
                        );
                        GeneralCategory::NonUnicodeControl
                    }
                };
                let sc = script.trim().to_string();
                (cc, bc, gc, sc)
            };

        let casing_partner = if casing_str.is_empty() {
            None
        } else if let Ok(v) = casing_str.parse::<u32>() {
            Some(v)
        } else {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Aa"),
                format!("Invalid Casing partner ID integer: '{casing_str}'"),
                Some("Must be a short Dc ID integer if present"),
            );
            None
        };

        let parsed_col = crate::column_spec::parse_aliases_or_base_column(
            &raw_aliases_untrimmed,
            file_path,
            line_no,
            report,
            false,
        );
        let aliases = parsed_col.aliases;
        let cross_references = parsed_col.cross_references;
        let decompositions = parsed_col.decompositions;
        let raw_dc_syntax = parsed_col.syntax_raw;
        let formal_aliases = parsed_col
            .formal_aliases
            .into_iter()
            .map(|f| (f.kind, f.alias))
            .collect();
        let annotations = parsed_col.annotations;

        let dc_syntax = if matches!(
            script.as_str(),
            ".EM Routines" | ".EL Routines"
        ) {
            if raw_dc_syntax.is_some() {
                report.add_error(
                    file_path,
                    Some(line_no),
                    Some("Aliases (syntax)"),
                    "Redundant explicit syntax rule on '.EM Routines' Document Character (syntax is derived automatically from the parameter declaration in Name)"
                        .to_string(),
                    Some("Remove explicit ':...' syntax rule from Aliases and declare parameter types in Name"),
                );
            }
            match derive_el_routine_syntax(&name) {
                Ok(rule) => rule,
                Err(e) => {
                    report.add_error(
                        file_path,
                        Some(line_no),
                        Some("Name (!=deprecated)"),
                        format!("Failed to derive '.EM Routines' parameter syntax from Name '{name}': {e}"),
                        Some("Specify parameters in the form 'retType routine.name([type] paramName, ...)'"),
                    );
                    None
                }
            }
        } else if let Some(raw_syn) = &raw_dc_syntax {
            match parse_dc_syntax(raw_syn) {
                Ok(rule) => Some(rule),
                Err(e) => {
                    report.add_error(
                        file_path,
                        Some(line_no),
                        Some("Aliases (syntax)"),
                        format!("Failed to parse Dc syntax DSL rule: {e}"),
                        Some("Verify Dc syntax DSL grammar"),
                    );
                    None
                }
            }
        } else {
            None
        };

        let (row_category, format_details) = if let Some(fmt_cat) = script
            .strip_prefix(".Formats:")
            .or_else(|| script.strip_prefix("Formats:"))
        {
            let cat_trimmed = fmt_cat.trim();
            if cat_trimmed.is_empty() {
                report.add_error(
                    file_path,
                    Some(line_no),
                    Some("Script"),
                    "Format script '.Formats:' is missing category name (e.g. '.Formats:calendar')".to_string(),
                    Some("Specify category name after '.Formats:'"),
                );
            }
            let formatted_cat = if cat_trimmed.starts_with("format_") {
                cat_trimmed.to_string()
            } else {
                format!("format_{cat_trimmed}")
            };
            (
                formatted_cat,
                Some(crate::dc_def::FormatDetails {
                    implies: None,
                    based_on: None,
                    chain: None,
                    format_spec: None,
                    extensions: None,
                    mime: None,
                    uti: None,
                    apple_type: None,
                    nicknames: if parsed_col.nicknames.is_empty() {
                        None
                    } else {
                        Some(parsed_col.nicknames.join(", "))
                    },
                    import_support: None,
                    export_support: None,
                    tests: None,
                    variant_types: None,
                    title: parsed_col.title.clone(),
                    default_line_ending: parsed_col.default_line_ending.clone(),
                    vary_as: parsed_col.vary_as.clone(),
                    varies: parsed_col.varies.clone(),
                }),
            )
        } else {
            (category.clone(), None)
        };

        if parsed_col.stable_ident && parsed_col.rust_ident.is_none() {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Aliases"),
                "Document Character has '@stable_ident()' but is missing an '@ident(\"...\")' declaration".to_string(),
                Some("Add an '@ident(\"...\")' declaration before marking it with '@stable_ident()'"),
            );
        }

        rows.push(DcDefn {
            dc_id,
            short_id,
            ident: parsed_col.rust_ident,
            stable_ident: parsed_col.stable_ident,
            title: parsed_col.title,
            name,
            category: row_category,
            combining_class,
            bidi_class,
            casing_partner,
            general_category,
            script,
            is_deprecated,
            is_deterministic: parsed_col.is_deterministic,
            decompositions,
            aliases,
            formal_aliases,
            cross_references,
            annotations,
            implies: parsed_col.implies,
            based_on: parsed_col.based_on,
            os_associations: parsed_col.os_associations,
            magic_names: parsed_col.magic_names,
            syntax: dc_syntax,
            closes: parsed_col.closes,
            description,
            format: format_details,
            source_file: file_path.to_string(),
            line_number: line_no,
        });
    }

    rows
}

/// Validates target references strictly (Dc short IDs, lowercase Unicode `uXXXX`, Formats `fXX`).
pub(super) fn collect_format_ids_from_expr(
    expr: &crate::format_spec::FormatExpr,
    ids: &mut Vec<usize>,
) {
    match expr {
        crate::format_spec::FormatExpr::Dc(
            ctb_storage_minimal::shorthand::DcShorthand::Format(fmt_id),
        ) => {
            ids.push(*fmt_id);
        }
        crate::format_spec::FormatExpr::Convert(l, r)
        | crate::format_spec::FormatExpr::Transmute(l, r)
        | crate::format_spec::FormatExpr::Transform(l, r) => {
            collect_format_ids_from_expr(l, ids);
            collect_format_ids_from_expr(r, ids);
        }
        crate::format_spec::FormatExpr::Union(children)
        | crate::format_spec::FormatExpr::Intersection(children) => {
            for child in children {
                collect_format_ids_from_expr(child, ids);
            }
        }
        crate::format_spec::FormatExpr::Apply { target, params } => {
            collect_format_ids_from_expr(target, ids);
            for p in params {
                match &p.value {
                    crate::format_spec::ParamValue::Dc(
                        ctb_storage_minimal::shorthand::DcShorthand::Format(
                            fmt_id,
                        ),
                    ) => {
                        ids.push(*fmt_id);
                    }
                    crate::format_spec::ParamValue::Expr(sub) => {
                        collect_format_ids_from_expr(sub, ids);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

pub(super) fn validate_target_token(
    token: &str,
    source_file: &str,
    line_no: usize,
    col_name: &str,
    known_dc_ids: &HashSet<u32>,
    deprecated_dc_ids: Option<&HashSet<u32>>,
    tag_name: Option<&str>,
    known_format_ids: &HashSet<usize>,
    deprecated_format_ids: Option<&HashSet<usize>>,
    report: &mut ValidationReport,
) {
    let trimmed = token.trim();
    if trimmed.contains('(') && trimmed.ends_with(')') {
        if let Ok(expr) = crate::format_spec::parse_format_expr(trimmed) {
            if let Err(e) = crate::format_spec::validate_format_expr(&expr) {
                report.add_error(
                    source_file,
                    Some(line_no),
                    Some(col_name),
                    format!("Invalid format specification in '{trimmed}': {e}"),
                    Some("Ensure valid format specification syntax and parameters"),
                );
            }
            let mut fmt_ids = Vec::new();
            collect_format_ids_from_expr(&expr, &mut fmt_ids);
            for fmt_id in fmt_ids {
                if !known_format_ids.contains(&fmt_id) {
                    report.add_error(
                        source_file,
                        Some(line_no),
                        Some(col_name),
                        format!(
                            "Referenced Format ID 'f{fmt_id}' does not exist in formats registry"
                        ),
                        Some(
                            "Ensure referenced format ID is defined in formats category files",
                        ),
                    );
                } else if let (Some(dep_fmts), Some(tag)) =
                    (deprecated_format_ids, tag_name)
                {
                    if dep_fmts.contains(&fmt_id) {
                        report.add_error(
                            source_file,
                            Some(line_no),
                            Some(col_name),
                            format!(
                                "Canonical equivalency or approximate relationship '<{tag}>' references deprecated Format ID 'f{fmt_id}'"
                            ),
                            Some("Canonical equivalencies and approximations must target active, non-deprecated Formats"),
                        );
                    }
                }
            }
            return;
        }
        // If it failed to parse as format spec, fall through to single token validation
    }

    let clean = token
        .trim()
        .trim_matches(|c| c == '(' || c == ')' || c == '>' || c == '<');
    if clean.is_empty() {
        return;
    }

    let Some(target) = parse_target_token(clean) else {
        report.add_error(
            source_file,
            Some(line_no),
            Some(col_name),
            format!(
                "Invalid target reference token '{clean}': must be a Short Dc ID (e.g. 240), format ID (e.g. f80), or lowercase Unicode hex (e.g. u12ab)"
            ),
            Some("Use canonical format IDs (f80), lowercase Unicode hex (u0020), or Short Dc IDs (240)"),
        );
        return;
    };

    match target {
        CharTarget::Format(fmt_id) => {
            let short_id = fmt_id
                .dc_id()
                .and_then(|dc| {
                    dc.checked_sub(
                        ctb_storage_minimal::global_graph_layout::FORMAT_REGION_START,
                    )
                })
                .and_then(|v| usize::try_from(v).ok());
            if short_id.is_none_or(|id| !known_format_ids.contains(&id)) {
                let shorthand = fmt_id.shorthand();
                report.add_error(
                    source_file,
                    Some(line_no),
                    Some(col_name),
                    format!("Referenced Format ID '{shorthand}' does not exist in formats registry"),
                    Some("Ensure referenced format ID is defined in formats category files"),
                );
            } else if let (Some(dep_fmts), Some(tag)) =
                (deprecated_format_ids, tag_name)
            {
                if short_id.is_some_and(|id| dep_fmts.contains(&id)) {
                    let shorthand = fmt_id.shorthand();
                    report.add_error(
                        source_file,
                        Some(line_no),
                        Some(col_name),
                        format!(
                            "Canonical equivalency or approximate relationship '<{tag}>' references deprecated Format ID '{shorthand}'"
                        ),
                        Some("Canonical equivalencies and approximations must target active, non-deprecated Formats"),
                    );
                }
            }
        }
        CharTarget::FormatRegionEnd => {
            report.add_error(
                source_file,
                Some(line_no),
                Some(col_name),
                format!(
                    "Referenced Format ID 'f{}' does not exist in formats registry",
                    ctb_storage_minimal::shorthand::MAX_FORMAT_ID
                ),
                Some("Ensure referenced format ID is defined in formats category files"),
            );
        }
        CharTarget::Unicode(cp) => {
            if !ctb_formats_unicode::is_assigned_unicode(cp) {
                report.add_error(
                    source_file,
                    Some(line_no),
                    Some(col_name),
                    format!(
                        "Referenced Unicode codepoint 'u{cp:04x}' (U+{cp:04X}) is not an assigned Unicode character"
                    ),
                    Some("Ensure referenced Unicode character exists in Unicode standard"),
                );
            } else if let Some(tag) = tag_name {
                if ctb_formats_unicode::is_deprecated_unicode(cp) {
                    report.add_error(
                        source_file,
                        Some(line_no),
                        Some(col_name),
                        format!(
                            "Canonical equivalency or approximate relationship '<{tag}>' references deprecated Unicode character 'u{cp:04x}' (U+{cp:04X})"
                        ),
                        Some("Canonical equivalencies and approximations must target active, non-deprecated Unicode characters"),
                    );
                }
            }
        }
        CharTarget::Dc(target_dc) => {
            if !known_dc_ids.contains(&target_dc) {
                report.add_error(
                    source_file,
                    Some(line_no),
                    Some(col_name),
                    format!("Referenced Dc ID '{target_dc}' does not exist in Document Characters registry"),
                    Some("Ensure referenced Dc ID is defined in a Dc category file"),
                );
            } else if let (Some(dep_ids), Some(tag)) =
                (deprecated_dc_ids, tag_name)
            {
                if dep_ids.contains(&target_dc) {
                    report.add_error(
                        source_file,
                        Some(line_no),
                        Some(col_name),
                        format!(
                            "Canonical equivalency or approximate relationship '<{tag}>' references deprecated Dc ID '{target_dc}'"
                        ),
                        Some("Canonical equivalencies and approximations must target active, non-deprecated Document Characters"),
                    );
                }
            }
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
    fn test_strict_target_token_rules() {
        // Valid Short Dc IDs
        assert_eq!(parse_target_token("246"), Some(CharTarget::Dc(246)));
        assert_eq!(parse_target_token("0"), Some(CharTarget::Dc(0)));

        // Valid Format IDs
        assert_eq!(
            parse_target_token("f80"),
            Some(CharTarget::Format(
                ctb_utilities::format_id::FormatId::from_shorthand("f80")
                    .unwrap()
            ))
        );
        assert_eq!(
            parse_target_token("f0"),
            Some(CharTarget::Format(
                ctb_utilities::format_id::FormatId::from_shorthand("f0")
                    .unwrap()
            ))
        );

        // Valid Unicode codepoints (lowercase hex only)
        assert_eq!(
            parse_target_token("u0020"),
            Some(CharTarget::Unicode(0x20))
        );
        assert_eq!(
            parse_target_token("u12ab"),
            Some(CharTarget::Unicode(0x12ab))
        );
        assert_eq!(parse_target_token("u0"), Some(CharTarget::Unicode(0)));

        // Rejected format variants
        assert_eq!(parse_target_token("format 80"), None);
        assert_eq!(parse_target_token("format80"), None);
        assert_eq!(parse_target_token("F80"), None);
        assert_eq!(parse_target_token("fmt80"), None);

        // Rejected Unicode variants (uppercase, U+, u+)
        assert_eq!(parse_target_token("U+12AB"), None);
        assert_eq!(parse_target_token("U+12ab"), None);
        assert_eq!(parse_target_token("u12AB"), None);
        assert_eq!(parse_target_token("u+0020"), None);
        assert_eq!(parse_target_token("U0020"), None);
        assert_eq!(parse_target_token("u1234567"), None); // Too long
    }

    #[crate::ctb_test]
    fn test_dc_syntax_dsl_parser() {
        // Comment rule: :~ [^248 255]+ 248
        let rule1 = parse_dc_syntax(":~ [^248 255]+ 248").unwrap();
        assert!(rule1.action.is_none());
        if let SyntaxPattern::Sequence(elements) = &rule1.pattern {
            assert_eq!(elements.len(), 3);
            assert_eq!(elements[0].term, SyntaxTerm::SelfChar);
            assert_eq!(
                elements[1].term,
                SyntaxTerm::CharSet {
                    negated: true,
                    members: vec![CharTarget::Dc(248), CharTarget::Dc(255)],
                }
            );
            assert_eq!(elements[1].quantifier, Quantifier::OneOrMore);
            assert_eq!(
                elements[2].term,
                SyntaxTerm::CharRef(CharTarget::Dc(248))
            );
        } else {
            panic!("Expected sequence pattern");
        }

        // Rule with macro expansion: :~ [260:] 259
        let rule2 = parse_dc_syntax(":~ [260:] 259").unwrap();
        if let SyntaxPattern::Sequence(elements) = &rule2.pattern {
            assert_eq!(elements.len(), 3);
            assert_eq!(
                elements[1].term,
                SyntaxTerm::RuleRef {
                    target: CharTarget::Dc(260)
                }
            );
            assert_eq!(elements[1].quantifier, Quantifier::ExactOne);
        } else {
            panic!("Expected sequence pattern");
        }
        assert!(parse_dc_syntax(":260:").is_err());
        assert!(parse_dc_syntax(":260 262 280: 263").is_err());

        // Rule with named constructs and action invocation:
        // :[identifier $ident] ~ [value $val] : lang.assign($ident, $val)
        let rule3 = parse_dc_syntax(
            ":[identifier $ident] ~ [value $val] : lang.assign($ident, $val)",
        )
        .unwrap();
        assert!(rule3.action.is_some());
        let action = rule3.action.unwrap();
        assert_eq!(action.method, "lang.assign");
        assert_eq!(
            action.args,
            vec![
                ActionArg::Variable("ident".to_string()),
                ActionArg::Variable("val".to_string()),
            ]
        );

        // Grouped alternation: :([statement] ~) | (~ ~)
        let rule4 = parse_dc_syntax(":([statement] ~) | (~ ~)").unwrap();
        if let SyntaxPattern::Alternation(branches) = &rule4.pattern {
            assert_eq!(branches.len(), 2);
        } else {
            panic!("Expected alternation pattern");
        }

        // Parameterized named construct with nested pattern: :[list:([filename] | 513)]
        let expected_nested =
            parse_dc_syntax(":([filename] | 513)").unwrap().pattern;
        let rule5 = parse_dc_syntax(":[list:([filename] | 513)]").unwrap();
        if let SyntaxPattern::Sequence(elements) = &rule5.pattern {
            assert_eq!(elements.len(), 1);
            assert_eq!(
                elements[0].term,
                SyntaxTerm::NamedConstruct {
                    name: "list".to_string(),
                    subtype: Some(SubtypeConstraint::Pattern(Box::new(
                        expected_nested.clone()
                    ))),
                    capture_var: None,
                }
            );
        } else {
            panic!("Expected sequence pattern");
        }

        // Parameterized named construct with capture variable: :[list:([filename] | 513) $path]
        let rule6 =
            parse_dc_syntax(":[list:([filename] | 513) $path]").unwrap();
        if let SyntaxPattern::Sequence(elements) = &rule6.pattern {
            assert_eq!(elements.len(), 1);
            assert_eq!(
                elements[0].term,
                SyntaxTerm::NamedConstruct {
                    name: "list".to_string(),
                    subtype: Some(SubtypeConstraint::Pattern(Box::new(
                        expected_nested
                    ))),
                    capture_var: Some("path".to_string()),
                }
            );
        } else {
            panic!("Expected sequence pattern");
        }

        // Parenthesized alternation in negated character set: :[^(314 | 312)]
        let rule7 = parse_dc_syntax(":[^(314 | 312)]").unwrap();
        if let SyntaxPattern::Sequence(elements) = &rule7.pattern {
            assert_eq!(elements.len(), 1);
            assert_eq!(
                elements[0].term,
                SyntaxTerm::CharSet {
                    negated: true,
                    members: vec![CharTarget::Dc(314), CharTarget::Dc(312)],
                }
            );
        } else {
            panic!("Expected sequence pattern");
        }

        // Bare pipe in negated character set must be an error
        let err_rule = parse_dc_syntax(":[^314 | 312]");
        assert!(err_rule.is_err());
        assert!(
            err_rule
                .unwrap_err()
                .to_string()
                .contains("enclosed in parentheses")
        );

        // Parenthesized alternation in positive character set: :[(246 | 247)]
        let rule8 = parse_dc_syntax(":[(246 | 247)]").unwrap();
        if let SyntaxPattern::Sequence(elements) = &rule8.pattern {
            assert_eq!(elements.len(), 1);
            assert_eq!(
                elements[0].term,
                SyntaxTerm::CharSet {
                    negated: false,
                    members: vec![CharTarget::Dc(246), CharTarget::Dc(247)],
                }
            );
        } else {
            panic!("Expected sequence pattern");
        }
    }

    #[crate::ctb_test]
    fn test_dc_syntax_validator_checks() {
        let mut report = ValidationReport::new();
        let known_dcs: HashSet<u32> =
            [246, 248, 255, 260].into_iter().collect();
        let known_fmts: HashSet<usize> = [80].into_iter().collect();
        let mut known_named_types: HashSet<String> = HashSet::new();
        known_named_types.insert("identifier".to_string());
        let mut known_scripts: HashSet<String> = HashSet::new();
        known_scripts.insert(".EM Types".to_string());
        let known_syntax_targets: HashSet<CharTarget> = HashSet::new();

        // Valid rule
        let valid_rule = parse_dc_syntax(":~ [^248 255]+ 248").unwrap();
        validate_dc_syntax(
            &valid_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            None,
            &mut report,
            "test/syntax.csv",
            10,
        );
        assert!(!report.has_errors());

        // Unknown Dc reference: 9999
        let invalid_rule = parse_dc_syntax(":~ 9999").unwrap();
        validate_dc_syntax(
            &invalid_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            None,
            &mut report,
            "test/syntax.csv",
            11,
        );
        assert!(report.has_errors());
        assert!(report.format_report().contains("Referenced Dc ID '9999'"));

        // Unbound variable in action
        let mut report2 = ValidationReport::new();
        let unbound_action_rule = parse_dc_syntax(
            ":[identifier $ident] ~ : lang.assign($ident, $unbound)",
        )
        .unwrap();
        validate_dc_syntax(
            &unbound_action_rule,
            269,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            None,
            &mut report2,
            "test/syntax.csv",
            12,
        );
        assert!(report2.has_errors());
        assert!(report2.format_report().contains("Variable '$unbound'"));

        // Unknown named type construct: [unknown_type]
        let mut report3 = ValidationReport::new();
        let unknown_type_rule = parse_dc_syntax(":[unknown_type]").unwrap();
        validate_dc_syntax(
            &unknown_type_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            None,
            &mut report3,
            "test/syntax.csv",
            13,
        );
        assert!(report3.has_errors());
        assert!(
            report3
                .format_report()
                .contains("Unknown named type construct '[unknown_type]'")
        );

        // Macro expansion of target without syntax: f80 has no syntax
        let mut report4 = ValidationReport::new();
        let macro_no_syntax_rule = parse_dc_syntax(":~ 511 [f80:]").unwrap();
        validate_dc_syntax(
            &macro_no_syntax_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            None,
            &mut report4,
            "test/syntax.csv",
            14,
        );
        assert!(report4.has_errors());
        assert!(report4.format_report().contains(
            "references target that does not define its own syntax rule"
        ));

        // Unknown script in [script:...]: [script:Nonexistent]
        let mut report5 = ValidationReport::new();
        let unknown_script_rule =
            parse_dc_syntax(":[script:Nonexistent]").unwrap();
        validate_dc_syntax(
            &unknown_script_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            None,
            &mut report5,
            "test/syntax.csv",
            15,
        );
        assert!(report5.has_errors());
        assert!(
            report5
                .format_report()
                .contains("Unknown script '[script:Nonexistent]'")
        );

        // [data] without subtype is valid
        let mut report6 = ValidationReport::new();
        let bare_data_rule = parse_dc_syntax(":[data]").unwrap();
        validate_dc_syntax(
            &bare_data_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            None,
            &mut report6,
            "test/syntax.csv",
            16,
        );
        assert!(!report6.has_errors());

        // Setup format registry for [data:...] tests
        let mut fmt_registry = FormatValidationRegistry::new();
        fmt_registry.add_format(crate::syntax::FormatValidationInfo {
            short_id: 248,
            ident: Some("Sha256".to_string()),
            stable_ident: true,
            category: "hash".to_string(),
            nicknames: vec!["sha256".to_string()],
            has_import_support: true,
            has_export_support: true,
            ..Default::default()
        });
        fmt_registry.add_format(crate::syntax::FormatValidationInfo {
            short_id: 99,
            ident: Some("NoExport".to_string()),
            stable_ident: true,
            category: "archive".to_string(),
            nicknames: vec![],
            has_import_support: true,
            has_export_support: false,
            ..Default::default()
        });
        fmt_registry.add_format(crate::syntax::FormatValidationInfo {
            short_id: 207,
            ident: Some("U32".to_string()),
            stable_ident: false,
            category: "number".to_string(),
            nicknames: vec![],
            has_import_support: true,
            has_export_support: true,
            ..Default::default()
        });
        fmt_registry.add_format(crate::syntax::FormatValidationInfo {
            short_id: 351,
            ident: Some("Natural1".to_string()),
            stable_ident: true,
            category: "number_abstract".to_string(),
            nicknames: vec![],
            has_import_support: false,
            has_export_support: false,
            ..Default::default()
        });

        // [data:hash] rejects category name
        let mut report_cat = ValidationReport::new();
        let cat_data_rule = parse_dc_syntax(":[data:hash]").unwrap();
        validate_dc_syntax(
            &cat_data_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            Some(&fmt_registry),
            &mut report_cat,
            "test/syntax.csv",
            17,
        );
        assert!(report_cat.has_errors());
        assert!(report_cat.format_report().contains("specifies a format category instead of a specific format identifier"));

        // [data:checksum] rejects unknown format (not a specific format identifier)
        let mut report_checksum = ValidationReport::new();
        let checksum_data_rule = parse_dc_syntax(":[data:checksum]").unwrap();
        validate_dc_syntax(
            &checksum_data_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            Some(&fmt_registry),
            &mut report_checksum,
            "test/syntax.csv",
            17,
        );
        assert!(report_checksum.has_errors());
        assert!(report_checksum.format_report().contains(
            "Unknown format identifier 'checksum' in '[data:checksum]'"
        ));

        // [data:f9999] rejects unknown format
        let mut report_unknown_fmt = ValidationReport::new();
        let unknown_fmt_rule = parse_dc_syntax(":[data:f9999]").unwrap();
        validate_dc_syntax(
            &unknown_fmt_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            Some(&fmt_registry),
            &mut report_unknown_fmt,
            "test/syntax.csv",
            18,
        );
        assert!(report_unknown_fmt.has_errors());
        assert!(
            report_unknown_fmt.format_report().contains(
                "Unknown format identifier 'f9999' in '[data:f9999]'"
            )
        );

        // [data:NoExport] rejects format without both import and export
        let mut report_no_export = ValidationReport::new();
        let no_export_rule = parse_dc_syntax(":[data:NoExport]").unwrap();
        validate_dc_syntax(
            &no_export_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            Some(&fmt_registry),
            &mut report_no_export,
            "test/syntax.csv",
            19,
        );
        assert!(report_no_export.has_errors());
        assert!(
            report_no_export
                .format_report()
                .contains("must have both import and export support")
        );

        // [data:Sha256] and [data:f248] succeed when format has both import and export
        let mut report_ok = ValidationReport::new();
        let ok_rule = parse_dc_syntax(":[data:Sha256] [data:f248]").unwrap();
        validate_dc_syntax(
            &ok_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            Some(&fmt_registry),
            &mut report_ok,
            "test/syntax.csv",
            20,
        );
        assert!(!report_ok.has_errors());

        // [number:U32] rejects format identifier not marked @stable_ident(), while [number:f207] and [number:Natural1] succeed
        let mut report_unstable_num = ValidationReport::new();
        let unstable_num_rule = parse_dc_syntax(":[number:U32]").unwrap();
        validate_dc_syntax(
            &unstable_num_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            Some(&fmt_registry),
            &mut report_unstable_num,
            "test/syntax.csv",
            21,
        );
        assert!(report_unstable_num.has_errors());
        assert!(
            report_unstable_num.format_report().contains(
                "Format identifier 'U32' in '[number:U32]' is not marked '@stable_ident()'"
            )
        );

        let mut report_stable_num = ValidationReport::new();
        let stable_num_rule = parse_dc_syntax(
            ":[number:Natural1] [number:f207] [number:Natural1&<(2^8)]",
        )
        .unwrap();
        validate_dc_syntax(
            &stable_num_rule,
            246,
            &known_dcs,
            &known_fmts,
            &known_named_types,
            Some(&known_scripts),
            &known_syntax_targets,
            Some(&fmt_registry),
            &mut report_stable_num,
            "test/syntax.csv",
            22,
        );
        assert!(
            !report_stable_num.has_errors(),
            "Unexpected errors: {}",
            report_stable_num.format_report()
        );

        // Invalid [number:...] bound expressions or empty '&'-clauses must be rejected at parse time
        for invalid_num_syntax in [
            ":[number:<not_a_number]",
            ":[number:Natural1&]",
            ":[number:<(2^8 - 1)]",
        ] {
            assert!(
                parse_dc_syntax(invalid_num_syntax).is_err(),
                "Expected parse error for '{invalid_num_syntax}'"
            );
        }
    }

    #[crate::ctb_test]
    fn test_redundant_quantifier_syntax_validation() {
        let known_dcs: HashSet<u32> =
            [246, 248, 255, 260, 262].into_iter().collect();
        let known_fmts: HashSet<usize> = [80].into_iter().collect();
        let mut known_named_types: HashSet<String> = HashSet::new();
        known_named_types.insert("identifier".to_string());
        let mut known_scripts: HashSet<String> = HashSet::new();
        known_scripts.insert(".EM Types".to_string());
        let mut known_syntax_targets: HashSet<CharTarget> = HashSet::new();
        known_syntax_targets.insert(CharTarget::Dc(262));

        // Redundant quantifiers like [262:]{1} must produce validation errors
        let redundant_cases = [
            ":[262:]{1}",
            ":[262:]{1..1}",
            ":[262:]{1,1}",
            ":246{1}",
            ":~{1}",
            ":[identifier]{1}",
            ":(246 | 248){1}",
            ":[246 248]{1}",
        ];

        for pattern in redundant_cases {
            let mut report = ValidationReport::new();
            let rule = parse_dc_syntax(pattern)
                .unwrap_or_else(|e| panic!("Failed to parse {pattern}: {e}"));
            validate_dc_syntax(
                &rule,
                246,
                &known_dcs,
                &known_fmts,
                &known_named_types,
                Some(&known_scripts),
                &known_syntax_targets,
                None,
                &mut report,
                "test/syntax.csv",
                1,
            );
            assert!(
                report.has_errors(),
                "Expected validation error for redundant quantifier in '{pattern}'"
            );
            assert!(
                report
                    .format_report()
                    .contains("Redundant quantifier '{1}'"),
                "Error report for '{pattern}' should mention redundant quantifier"
            );
        }

        // Non-redundant quantifiers and unquantified elements must pass validation
        let valid_cases = [
            ":[262:]",
            ":246{2}",
            ":246{1..2}",
            ":[246]+",
            ":[246]*",
            ":[246]?",
            ":(246)+",
            ":~",
            ":[identifier]",
            ":(246 | 248)",
            ":[246 248]",
        ];

        for pattern in valid_cases {
            let mut report = ValidationReport::new();
            let rule = parse_dc_syntax(pattern)
                .unwrap_or_else(|e| panic!("Failed to parse {pattern}: {e}"));
            validate_dc_syntax(
                &rule,
                246,
                &known_dcs,
                &known_fmts,
                &known_named_types,
                Some(&known_scripts),
                &known_syntax_targets,
                None,
                &mut report,
                "test/syntax.csv",
                1,
            );
            assert!(
                !report.has_errors(),
                "Expected no validation errors for valid pattern '{pattern}', got: {}",
                report.format_report()
            );
        }
    }

    #[crate::ctb_test]
    fn test_column_count_mismatch_validation() {
        let mut report = ValidationReport::default();

        // 1. Dc category with row having 9 columns instead of 10
        let invalid_dc_csv = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Null,0,BN,,Cc,Controls,\n";
        validate_dc_category_file(
            invalid_dc_csv,
            "invalid_dc.csv",
            &mut report,
        );
        assert!(report.has_errors());
        assert!(
            report
                .format_report()
                .contains("Row has 9 columns, expected 10")
        );

        // 2. Format category with row having 16 columns instead of 17
        let mut fmt_report = ValidationReport::default();
        let invalid_fmt_csv = b"Dc,Short,Ident (Rust-friendly),Label,Category,BaseFormat,Extensions,MIME,UTI,Apple Type,Nicknames,Import,Export,Tests,Variants,Comments,References\n2228224,0,FmtZero,Format Zero,document,,.fz,,,,3,3,1,,,\n";
        let valid_variants = HashSet::new();
        validate_formats_category_file(
            invalid_fmt_csv,
            "invalid_fmt.csv",
            &valid_variants,
            &mut fmt_report,
        );
        assert!(fmt_report.has_errors());
        assert!(
            fmt_report
                .format_report()
                .contains("Row has 16 columns, expected 17")
        );

        // 3. Layout table with row having 4 columns instead of 5
        let mut layout_report = ValidationReport::default();
        let invalid_layout_csv = b"Partition Name,First ID,Last ID,Count,Description\n0,1114111,1114112,Unicode\n";
        validate_layout_table(
            invalid_layout_csv,
            "invalid_layout.csv",
            &mut layout_report,
        );
        assert!(layout_report.has_errors());
        assert!(
            layout_report
                .format_report()
                .contains("Row has 4 columns, expected 5")
        );
    }


    #[crate::ctb_test]
    fn test_reject_uppercase_f_format_shorthand() {
        let mut report = ValidationReport::default();
        let invalid_csv = b"Dc,Short,Ident (Rust-friendly),Label,Category,BaseFormat,Extensions,MIME,UTI,Apple Type,Nicknames,Import,Export,Tests,Variants,Comments,References\n2228224,F0,FmtZero,Format Zero,document,,.fz,,,,3,3,1,,,\n";
        let valid_variants = HashSet::new();
        validate_formats_category_file(
            invalid_csv,
            "invalid_fmt.csv",
            &valid_variants,
            &mut report,
        );
        assert!(report.has_errors());
        assert!(
            report
                .format_report()
                .contains("Invalid Short format ID integer: 'F0'")
        );
    }
}
