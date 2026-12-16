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

mod dc_category;
pub use dc_category::*;
mod dc_cross_file;
pub use dc_cross_file::*;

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
}
