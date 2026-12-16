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

//! Merged unified-schema CSV table generation and Rust Dc/FormatId codegen re-exports.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

/// Generates merged `DcList.generated.csv`, `formats.generated.csv`,
/// `unicode.generated.csv`, and `all.generated.csv` files sharing a common schema,
/// sorted strictly ascending by Dc ID.
pub fn generate_merged_csvs(repo_root: &Path) -> Result<MergedGenerationStats> {
    let mut stats = MergedGenerationStats::default();
    let canonical_header: Vec<String> = UNIFIED_SCHEMA_HEADER
        .iter()
        .map(std::string::ToString::to_string)
        .collect();

    // 1. Generate formats.generated.csv
    let formats_dir =
        repo_root.join("src/formats/dcdata/data-src/categories/formats");
    let mut all_format_rows = Vec::new();
    if formats_dir.is_dir() {
        for entry in fs::read_dir(&formats_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let Some(file_name) = path.file_name().and_then(|n| n.to_str())
                else {
                    continue;
                };
                if file_name.ends_with(".csv")
                    && file_name != "schema.csv"
                    && !file_name.ends_with(".generated.csv")
                {
                    let (_, rows) = read_csv_file(&path)?;
                    for row in rows {
                        if !is_empty_row(&row) {
                            // Reason for fallback: cells beyond the row length default to empty string
                            let get = |idx: usize| -> String {
                                row.get(idx).cloned().unwrap_or_default()
                            };
                            let label = get(3);
                            let ident = get(2);
                            let is_deprecated = label.starts_with('!')
                                || ident.starts_with('!');
                            let clean_label =
                                label.trim_start_matches('!').trim();
                            let name_cell = if is_deprecated {
                                format!("!{clean_label}")
                            } else {
                                clean_label.to_string()
                            };

                            let short_cell = if let Ok(s_id) =
                                parse_format_shorthand(&get(1))
                            {
                                format!("f{s_id}")
                            } else if let Ok(dc_id) = get(0).parse::<u128>() {
                                let s_id =
                                    dc_id.saturating_sub(FORMAT_REGION_START);
                                format!("f{s_id}")
                            } else {
                                get(1)
                            };

                            let format_category = get(4);
                            let script_cell = if format_category.is_empty() {
                                ".Formats".to_string()
                            } else {
                                format!(".Formats:{format_category}")
                            };

                            let clean_ident =
                                ident.trim_start_matches('!').trim();
                            let mut alias_parts = Vec::new();
                            if !clean_ident.is_empty() {
                                alias_parts.push(format!(
                                    "@ident(\"{}\")",
                                    escape_directive_string(clean_ident)
                                ));
                            }
                            let raw_nicknames = get(10);
                            if !raw_nicknames.is_empty() {
                                for nick in
                                    crate::shared::split_comma_separated_items(
                                        &raw_nicknames,
                                    )
                                {
                                    if !nick.is_empty() {
                                        alias_parts.push(format!(
                                            "@nick(\"{}\")",
                                            escape_directive_string(&nick)
                                        ));
                                    }
                                }
                            }
                            let base_chain_syn = get(5);
                            if !base_chain_syn.is_empty() {
                                alias_parts.push(base_chain_syn);
                            }
                            let aliases_cell = alias_parts.join(", ");

                            let unified_row = vec![
                                get(0),            // Dc
                                short_cell,        // Short
                                name_cell,         // Name (!=deprecated)
                                "0".to_string(),   // ◌
                                "BN".to_string(),  // ⇆
                                String::new(),     // Aa
                                "!Cx".to_string(), // Type
                                script_cell,       // Script
                                aliases_cell, // Aliases / Base / Chain / Syntax / @ident / @nick
                                get(15),      // Description / Comments
                                get(6),       // Extensions
                                get(7),       // MIME
                                get(8),       // Apple UTI
                                get(9),       // Apple Type code
                                get(11),      // Import support
                                get(12),      // Export support
                                get(13),      // Tests
                                get(14),      // Variant Types
                                get(16),      // References
                            ];
                            all_format_rows.push(unified_row);
                        }
                    }
                }
            }
        }

        all_format_rows.sort_by(|a, b| {
            // Reason for fallback: rows with missing or unparseable IDs sort to the end of the merged table
            let id_a = a
                .first()
                .and_then(|s| s.trim().parse::<u128>().ok())
                .unwrap_or(u128::MAX);
            // Reason for fallback: rows with missing or unparseable IDs sort to the end of the merged table
            let id_b = b
                .first()
                .and_then(|s| s.trim().parse::<u128>().ok())
                .unwrap_or(u128::MAX);
            id_a.cmp(&id_b)
        });

        let target_path =
            repo_root.join("src/formats/dcdata/data-src/formats.generated.csv");
        write_csv_file(&target_path, &canonical_header, &all_format_rows)?;
        stats.format_records_merged = all_format_rows.len();
    }

    // 2. Generate DcList.generated.csv
    let categories_dir =
        repo_root.join("src/formats/dcdata/data-src/categories");
    let mut all_dc_rows = Vec::new();
    if categories_dir.is_dir() {
        for entry in fs::read_dir(&categories_dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                let Some(file_name) = path.file_name().and_then(|n| n.to_str())
                else {
                    continue;
                };
                if file_name.ends_with(".csv")
                    && file_name != "schema.csv"
                    && !file_name.ends_with(".generated.csv")
                    && file_name != "unicode-clarifications.csv"
                {
                    let (_, rows) = read_csv_file(&path)?;
                    for mut row in rows {
                        if !is_empty_row(&row) {
                            if let Some(dc_cell) = row.first_mut() {
                                if let Ok(cp) = parse_unicode_shorthand(dc_cell)
                                {
                                    *dc_cell = cp.to_string();
                                    if let Some(short_cell) = row.get_mut(1) {
                                        short_cell.clear();
                                    }
                                }
                            }
                            // Reason for fallback: cells beyond the row length default to empty string
                            let get = |idx: usize| -> String {
                                row.get(idx).cloned().unwrap_or_default()
                            };
                            let unified_row = vec![
                                get(0),        // Dc
                                get(1),        // Short
                                get(2),        // Name (!=deprecated)
                                get(3),        // ◌
                                get(4),        // ⇆
                                get(5),        // Aa
                                get(6),        // Type
                                get(7),        // Script
                                get(8),        // Aliases...
                                get(9),        // Description
                                String::new(), // Extensions
                                String::new(), // MIME
                                String::new(), // Apple UTI
                                String::new(), // Apple Type code
                                String::new(), // Import support
                                String::new(), // Export support
                                String::new(), // Tests
                                String::new(), // Variant Types
                                String::new(), // References
                            ];
                            all_dc_rows.push(unified_row);
                        }
                    }
                }
            }
        }

        all_dc_rows.sort_by(|a, b| {
            // Reason for fallback: rows with missing or unparseable IDs sort to the end of the merged table
            let id_a = a
                .first()
                .and_then(|s| s.trim().parse::<u128>().ok())
                .unwrap_or(u128::MAX);
            // Reason for fallback: rows with missing or unparseable IDs sort to the end of the merged table
            let id_b = b
                .first()
                .and_then(|s| s.trim().parse::<u128>().ok())
                .unwrap_or(u128::MAX);
            id_a.cmp(&id_b)
        });

        let target_path =
            repo_root.join("src/formats/dcdata/data-src/DcList.generated.csv");
        write_csv_file(&target_path, &canonical_header, &all_dc_rows)?;
        stats.dc_records_merged = all_dc_rows.len();
    }

    // 3. Load unicode clarifications to supplement (without replacing) real Unicode data
    let mut unicode_clarifications: HashMap<u32, (String, String)> =
        HashMap::new();
    let clar_path = repo_root.join(
        "src/formats/dcdata/data-src/categories/unicode-clarifications.csv",
    );
    if clar_path.is_file() {
        if let Ok((_, rows)) = read_csv_file(&clar_path) {
            for row in rows {
                if let Some(dc_cell) = row.first() {
                    if let Ok(cp) = parse_unicode_shorthand(dc_cell) {
                        // Reason for fallback: optional aliases column defaults to empty string if row is short
                        let aliases = row.get(8).cloned().unwrap_or_default();
                        // Reason for fallback: optional description column defaults to empty string if row is short
                        let desc = row.get(9).cloned().unwrap_or_default();
                        unicode_clarifications.insert(cp, (aliases, desc));
                    }
                }
            }
        }
    }

    // 4. Generate unicode.generated.csv
    let unicode_records = ctb_formats_unicode::get_assigned_unicode_records();
    let mut all_unicode_rows = Vec::with_capacity(unicode_records.len());
    for rec in unicode_records {
        let name_str = if rec.is_deprecated {
            format!("!{}", rec.name)
        } else {
            rec.name
        };
        let (merged_aliases, merged_desc) =
            if let Some((clar_aliases, clar_desc)) =
                unicode_clarifications.get(&rec.cp)
            {
                let a = if rec.aliases.is_empty() {
                    format_canonical_aliases_cell(clar_aliases)
                } else if !clar_aliases.is_empty() {
                    format_canonical_aliases_cell(&format!(
                        "{}, {}",
                        rec.aliases, clar_aliases
                    ))
                } else {
                    rec.aliases
                };
                let d = if rec.description.is_empty() {
                    clar_desc.clone()
                } else if !clar_desc.is_empty() {
                    format!("{}; {}", rec.description, clar_desc)
                } else {
                    rec.description
                };
                (a, d)
            } else {
                (rec.aliases, rec.description)
            };

        all_unicode_rows.push(vec![
            rec.cp.to_string(),               // Dc
            format!("u{:x}", rec.cp),         // Short
            name_str,                         // Name (!=deprecated)
            rec.combining_class.to_string(),  // ◌
            rec.bidi_class.to_string(),       // ⇆
            String::new(),                    // Aa
            rec.general_category.to_string(), // Type
            rec.script,                       // Script
            merged_aliases,                   // Aliases
            merged_desc,                      // Description
            String::new(),                    // Extensions
            String::new(),                    // MIME
            String::new(),                    // Apple UTI
            String::new(),                    // Apple Type code
            String::new(),                    // Import support
            String::new(),                    // Export support
            String::new(),                    // Tests
            String::new(),                    // Variant Types
            String::new(),                    // References
        ]);
    }

    let _unicode_target_path =
        repo_root.join("src/formats/dcdata/data-src/unicode.generated.csv");
    // write_csv_file(&unicode_target_path, &canonical_header, &all_unicode_rows)?;
    stats.unicode_records_merged = all_unicode_rows.len();

    // 5. Generate all.generated.csv
    let mut combined_rows = Vec::with_capacity(
        all_unicode_rows
            .len()
            .saturating_add(all_dc_rows.len())
            .saturating_add(all_format_rows.len()),
    );

    combined_rows.extend(all_unicode_rows);
    combined_rows.extend(all_dc_rows);
    combined_rows.extend(all_format_rows);

    combined_rows.sort_by(|a, b| {
        // Reason for fallback: rows with missing or unparseable IDs sort to the end of the merged table
        let id_a = a
            .first()
            .and_then(|s| s.trim().parse::<u128>().ok())
            .unwrap_or(u128::MAX);
        // Reason for fallback: rows with missing or unparseable IDs sort to the end of the merged table
        let id_b = b
            .first()
            .and_then(|s| s.trim().parse::<u128>().ok())
            .unwrap_or(u128::MAX);
        id_a.cmp(&id_b)
    });

    let _all_target_path =
        repo_root.join("src/formats/dcdata/data-src/all.generated.csv");
    // write_csv_file(&all_target_path, &canonical_header, &combined_rows)?;
    stats.total_records_merged = combined_rows.len();

    // 5. Clean up old .generated.json files if present
    let old_dc_json =
        repo_root.join("src/formats/dcdata/data-src/DcList.generated.json");
    if old_dc_json.exists() {
        let _ = fs::remove_file(&old_dc_json);
    }
    let old_fmt_json =
        repo_root.join("src/formats/dcdata/data-src/formats.generated.json");
    if old_fmt_json.exists() {
        let _ = fs::remove_file(&old_fmt_json);
    }

    Ok(stats)
}

/// Escapes double quotes and backslashes for inclusion inside a quoted directive string literal.
fn escape_directive_string(s: &str) -> String {
    let mut res = String::with_capacity(s.len().saturating_add(4));
    for c in s.chars() {
        match c {
            '\\' => res.push_str("\\\\"),
            '"' => res.push_str("\\\""),
            other => res.push(other),
        }
    }
    res
}

/// Formats and orders directives in an aliases cell into canonical order.
fn format_canonical_aliases_cell(raw: &str) -> String {
    if raw.trim().is_empty() {
        return String::new();
    }
    let mut report = crate::report::ValidationReport::new();
    let parsed = crate::column_spec::parse_aliases_or_base_column(
        raw,
        "",
        0,
        &mut report,
        false,
    );
    let mut parts = Vec::new();
    for fa in parsed.formal_aliases {
        parts.push(format!(
            "@formalAlias{}(\"{}\")",
            fa.kind,
            escape_directive_string(&fa.alias)
        ));
    }
    if let Some(ident) = parsed.rust_ident {
        parts.push(format!("@ident(\"{}\")", escape_directive_string(&ident)));
    }
    if parsed.stable_ident {
        parts.push("@stable_ident()".to_string());
    }
    if parsed.is_deterministic {
        parts.push("@deterministic()".to_string());
    }
    if let Some(title) = parsed.title {
        parts.push(format!("@title(\"{}\")", escape_directive_string(&title)));
    }
    for nick in parsed.nicknames {
        parts.push(format!("@nick(\"{}\")", escape_directive_string(&nick)));
    }
    let mut seen_aliases = HashSet::new();
    for a in parsed.aliases {
        if seen_aliases.insert(a.to_lowercase()) {
            parts.push(a);
        }
    }
    for xr in parsed.cross_references {
        if xr.starts_with('>') {
            parts.push(xr);
        } else {
            parts.push(format!("@xref({xr})"));
        }
    }
    for d in parsed.decompositions {
        parts.push(d);
    }
    for an in parsed.annotations {
        parts
            .push(format!("@annotation(\"{}\")", escape_directive_string(&an)));
    }
    if let Some(syn) = parsed.syntax_raw {
        parts.push(syn);
    }
    if let Some(chain) = parsed.format_spec_raw {
        parts.push(chain);
    }
    if let Some(closes) = parsed.closes {
        parts.push(format!("@closes({closes})"));
    }
    for bo in parsed.based_on {
        parts.push(format!("@based_on({bo})"));
    }
    for imp in parsed.implies {
        parts.push(format!("@implies({imp})"));
    }
    for os in parsed.os_associations {
        parts.push(format!("@os({os})"));
    }
    for mn in parsed.magic_names {
        parts
            .push(format!("@magic_name(\"{}\")", escape_directive_string(&mn)));
    }
    parts.join(", ")
}

fn to_snake_case(s: &str) -> String {
    let mut res = String::new();
    let mut prev_is_upper = false;
    for (i, c) in s.chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 && !prev_is_upper {
                res.push('_');
            }
            res.push(c.to_ascii_lowercase());
            prev_is_upper = true;
        } else {
            res.push(c);
            prev_is_upper = false;
        }
    }
    res
}

fn to_screaming_snake_case(s: &str) -> String {
    to_snake_case(s).to_ascii_uppercase()
}

pub(crate) fn write_if_changed(path: &Path, content: &str) -> Result<bool> {
    if path.exists() {
        if let Ok(existing) = fs::read_to_string(path) {
            if existing == content {
                return Ok(false);
            }
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, content)?;
    Ok(true)
}

pub use ctb_build_support::dc_codegen::{
    generate_dc_code, generate_dc_file, generate_dc_file_from_index,
};
pub use ctb_build_support::format_id_codegen::{
    generate_format_id_code, generate_format_id_file,
    generate_format_id_file_from_index,
};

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


    #[crate::ctb_test]
    fn test_codegen_from_system_graph() {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = find_repository_root_from(manifest).unwrap();
        let graph_dir = repo_root.join("assets/data/graph");

        let dc_code = generate_dc_code(&graph_dir).unwrap();
        assert!(
            dc_code.contains(
                "pub const DC_RANGE: DcChar = DcChar::from_short(4);"
            ),
            "dc_code did not contain DC_RANGE"
        );
        let role_code =
            ctb_build_support::dc_codegen::generate_role_code(&graph_dir)
                .unwrap();
        assert!(
            role_code.contains("BeginNumber,"),
            "role_code did not contain BeginNumber"
        );

        let fmt_code = generate_format_id_code(&graph_dir).unwrap();
        assert!(
            fmt_code.contains("Self::Utf8 => \"f0\","),
            "fmt_code did not map Utf8 to f0"
        );
    }

    #[crate::ctb_test]
    fn test_generate_format_id_file() {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        let updated = generate_format_id_file(manifest).unwrap();
        println!("format_id.generated.rs generated: {updated}");
        let dc_updated = generate_dc_file(manifest).unwrap();
        println!("dc.generated.rs generated: {dc_updated}");
        let repo_root = find_repository_root_from(manifest).unwrap();
        let merged = generate_merged_csvs(&repo_root).unwrap();
        println!("merged csvs generated: {merged:?}");
    }
}
