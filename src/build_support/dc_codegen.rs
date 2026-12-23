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

//! Build-time code generator for `src/formats/dcdata/dc.generated.rs`,
//! `src/formats/dcdata/data-src/stage_1_impls/std/dc.generated.sl3`,
//! `src/formats/dcdata/data-src/stage_1_impls/std/format.generated.sl3`, and
//! `src/formats/dcdata/syntax/role.generated.rs` from the system graph in
//! `assets/data/graph/`.

mod wasm_stagel;
pub use wasm_stagel::*;

use crate::ctbnbdl::CtbnbdlFramingDcs;
use crate::global_graph_layout::FORMAT_REGION_START;
use crate::graph_index::{
    BuildGraphIndex, BuildSeedEntity,
    resolve_ctbnbdl_framing_dcs_from_graph_dir,
};
use crate::license_consts::{DEFAULT_AGPL_HEADER, STAGEL_AGPL_HEADER};
use crate::shorthand::DcShorthand;
use anyhow::{Context, Result, bail, ensure};
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
struct DcConstRecord {
    short_id: u32,
    ident: String,
    stagel_name_override: Option<String>,
    name: String,
    description: String,
}

#[derive(Debug, Clone)]
struct FormatConstRecord {
    dc_id: u128,
    shorthand: String,
    ident: String,
    label: String,
    description: String,
}

/// Validates that an identifier is a valid non-empty Rust identifier.
fn is_valid_rust_ident(ident: &str) -> bool {
    if ident.is_empty() {
        return false;
    }
    let mut chars = ident.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !first.is_ascii_alphabetic() && first != '_' {
        return false;
    }
    chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// Converts a `PascalCase` or `camelCase` identifier into `SCREAMING_SNAKE_CASE`.
#[must_use]
pub fn to_screaming_snake_case(ident: &str) -> String {
    if ident.chars().all(|c| !c.is_ascii_lowercase()) {
        return ident.to_string();
    }

    let chars: Vec<char> = ident.chars().collect();
    let mut out = String::with_capacity(ident.len().saturating_add(4));

    for (i, &ch) in chars.iter().enumerate() {
        if ch == '_' {
            if !out.ends_with('_') {
                out.push('_');
            }
            continue;
        }
        if i > 0 && ch.is_ascii_uppercase() {
            let prev = chars.get(i.saturating_sub(1)).copied();
            let next = chars.get(i.saturating_add(1)).copied();
            let prev_is_lower_or_digit = prev
                .is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit());
            let prev_is_upper = prev.is_some_and(|p| p.is_ascii_uppercase());
            let next_is_lower = next.is_some_and(|n| n.is_ascii_lowercase());

            if (prev_is_lower_or_digit || (prev_is_upper && next_is_lower))
                && !out.ends_with('_')
            {
                out.push('_');
            }
        }
        out.push(ch.to_ascii_uppercase());
    }

    out
}

/// Converts a `PascalCase`, `camelCase`, or `SCREAMING_SNAKE_CASE` `@ident(...)`
/// into its underscore-free `camelCase` StageL 3 / StageR 3 `std/dc` constant
/// identifier (`dcRange`, `dcBeginLiteral`, `dcStartEncapsulationUtf8`).
#[must_use]
pub fn to_stagel_dc_const_name(ident: &str) -> String {
    to_stagel_prefixed_const_name("dc", ident)
}

/// Converts a format `@ident(...)` into its underscore-free `camelCase`
/// StageL 3 / StageR 3 `std/format` constant identifier (`fmtInteger`, `fmtU8`).
#[must_use]
pub fn to_stagel_format_const_name(ident: &str) -> String {
    to_stagel_prefixed_const_name("fmt", ident)
}

fn to_stagel_prefixed_const_name(prefix: &str, ident: &str) -> String {
    let screaming = to_screaming_snake_case(ident);
    let mut out =
        String::with_capacity(screaming.len().saturating_add(prefix.len()));
    out.push_str(prefix);
    for part in screaming.split('_') {
        if part.is_empty() {
            continue;
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            for ch in chars {
                out.push(ch.to_ascii_lowercase());
            }
        }
    }
    out
}

/// Collects all Short Dc records that declare a `ProgrammaticIdentifier` in `index`.
fn collect_dc_const_records(
    index: &BuildGraphIndex,
) -> Result<Vec<DcConstRecord>> {
    let sh_name = index.require_ident("CanonicalName")?;
    let sh_desc = index.require_ident("Description")?;

    let mut records = Vec::new();
    let mut seen_idents = HashSet::new();
    let mut seen_stagel_ci = HashSet::new();
    let mut seen_shorts = HashSet::new();

    for short_id in index.all_short_dc_ids()? {
        let subj = DcShorthand::Short(short_id);
        let Some(ident_raw) = index.ident_for_shorthand(subj) else {
            continue;
        };
        let ident = ident_raw.trim().to_string();
        ensure!(
            is_valid_rust_ident(&ident),
            "Invalid @ident(\"{ident}\") on Dc {short_id}"
        );
        let const_name = format!("DC_{}", to_screaming_snake_case(&ident));
        if !seen_idents.insert(const_name.clone()) {
            bail!(
                "Duplicate @ident(\"{ident}\") (constant {const_name}) on Dc {short_id}"
            );
        }
        let stagel_name = to_stagel_dc_const_name(&ident);
        if !seen_stagel_ci.insert(stagel_name.to_ascii_lowercase()) {
            bail!(
                "Case-insensitive StageL std/dc constant collision '{stagel_name}' on Dc {short_id}"
            );
        }
        if !seen_shorts.insert(short_id) {
            bail!("Duplicate short ID {short_id} with @ident(\"{ident}\")");
        }
        // Reason for fallback: subjects returned by all_short_dc_ids have a CanonicalName.
        let name = index
            .single_property_string(subj, sh_name)
            .unwrap_or_default()
            .trim()
            .to_string();
        // Reason for fallback: Dcs without an explicit description default to empty string.
        let description = index
            .single_property_string(subj, sh_desc)
            .unwrap_or_default()
            .trim()
            .to_string();

        records.push(DcConstRecord {
            short_id,
            ident,
            stagel_name_override: None,
            name,
            description,
        });
    }

    records.sort_by_key(|r| r.short_id);
    Ok(records)
}

fn collect_pending_csv_dc_const_records(
    categories_dir: &Path,
    records: &mut Vec<DcConstRecord>,
) -> Result<()> {
    if !categories_dir.is_dir() {
        return Ok(());
    }
    let mut seen_shorts: HashSet<u32> =
        records.iter().map(|r| r.short_id).collect();
    let mut seen_idents: HashSet<String> = records
        .iter()
        .map(|r| format!("DC_{}", to_screaming_snake_case(&r.ident)))
        .collect();

    let mut entries: Vec<_> = fs::read_dir(categories_dir)?
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("csv"))
        .collect();
    entries.sort();

    for path in entries {
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .from_path(&path)?;
        for result in rdr.records() {
            let row = result?;
            let Some(short_str) = row.get(1).map(str::trim) else {
                continue;
            };
            let Ok(short_id) = short_str.parse::<u32>() else {
                continue;
            };
            // Reason for fallback: CSV rows missing Name or Description default to empty string.
            let raw_name = row.get(2).unwrap_or("").trim();
            // Reason for fallback: only exact-casing CSV names carry a leading '!' marker.
            let name =
                raw_name.strip_prefix('!').unwrap_or(raw_name).trim().to_string();
            // Reason for fallback: CSV rows missing Name or Description default to empty string.
            let description = row.get(9).unwrap_or("").trim().to_string();
            let parsed_ident = row
                .get(8)
                .and_then(|xrefs| {
                    let ident_start = xrefs.find("@ident(\"")?;
                    let after_prefix =
                        xrefs.get(ident_start.saturating_add(8)..)?;
                    let ident_end = after_prefix.find("\")")?;
                    after_prefix.get(..ident_end)
                })
                .map(|s| s.trim().to_string())
                .filter(|s| is_valid_rust_ident(s));
            if seen_shorts.contains(&short_id) {
                if let Some(existing) =
                    records.iter_mut().find(|r| r.short_id == short_id)
                {
                    if !name.is_empty() {
                        existing.name = name;
                    }
                    existing.description = description;
                    if let Some(new_ident) = parsed_ident
                        && new_ident != existing.ident
                    {
                        let old_const = format!(
                            "DC_{}",
                            to_screaming_snake_case(&existing.ident)
                        );
                        let new_const = format!(
                            "DC_{}",
                            to_screaming_snake_case(&new_ident)
                        );
                        seen_idents.remove(&old_const);
                        if seen_idents.insert(new_const) {
                            existing.ident = new_ident;
                            existing.stagel_name_override = None;
                        } else {
                            seen_idents.insert(old_const);
                        }
                    }
                }
                continue;
            }
            let Some(ident) = parsed_ident else {
                continue;
            };
            let const_name = format!("DC_{}", to_screaming_snake_case(&ident));
            if !seen_idents.insert(const_name) {
                continue;
            }
            seen_shorts.insert(short_id);
            records.push(DcConstRecord {
                short_id,
                ident,
                stagel_name_override: None,
                name,
                description,
            });
        }
    }
    records.sort_by_key(|r| r.short_id);
    Ok(())
}

fn format_dc_code_from_records(records: &[DcConstRecord]) -> String {
    let mut out = String::new();
    out.push_str(DEFAULT_AGPL_HEADER);
    out.push_str("\n\n");
    out.push_str(
        "//! Constants and definitions for Document Character (Dc) data.\n",
    );
    out.push_str(
        "//! @generated by ctb-build-support::dc_codegen from category data tables.\n",
    );
    out.push_str("//! Do not edit by hand.\n\n");
    out.push_str(
        "#[allow(\n    unused_imports,\n    clippy::wildcard_imports,\n    reason = \"Standard workspace module prelude\"\n)]\nuse crate::utilities::*;\n\n",
    );
    out.push_str(
        "pub use ctb_storage_minimal::global_graph_layout::{\n    SHORT_DC_REGION_END, SHORT_DC_REGION_START,\n};\n\n",
    );
    out.push_str("pub use crate::dc_char::DcChar;\n\n");

    for rec in records {
        let const_name = to_screaming_snake_case(&rec.ident);
        let doc = if rec.description.is_empty() {
            &rec.name
        } else {
            &rec.description
        };
        let doc_clean = doc.replace('\n', " ").replace('\r', "");
        out.push_str(&format!(
            "/// {} (Dc {}).\npub const DC_{}: DcChar = DcChar::from_short({});\n",
            doc_clean, rec.short_id, const_name, rec.short_id
        ));
    }

    out.push_str(
        "\n/// Converts a short Document Character (Dc) ID to its long (Global Graph) ID.\n",
    );
    out.push_str("#[must_use]\n");
    out.push_str("pub fn short_to_long_dc(short_id: u32) -> u128 {\n");
    out.push_str(
        "    SHORT_DC_REGION_START.saturating_add(u128::from(short_id))\n",
    );
    out.push_str("}\n\n");

    out.push_str(
        "/// Converts a long (Global Graph) Document Character ID to its short Dc ID, if within short range.\n",
    );
    out.push_str("#[must_use]\n");
    out.push_str("pub fn long_to_short_dc(dc_id: u128) -> Option<u32> {\n");
    out.push_str(
        "    if (SHORT_DC_REGION_START..=SHORT_DC_REGION_END).contains(&dc_id) {\n",
    );
    out.push_str(
        "        u32::try_from(dc_id.saturating_sub(SHORT_DC_REGION_START)).ok()\n",
    );
    out.push_str("    } else {\n");
    out.push_str("        None\n");
    out.push_str("    }\n");
    out.push_str("}\n");

    out
}

/// Generates the contents of `dc.generated.rs` from a pre-built [`BuildGraphIndex`].
///
/// # Errors
/// Returns an error if the graph is missing required ontology Dcs or contains invalid identifiers.
pub fn generate_dc_code_from_index(index: &BuildGraphIndex) -> Result<String> {
    let records = collect_dc_const_records(index)?;
    Ok(format_dc_code_from_records(&records))
}

/// Generates the contents of `dc.generated.rs` from the system graph in `graph_dir`.
///
/// # Errors
/// Returns an error if `graph_dir` cannot be read or contains invalid data.
pub fn generate_dc_code(graph_dir: &Path) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    let mut records = collect_dc_const_records(&index)?;
    if let Ok(repo_root) = crate::find_repository_root_from(graph_dir) {
        let categories_dir = repo_root
            .join("src")
            .join("formats")
            .join("dcdata")
            .join("data-src")
            .join("categories");
        collect_pending_csv_dc_const_records(&categories_dir, &mut records)?;
    }
    Ok(format_dc_code_from_records(&records))
}

/// Generates `src/formats/dcdata/dc.generated.rs` from a preloaded [`BuildGraphIndex`]
/// (including any pending `categories/*.csv` `@ident(...)` records) if its contents have changed.
///
/// # Errors
/// Returns an error if generating code or writing the generated file fails.
pub fn generate_dc_file_from_index(
    base_dir: &Path,
    index: &BuildGraphIndex,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("dc.generated.rs");

    let mut records = collect_dc_const_records(index)?;
    let categories_dir = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("categories");
    collect_pending_csv_dc_const_records(&categories_dir, &mut records)?;
    let code = format_dc_code_from_records(&records);

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/dc.generated.rs` if its contents have changed.
///
/// # Errors
/// Returns an error if reading the system graph or writing the generated file fails.
pub fn generate_dc_file(base_dir: &Path) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let graph_dir = repo_root.join("assets").join("data").join("graph");
    ensure!(
        graph_dir.is_dir(),
        "Could not locate system graph directory at {}",
        graph_dir.display()
    );
    let index = BuildGraphIndex::from_graph_dir(&graph_dir)?;
    generate_dc_file_from_index(&repo_root, &index)
}

const MAX_STAGEL_LINE_COLS: usize = 70;
const MAX_STAGEL_COMMENT_BODY_COLS: usize = 68;

fn push_wrapped_stagel_comment(text: &str, out: &mut String) {
    let normalized = text
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if normalized.is_empty() {
        return;
    }
    let mut current_line = String::new();
    let mut current_cols = 0usize;
    for word in normalized.split(' ') {
        let word_cols = word.chars().count();
        if current_cols == 0 {
            if word_cols <= MAX_STAGEL_COMMENT_BODY_COLS {
                current_line.push_str(word);
                current_cols = word_cols;
            } else {
                for ch in word.chars() {
                    if current_cols >= MAX_STAGEL_COMMENT_BODY_COLS {
                        out.push_str(": ");
                        out.push_str(&current_line);
                        out.push('\n');
                        current_line.clear();
                        current_cols = 0;
                    }
                    current_line.push(ch);
                    current_cols = current_cols.saturating_add(1);
                }
            }
        } else if current_cols.saturating_add(1).saturating_add(word_cols)
            <= MAX_STAGEL_COMMENT_BODY_COLS
        {
            current_line.push(' ');
            current_line.push_str(word);
            current_cols =
                current_cols.saturating_add(1).saturating_add(word_cols);
        } else {
            out.push_str(": ");
            out.push_str(&current_line);
            out.push('\n');
            current_line.clear();
            current_cols = 0;
            if word_cols <= MAX_STAGEL_COMMENT_BODY_COLS {
                current_line.push_str(word);
                current_cols = word_cols;
            } else {
                for ch in word.chars() {
                    if current_cols >= MAX_STAGEL_COMMENT_BODY_COLS {
                        out.push_str(": ");
                        out.push_str(&current_line);
                        out.push('\n');
                        current_line.clear();
                        current_cols = 0;
                    }
                    current_line.push(ch);
                    current_cols = current_cols.saturating_add(1);
                }
            }
        }
    }
    if !current_line.is_empty() {
        out.push_str(": ");
        out.push_str(&current_line);
        out.push('\n');
    }
}

fn format_stagel_dc_code_from_records(
    records: &[DcConstRecord],
    export_ids: &BTreeMap<String, u128>,
) -> Result<String> {
    let mut out = String::new();
    out.push_str(STAGEL_AGPL_HEADER);
    out.push_str("\n\n");
    out.push_str(": Generated Document Character (`dcVal` / `dc`) constants.\n");
    out.push_str(
        ": @generated by ctb-build-support::dc_codegen from the system graph.\n",
    );
    out.push_str(": Do not edit by hand.\n");
    out.push_str("ns std/dc.\n");
    out.push_str("use std/dc_val: dcVal }.\n");

    for rec in records {
        out.push('\n');
        let const_name = wasm_stagel::record_stagel_const_name(rec);
        let doc_base = if rec.description.is_empty() {
            &rec.name
        } else {
            &rec.description
        };
        let comment = format!("{doc_base} (Dc {}).", rec.short_id);
        push_wrapped_stagel_comment(&comment, &mut out);

        if let Some(&entity_id) = export_ids.get(&const_name) {
            out.push_str(&format!(": @dc l{entity_id}\n"));
        }

        let gid = DcShorthand::Short(rec.short_id).to_global_id()?;
        let head = format!("pub dcVal/{const_name}");
        ensure!(
            head.chars().count() <= MAX_STAGEL_LINE_COLS,
            "StageL std/dc constant header '{head}' exceeds {MAX_STAGEL_LINE_COLS} columns"
        );
        let val = format!("structNew dcVal: u64:{gid} u64:0 }}");
        let single_cols = head
            .chars()
            .count()
            .saturating_add(1)
            .saturating_add(val.chars().count())
            .saturating_add(1);
        if single_cols <= MAX_STAGEL_LINE_COLS {
            out.push_str(&head);
            out.push(' ');
            out.push_str(&val);
            out.push_str(".\n");
        } else {
            out.push_str(&head);
            out.push_str("\n    ");
            out.push_str(&val);
            out.push_str(".\n");
        }
    }

    Ok(out)
}

/// Generates the contents of `stage_1_impls/std/dc.generated.sl3` from a pre-built
/// [`BuildGraphIndex`].
///
/// # Errors
/// Returns an error if the graph is missing required ontology Dcs or contains invalid identifiers.
pub fn generate_stagel_dc_code_from_index(
    index: &BuildGraphIndex,
) -> Result<String> {
    let records = wasm_stagel::collect_stagel_dc_const_records(index)?;
    let export_ids = index.stagel_namespace_export_ids(&["std", "dc"])?;
    format_stagel_dc_code_from_records(&records, &export_ids)
}

/// Generates the contents of `stage_1_impls/std/dc.generated.sl3` strictly from the
/// active system graph in `graph_dir` (preserving all `: @dc l<id>` entity anchors).
///
/// # Errors
/// Returns an error if `graph_dir` cannot be read or contains invalid data.
pub fn generate_stagel_dc_code(graph_dir: &Path) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    generate_stagel_dc_code_from_index(&index)
}

/// Generates the contents of `stage_1_impls/std/dc.generated.sl3` from `graph_dir`
/// plus any newly assigned `@ident(...)` entries in `categories/*.csv` so
/// `validate-data-tables --write` allocates their `: @dc l<id>` entities in one pass.
///
/// # Errors
/// Returns an error if reading `graph_dir` or `categories/*.csv` fails.
pub fn generate_stagel_dc_code_with_pending_csv(
    graph_dir: &Path,
) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    let mut records = wasm_stagel::collect_stagel_dc_const_records(&index)?;
    if let Ok(repo_root) = crate::find_repository_root_from(graph_dir) {
        let categories_dir = repo_root
            .join("src")
            .join("formats")
            .join("dcdata")
            .join("data-src")
            .join("categories");
        collect_pending_csv_dc_const_records(&categories_dir, &mut records)?;
        wasm_stagel::append_pending_csv_wasm_dc_const_records(
            &categories_dir,
            &mut records,
        )?;
    }
    let export_ids = index.stagel_namespace_export_ids(&["std", "dc"])?;
    format_stagel_dc_code_from_records(&records, &export_ids)
}

fn write_stagel_dc_file_inner(
    base_dir: &Path,
    include_pending_csv: bool,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let graph_dir = repo_root.join("assets").join("data").join("graph");
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("stage_1_impls")
        .join("std")
        .join("dc.generated.sl3");

    ensure!(
        graph_dir.is_dir(),
        "Could not locate system graph directory at {}",
        graph_dir.display()
    );

    let code = if include_pending_csv {
        generate_stagel_dc_code_with_pending_csv(&graph_dir)?
    } else {
        generate_stagel_dc_code(&graph_dir)?
    };

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/dc.generated.sl3` from
/// a preloaded [`BuildGraphIndex`] if its contents have changed.
///
/// # Errors
/// Returns an error if generating code or writing the generated file fails.
pub fn generate_stagel_dc_file_from_index(
    base_dir: &Path,
    index: &BuildGraphIndex,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("stage_1_impls")
        .join("std")
        .join("dc.generated.sl3");

    let code = generate_stagel_dc_code_from_index(index)?;

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/dc.generated.sl3` from
/// a preloaded [`BuildGraphIndex`] plus pending `categories/*.csv` `@ident(...)` declarations.
///
/// # Errors
/// Returns an error if reading CSVs, generating code, or writing the file fails.
pub fn generate_stagel_dc_file_with_pending_csv_from_index(
    base_dir: &Path,
    index: &BuildGraphIndex,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("stage_1_impls")
        .join("std")
        .join("dc.generated.sl3");

    let mut records = wasm_stagel::collect_stagel_dc_const_records(index)?;
    let categories_dir = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("categories");
    collect_pending_csv_dc_const_records(&categories_dir, &mut records)?;
    wasm_stagel::append_pending_csv_wasm_dc_const_records(
        &categories_dir,
        &mut records,
    )?;
    let export_ids = index.stagel_namespace_export_ids(&["std", "dc"])?;
    let code = format_stagel_dc_code_from_records(&records, &export_ids)?;

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/dc.generated.sl3` from
/// `assets/data/graph/` if its contents have changed.
///
/// # Errors
/// Returns an error if reading the system graph or writing the generated file fails.
pub fn generate_stagel_dc_file(base_dir: &Path) -> Result<bool> {
    write_stagel_dc_file_inner(base_dir, false)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/dc.generated.sl3` from
/// `assets/data/graph/` plus pending `categories/*.csv` `@ident(...)` declarations.
///
/// # Errors
/// Returns an error if reading the system graph, reading CSVs, or writing fails.
pub fn generate_stagel_dc_file_with_pending_csv(
    base_dir: &Path,
) -> Result<bool> {
    write_stagel_dc_file_inner(base_dir, true)
}

fn collect_format_const_records(
    index: &BuildGraphIndex,
) -> Result<Vec<FormatConstRecord>> {
    let sh_name = index.require_ident("CanonicalName")?;
    let sh_desc = index.require_ident("Description")?;

    let mut records = Vec::new();
    let mut seen_stagel_ci = HashSet::new();
    let mut seen_dcs = HashSet::new();

    for fmt_short in index.all_format_short_ids()? {
        let fid_usize = usize::try_from(fmt_short).with_context(|| {
            format!("Format short ID {fmt_short} exceeds usize::MAX")
        })?;
        let subj = DcShorthand::Format(fid_usize);
        let dc_id = FORMAT_REGION_START.saturating_add(u128::from(fmt_short));
        let shorthand = format!("f{fmt_short}");
        let ident = index
            .ident_for_shorthand(subj)
            .with_context(|| {
                format!(
                    "Format {shorthand} has no @ident(\"...\") in system graph"
                )
            })?
            .trim()
            .to_string();
        ensure!(
            is_valid_rust_ident(&ident),
            "Format {shorthand} has invalid identifier '{ident}'"
        );
        let stagel_name = to_stagel_format_const_name(&ident);
        if !seen_stagel_ci.insert(stagel_name.to_ascii_lowercase()) {
            bail!(
                "Case-insensitive StageL std/format constant collision '{stagel_name}' on {shorthand}"
            );
        }
        if !seen_dcs.insert(dc_id) {
            bail!("Duplicate Format Dc ID {dc_id} ({shorthand})");
        }
        // Reason for fallback: subjects returned by all_format_short_ids have a CanonicalName.
        let label = index
            .single_property_string(subj, sh_name)
            .unwrap_or_default()
            .trim()
            .to_string();
        // Reason for fallback: formats without an explicit description default to empty string.
        let description = index
            .single_property_string(subj, sh_desc)
            .unwrap_or_default()
            .trim()
            .to_string();
        records.push(FormatConstRecord {
            dc_id,
            shorthand,
            ident,
            label,
            description,
        });
    }

    records.sort_by_key(|r| r.dc_id);
    Ok(records)
}

fn collect_pending_csv_format_const_records(
    formats_dir: &Path,
    records: &mut Vec<FormatConstRecord>,
) -> Result<()> {
    if !formats_dir.is_dir() {
        return Ok(());
    }
    let mut seen_dcs: HashSet<u128> = records.iter().map(|r| r.dc_id).collect();
    let mut seen_stagel_ci: HashSet<String> = records
        .iter()
        .map(|r| to_stagel_format_const_name(&r.ident).to_ascii_lowercase())
        .collect();

    let mut entries: Vec<_> = fs::read_dir(formats_dir)?
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("csv"))
        .collect();
    entries.sort();

    for path in entries {
        let mut rdr = csv::ReaderBuilder::new()
            .has_headers(true)
            .flexible(true)
            .from_path(&path)?;
        for result in rdr.records() {
            let row = result?;
            let Some(dc_str) = row.get(0).map(str::trim) else {
                continue;
            };
            let Ok(dc_id) = dc_str.parse::<u128>() else {
                continue;
            };
            let Some(short_str) = row.get(1).map(str::trim) else {
                continue;
            };
            if short_str.is_empty() {
                continue;
            }
            // Reason for fallback: CSV rows missing Label or Comments default to empty string.
            let raw_label = row.get(3).unwrap_or("").trim();
            // Reason for fallback: only exact-casing CSV labels carry a leading '!' marker.
            let label = raw_label
                .strip_prefix('!')
                .unwrap_or(raw_label)
                .trim()
                .to_string();
            // Reason for fallback: CSV rows missing Label or Comments default to empty string.
            let description = row.get(15).unwrap_or("").trim().to_string();
            let parsed_ident = row
                .get(2)
                .map(str::trim)
                // Reason for fallback: only exact-casing CSV idents carry a leading '!' marker.
                .map(|col| col.strip_prefix('!').unwrap_or(col).trim())
                .filter(|s| is_valid_rust_ident(s));
            if seen_dcs.contains(&dc_id) {
                if let Some(existing) =
                    records.iter_mut().find(|r| r.dc_id == dc_id)
                {
                    if !label.is_empty() {
                        existing.label = label;
                    }
                    existing.description = description;
                    if let Some(new_ident) = parsed_ident
                        && new_ident != existing.ident
                    {
                        let old_ci = to_stagel_format_const_name(&existing.ident)
                            .to_ascii_lowercase();
                        let new_ci = to_stagel_format_const_name(new_ident)
                            .to_ascii_lowercase();
                        seen_stagel_ci.remove(&old_ci);
                        if seen_stagel_ci.insert(new_ci) {
                            existing.ident = new_ident.to_string();
                        } else {
                            seen_stagel_ci.insert(old_ci);
                        }
                    }
                }
                continue;
            }
            let Some(ident_raw) = parsed_ident else {
                continue;
            };
            let stagel_name =
                to_stagel_format_const_name(ident_raw).to_ascii_lowercase();
            if !seen_stagel_ci.insert(stagel_name) {
                continue;
            }
            seen_dcs.insert(dc_id);
            records.push(FormatConstRecord {
                dc_id,
                shorthand: format!("f{short_str}"),
                ident: ident_raw.to_string(),
                label,
                description,
            });
        }
    }
    records.sort_by_key(|r| r.dc_id);
    Ok(())
}

fn format_stagel_format_code_from_records(
    records: &[FormatConstRecord],
    export_ids: &BTreeMap<String, u128>,
) -> Result<String> {
    let mut out = String::new();
    out.push_str(STAGEL_AGPL_HEADER);
    out.push_str("\n\n");
    out.push_str(": Generated Format Document Character (`dcVal` / `dc`) constants.\n");
    out.push_str(
        ": @generated by ctb-build-support::dc_codegen from the system graph.\n",
    );
    out.push_str(": Do not edit by hand.\n");
    out.push_str("ns std/format.\n");
    out.push_str("use std/dc_val: dcVal }.\n");

    for rec in records {
        out.push('\n');
        let const_name = to_stagel_format_const_name(&rec.ident);
        let doc_base = if rec.description.is_empty() {
            &rec.label
        } else {
            &rec.description
        };
        let comment = format!("{doc_base} (Dc {}).", rec.shorthand);
        push_wrapped_stagel_comment(&comment, &mut out);

        if let Some(&entity_id) = export_ids.get(&const_name) {
            out.push_str(&format!(": @dc l{entity_id}\n"));
        }

        let gid = rec.dc_id;
        let head = format!("pub dcVal/{const_name}");
        ensure!(
            head.chars().count() <= MAX_STAGEL_LINE_COLS,
            "StageL std/format constant header '{head}' exceeds {MAX_STAGEL_LINE_COLS} columns"
        );
        let val = format!("structNew dcVal: u64:{gid} u64:0 }}");
        let single_cols = head
            .chars()
            .count()
            .saturating_add(1)
            .saturating_add(val.chars().count())
            .saturating_add(1);
        if single_cols <= MAX_STAGEL_LINE_COLS {
            out.push_str(&head);
            out.push(' ');
            out.push_str(&val);
            out.push_str(".\n");
        } else {
            out.push_str(&head);
            out.push_str("\n    ");
            out.push_str(&val);
            out.push_str(".\n");
        }
    }

    Ok(out)
}

/// Generates the contents of `stage_1_impls/std/format.generated.sl3` from a pre-built
/// [`BuildGraphIndex`].
///
/// # Errors
/// Returns an error if the graph is missing required ontology Dcs or contains invalid identifiers.
pub fn generate_stagel_format_code_from_index(
    index: &BuildGraphIndex,
) -> Result<String> {
    let records = collect_format_const_records(index)?;
    let export_ids = index.stagel_namespace_export_ids(&["std", "format"])?;
    format_stagel_format_code_from_records(&records, &export_ids)
}

/// Generates the contents of `stage_1_impls/std/format.generated.sl3` strictly from
/// the active system graph in `graph_dir` (preserving all `: @dc l<id>` entity anchors).
///
/// # Errors
/// Returns an error if `graph_dir` cannot be read or contains invalid data.
pub fn generate_stagel_format_code(graph_dir: &Path) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    generate_stagel_format_code_from_index(&index)
}

/// Generates the contents of `stage_1_impls/std/format.generated.sl3` from `graph_dir`
/// plus any pending format entries in `categories/formats/*.csv` so
/// `validate-data-tables --write` allocates their `: @dc l<id>` entities in one pass.
///
/// # Errors
/// Returns an error if reading `graph_dir` or `categories/formats/*.csv` fails.
pub fn generate_stagel_format_code_with_pending_csv(
    graph_dir: &Path,
) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    let mut records = collect_format_const_records(&index)?;
    if let Ok(repo_root) = crate::find_repository_root_from(graph_dir) {
        let formats_dir = repo_root
            .join("src")
            .join("formats")
            .join("dcdata")
            .join("data-src")
            .join("categories")
            .join("formats");
        collect_pending_csv_format_const_records(&formats_dir, &mut records)?;
    }
    let export_ids = index.stagel_namespace_export_ids(&["std", "format"])?;
    format_stagel_format_code_from_records(&records, &export_ids)
}

fn write_stagel_format_file_inner(
    base_dir: &Path,
    include_pending_csv: bool,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let graph_dir = repo_root.join("assets").join("data").join("graph");
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("stage_1_impls")
        .join("std")
        .join("format.generated.sl3");

    ensure!(
        graph_dir.is_dir(),
        "Could not locate system graph directory at {}",
        graph_dir.display()
    );

    let code = if include_pending_csv {
        generate_stagel_format_code_with_pending_csv(&graph_dir)?
    } else {
        generate_stagel_format_code(&graph_dir)?
    };

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/format.generated.sl3` from
/// a preloaded [`BuildGraphIndex`] if its contents have changed.
///
/// # Errors
/// Returns an error if generating code or writing the generated file fails.
pub fn generate_stagel_format_file_from_index(
    base_dir: &Path,
    index: &BuildGraphIndex,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("stage_1_impls")
        .join("std")
        .join("format.generated.sl3");

    let code = generate_stagel_format_code_from_index(index)?;

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/format.generated.sl3` from
/// a preloaded [`BuildGraphIndex`] plus pending `categories/formats/*.csv` declarations.
///
/// # Errors
/// Returns an error if reading CSVs, generating code, or writing the file fails.
pub fn generate_stagel_format_file_with_pending_csv_from_index(
    base_dir: &Path,
    index: &BuildGraphIndex,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("stage_1_impls")
        .join("std")
        .join("format.generated.sl3");

    let mut records = collect_format_const_records(index)?;
    let formats_dir = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("categories")
        .join("formats");
    collect_pending_csv_format_const_records(&formats_dir, &mut records)?;
    let export_ids = index.stagel_namespace_export_ids(&["std", "format"])?;
    let code = format_stagel_format_code_from_records(&records, &export_ids)?;

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/format.generated.sl3` from
/// `assets/data/graph/` if its contents have changed.
///
/// # Errors
/// Returns an error if reading the system graph or writing the generated file fails.
pub fn generate_stagel_format_file(base_dir: &Path) -> Result<bool> {
    write_stagel_format_file_inner(base_dir, false)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/format.generated.sl3` from
/// `assets/data/graph/` plus pending `categories/formats/*.csv` declarations.
///
/// # Errors
/// Returns an error if reading the system graph, reading CSVs, or writing fails.
pub fn generate_stagel_format_file_with_pending_csv(
    base_dir: &Path,
) -> Result<bool> {
    write_stagel_format_file_inner(base_dir, true)
}

/// Formats a sorted set of `u128` global IDs into a compact Rust pattern.
fn format_u128_id_pattern(ids: &BTreeSet<u128>) -> String {
    let mut ranges: Vec<(u128, u128)> = Vec::new();
    for &id in ids {
        if let Some(last) = ranges.last_mut() {
            if id == last.1.saturating_add(1) {
                last.1 = id;
                continue;
            }
        }
        ranges.push((id, id));
    }

    let parts: Vec<String> = ranges
        .into_iter()
        .map(|(start, end)| {
            if start == end {
                format!("{start}")
            } else if end == start.saturating_add(1) {
                format!("{start} | {end}")
            } else {
                format!("{start}..={end}")
            }
        })
        .collect();

    if parts.is_empty() {
        "u128::MAX".to_string()
    } else {
        parts.join(" | ")
    }
}

/// Formats a sorted set of `u32` short IDs into a compact Rust pattern (e.g. `127..=190 | 195`).
fn format_short_id_pattern(ids: &BTreeSet<u32>) -> String {
    let mut ranges: Vec<(u32, u32)> = Vec::new();
    for &id in ids {
        if let Some(last) = ranges.last_mut() {
            if id == last.1.saturating_add(1) {
                last.1 = id;
                continue;
            }
        }
        ranges.push((id, id));
    }

    let parts: Vec<String> = ranges
        .into_iter()
        .map(|(start, end)| {
            if start == end {
                format!("{start}")
            } else if end == start.saturating_add(1) {
                format!("{start} | {end}")
            } else {
                format!("{start}..={end}")
            }
        })
        .collect();

    if parts.is_empty() {
        "u32::MAX".to_string()
    } else {
        parts.join(" | ")
    }
}

fn generate_role_code_from_index_and_records(
    index: &BuildGraphIndex,
    records: &[DcConstRecord],
) -> Result<String> {

    let require_short = |ident: &str| -> Result<u32> {
        let sh = index.require_ident(ident)?;
        let DcShorthand::Short(sid) = sh else {
            bail!("Expected Short Dc for @ident(\"{ident}\"), found {sh}");
        };
        Ok(sid)
    };

    let base64_start = require_short("Base64Start")?;
    let base64_end = require_short("Base64End")?;
    let base64_padding = require_short("Base64Padding")?;
    ensure!(
        base64_start <= base64_end,
        "Base64Start ({base64_start}) must be <= Base64End ({base64_end})"
    );
    let base64_digits: BTreeSet<u32> = (base64_start..=base64_end).collect();

    // 1. TypeToken: all Short Dcs in `.EM Types` (or legacy `.EL Types`) or `.Semantic:Ontological`, plus
    // TypeUnion, FilePathDelimiter, TypeIntersection, FormatParamApplication, ValueRange.
    let mut type_tokens: BTreeSet<u32> = BTreeSet::new();
    for short_id in index.all_short_dc_ids()? {
        let subj = DcShorthand::Short(short_id);
        if matches!(
            index.subject_script(subj),
            Some(".EM Types" | ".EL Types" | ".Semantic:Ontological")
        ) {
            type_tokens.insert(short_id);
        }
    }
    for ident in [
        "TypeUnion",
        "FilePathDelimiter",
        "TypeIntersection",
        "FormatParamApplication",
        "ValueRange",
    ] {
        type_tokens.insert(require_short(ident)?);
    }

    // 2. EvaluableExpressionStarter: all Short Dcs in `.EM Routines` or `.EM Builtins` (or legacy `.EL`), plus Short Dc
    // subpattern targets (`605 <sid>`) in NamedConstruct("value"), plus
    // EquivalentRepresentations and PartiallyEquivalentRepresentations.
    let sh_syntax_rule = index.require_ident("SyntaxRule")?;
    let sh_subpat = index.require_ident("SubpatternMatch")?;
    let mut evaluable_starters: BTreeSet<u32> = BTreeSet::new();
    for short_id in index.all_short_dc_ids()? {
        let subj = DcShorthand::Short(short_id);
        if matches!(
            index.subject_script(subj),
            Some(
                ".EM Routines"
                    | ".EM Builtins"
                    | ".EL Routines"
                    | ".EL Builtins"
            )
        ) {
            evaluable_starters.insert(short_id);
        }
    }
    if let Some(val_seed_id) = index
        .seed_node_id(&BuildSeedEntity::NamedConstruct("value".to_string()))
    {
        if let Some(DcShorthand::Long(rule_node_id)) = index
            .single_property(DcShorthand::Long(val_seed_id), sh_syntax_rule)
        {
            if let Some(tokens) = index.node_tokens(rule_node_id) {
                for window in tokens.windows(2) {
                    if let &[op, DcShorthand::Short(sid)] = window {
                        if op == sh_subpat {
                            evaluable_starters.insert(sid);
                        }
                    }
                }
            }
        }
    }
    for ident in [
        "EquivalentRepresentations",
        "PartiallyEquivalentRepresentations",
    ] {
        evaluable_starters.insert(require_short(ident)?);
    }

    // 3. DeterministicWasmToken: fail-closed allowlist of `.WASM*` Short Dcs and
    // WebAssembly value-type Format Dcs explicitly marked `IsDeterministic == BooleanTrue`
    // in the System graph. Any untagged or newly added WASM Dc/format is denied by default.
    let sh_boolean_true = index.require_ident("BooleanTrue")?;
    let mut deterministic_wasm_shorts: BTreeSet<u32> = BTreeSet::new();
    let mut deterministic_wasm_format_tokens: BTreeSet<u128> = BTreeSet::new();
    if let Some(sh_is_det) = index.shorthand_by_ident("IsDeterministic") {
        for short_id in index.all_short_dc_ids()? {
            let subj = DcShorthand::Short(short_id);
            let is_wasm_script = index
                .subject_script(subj)
                .is_some_and(|s| s == ".WASM" || s.starts_with(".WASM "));
            if is_wasm_script
                && index
                    .direct_objects(sh_is_det, subj)
                    .contains(&sh_boolean_true)
            {
                deterministic_wasm_shorts.insert(short_id);
            }
        }
        for fmt_short in index.all_format_short_ids()? {
            let subj = DcShorthand::Format(
                usize::try_from(fmt_short)
                    .context("Format short ID exceeds usize")?,
            );
            if index
                .direct_objects(sh_is_det, subj)
                .contains(&sh_boolean_true)
            {
                deterministic_wasm_format_tokens.insert(subj.to_global_id()?);
            }
        }
    }

    // 4. AllowedWasmDocumentToken: `DeterministicWasmToken` unioned with the explicit
    // structural, literal, number, binary-encapsulation, comment, pin, and host-capability
    // Short Dcs permitted in a WASM-lowered document.
    let mut wasm_doc_structural_shorts: BTreeSet<u32> = base64_digits.clone();
    for ident in [
        "BeginNumber",
        "EndNumber",
        "Positive",
        "Negative",
        "Base64Padding",
        "StartEncapsulationBinary",
        "EndEncapsulationBinary",
        "BeginSingleLineComment",
        "BeginSingleLineCommentNewLine",
        "EndSingleLineComment",
        "BeginBlockComment",
        "BeginBlockCommentNewLine",
        "EndBlockComment",
        "Escape",
        "QuoteFollowingDcAsAtom",
        "BeginLiteral",
        "EndLiteral",
        "BeginTypeDef",
        "EndTypeDef",
        "TypeString",
        "TypeAny",
        "TypeRoutine",
        "EntityType",
        "BeginIdentifier",
        "EndIdentifier",
        "BeginList",
        "EndList",
        "ListElementSeparator",
        "OptionalPresent",
        "OptionalAbsent",
        "BeginFormatRepresentation",
        "EndFormatRepresentation",
        "BeginKvPair",
        "EndKvPair",
        "BeginKvMap",
        "EndKvMap",
        "BeginLegacyKvMap",
        "EndLegacyKvMap",
        "GlobalGraphSystemBlockMostRecentNodeId",
        "ResolveToPin",
        "MinimalSystemGraphQuery",
        "ExecutePureWasmProgram",
        "HostFilesystemOperation",
        "HostNetworkOperation",
        "HostClockTimerOperation",
        "RequestAdditionalComputeQuota",
        "RequestHostCapabilityOp",
        "DcDocumentExecutionKernel",
        "CollectiveToolboxWorkspace",
    ] {
        wasm_doc_structural_shorts.insert(require_short(ident)?);
    }
    if let Some(DcShorthand::Short(raw_q_sid)) =
        index.shorthand_by_ident("DirectRawQueryOfSystemBlockOfGlobalGraph")
    {
        wasm_doc_structural_shorts.insert(raw_q_sid);
    }

    let base64_digits_pat = format_short_id_pattern(&base64_digits);
    let type_tokens_pat = format_short_id_pattern(&type_tokens);
    let evaluable_starters_pat = format_short_id_pattern(&evaluable_starters);
    let det_wasm_shorts_expr = if deterministic_wasm_shorts.is_empty() {
        "false".to_string()
    } else {
        format!(
            "matches!(short, Some({}))",
            format_short_id_pattern(&deterministic_wasm_shorts)
        )
    };
    let det_wasm_formats_expr = if deterministic_wasm_format_tokens.is_empty() {
        "false".to_string()
    } else {
        format!(
            "matches!(token, {})",
            format_u128_id_pattern(&deterministic_wasm_format_tokens)
        )
    };
    let wasm_doc_structural_pat =
        format_short_id_pattern(&wasm_doc_structural_shorts);

    let mut out = String::new();
    out.push_str(DEFAULT_AGPL_HEADER);
    out.push_str("\n\n");
    out.push_str(
        "//! Document Character (Dc) syntactic and semantic role classifications.\n",
    );
    out.push_str("//!\n");
    out.push_str(
        "//! @generated by ctb-build-support::dc_codegen from category data tables.\n",
    );
    out.push_str("//! Do not edit by hand.\n\n");
    out.push_str(
        "#[allow(\n    unused_imports,\n    clippy::wildcard_imports,\n    reason = \"Standard workspace module prelude\"\n)]\nuse crate::utilities::*;\n\n",
    );
    out.push_str(
        "use ctb_utilities::dc_char::{FORMAT_REGION_END, FORMAT_REGION_START};\n",
    );
    out.push_str("use serde::{Deserialize, Serialize};\n\n");

    out.push_str(
        "/// Classification of syntactic framing and semantic roles for Document\n",
    );
    out.push_str("/// Characters.\n");
    out.push_str(
        "#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]\n",
    );
    out.push_str("pub enum DcRole {\n");

    for rec in records {
        let doc = if rec.description.is_empty() {
            &rec.name
        } else {
            &rec.description
        };
        let doc_clean = doc.replace('\n', " ").replace('\r', "");
        out.push_str(&format!(
            "    /// {} (`{}`).\n    {},\n",
            doc_clean, rec.short_id, rec.ident
        ));
    }

    out.push_str(
        "    /// Base64 encapsulation digit character (0..=63).\n\
    Base64Digit,\n\
    /// Built-in type token, format token, or type operator.\n\
    TypeToken,\n\
    /// Expression starter token that can be evaluated (`.EM Routines`, references, invocations, representation sets).\n\
    EvaluableExpressionStarter,\n\
    /// Fail-closed allowlist of deterministic `.WASM*` instructions/framing and deterministic WASM value-type formats.\n\
    DeterministicWasmToken,\n\
    /// Fail-closed repertoire of Document Characters permitted in a WASM-lowered document (`DeterministicWasmToken` or allow-listed structural/capability Dcs).\n\
    AllowedWasmDocumentToken,\n\
}\n\n"
    );

    out.push_str("impl DcRole {\n");
    out.push_str(
        "    /// Returns the defining short Dc ID for this role, if uniquely defined by a single Document Character.\n\
#[must_use]\n\
pub fn defining_short(self) -> Option<u32> {\n\
match self {\n"
    );
    for rec in records {
        out.push_str(&format!(
            "            Self::{} => Some({}),\n",
            rec.ident, rec.short_id
        ));
    }
    out.push_str(
        "            _ => None,\n\
}\n\
}\n\n\
    /// Returns the defining `DcChar` for this role, if uniquely defined by a single Document Character.\n\
#[must_use]\n\
pub fn defining_dc(self) -> Option<DcChar> {\n\
self.defining_short().map(DcChar::from_short)\n\
}\n\n\
    /// Returns true if the given canonical token (in global graph `u128` layout)\n\
/// directly matches this role.\n\
#[must_use]\n\
pub fn matches_canonical(self, token: u128) -> bool {\n\
let short = DcChar::from_u128(token).to_short_dc();\n\
match self {\n"
    );
    for rec in records {
        out.push_str(&format!(
            "            Self::{} => short == Some({}),\n",
            rec.ident, rec.short_id
        ));
    }
    out.push_str(&format!(
        "            Self::Base64Digit => matches!(short, Some({base64_digits_pat})),\n\
Self::TypeToken => {{\n\
(FORMAT_REGION_START..=FORMAT_REGION_END).contains(&token)\n\
|| matches!(short, Some({type_tokens_pat}))\n\
}}\n\
Self::EvaluableExpressionStarter => {{\n\
matches!(short, Some({evaluable_starters_pat}))\n\
}}\n\
Self::DeterministicWasmToken => {{\n\
{det_wasm_shorts_expr} || {det_wasm_formats_expr}\n\
}}\n\
Self::AllowedWasmDocumentToken => {{\n\
Self::DeterministicWasmToken.matches_canonical(token)\n\
|| matches!(short, Some({wasm_doc_structural_pat}))\n\
}}\n\
}}\n\
}}\n\n\
    /// Returns the Base64 numeral digit value (`0..=63`) or padding sentinel\n\
/// (`64`) if `token` represents a Base64 encapsulation character.\n\
#[must_use]\n\
pub fn base64_digit_value(token: u128) -> Option<u8> {{\n\
let short = DcChar::from_u128(token).to_short_dc()?;\n\
if short == {base64_padding} {{\n\
Some(64)\n\
}} else if ({base64_start}..={base64_end}).contains(&short) {{\n\
u8::try_from(short.saturating_sub({base64_start})).ok()\n\
}} else {{\n\
None\n\
}}\n\
}}\n\
}}\n"
    ));

    Ok(out)
}

/// Generates the contents of `src/formats/dcdata/syntax/role.generated.rs` from a [`BuildGraphIndex`].
///
/// # Errors
/// Returns an error if required ontology entities are missing from `index`.
pub fn generate_role_code_from_index(
    index: &BuildGraphIndex,
) -> Result<String> {
    let records = collect_dc_const_records(index)?;
    generate_role_code_from_index_and_records(index, &records)
}

/// Generates the contents of `src/formats/dcdata/syntax/role.generated.rs` from the system graph in `graph_dir`.
///
/// # Errors
/// Returns an error if `graph_dir` cannot be read or contains invalid data.
pub fn generate_role_code(graph_dir: &Path) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    let mut records = collect_dc_const_records(&index)?;
    if let Ok(repo_root) = crate::find_repository_root_from(graph_dir) {
        let categories_dir = repo_root
            .join("src")
            .join("formats")
            .join("dcdata")
            .join("data-src")
            .join("categories");
        collect_pending_csv_dc_const_records(&categories_dir, &mut records)?;
    }
    generate_role_code_from_index_and_records(&index, &records)
}

/// Generates `src/formats/dcdata/syntax/role.generated.rs` from a preloaded [`BuildGraphIndex`]
/// (including any pending `categories/*.csv` `@ident(...)` records) if its contents have changed.
///
/// # Errors
/// Returns an error if generating code or writing the generated file fails.
pub fn generate_role_file_from_index(
    base_dir: &Path,
    index: &BuildGraphIndex,
) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let out_file = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("syntax")
        .join("role.generated.rs");

    let mut records = collect_dc_const_records(index)?;
    let categories_dir = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("categories");
    collect_pending_csv_dc_const_records(&categories_dir, &mut records)?;
    let code = generate_role_code_from_index_and_records(index, &records)?;

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/syntax/role.generated.rs` if its contents have changed.
///
/// # Errors
/// Returns an error if reading the system graph or writing the generated file fails.
pub fn generate_role_file(base_dir: &Path) -> Result<bool> {
    let repo_root = crate::find_repository_root_from(base_dir)?;
    let graph_dir = repo_root.join("assets").join("data").join("graph");
    ensure!(
        graph_dir.is_dir(),
        "Could not locate system graph directory at {}",
        graph_dir.display()
    );
    let index = BuildGraphIndex::from_graph_dir(&graph_dir)?;
    generate_role_file_from_index(&repo_root, &index)
}

/// Resolves all 16 [`CtbnbdlFramingDcs`] short IDs from the `.ctbnodes` system graph in `graph_dir`.
///
/// # Errors
/// Returns an error if `graph_dir` cannot be read or any required framing Dc is missing.
pub fn resolve_ctbnbdl_framing_dcs(
    graph_dir: &Path,
) -> Result<CtbnbdlFramingDcs> {
    resolve_ctbnbdl_framing_dcs_from_graph_dir(graph_dir)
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

    #[test]
    fn test_to_screaming_snake_case() {
        assert_eq!(to_screaming_snake_case("BeginNumber"), "BEGIN_NUMBER");
        assert_eq!(
            to_screaming_snake_case("StartEncapsulationUtf8"),
            "START_ENCAPSULATION_UTF8"
        );
        assert_eq!(to_screaming_snake_case("LangSay"), "LANG_SAY");
        assert_eq!(to_screaming_snake_case("LongDc"), "LONG_DC");
        assert_eq!(to_screaming_snake_case("ALREADY_UPPER"), "ALREADY_UPPER");
        assert_eq!(to_stagel_dc_const_name("BeginNumber"), "dcBeginNumber");
        assert_eq!(
            to_stagel_dc_const_name("StartEncapsulationUtf8"),
            "dcStartEncapsulationUtf8"
        );
        assert_eq!(to_stagel_dc_const_name("ALREADY_UPPER"), "dcAlreadyUpper");
        assert_eq!(to_stagel_format_const_name("Integer"), "fmtInteger");
        assert_eq!(to_stagel_format_const_name("U8"), "fmtU8");
        assert_eq!(
            to_stagel_format_const_name("StageR3ToStageL3"),
            "fmtStageR3ToStageL3"
        );
    }

    fn shared_test_graph_index() -> &'static BuildGraphIndex {
        static INDEX: std::sync::OnceLock<BuildGraphIndex> =
            std::sync::OnceLock::new();
        INDEX.get_or_init(|| {
            let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
            let repo_root = crate::find_repository_root_from(manifest).unwrap();
            let graph_dir = repo_root.join("assets").join("data").join("graph");
            BuildGraphIndex::from_graph_dir(&graph_dir).unwrap()
        })
    }

    #[test]
    fn test_generate_dc_code_succeeds() {
        let code =
            generate_dc_code_from_index(shared_test_graph_index()).unwrap();
        assert!(
            code.contains(
                "pub const DC_RANGE: DcChar = DcChar::from_short(4);"
            )
        );
        assert!(code.contains(
            "pub const DC_LONG_DC: DcChar = DcChar::from_short(308);"
        ));
        assert!(code.contains("pub fn short_to_long_dc("));
        assert!(code.contains("pub fn long_to_short_dc("));
    }

    #[test]
    fn test_generate_stagel_dc_code_succeeds_and_wraps_70_cols() {
        let index = shared_test_graph_index();
        let export_ids = index.stagel_namespace_export_ids(&["std", "dc"]).unwrap();
        let ident_records = collect_dc_const_records(index).unwrap();
        assert!(
            export_ids.len() >= ident_records.len(),
            "All std/dc @ident constants must resolve their allocated : @dc l<id> entity IDs from BuildGraphIndex"
        );
        for rec in &ident_records {
            let cname = to_stagel_dc_const_name(&rec.ident);
            assert!(
                export_ids.contains_key(&cname),
                "Missing std/dc : @dc export entity ID for @ident constant {cname}"
            );
        }
        assert_eq!(export_ids.get("dcRange").copied(), Some(8_590_029_676));
        let stagel_records =
            wasm_stagel::collect_stagel_dc_const_records(index).unwrap();
        assert_eq!(stagel_records.len(), ident_records.len() + 499);
        assert_eq!(
            export_ids.len(),
            stagel_records.len(),
            "All std/dc constants (including dcWasm* instructions) must resolve their allocated : @dc l<id> entity IDs from BuildGraphIndex"
        );
        let code = generate_stagel_dc_code_from_index(index).unwrap();
        assert!(code.contains("ns std/dc.\n"));
        assert!(code.contains(": @dc l8590029676\n"));
        assert!(
            code.contains(
                "pub dcVal/dcRange structNew dcVal: u64:1114116 u64:0 }.\n"
            )
        );
        assert!(
            code.contains(
                "pub dcVal/dcBeginLiteral structNew dcVal: u64:1114372 u64:0 }.\n"
            )
        );
        assert!(code.contains("pub dcVal/dcWasmUnreachable"));
        assert!(code.contains("pub dcVal/dcWasmI32Load8U"));
        assert!(
            code.contains(
                "pub dcVal/dcWasmI32Const structNew dcVal: u64:1114824 u64:0 }.\n"
            )
        );
        for (line_idx, line) in code.lines().enumerate() {
            assert!(
                line.chars().count() <= 70,
                "Generated dc.generated.sl3 line {} exceeds 70 cols ({}): {line}",
                line_idx + 1,
                line.chars().count()
            );
            if !line.starts_with(':') && !line.starts_with("use ") {
                assert!(
                    !line.contains('_'),
                    "Non-comment line {} contains underscore: {line}",
                    line_idx + 1
                );
            }
        }
    }

    #[test]
    fn test_generate_stagel_format_code_succeeds_and_wraps_70_cols() {
        let index = shared_test_graph_index();
        let records = collect_format_const_records(index).unwrap();
        assert!(!records.is_empty());
        let code = generate_stagel_format_code_from_index(index).unwrap();
        assert!(code.contains("ns std/format.\n"));
        assert!(code.contains("use std/dc_val: dcVal }.\n"));
        assert!(
            code.contains(
                "pub dcVal/fmtInteger structNew dcVal: u64:2228423 u64:0 }.\n"
            )
        );
        assert!(
            code.contains(
                "pub dcVal/fmtU8 structNew dcVal: u64:2228427 u64:0 }.\n"
            )
        );
        for (line_idx, line) in code.lines().enumerate() {
            assert!(
                line.chars().count() <= 70,
                "Generated format.generated.sl3 line {} exceeds 70 cols ({}): {line}",
                line_idx + 1,
                line.chars().count()
            );
            if !line.starts_with(':') && !line.starts_with("use ") {
                assert!(
                    !line.contains('_'),
                    "Non-comment line {} contains underscore: {line}",
                    line_idx + 1
                );
            }
        }
        let repo_root = crate::find_repository_root().unwrap();
        let graph_dir = repo_root.join("assets").join("data").join("graph");
        assert_eq!(
            generate_stagel_format_code(&graph_dir).unwrap(),
            generate_stagel_format_code_with_pending_csv(&graph_dir).unwrap(),
            "Format codegen with and without pending CSV overlay must be identical when CSVs and graph match"
        );
        assert_eq!(
            generate_stagel_dc_code(&graph_dir).unwrap(),
            generate_stagel_dc_code_with_pending_csv(&graph_dir).unwrap(),
            "Dc codegen with and without pending CSV overlay must be identical when CSVs and graph match"
        );
    }

    #[test]
    fn test_generate_role_code_succeeds() {
        let code =
            generate_role_code_from_index(shared_test_graph_index()).unwrap();
        assert!(code.contains("pub enum DcRole {"));
        assert!(code.contains("BeginNumber,"));
        assert!(code.contains("BeginLiteral,"));
        assert!(code.contains("TypeToken,"));
        assert!(code.contains("EvaluableExpressionStarter,"));
        assert!(code.contains("DeterministicWasmToken,"));
        assert!(code.contains("AllowedWasmDocumentToken,"));
        assert!(
            code.contains(
                "pub fn matches_canonical(self, token: u128) -> bool"
            )
        );
        assert!(
            code.contains(
                "pub fn base64_digit_value(token: u128) -> Option<u8>"
            )
        );
        assert!(
            !code.contains("format_short"),
            "role.generated.rs must match global u128 Format Dc IDs directly without bare short format IDs"
        );
    }

    #[test]
    fn test_resolve_ctbnbdl_framing_dcs_succeeds() {
        let framing = shared_test_graph_index().framing();
        assert_eq!(framing.begin_node, DcShorthand::Short(617));
        assert_eq!(framing.end_node, DcShorthand::Short(618));
        assert_eq!(framing.escape, DcShorthand::Short(255));
        assert_eq!(framing.evaluate_as_atom, DcShorthand::Short(616));
        assert_eq!(framing.has_a, DcShorthand::Short(584));
        assert_eq!(framing.has_value, DcShorthand::Short(610));
        assert_eq!(framing.preferred, DcShorthand::Short(570));
        assert_eq!(framing.supersedes, DcShorthand::Short(591));
        assert_eq!(framing.retracts, DcShorthand::Short(592));
        assert_eq!(framing.enclosing_document, DcShorthand::Short(615));
        assert_eq!(framing.is_instance_of, DcShorthand::Short(586));
        assert_eq!(framing.is_subtype_of, DcShorthand::Short(587));
        assert_eq!(framing.is_based_on, DcShorthand::Short(588));
        assert_eq!(framing.is_deprecated, DcShorthand::Short(589));
        assert_eq!(framing.is_closing_delimiter_for, DcShorthand::Short(590));
        assert_eq!(framing.is_associated_with, DcShorthand::Short(598));
        assert_eq!(
            framing.is_deterministic,
            Some(DcShorthand::Short(2736))
        );
        assert_eq!(framing.is_member_of, Some(DcShorthand::Short(2737)));
    }
}
