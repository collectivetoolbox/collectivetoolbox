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

//! Appends non-reserved `.WASM*` WebAssembly instruction Document Character
//! constants (`dcWasmUnreachable`, `dcWasmBlock`, `dcWasmI32Load8U`, ...) to
//! `src/formats/dcdata/data-src/stage_1_impls/std/dc.generated.sl3` (`ns std/dc.`),
//! deduplicating instructions that already declare a matching `@ident("Wasm...")`.

use super::{DcConstRecord, to_stagel_dc_const_name};
use crate::graph_index::BuildGraphIndex;
use crate::shorthand::DcShorthand;
use anyhow::{Result, bail};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

fn is_wasm_script_name(script: &str) -> bool {
    script == ".WASM" || script.starts_with(".WASM ")
}

/// Converts a canonical WebAssembly instruction Dc name (such as
/// `"WASM i32.load8_u"` or `"WASM ref.test (ref null t)"`) into its
/// underscore-free `camelCase` StageL 3 / StageR 3 `std/dc` constant
/// identifier (`dcWasmI32Load8U`, `dcWasmRefTestRefNullT`).
///
/// Returns `None` for non-instruction `.WASM` entries (such as
/// `"Begin WASM program"` or `"WASM Reserved 0x06"`).
#[must_use]
pub fn to_stagel_wasm_dc_const_name(canonical_name: &str) -> Option<String> {
    let mnemonic = canonical_name.trim().strip_prefix("WASM ")?;
    if mnemonic.starts_with("Reserved ") {
        return None;
    }

    let mut out = String::with_capacity(mnemonic.len().saturating_add(6));
    out.push_str("dcWasm");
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

pub(super) fn record_stagel_const_name(rec: &DcConstRecord) -> String {
    if let Some(ref explicit) = rec.stagel_name_override {
        explicit.clone()
    } else {
        to_stagel_dc_const_name(&rec.ident)
    }
}

pub(super) fn collect_stagel_dc_const_records(
    index: &BuildGraphIndex,
) -> Result<Vec<DcConstRecord>> {
    let mut records = super::collect_dc_const_records(index)?;
    append_wasm_dc_const_records_from_index(index, &mut records)?;
    Ok(records)
}

fn append_wasm_dc_const_records_from_index(
    index: &BuildGraphIndex,
    records: &mut Vec<DcConstRecord>,
) -> Result<()> {
    let sh_name = index.require_ident("CanonicalName")?;
    let sh_desc = index.require_ident("Description")?;

    let mut seen_stagel_ci: HashMap<String, u32> = records
        .iter()
        .map(|r| {
            (
                record_stagel_const_name(r).to_ascii_lowercase(),
                r.short_id,
            )
        })
        .collect();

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
        let Some(const_name) = to_stagel_wasm_dc_const_name(&name) else {
            continue;
        };
        let ci_key = const_name.to_ascii_lowercase();
        if let Some(&existing_short) = seen_stagel_ci.get(&ci_key) {
            if existing_short == short_id {
                continue;
            }
            bail!(
                "Case-insensitive StageL std/dc WASM constant collision '{const_name}' between Dc {existing_short} and Dc {short_id}"
            );
        }
        seen_stagel_ci.insert(ci_key, short_id);

        // Reason for fallback: Dcs without an explicit description default to empty string.
        let description = index
            .single_property_string(subj, sh_desc)
            .unwrap_or_default()
            .trim()
            .to_string();

        records.push(DcConstRecord {
            short_id,
            ident: String::new(),
            stagel_name_override: Some(const_name),
            name,
            description,
        });
    }

    records.sort_by(|a, b| {
        a.short_id
            .cmp(&b.short_id)
            .then_with(|| a.stagel_name_override.is_some().cmp(&b.stagel_name_override.is_some()))
            .then_with(|| record_stagel_const_name(a).cmp(&record_stagel_const_name(b)))
    });
    Ok(())
}

pub(super) fn append_pending_csv_wasm_dc_const_records(
    categories_dir: &Path,
    records: &mut Vec<DcConstRecord>,
) -> Result<()> {
    if !categories_dir.is_dir() {
        return Ok(());
    }
    let mut seen_stagel_ci: HashMap<String, u32> = records
        .iter()
        .map(|r| {
            (
                record_stagel_const_name(r).to_ascii_lowercase(),
                r.short_id,
            )
        })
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

            let mut updated_override = false;
            for existing in records.iter_mut() {
                if existing.short_id == short_id
                    && existing.stagel_name_override.is_some()
                {
                    if let Some(new_const) = to_stagel_wasm_dc_const_name(&name)
                    {
                        existing.stagel_name_override = Some(new_const);
                    }
                    if !name.is_empty() {
                        existing.name.clone_from(&name);
                    }
                    existing.description.clone_from(&description);
                    updated_override = true;
                }
            }
            if updated_override {
                continue;
            }

            let Some(const_name) = to_stagel_wasm_dc_const_name(&name) else {
                continue;
            };
            let ci_key = const_name.to_ascii_lowercase();
            if seen_stagel_ci.contains_key(&ci_key) {
                continue;
            }
            seen_stagel_ci.insert(ci_key, short_id);
            records.push(DcConstRecord {
                short_id,
                ident: String::new(),
                stagel_name_override: Some(const_name),
                name,
                description,
            });
        }
    }

    records.sort_by(|a, b| {
        a.short_id
            .cmp(&b.short_id)
            .then_with(|| a.stagel_name_override.is_some().cmp(&b.stagel_name_override.is_some()))
            .then_with(|| record_stagel_const_name(a).cmp(&record_stagel_const_name(b)))
    });
    Ok(())
}
