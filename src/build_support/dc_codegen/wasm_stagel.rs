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

//! Build-time code generator for
//! `src/formats/dcdata/data-src/stage_1_impls/std/wasm.generated.sl3`
//! (`ns std/wasm.`), exposing named `dcVal` / `dc` constants for every
//! non-reserved WebAssembly instruction Document Character in `.WASM*` scripts.

use super::{
    MAX_STAGEL_LINE_COLS, STAGEL_AGPL_HEADER, push_wrapped_stagel_comment,
};
use crate::graph_index::BuildGraphIndex;
use crate::shorthand::DcShorthand;
use anyhow::{Context, Result, bail, ensure};
use std::collections::{BTreeMap, HashSet};
use std::fs;
use std::path::Path;

#[derive(Debug, Clone)]
pub(super) struct WasmConstRecord {
    pub(super) short_id: u32,
    pub(super) const_name: String,
    pub(super) name: String,
    pub(super) description: String,
}

fn is_wasm_script_name(script: &str) -> bool {
    script == ".WASM" || script.starts_with(".WASM ")
}

/// Converts a canonical WebAssembly instruction Dc name (such as
/// `"WASM i32.load8_u"` or `"WASM ref.test (ref null t)"`) into its
/// underscore-free `camelCase` StageL 3 / StageR 3 `std/wasm` constant
/// identifier (`wasmI32Load8U`, `wasmRefTestRefNullT`).
///
/// Returns `None` for non-instruction `.WASM` entries (such as
/// `"Begin WASM program"` or `"WASM Reserved 0x06"`).
#[must_use]
pub fn to_stagel_wasm_const_name(canonical_name: &str) -> Option<String> {
    let mnemonic = canonical_name.trim().strip_prefix("WASM ")?;
    if mnemonic.starts_with("Reserved ") {
        return None;
    }

    let mut out = String::with_capacity(mnemonic.len().saturating_add(4));
    out.push_str("wasm");
    let mut wrote_segment = false;
    for part in mnemonic.split(|c: char| !c.is_ascii_alphanumeric()) {
        if part.is_empty() {
            continue;
        }
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            wrote_segment = true;
            out.push(first.to_ascii_uppercase());
            for ch in chars {
                out.push(ch.to_ascii_lowercase());
            }
        }
    }
    if wrote_segment { Some(out) } else { None }
}

pub(super) fn collect_wasm_const_records(
    index: &BuildGraphIndex,
) -> Result<Vec<WasmConstRecord>> {
    let sh_name = index.require_ident("CanonicalName")?;
    let sh_desc = index.require_ident("Description")?;

    let mut records = Vec::new();
    let mut seen_stagel_ci = HashSet::new();
    let mut seen_shorts = HashSet::new();

    for short_id in index.all_short_dc_ids()? {
        let subj = DcShorthand::Short(short_id);
        let is_wasm_script = index
            .subject_script(subj)
            .is_some_and(is_wasm_script_name);
        if !is_wasm_script {
            continue;
        }
        // Reason for fallback: subjects returned by all_short_dc_ids have a CanonicalName.
        let name = index
            .single_property_string(subj, sh_name)
            .unwrap_or_default()
            .trim()
            .to_string();
        let Some(const_name) = to_stagel_wasm_const_name(&name) else {
            continue;
        };
        if !seen_stagel_ci.insert(const_name.to_ascii_lowercase()) {
            bail!(
                "Case-insensitive StageL std/wasm constant collision '{const_name}' on Dc {short_id}"
            );
        }
        if !seen_shorts.insert(short_id) {
            bail!("Duplicate WASM short ID {short_id} ({name})");
        }
        // Reason for fallback: Dcs without an explicit description default to empty string.
        let description = index
            .single_property_string(subj, sh_desc)
            .unwrap_or_default()
            .trim()
            .to_string();

        records.push(WasmConstRecord {
            short_id,
            const_name,
            name,
            description,
        });
    }

    records.sort_by_key(|r| r.short_id);
    Ok(records)
}

fn collect_pending_csv_wasm_const_records(
    categories_dir: &Path,
    records: &mut Vec<WasmConstRecord>,
) -> Result<()> {
    if !categories_dir.is_dir() {
        return Ok(());
    }
    let mut seen_shorts: HashSet<u32> =
        records.iter().map(|r| r.short_id).collect();
    let mut seen_stagel_ci: HashSet<String> = records
        .iter()
        .map(|r| r.const_name.to_ascii_lowercase())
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
            // Reason for fallback: CSV rows missing Script default to empty string.
            let script = row.get(7).unwrap_or("").trim();
            if !is_wasm_script_name(script) {
                continue;
            }
            // Reason for fallback: CSV rows missing Name or Description default to empty string.
            let raw_name = row.get(2).unwrap_or("").trim();
            // Reason for fallback: only exact-casing CSV names carry a leading '!' marker.
            let name = raw_name
                .strip_prefix('!')
                .unwrap_or(raw_name)
                .trim()
                .to_string();
            // Reason for fallback: CSV rows missing Name or Description default to empty string.
            let description = row.get(9).unwrap_or("").trim().to_string();
            if seen_shorts.contains(&short_id) {
                if let Some(existing) =
                    records.iter_mut().find(|r| r.short_id == short_id)
                {
                    if let Some(updated_const) =
                        to_stagel_wasm_const_name(&name)
                    {
                        existing.const_name = updated_const;
                    }
                    if !name.is_empty() {
                        existing.name = name;
                    }
                    existing.description = description;
                }
                continue;
            }
            let Some(const_name) = to_stagel_wasm_const_name(&name) else {
                continue;
            };
            if !seen_stagel_ci.insert(const_name.to_ascii_lowercase()) {
                continue;
            }
            seen_shorts.insert(short_id);
            records.push(WasmConstRecord {
                short_id,
                const_name,
                name,
                description,
            });
        }
    }

    records.sort_by_key(|r| r.short_id);
    Ok(())
}

fn format_stagel_wasm_code_from_records(
    records: &[WasmConstRecord],
    export_ids: &BTreeMap<String, u128>,
) -> Result<String> {
    let mut out = String::new();
    out.push_str(STAGEL_AGPL_HEADER);
    out.push_str("\n\n");
    out.push_str(
        ": Generated WebAssembly Instruction (`dcVal` / `dc`) constants.\n",
    );
    out.push_str(
        ": @generated by ctb-build-support::dc_codegen from the system graph.\n",
    );
    out.push_str(": Do not edit by hand.\n");
    out.push_str("ns std/wasm.\n");
    out.push_str("use std/dc_val: dcVal }.\n");

    for rec in records {
        out.push('\n');
        let const_name = &rec.const_name;
        let doc_base = if rec.description.is_empty() {
            &rec.name
        } else {
            &rec.description
        };
        let comment = format!("{doc_base} (Dc {}).", rec.short_id);
        push_wrapped_stagel_comment(&comment, &mut out);

        if let Some(&entity_id) = export_ids.get(const_name) {
            out.push_str(&format!(": @dc l{entity_id}\n"));
        }

        let gid = DcShorthand::Short(rec.short_id).to_global_id()?;
        let head = format!("pub dcVal/{const_name}");
        ensure!(
            head.chars().count() <= MAX_STAGEL_LINE_COLS,
            "StageL std/wasm constant header '{head}' exceeds {MAX_STAGEL_LINE_COLS} columns"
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

/// Generates the contents of `stage_1_impls/std/wasm.generated.sl3` from a
/// pre-built [`BuildGraphIndex`].
///
/// # Errors
/// Returns an error if the graph is missing required ontology Dcs or contains
/// colliding WASM instruction identifiers.
pub fn generate_stagel_wasm_code_from_index(
    index: &BuildGraphIndex,
) -> Result<String> {
    let records = collect_wasm_const_records(index)?;
    let export_ids = index.stagel_namespace_export_ids(&["std", "wasm"])?;
    format_stagel_wasm_code_from_records(&records, &export_ids)
}

/// Generates the contents of `stage_1_impls/std/wasm.generated.sl3` strictly
/// from the active system graph in `graph_dir` (preserving all `: @dc l<id>`
/// entity anchors).
///
/// # Errors
/// Returns an error if `graph_dir` cannot be read or contains invalid data.
pub fn generate_stagel_wasm_code(graph_dir: &Path) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    generate_stagel_wasm_code_from_index(&index)
}

/// Generates the contents of `stage_1_impls/std/wasm.generated.sl3` from
/// `graph_dir` plus any pending `.WASM*` entries in `categories/*.csv` so
/// `validate-data-tables --write` allocates their `: @dc l<id>` entities in
/// one pass.
///
/// # Errors
/// Returns an error if reading `graph_dir` or `categories/*.csv` fails.
pub fn generate_stagel_wasm_code_with_pending_csv(
    graph_dir: &Path,
) -> Result<String> {
    let index = BuildGraphIndex::from_graph_dir(graph_dir)?;
    let mut records = collect_wasm_const_records(&index)?;
    if let Ok(repo_root) = crate::find_repository_root_from(graph_dir) {
        let categories_dir = repo_root
            .join("src")
            .join("formats")
            .join("dcdata")
            .join("data-src")
            .join("categories");
        collect_pending_csv_wasm_const_records(&categories_dir, &mut records)?;
    }
    let export_ids = index.stagel_namespace_export_ids(&["std", "wasm"])?;
    format_stagel_wasm_code_from_records(&records, &export_ids)
}

fn write_stagel_wasm_file_inner(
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
        .join("wasm.generated.sl3");

    ensure!(
        graph_dir.is_dir(),
        "Could not locate system graph directory at {}",
        graph_dir.display()
    );

    let code = if include_pending_csv {
        generate_stagel_wasm_code_with_pending_csv(&graph_dir)?
    } else {
        generate_stagel_wasm_code(&graph_dir)?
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

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/wasm.generated.sl3`
/// from a preloaded [`BuildGraphIndex`] if its contents have changed.
///
/// # Errors
/// Returns an error if generating code or writing the generated file fails.
pub fn generate_stagel_wasm_file_from_index(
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
        .join("wasm.generated.sl3");

    let code = generate_stagel_wasm_code_from_index(index)?;

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/wasm.generated.sl3`
/// from a preloaded [`BuildGraphIndex`] plus pending `categories/*.csv`
/// `.WASM*` instruction rows.
///
/// # Errors
/// Returns an error if reading CSVs, generating code, or writing the file fails.
pub fn generate_stagel_wasm_file_with_pending_csv_from_index(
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
        .join("wasm.generated.sl3");

    let mut records = collect_wasm_const_records(index)?;
    let categories_dir = repo_root
        .join("src")
        .join("formats")
        .join("dcdata")
        .join("data-src")
        .join("categories");
    collect_pending_csv_wasm_const_records(&categories_dir, &mut records)?;
    let export_ids = index.stagel_namespace_export_ids(&["std", "wasm"])?;
    let code = format_stagel_wasm_code_from_records(&records, &export_ids)?;

    if let Ok(existing) = fs::read_to_string(&out_file)
        && existing == code
    {
        return Ok(false);
    }

    fs::write(&out_file, code)
        .with_context(|| format!("Failed to write {}", out_file.display()))?;
    Ok(true)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/wasm.generated.sl3`
/// from `assets/data/graph/` if its contents have changed.
///
/// # Errors
/// Returns an error if reading the system graph or writing the generated file fails.
pub fn generate_stagel_wasm_file(base_dir: &Path) -> Result<bool> {
    write_stagel_wasm_file_inner(base_dir, false)
}

/// Generates `src/formats/dcdata/data-src/stage_1_impls/std/wasm.generated.sl3`
/// from `assets/data/graph/` plus pending `categories/*.csv` `.WASM*` entries.
///
/// # Errors
/// Returns an error if reading the system graph, reading CSVs, or writing fails.
pub fn generate_stagel_wasm_file_with_pending_csv(
    base_dir: &Path,
) -> Result<bool> {
    write_stagel_wasm_file_inner(base_dir, true)
}
