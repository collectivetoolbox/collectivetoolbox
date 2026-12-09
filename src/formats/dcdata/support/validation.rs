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

//! Comprehensive table validators for Document Characters (Dcs), Formats, and
//! Global Graph Layout datasets.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{HashMap, HashSet};
use std::path::Path;

use include_dir::Dir;

use crate::dc::{SHORT_DC_REGION_END, SHORT_DC_REGION_START};
use crate::dc_def::DcDefn;
use crate::format::validate_all_format_files_from_disk;
use crate::layout::validate_layout_table;
use crate::report::ValidationReport;
use crate::shared::{
    BidiClass, GeneralCategory, validate_bidi_class, validate_combining_class,
    validate_cross_table_uniqueness, validate_general_category,
};
use crate::syntax::{
    CharTarget, DcSyntaxRule, FormatValidationRegistry,
    build_format_validation_registry, normalize_syntax_pattern,
    parse_dc_syntax, parse_target_token, validate_dc_syntax,
};
use ctb_storage_minimal::shorthand::parse_unicode_shorthand;

/// Runs comprehensive validation across all repository data tables.
pub fn validate_all_data_tables() -> ValidationReport {
    validate_all_data_tables_embedded()
}

/// Runs validation across all repository data tables located in the repository.
pub fn validate_all_data_tables_embedded() -> ValidationReport {
    match crate::find_repository_root() {
        Ok(repo_root) => validate_all_data_tables_from_repo(&repo_root),
        Err(e) => {
            let mut report = ValidationReport::new();
            report.add_error(
                "src/formats/dcdata/data-src",
                None,
                None,
                format!("Could not locate repository root: {e}"),
                None,
            );
            report
        }
    }
}

/// Runs validation directly against live files in a repository directory.
pub fn validate_all_data_tables_from_repo(
    repo_root: &Path,
) -> ValidationReport {
    validate_all_data_tables_from_repo_with_options(repo_root, true)
}

/// Runs validation directly against live files in a repository directory, optionally
/// checking on-disk `assets/data/graph/*.ctbnodes` synchronization (`check_ledger_sync`).
pub fn validate_all_data_tables_from_repo_with_options(
    repo_root: &Path,
    check_ledger_sync: bool,
) -> ValidationReport {
    let mut report = ValidationReport::new();

    if let Err(error) = crate::updater::validate_category_allocations(repo_root)
    {
        report.add_error(
            "src/formats/dcdata/data-src",
            None,
            None,
            format!("Invalid block reservations or ID assignments: {error:#}"),
            Some("Check block ranges, allocation high-water marks, and category IDs"),
        );
    }

    // 1. Validate Global Graph Layout table
    let layout_path =
        repo_root.join("src/storage/minimal/data/global-graph-layout.csv");
    if let Ok(bytes) = std::fs::read(&layout_path) {
        validate_layout_table(
            &bytes,
            "storage/minimal/data/global-graph-layout.csv",
            &mut report,
        );
    } else {
        report.add_error(
            "storage/minimal/data/global-graph-layout.csv",
            None,
            None,
            "Could not locate global-graph-layout.csv on disk",
            Some("Ensure file exists in storage/minimal/data/"),
        );
    }

    // 2. Validate Scripts Registry table
    let scripts_path =
        repo_root.join("src/formats/dcdata/data-src/README.scripts.csv");
    let Ok(bytes) = std::fs::read(&scripts_path) else {
        report.add_error(
            "src/formats/dcdata/data-src/README.scripts.csv",
            None,
            None,
            "Could not locate README.scripts.csv on disk",
            Some("Ensure file exists in src/formats/dcdata/data-src/"),
        );
        return report;
    };
    let known_scripts = validate_scripts_table(
        &bytes,
        "src/formats/dcdata/data-src/README.scripts.csv",
        &mut report,
    );
    if report.has_errors() && known_scripts.is_empty() {
        return report;
    }

    // 3. Validate Formats category files
    let formats_dir =
        repo_root.join("src/formats/dcdata/data-src/categories/formats");
    let format_rows = validate_all_format_files_from_disk(
        &formats_dir,
        Some(&known_scripts),
        &mut report,
    );
    let known_format_ids: HashSet<usize> =
        format_rows.iter().filter_map(|r| r.short_id).collect();
    let known_format_with_syntax: HashSet<usize> = format_rows
        .iter()
        .filter(|r| r.syntax.is_some())
        .filter_map(|r| r.short_id)
        .collect();

    // 4. Validate Decompositions table
    let decomp_path =
        repo_root.join("src/formats/dcdata/data-src/README-decompositions.csv");
    let known_decomp_tags = if let Ok(bytes) = std::fs::read(&decomp_path) {
        validate_decompositions_table(
            &bytes,
            "src/formats/dcdata/data-src/README-decompositions.csv",
            &mut report,
        )
    } else {
        report.add_error(
            "src/formats/dcdata/data-src/README-decompositions.csv",
            None,
            None,
            "Could not locate README-decompositions.csv on disk",
            Some("Ensure file exists in src/formats/dcdata/data-src/"),
        );
        HashSet::new()
    };

    let named_types_path =
        repo_root.join("src/formats/dcdata/data-src/README-named-types.csv");
    let named_types_bytes_opt = std::fs::read(&named_types_path).ok();
    // Reason for fallback: optional named types file defaults to empty set if not present on disk
    let known_named_types = named_types_bytes_opt
        .as_ref()
        .map(|b| extract_named_type_names(b))
        .unwrap_or_default();

    let format_registry = build_format_validation_registry(&format_rows);

    // 5. Validate Document Characters category files
    let dc_dir = repo_root.join("src/formats/dcdata/data-src/categories");
    let dc_rows = validate_all_dc_files_from_disk(
        &dc_dir,
        &known_format_ids,
        Some(&known_decomp_tags),
        Some(&known_named_types),
        Some(&known_scripts),
        Some(&known_format_with_syntax),
        Some(&format_registry),
        &mut report,
    );

    // 6. Validate Cross-Table Name / Label Uniqueness
    let dc_names: Vec<(usize, &str, &str)> = dc_rows
        .iter()
        .filter_map(|r| {
            r.short_id
                .map(|sid| (sid, r.name.as_str(), r.source_file.as_str()))
        })
        .collect();

    let format_labels: Vec<(usize, &str, &str)> = format_rows
        .iter()
        .filter_map(|r| {
            r.short_id
                .map(|sid| (sid, r.name.as_str(), r.source_file.as_str()))
        })
        .collect();

    validate_cross_table_uniqueness(&dc_names, &format_labels, &mut report);

    // 7. Validate Named Types table
    let known_dc_ids: HashSet<u32> = dc_rows
        .iter()
        .filter_map(|r| r.short_id)
        .filter_map(|id| u32::try_from(id).ok())
        .collect();

    let mut known_syntax_targets: HashSet<CharTarget> = dc_rows
        .iter()
        .filter(|r| r.syntax.is_some())
        .filter_map(|r| r.short_id)
        .filter_map(|id| u32::try_from(id).ok())
        .map(CharTarget::Dc)
        .collect();
    for &fid in &known_format_with_syntax {
        if let Some(format_id) =
            ctb_utilities::format_id::FormatId::from_shorthand(&format!(
                "f{fid}"
            ))
        {
            known_syntax_targets.insert(CharTarget::Format(format_id));
        }
    }

    if let Some(bytes) = named_types_bytes_opt {
        validate_named_types_table(
            &bytes,
            "src/formats/dcdata/data-src/README-named-types.csv",
            &known_dc_ids,
            &known_format_ids,
            Some(&known_scripts),
            Some(&known_syntax_targets),
            Some(&format_registry),
            &mut report,
        );
    } else {
        report.add_error(
            "src/formats/dcdata/data-src/README-named-types.csv",
            None,
            None,
            "Could not locate README-named-types.csv on disk",
            Some("Ensure file exists in src/formats/dcdata/data-src/"),
        );
    }

    // 8. Validate StageL 3 PSR-4 files, `: @dc` ledger bindings, and Gate 4 `.WASM` boundaries
    crate::support::stagel_dc_alloc::validate_stagel_and_system_graph_in_repo_with_options(
        repo_root,
        &repo_root.join("src/formats/dcdata/data-src"),
        &known_dc_ids,
        &known_format_ids,
        Some(&format_registry),
        check_ledger_sync,
        &mut report,
    );

    report
}

/// Validates the README.scripts.csv registry table, verifying schema, uniqueness,
/// and block increment sizes (`TBD` or a positive integer multiple of 16),
/// and returning the set of valid script identifiers.
pub fn validate_scripts_table(
    csv_bytes: &[u8],
    file_path: &str,
    report: &mut ValidationReport,
) -> HashSet<String> {
    parse_scripts_block_sizes_with_report(csv_bytes, file_path, report)
        .into_keys()
        .collect()
}

/// Validates and parses the `README.scripts.csv` registry table into a map from
/// script name to its optional block increment size (`None` when `"TBD"`, or
/// `Some(size)` where `size` is a positive multiple of 16).
pub fn parse_scripts_block_sizes_with_report(
    csv_bytes: &[u8],
    file_path: &str,
    report: &mut ValidationReport,
) -> HashMap<String, Option<u32>> {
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
            return HashMap::new();
        }
    };

    let mut valid_scripts = HashMap::new();
    for i in 0..table.row_count() {
        let line_no = i.saturating_add(2);
        let Some(row) = table.row(i) else {
            continue;
        };

        if row.is_empty() {
            report.add_error(
                file_path,
                Some(line_no),
                None,
                "Empty row in scripts registry".to_string(),
                Some("Specify script name and block increment size"),
            );
            continue;
        }

        #[expect(
            clippy::expect_used,
            reason = "Row is guaranteed non-empty by the is_empty() check above"
        )]
        let script = row.first().expect("row is non-empty").trim();
        // Reason for fallback: a missing second CSV column is treated as empty so the validation check below reports a missing block increment size.
        let raw_block_size = row.get(1).map_or("", |s| s.trim());

        let parsed_block_size = if raw_block_size.is_empty() {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Block increment size"),
                format!("Script '{script}' is missing a Block increment size"),
                Some("Specify 'TBD' or a positive integer multiple of 16 (e.g. 16, 32, 64, 128, 256)"),
            );
            None
        } else if raw_block_size == "TBD" {
            None
        } else {
            match raw_block_size.parse::<u32>() {
                Ok(size) if size > 0 && size.is_multiple_of(16) => Some(size),
                Ok(size) => {
                    report.add_error(
                        file_path,
                        Some(line_no),
                        Some("Block increment size"),
                        format!(
                            "Block increment size {size} for script '{script}' must be a positive multiple of 16"
                        ),
                        Some("Use a multiple of 16 so blocks align to 0..F hexadecimal boundaries"),
                    );
                    None
                }
                Err(_) => {
                    report.add_error(
                        file_path,
                        Some(line_no),
                        Some("Block increment size"),
                        format!(
                            "Invalid Block increment size '{raw_block_size}' for script '{script}'"
                        ),
                        Some("Specify 'TBD' or a positive integer multiple of 16"),
                    );
                    None
                }
            }
        };

        if script.is_empty() {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Script"),
                "Script identifier cannot be empty".to_string(),
                Some("Specify a script name"),
            );
        } else if !script.starts_with('.')
            && !ctb_formats_unicode::is_valid_unicode_script(script)
        {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Script"),
                format!(
                    "Script '{script}' must start with a full stop '.' or be a valid Unicode script"
                ),
                Some("Prefix Dc-specific script name with '.'"),
            );
        } else if valid_scripts
            .insert(script.to_string(), parsed_block_size)
            .is_some()
        {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Script"),
                format!("Duplicate script '{script}'"),
                Some("Ensure each script is defined uniquely"),
            );
        }
    }

    valid_scripts
}

/// Loads and validates the known scripts table from embedded assets.
///
/// Returns `None` if the file could not be found or if validation failed.
pub fn load_embedded_known_scripts(
    report: &mut ValidationReport,
) -> Option<HashSet<String>> {
    let Some(scripts_bytes) = crate::get_dc_data_file("README.scripts.csv")
    else {
        report.add_error(
            "data/README.scripts.csv",
            None,
            None,
            "Could not locate embedded README.scripts.csv",
            None,
        );
        return None;
    };
    let scripts = validate_scripts_table(
        &scripts_bytes,
        "data/README.scripts.csv",
        report,
    );
    if report.has_errors() && scripts.is_empty() {
        None
    } else {
        Some(scripts)
    }
}

/// Validates the README-decompositions.csv table, verifying schema and uniqueness,
/// and returning the set of valid decomposition tags.
pub fn validate_decompositions_table(
    csv_bytes: &[u8],
    file_path: &str,
    report: &mut ValidationReport,
) -> HashSet<String> {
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
            return HashSet::new();
        }
    };

    let mut valid_tags = HashSet::new();
    for i in 0..table.row_count() {
        let line_no = i.saturating_add(2);
        let Some(row) = table.row(i) else {
            continue;
        };

        let (Some(raw_tag), Some(raw_desc)) = (row.first(), row.get(1)) else {
            report.add_error(
                file_path,
                Some(line_no),
                None,
                format!("Row has {} columns, expected at least 2", row.len()),
                Some(
                    "Ensure row has 'Decomposition' and 'Description' columns",
                ),
            );
            continue;
        };
        let (tag, desc) = (raw_tag.trim(), raw_desc.trim());

        if tag.is_empty() {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Decomposition"),
                "Decomposition tag cannot be empty".to_string(),
                Some("Specify a tag name for the decomposition"),
            );
        } else if !tag.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Decomposition"),
                format!("Invalid characters in decomposition tag '{tag}'"),
                Some("Decomposition tags must be alphanumeric"),
            );
        } else if !valid_tags.insert(tag.to_string()) {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Decomposition"),
                format!("Duplicate decomposition tag '{tag}'"),
                Some("Ensure each decomposition tag is defined uniquely"),
            );
        }

        if desc.is_empty() {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Description"),
                "Decomposition description cannot be empty".to_string(),
                Some("Provide a description explaining the decomposition semantics"),
            );
        }
    }

    valid_tags
}

/// Extracts the set of named type identifiers from the README-named-types.csv table.
pub fn extract_named_type_names(csv_bytes: &[u8]) -> HashSet<String> {
    let vec_bytes = csv_bytes.to_vec();
    let Ok(table) = csv_tools::parse_csv_reader(
        &vec_bytes,
        csv_tools::CsvParseOptions {
            has_header: true,
            flexible: true,
            ..Default::default()
        },
    ) else {
        return HashSet::new();
    };

    let mut names = HashSet::new();
    for i in 0..table.row_count() {
        if let Some(row) = table.row(i) {
            if let Some(name) = row.first() {
                let trimmed = name.trim();
                if !trimmed.is_empty() {
                    names.insert(trimmed.to_string());
                }
            }
        }
    }
    names
}

/// Validates the README-named-types.csv table, verifying syntax declarations
/// for each named type, and returning the set of valid named type names.
pub fn validate_named_types_table(
    csv_bytes: &[u8],
    file_path: &str,
    known_dc_ids: &HashSet<u32>,
    known_format_ids: &HashSet<usize>,
    known_scripts: Option<&HashSet<String>>,
    known_syntax_targets: Option<&HashSet<CharTarget>>,
    format_registry: Option<&FormatValidationRegistry>,
    report: &mut ValidationReport,
) -> HashSet<String> {
    let all_known_names = extract_named_type_names(csv_bytes);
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
            return HashSet::new();
        }
    };

    let default_syntax_targets = HashSet::new();
    // Reason for fallback: optional known syntax targets registry defaults to empty set when omitted
    let syntax_targets =
        known_syntax_targets.unwrap_or(&default_syntax_targets);

    let mut seen_names = HashSet::new();
    for i in 0..table.row_count() {
        let line_no = i.saturating_add(2);
        let Some(row) = table.row(i) else {
            continue;
        };

        let (Some(raw_name), Some(raw_syntax)) = (row.first(), row.get(1))
        else {
            report.add_error(
                file_path,
                Some(line_no),
                None,
                format!("Row has {} columns, expected at least 2", row.len()),
                Some("Ensure row has 'Named type' and 'Syntax' columns"),
            );
            continue;
        };
        let (name, syntax) = (raw_name.trim(), raw_syntax.trim());

        if name.is_empty() {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Named type"),
                "Named type cannot be empty".to_string(),
                Some("Specify a name for the named type construct"),
            );
        } else if !seen_names.insert(name.to_string()) {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Named type"),
                format!("Duplicate named type '{name}'"),
                Some("Ensure each named type is defined uniquely"),
            );
        }

        if syntax.is_empty() {
            report.add_error(
                file_path,
                Some(line_no),
                Some("Syntax"),
                "Syntax rule cannot be empty".to_string(),
                Some("Provide a Dc syntax declaration for the named type"),
            );
        } else {
            match parse_dc_syntax(syntax) {
                Ok(rule) => {
                    validate_dc_syntax(
                        &rule,
                        0,
                        known_dc_ids,
                        known_format_ids,
                        &all_known_names,
                        known_scripts,
                        syntax_targets,
                        format_registry,
                        report,
                        file_path,
                        line_no,
                    );
                }
                Err(e) => {
                    report.add_error(
                        file_path,
                        Some(line_no),
                        Some("Syntax"),
                        format!("Failed to parse syntax DSL rule: {e}"),
                        Some("Verify syntax DSL grammar"),
                    );
                }
            }
        }
    }

    seen_names
}

/// Parses the composite Aliases/cross-reference/decomposition/syntax column and
/// validates all spacing, delimiter, and formatting conventions in a single pass.
///
/// Ensures:
/// - No leading or trailing whitespace in the cell.
/// - Every comma is followed by exactly one space (no missing space, no
///   multiple spaces).
/// - No whitespace before a comma.
/// - No empty elements or misplaced commas (leading/trailing/consecutive
///   commas).
/// - Decompositions (`<tag>...`):
///   - No whitespace inside the tag brackets (e.g. `< approx>`, `<approx >`).
///   - No whitespace immediately following the closing `>` (e.g. `<approx> 0`
///     has extra space before 0).
///   - Tokens in decomposition payload are separated by single spaces.
/// - Cross-references (`>...`):
///   - No whitespace immediately following `>` (e.g. `> 32` has extra space
///     before 32).
/// - Plain aliases and syntax declarations:
///   - No multiple consecutive spaces.
pub fn parse_dc_aliases_column(
    raw: &str,
    file_path: &str,
    line_no: usize,
    report: &mut ValidationReport,
) -> (Vec<String>, Vec<String>, Vec<String>, Option<String>) {
    let parsed = crate::column_spec::parse_aliases_or_base_column(
        raw, file_path, line_no, report, false,
    );
    (
        parsed.aliases,
        parsed.cross_references,
        parsed.decompositions,
        parsed.syntax_raw,
    )
}

/// Splits the composite aliases/cross-reference/decomposition/syntax column.
pub fn split_dc_aliases_column(
    raw: &str,
) -> (Vec<String>, Vec<String>, Vec<String>, Option<String>) {
    let mut dummy_report = ValidationReport::default();
    parse_dc_aliases_column(raw, "", 0, &mut dummy_report)
}

/// Validates spacing and formatting conventions in the Aliases column.
pub fn validate_dc_aliases_spacing(
    raw: &str,
    file_path: &str,
    line_no: usize,
    report: &mut ValidationReport,
) {
    let _ = parse_dc_aliases_column(raw, file_path, line_no, report);
}

/// Derives a [`DcSyntaxRule`] for a `.EM Routines` entry from the parameter
/// signature in its `Name` column (e.g. `void lang.say([string] text)` ->
/// `:~ 258 [string $text] 259`).
pub fn derive_el_routine_syntax(name: &str) -> Result<Option<DcSyntaxRule>> {
    let trimmed = name.trim();
    let Some(open_idx) = trimmed.find('(') else {
        return Ok(Some(parse_dc_syntax(":~")?));
    };
    let Some(close_idx) = trimmed.rfind(')') else {
        bail!("Routine signature '{trimmed}' has '(' without matching ')'");
    };
    ensure!(
        open_idx < close_idx,
        "Mismatched parentheses in routine signature '{trimmed}'"
    );
    let params_raw = trimmed
        .get(open_idx.saturating_add(1)..close_idx)
        .context("Invalid parameter slice bounds")?
        .trim();
    if params_raw.is_empty() {
        return Ok(Some(parse_dc_syntax(":~")?));
    }

    let mut params = Vec::new();
    let mut current = String::new();
    let mut depth_p = 0usize;
    let mut depth_b = 0usize;
    for ch in params_raw.chars() {
        match ch {
            '(' => {
                depth_p = depth_p.saturating_add(1);
                current.push(ch);
            }
            ')' => {
                depth_p = depth_p.saturating_sub(1);
                current.push(ch);
            }
            '[' => {
                depth_b = depth_b.saturating_add(1);
                current.push(ch);
            }
            ']' => {
                depth_b = depth_b.saturating_sub(1);
                current.push(ch);
            }
            ',' if depth_p == 0 && depth_b == 0 => {
                params.push(current.trim().to_string());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        params.push(current.trim().to_string());
    }

    let mut rule_parts = vec![":~".to_string()];
    for param in params {
        let mut alt_branches = Vec::new();
        let mut branch_cur = String::new();
        let mut dp = 0usize;
        let mut db = 0usize;
        for ch in param.chars() {
            match ch {
                '(' => {
                    dp = dp.saturating_add(1);
                    branch_cur.push(ch);
                }
                ')' => {
                    dp = dp.saturating_sub(1);
                    branch_cur.push(ch);
                }
                '[' => {
                    db = db.saturating_add(1);
                    branch_cur.push(ch);
                }
                ']' => {
                    db = db.saturating_sub(1);
                    branch_cur.push(ch);
                }
                '|' if dp == 0 && db == 0 => {
                    alt_branches.push(branch_cur.trim().to_string());
                    branch_cur.clear();
                }
                _ => branch_cur.push(ch),
            }
        }
        if !branch_cur.trim().is_empty() {
            alt_branches.push(branch_cur.trim().to_string());
        }

        let mut converted_branches = Vec::new();
        for branch in &alt_branches {
            let b = branch.trim();
            ensure!(
                b.starts_with('['),
                "Routine parameter '{b}' in '{trimmed}' must start with a bracketed type '[type]'"
            );
            let mut close_b_idx = None;
            let mut b_depth = 0usize;
            for (i, c) in b.char_indices() {
                match c {
                    '[' => b_depth = b_depth.saturating_add(1),
                    ']' => {
                        b_depth = b_depth.saturating_sub(1);
                        if b_depth == 0 {
                            close_b_idx = Some(i);
                            break;
                        }
                    }
                    _ => {}
                }
            }
            let Some(end_bracket) = close_b_idx else {
                bail!("Unclosed '[' in routine parameter '{b}' in '{trimmed}'");
            };
            let type_content = b
                .get(1..end_bracket)
                .context("Invalid bracket slice")?
                .trim();
            let param_name = b
                .get(end_bracket.saturating_add(1)..)
                .context("Invalid parameter name slice bounds")?
                .trim();
            ensure!(
                !type_content.is_empty(),
                "Empty type in routine parameter '{b}' in '{trimmed}'"
            );
            if param_name.is_empty() {
                converted_branches.push(format!("[{type_content}]"));
            } else {
                let clean_var = param_name.trim_start_matches('$');
                converted_branches
                    .push(format!("[{type_content} ${clean_var}]"));
            }
        }

        if converted_branches.len() == 1 {
            if let Some(single) = converted_branches.first() {
                rule_parts.push(format!("258 {single} 259"));
            }
        } else {
            rule_parts
                .push(format!("258 ({}) 259", converted_branches.join(" | ")));
        }
    }

    let raw_rule = rule_parts.join(" ");
    Ok(Some(parse_dc_syntax(&raw_rule)?))
}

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
fn collect_format_ids_from_expr(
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

fn validate_target_token(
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
    fn test_validate_all_data_tables_repository() {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let report = validate_all_data_tables();
        assert!(
            !report.has_errors(),
            "Data table validation failed:\n{}",
            report.format_report()
        );
    }

    #[crate::ctb_test]
    fn test_math_format_metadata() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let repo_root = crate::find_repository_root()?;
        let report = validate_all_data_tables_from_repo(&repo_root);
        ensure!(
            !report.has_errors(),
            "Live data table validation failed:\n{}",
            report.format_report()
        );

        let mut report = ValidationReport::new();
        let rows = validate_all_format_files_from_disk(
            &repo_root.join("src/formats/dcdata/data-src/categories/formats"),
            None,
            &mut report,
        );
        ensure!(!report.has_errors(), "{}", report.format_report());

        for (short_id, ident, base) in [
            (505, "Point1D", "f504"),
            (506, "Point2D", "f504"),
            (507, "Point3D", "f504"),
            (509, "Vector1D", "f508"),
            (510, "Vector2D", "f508"),
            (511, "Vector3D", "f508"),
        ] {
            let row = rows
                .iter()
                .find(|row| row.short_id == Some(short_id))
                .context("Missing fixed-dimensional math format")?;
            assert_eq!(row.ident.as_deref(), Some(ident));
            let details =
                row.format.as_ref().context("Missing format details")?;
            assert_eq!(details.implies.as_deref(), Some(base));
            assert!(row.syntax.is_some());
            assert!(row.decompositions.is_empty());
        }

        for short_id in 515..=524 {
            let row = rows
                .iter()
                .find(|row| row.short_id == Some(short_id))
                .context("Missing specialized math format")?;
            assert!(row.decompositions.iter().all(|decomposition| {
                !decomposition.starts_with("<semantic>")
            }));
            assert!(row.description.contains("metadata relationships"));
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_validate_rust_identifier() {
        validate_rust_identifier("Utf8").unwrap();
        validate_rust_identifier("_Valid123").unwrap();
        validate_rust_identifier("MyFormat").unwrap();

        assert!(validate_rust_identifier("").is_err());
        assert!(validate_rust_identifier("123abc").is_err());
        assert!(validate_rust_identifier("bad-name").is_err());
        assert!(validate_rust_identifier("type").is_err());
        assert!(validate_rust_identifier("match").is_err());
    }

    #[crate::ctb_test]
    fn test_validate_support_level() {
        // Blank or whitespace-only is valid (interpreted as 0 0)
        validate_support_level("").unwrap();
        validate_support_level("   ").unwrap();
        let empty_lvl = SupportLevel::parse("").unwrap();
        assert_eq!(empty_lvl.general, 0);
        assert_eq!(empty_lvl.dc, 0);

        // Valid two-level specifications
        let s1 = SupportLevel::parse("3 1").unwrap();
        assert_eq!(s1.general, 3);
        assert_eq!(s1.dc, 1);

        let s2 = SupportLevel::parse("2 0").unwrap();
        assert_eq!(s2.general, 2);
        assert_eq!(s2.dc, 0);

        let s3 = SupportLevel::parse("-1 -1").unwrap();
        assert_eq!(s3.general, -1);
        assert_eq!(s3.dc, -1);

        let s4 = SupportLevel::parse("5 4").unwrap();
        assert_eq!(s4.general, 5);
        assert_eq!(s4.dc, 4);

        // Single values must fail validation
        assert!(validate_support_level("2").is_err());
        assert!(validate_support_level("0").is_err());
        assert!(validate_support_level("-1").is_err());
        assert!(validate_support_level("3").is_err());

        // Invalid counts and out-of-range components
        assert!(validate_support_level("1 2 3").is_err());
        assert!(validate_support_level("6 1").is_err());
        assert!(validate_support_level("1 -2").is_err());
        assert!(validate_support_level("foo bar").is_err());
    }

    #[crate::ctb_test]
    fn test_validate_extension_rules() {
        // Plain extensions must have leading dots
        validate_extension_entry(".txt").unwrap();
        validate_extension_entry(".tar.gz").unwrap();
        assert!(validate_extension_entry("txt").is_err());

        // Regex patterns with ~...~
        validate_extension_entry(r"~^\._~").unwrap();
        validate_extension_entry(r"~/\.AppleDouble/~").unwrap();
        assert!(validate_extension_entry(r"~[invalid regex(+~").is_err());

        // Case-sensitive prefix syntax
        validate_extension_entry("case:.Z").unwrap();
        validate_extension_entry("case:.C").unwrap();
        validate_extension_entry("case:.z").unwrap();
        assert!(validate_extension_entry("case:").is_err());
        assert!(validate_extension_entry("case:txt").is_err());
        assert!(validate_extension_entry("sensitive:.C").is_err());
    }

    #[crate::ctb_test]
    fn test_split_dc_aliases_column() {
        let raw = "xon, resume transmission, >32, <equiv>240 239";
        let (aliases, xrefs, decomps, syntax) = split_dc_aliases_column(raw);

        assert_eq!(aliases, vec!["xon", "resume transmission"]);
        assert_eq!(xrefs, vec![">32"]);
        assert_eq!(decomps, vec!["<equiv>240 239"]);
        assert!(syntax.is_none());

        let raw_syntax = ":~ [^248 255]+ 248";
        let (aliases_s, xrefs_s, decomps_s, syntax_s) =
            split_dc_aliases_column(raw_syntax);
        assert!(aliases_s.is_empty());
        assert!(xrefs_s.is_empty());
        assert!(decomps_s.is_empty());
        assert_eq!(syntax_s.as_deref(), Some(":~ [^248 255]+ 248"));
    }

    #[crate::ctb_test]
    fn test_cross_table_uniqueness() {
        let mut report = ValidationReport::new();
        let dc_names = vec![(10, "UniqueDc", "test/dc.csv")];
        let fmt_labels = vec![(20, "UniqueDc", "test/fmt.csv")];

        validate_cross_table_uniqueness(&dc_names, &fmt_labels, &mut report);
        assert!(report.has_errors());
        assert!(report.format_report().contains("collides with Dc name"));
    }

    #[crate::ctb_test]
    fn test_dc_gap_detection() {
        let mut report = ValidationReport::new();
        let _known_formats: HashSet<usize> = HashSet::new();

        // Create a simulated in-memory category with gap: Short IDs 0 and 2 (missing 1)
        let csv_data = b"Dc,Short,Name (!=deprecated),comb,bidi,Aa,Type,Script,Aliases,Description,\n1114112,0,Null,0,BN,,Cc,,,, \n1114114,2,Two,0,BN,,Po,,,, \n";
        let rows = validate_dc_category_file(
            csv_data,
            "test/categories/test.csv",
            &mut report,
        );
        assert_eq!(rows.len(), 2);

        // Run gap validation logic
        let known_dc_ids: HashSet<usize> =
            rows.iter().filter_map(|r| r.short_id).collect();
        if let Some(&max_id) = known_dc_ids.iter().max() {
            let mut missing_ids = Vec::new();
            for id in 0..=max_id {
                if !known_dc_ids.contains(&id) {
                    missing_ids.push(id);
                }
            }
            if !missing_ids.is_empty() {
                report.add_error(
                    "test/categories/",
                    None,
                    Some("Short"),
                    format!("Missing IDs: {missing_ids:?}"),
                    None,
                );
            }
        }

        assert!(report.has_errors());
        assert!(report.format_report().contains("Missing IDs: [1]"));
    }

    #[crate::ctb_test]
    fn test_end_to_end_assign_and_merge_cycle() {
        let temp_dir = tempfile::tempdir().unwrap();
        let repo = temp_dir.path();

        let dc_cats = repo.join("src/formats/dcdata/data-src/categories");
        let fmt_cats =
            repo.join("src/formats/dcdata/data-src/categories/formats");
        std::fs::create_dir_all(&dc_cats).unwrap();
        std::fs::create_dir_all(&fmt_cats).unwrap();

        // Write schema.csv files
        let dc_schema_header = vec![
            "Dc".to_string(),
            "Short".to_string(),
            "Name (!=deprecated)".to_string(),
            "◌".to_string(),
            "⇆".to_string(),
            "Aa".to_string(),
            "Type".to_string(),
            "Script".to_string(),
            "Aliases; >=xref, <=decompos., :=Dc syntax".to_string(),
            "Description".to_string(),
        ];
        write_csv_file(
            &repo.join("src/formats/dcdata/data-src/schema.csv"),
            &dc_schema_header,
            &[],
        )
        .unwrap();

        let fmt_schema_header = vec![
            "Dc".to_string(),
            "Short".to_string(),
            "Ident (Rust-friendly)".to_string(),
            "Label".to_string(),
            "Category".to_string(),
            "BaseFormat".to_string(),
            "Extensions".to_string(),
            "MIME".to_string(),
            "UTI".to_string(),
            "Apple Type".to_string(),
            "Nicknames".to_string(),
            "Import".to_string(),
            "Export".to_string(),
            "Tests".to_string(),
            "Variants".to_string(),
            "Comments".to_string(),
            "References".to_string(),
        ];
        write_csv_file(
            &repo.join(
                "src/formats/dcdata/data-src/categories/formats/schema.csv",
            ),
            &fmt_schema_header,
            &[],
        )
        .unwrap();

        // Write category files with AUTO IDs
        let dc_rows = vec![
            vec![
                "1114112".to_string(),
                "0".to_string(),
                "Null".to_string(),
                "0".to_string(),
                "BN".to_string(),
                String::new(),
                "Cc".to_string(),
                ".Controls".to_string(),
                String::new(),
                String::new(),
            ],
            vec![
                String::new(),
                "AUTO".to_string(),
                "CustomDc".to_string(),
                "0".to_string(),
                "BN".to_string(),
                String::new(),
                "Po".to_string(),
                ".Punctuation".to_string(),
                String::new(),
                String::new(),
            ],
        ];
        write_csv_file(
            &dc_cats.join("custom.csv"),
            &dc_schema_header,
            &dc_rows,
        )
        .unwrap();

        let fmt_rows = vec![
            vec![
                "2228224".to_string(),
                "0".to_string(),
                "FormatZero".to_string(),
                "Format Zero".to_string(),
                "document".to_string(),
                String::new(),
                ".fz".to_string(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                "3".to_string(),
                "3".to_string(),
                "1".to_string(),
                String::new(),
                String::new(),
                String::new(),
            ],
            vec![
                String::new(),
                "AUTO".to_string(),
                "FormatOne".to_string(),
                "Format One".to_string(),
                "document".to_string(),
                String::new(),
                ".fo".to_string(),
                String::new(),
                String::new(),
                String::new(),
                String::new(),
                "3".to_string(),
                "3".to_string(),
                "1".to_string(),
                String::new(),
                String::new(),
                String::new(),
            ],
        ];
        write_csv_file(
            &fmt_cats.join("doc.csv"),
            &fmt_schema_header,
            &fmt_rows,
        )
        .unwrap();

        // Sparse fixtures must still reserve the complete legacy regions.
        let dc_stats = assign_and_update_dc_categories(repo).unwrap();
        assert_eq!(dc_stats.new_ids_assigned, 1);
        assert_eq!(dc_stats.max_short_id, 1936);

        let fmt_stats = assign_and_update_format_categories(repo).unwrap();
        assert_eq!(fmt_stats.new_ids_assigned, 1);
        assert_eq!(fmt_stats.max_short_id, 656);

        // Run merge generation
        let gen_stats = generate_merged_csvs(repo).unwrap();
        assert_eq!(gen_stats.dc_records_merged, 2);
        assert_eq!(gen_stats.format_records_merged, 2);
        assert!(gen_stats.unicode_records_merged > 0);
        assert!(gen_stats.total_records_merged >= 4);

        let canonical_header: Vec<String> = UNIFIED_SCHEMA_HEADER
            .iter()
            .map(|s| (*s).to_string())
            .collect();

        // Verify generated DcList.generated.csv contents and order
        let (dc_gen_hdr, dc_gen_rows) = read_csv_file(
            &repo.join("src/formats/dcdata/data-src/DcList.generated.csv"),
        )
        .unwrap();
        assert_eq!(dc_gen_hdr, canonical_header);
        assert_eq!(dc_gen_rows.len(), 2);
        assert_eq!(dc_gen_rows[0][0], "1114112");
        assert_eq!(dc_gen_rows[0][1], "0");
        assert_eq!(dc_gen_rows[1][0], "1116048");
        assert_eq!(dc_gen_rows[1][1], "1936");

        // Verify generated formats.generated.csv contents and order
        let (fmt_gen_hdr, fmt_gen_rows) = read_csv_file(
            &repo.join("src/formats/dcdata/data-src/formats.generated.csv"),
        )
        .unwrap();
        assert_eq!(fmt_gen_hdr, canonical_header);
        assert_eq!(fmt_gen_rows.len(), 2);
        assert_eq!(fmt_gen_rows[0][0], "2228224");
        assert_eq!(fmt_gen_rows[0][1], "f0");
        assert_eq!(fmt_gen_rows[1][0], "2228880");
        assert_eq!(fmt_gen_rows[1][1], "f656");

        // FIXME Readd this but not included in the binary.
        /*
                // Verify generated unicode.generated.csv
        let (uni_gen_hdr, uni_gen_rows) = read_csv_file(
            &repo.join("src/formats/dcdata/data-src/unicode.generated.csv"),
        )
        .unwrap();
        assert_eq!(uni_gen_hdr, canonical_header);
        assert_eq!(uni_gen_rows.len(), gen_stats.unicode_records_merged);
        assert_eq!(uni_gen_rows[0][0], "0");
        assert_eq!(uni_gen_rows[0][1], "u0");

        // Verify generated all.generated.csv
        let (all_gen_hdr, all_gen_rows) = read_csv_file(
            &repo.join("src/formats/dcdata/data-src/all.generated.csv"),
        )
        .unwrap();
        assert_eq!(all_gen_hdr, canonical_header);
        assert_eq!(all_gen_rows.len(), gen_stats.total_records_merged);

        */
        // Verify unicode and all tables are NOT generated
        let uni_csv_path =
            repo.join("src/formats/dcdata/data-src/unicode.generated.csv");
        assert!(!uni_csv_path.exists());
        let all_csv_path =
            repo.join("src/formats/dcdata/data-src/all.generated.csv");
        assert!(!all_csv_path.exists());

        // Verify JSON files are NOT generated
        let dc_json_path =
            repo.join("src/formats/dcdata/data-src/DcList.generated.json");
        assert!(!dc_json_path.exists());
        let fmt_json_path =
            repo.join("src/formats/dcdata/data-src/formats.generated.json");
        assert!(!fmt_json_path.exists());
    }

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
    fn test_decomposition_tag_validation() {
        let known_formats: HashSet<usize> = HashSet::new();
        let mut known_tags: HashSet<String> = HashSet::new();
        known_tags.insert("equiv".to_string());
        known_tags.insert("approx".to_string());

        // Unknown decomposition tag <unknown_decomp>
        let mut report = ValidationReport::default();
        let csv_unknown_tag = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<unknown_decomp>0,\n";
        validate_dc_files_data(
            [("test.csv", &csv_unknown_tag[..])],
            "test",
            &known_formats,
            Some(&known_tags),
            None,
            None,
            None,
            None,
            &mut report,
        );
        assert!(report.has_errors());
        assert!(
            report
                .format_report()
                .contains("Unknown decomposition tag '<unknown_decomp>'")
        );

        // Valid decomposition tag <equiv>
        let mut report_valid = ValidationReport::default();
        let csv_valid = b"Dc,Short,Name (!=deprecated),\xe2\x97\x8c,\xe2\x87\x86,Aa,Type,Script,Aliases,Description\n1114112,0,Zero,0,BN,,Cc,Controls,,\n1114113,1,One,0,BN,,Po,Controls,<equiv>0,\n";
        validate_dc_files_data(
            [("test.csv", &csv_valid[..])],
            "test",
            &known_formats,
            Some(&known_tags),
            None,
            None,
            None,
            None,
            &mut report_valid,
        );
        assert!(!report_valid.has_errors());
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

    #[crate::ctb_test]
    fn test_dc_aliases_spacing_validation() {
        // 1. Contrived example with two spacing errors:
        //    "<approx> 0,<equiv>u15"
        //    - extra space before 0
        //    - missing space after ,
        let mut report_contrived = ValidationReport::default();
        validate_dc_aliases_spacing(
            "<approx> 0,<equiv>u15",
            "test/categories.csv",
            2,
            &mut report_contrived,
        );
        assert!(report_contrived.has_errors());
        assert_eq!(report_contrived.error_count(), 2);
        let report_text = report_contrived.format_report();
        assert!(
            report_text.contains("Extra space before '0' in decomposition")
        );
        assert!(
            report_text.contains("Missing space after ',' in Aliases column")
        );

        // 2. Extra space before comma: "<approx>0 , <equiv>u15"
        let mut report_space_before_comma = ValidationReport::default();
        validate_dc_aliases_spacing(
            "<approx>0 , <equiv>u15",
            "test/categories.csv",
            2,
            &mut report_space_before_comma,
        );
        assert!(report_space_before_comma.has_errors());
        assert!(
            report_space_before_comma
                .format_report()
                .contains("Extra space before ','")
        );

        // 3. Multiple spaces after comma: "<approx>0,  <equiv>u15"
        let mut report_multiple_spaces = ValidationReport::default();
        validate_dc_aliases_spacing(
            "<approx>0,  <equiv>u15",
            "test/categories.csv",
            2,
            &mut report_multiple_spaces,
        );
        assert!(report_multiple_spaces.has_errors());
        assert!(
            report_multiple_spaces
                .format_report()
                .contains("Multiple spaces after ','")
        );

        // 4. Extra space after '>' in cross-reference: "> 32"
        let mut report_xref_space = ValidationReport::default();
        validate_dc_aliases_spacing(
            "> 32",
            "test/categories.csv",
            2,
            &mut report_xref_space,
        );
        assert!(report_xref_space.has_errors());
        assert!(
            report_xref_space
                .format_report()
                .contains("Extra space before '32' in cross-reference")
        );

        // 5. Extra space inside tag name: "< approx>0"
        let mut report_tag_space = ValidationReport::default();
        validate_dc_aliases_spacing(
            "< approx>0",
            "test/categories.csv",
            2,
            &mut report_tag_space,
        );
        assert!(report_tag_space.has_errors());
        assert!(
            report_tag_space
                .format_report()
                .contains("Extra space after '<'")
        );

        // 6. Cell leading and trailing whitespace
        let mut report_cell_ws = ValidationReport::default();
        validate_dc_aliases_spacing(
            " <approx>0",
            "test/categories.csv",
            2,
            &mut report_cell_ws,
        );
        assert!(report_cell_ws.has_errors());
        assert!(
            report_cell_ws
                .format_report()
                .contains("Cell has leading whitespace")
        );

        // 7. Multiple spaces in alias name: "word  separator"
        let mut report_alias_spaces = ValidationReport::default();
        validate_dc_aliases_spacing(
            "word  separator",
            "test/categories.csv",
            2,
            &mut report_alias_spaces,
        );
        assert!(report_alias_spaces.has_errors());
        assert!(
            report_alias_spaces
                .format_report()
                .contains("Multiple consecutive spaces in alias")
        );

        // 8. Correctly formatted aliases pass without any error
        let mut report_ok = ValidationReport::default();
        validate_dc_aliases_spacing(
            "<approx>0, <equiv>u15",
            "test/categories.csv",
            2,
            &mut report_ok,
        );
        validate_dc_aliases_spacing(
            "word separator, <equiv>u20, >32, <approx>u2d",
            "test/categories.csv",
            2,
            &mut report_ok,
        );
        validate_dc_aliases_spacing(
            "line feed, end of line, <equiv>240 239",
            "test/categories.csv",
            2,
            &mut report_ok,
        );
        validate_dc_aliases_spacing(
            ":~ [number]",
            "test/categories.csv",
            2,
            &mut report_ok,
        );
        assert!(!report_ok.has_errors());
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
    fn test_validate_scripts_table_block_sizes() {
        let mut report = ValidationReport::default();
        let valid_csv = b"Script,Block increment size,Comments\n.Controls,256,Core\n.Emoji,TBD,Deferred\nLatin,TBD,Deprecated short Latin Dcs\n.Formats:v:case,32,Small\n";
        let map = parse_scripts_block_sizes_with_report(
            valid_csv,
            "README.scripts.csv",
            &mut report,
        );
        assert!(
            !report.has_errors(),
            "Unexpected errors: {}",
            report.format_report()
        );
        assert_eq!(map.get(".Controls"), Some(&Some(256)));
        assert_eq!(map.get(".Emoji"), Some(&None));
        assert_eq!(map.get("Latin"), Some(&None));
        assert_eq!(map.get(".Formats:v:case"), Some(&Some(32)));

        let mut bad_report = ValidationReport::default();
        let bad_csv = b"Script,Block increment size,Comments\n.BadMissing,,Missing\n.BadZero,0,Zero\n.BadOdd,24,Not multiple of 16\n.BadText,none,Old token\n";
        let _ = parse_scripts_block_sizes_with_report(
            bad_csv,
            "README.scripts.csv",
            &mut bad_report,
        );
        assert!(bad_report.has_errors());
        let formatted = bad_report.format_report();
        assert!(formatted.contains("missing a Block increment size"));
        assert!(formatted.contains("must be a positive multiple of 16"));
        assert!(formatted.contains("Invalid Block increment size 'none'"));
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
