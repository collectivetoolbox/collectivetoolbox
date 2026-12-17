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

//! Automated `@dc` entity ID assignment and canonical `.sl3`/`.sr3` source formatting.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

#[derive(Debug, Clone)]
struct DiscoveredStandaloneConverterFile {
    disk_path: PathBuf,
    repo_rel_path: String,
    ext: String,
    source: String,
    converts_line: usize,
    src_sh: DcShorthand,
    dst_sh: DcShorthand,
    dc_entity: Option<u128>,
}

fn discover_standalone_converter_files(
    data_src_dir: &Path,
) -> Result<Vec<DiscoveredStandaloneConverterFile>> {
    let mut out = Vec::new();
    for stage in ImplStage::ALL {
        let dir_path = data_src_dir.join(stage.dir_name());
        if !dir_path.exists() {
            continue;
        }
        let mut entries: Vec<_> = std::fs::read_dir(&dir_path)
            .with_context(|| {
                format!("Failed to read directory {}", dir_path.display())
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str())
            else {
                continue;
            };
            if file_name.starts_with('.') || file_name.ends_with(".md") {
                continue;
            }
            // Reason for fallback: extensionless files map to "".
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_owned();
            let rel_path = format!(
                "src/formats/dcdata/data-src/{}/{file_name}",
                stage.dir_name()
            );
            let raw_bytes = std::fs::read(&path).with_context(|| {
                format!("Failed to read {}", path.display())
            })?;
            let source = String::from_utf8(raw_bytes).with_context(|| {
                format!("Implementation file {rel_path} is not valid UTF-8")
            })?;
            let directives =
                crate::wat::parse_staged_header_directives(&source, &rel_path)?;
            if let Some((conv_line, src_sh, dst_sh)) = directives.converts {
                out.push(DiscoveredStandaloneConverterFile {
                    disk_path: path,
                    repo_rel_path: rel_path,
                    ext,
                    source,
                    converts_line: conv_line,
                    src_sh,
                    dst_sh,
                    dc_entity: directives.dc_entity.map(|(_, nid)| nid),
                });
            }
        }
    }
    Ok(out)
}

fn insert_staged_dc_directive_at_line(
    original: &str,
    ext: &str,
    one_based_line: usize,
    entity_id: u128,
) -> Result<String> {
    let prefix = match ext {
        "wat" => ";; @dc l",
        "dcsh" => "# @dc l",
        _ => ": @dc l",
    };
    let lines: Vec<&str> = original.split('\n').collect();
    ensure!(
        one_based_line >= 1 && one_based_line <= lines.len(),
        "Invalid directive insertion line {one_based_line} (file has {} lines)",
        lines.len()
    );
    let mut out = String::with_capacity(original.len().saturating_add(32));
    for (idx, &raw_line) in lines.iter().enumerate() {
        let cur = idx.saturating_add(1);
        if cur == one_based_line {
            out.push_str(prefix);
            out.push_str(&entity_id.to_string());
            if raw_line.ends_with('\r') {
                out.push_str("\r\n");
            } else {
                out.push('\n');
            }
        }
        out.push_str(raw_line);
        if idx.saturating_add(1) < lines.len() {
            out.push('\n');
        }
    }
    Ok(out)
}

fn assign_and_update_standalone_converter_dc_ids(
    repo_root: &Path,
) -> Result<StagelAllocStats> {
    let data_dir = repo_root.join("src/formats/dcdata/data-src");
    let conv_files = discover_standalone_converter_files(&data_dir)?;
    let unassigned: Vec<&DiscoveredStandaloneConverterFile> = conv_files
        .iter()
        .filter(|f| f.dc_entity.is_none())
        .collect();
    if unassigned.is_empty() {
        return Ok(StagelAllocStats::default());
    }

    // Dry-run compile each unassigned standalone converter BEFORE allocating permanent ledger nodes.
    for (idx, cf) in unassigned.iter().enumerate() {
        let placeholder_id =
            SYSTEM_REGION_END.saturating_sub(u128::try_from(idx)?);
        let preview = insert_staged_dc_directive_at_line(
            &cf.source,
            &cf.ext,
            cf.converts_line,
            placeholder_id,
        )?;
        let _ = crate::wat::parse_staged_header_directives(
            &preview,
            &cf.repo_rel_path,
        )?;
        if cf.ext == "wat" {
            let _ = crate::wat::wat_to_staged_dc_entries(&preview)
                .with_context(|| {
                    format!("Failed to compile {}", cf.repo_rel_path)
                })?;
        }
    }

    let specs: Vec<(ValueSpec, String)> = unassigned
        .iter()
        .map(|cf| {
            (
                ValueSpec::Direct(sh(DC_TYPE_ROUTINE)),
                format!(
                    "{} (@converts {} -> {})",
                    cf.repo_rel_path, cf.src_sh, cf.dst_sh
                ),
            )
        })
        .collect();
    let allocated_ids = allocate_stagel_entities_in_repo(repo_root, &specs)?;
    ensure!(
        allocated_ids.len() == unassigned.len(),
        "Allocated entity count {} did not match unassigned converter count {}",
        allocated_ids.len(),
        unassigned.len()
    );

    for (cf, &entity_id) in unassigned.iter().zip(allocated_ids.iter()) {
        let updated = insert_staged_dc_directive_at_line(
            &cf.source,
            &cf.ext,
            cf.converts_line,
            entity_id,
        )?;
        std::fs::write(&cf.disk_path, updated.as_bytes()).with_context(
            || {
                format!(
                    "Failed to write updated converter file {}",
                    cf.repo_rel_path
                )
            },
        )?;
    }

    Ok(StagelAllocStats {
        entities_allocated: allocated_ids.len(),
        files_updated: unassigned.len(),
    })
}

/// Verifies that no `.sl3` namespace files or standalone `@converts(...)` files in `repo_root`
/// have missing `@dc l<id>` directives.
pub fn check_stagel_files_need_no_dc_updates(repo_root: &Path) -> Result<()> {
    let data_dir = repo_root.join("src/formats/dcdata/data-src");
    let conv_files = discover_standalone_converter_files(&data_dir)?;
    for cf in &conv_files {
        if cf.dc_entity.is_none() {
            bail!(
                "Standalone converter '@converts({} {})' in {} (line {}) is missing '@dc l<id>'; run validate-data-tables --write to allocate IDs",
                cf.src_sh,
                cf.dst_sh,
                cf.repo_rel_path,
                cf.converts_line
            );
        }
    }
    let files = discover_stagel_namespace_files(&data_dir)?;
    let _workspace = parse_validate_and_test_stagel_files(&files)?;
    let unassigned = scan_unassigned_via_bridge(&files, false)?;
    if let Some(first) = unassigned.first() {
        let fmeta = files.get(first.file_idx).context("Invalid file index")?;
        bail!(
            "StageL declaration '{}' in {} (line {}) is missing ': @dc l<id>'; run validate-data-tables --write to allocate IDs",
            first.label,
            fmeta.repo_rel_path,
            first.one_based_line
        );
    }
    Ok(())
}

/// Strictly auto-formats (or checks formatting of) all `.sl3` and `.sr3`
/// namespace files in `src/formats/dcdata/data-src/` to `<= 70` columns,
/// re-validating and running all inline tests before writing any changes.
pub fn format_all_stagel_files_in_repo(
    repo_root: &Path,
    check_only: bool,
) -> Result<usize> {
    let data_dir = repo_root.join("src/formats/dcdata/data-src");
    let mut files = discover_stagel_namespace_files(&data_dir)?;
    if files.is_empty() {
        return Ok(0);
    }

    let formatted_results = parallel_map_slice(&files, |f| -> Result<String> {
        if f.psr4_rel_path.ends_with(".em3") {
            Ok(f.source.clone())
        } else if f.psr4_rel_path.ends_with(".sr3") {
            format_sr3_source_strict(&f.source).with_context(|| {
                format!("Strict <=70-col formatting failed in {}", f.repo_rel_path)
            })
        } else {
            format_sl3_source_strict(&f.source).with_context(|| {
                format!("Strict <=70-col formatting failed in {}", f.repo_rel_path)
            })
        }
    })?;
    let mut formatted_sources = Vec::with_capacity(files.len());
    for res in formatted_results {
        formatted_sources.push(res?);
    }

    let any_source_changed = files
        .iter()
        .zip(formatted_sources.iter())
        .any(|(f, s)| f.source != *s);

    if !any_source_changed {
        parse_validate_and_test_stagel_files(&files).context(
            "Running validation and inline tests on formatted workspace failed",
        )?;
    } else {
        let inputs: Vec<ModuleInput<'_>> = files
            .iter()
            .map(|f| ModuleInput {
                source: f.source.as_str(),
                source_path: Some(f.repo_rel_path.as_str()),
            })
            .collect();
        validate_stager_or_mixed_workspace(&inputs, false)?;

        // Re-parse, re-validate, and run inline tests across the formatted workspace
        // AND verify second-pass formatting idempotency before writing to disk.
        let mut formatted_files = files.clone();
        for (fm, s) in formatted_files.iter_mut().zip(formatted_sources.iter())
        {
            fm.source.clone_from(s);
            fm.raw_bytes = s.as_bytes().to_vec();
        }
        parse_validate_and_test_stagel_files(&formatted_files).context(
            "Running validation and inline tests on formatted workspace failed",
        )?;
    }

    let pairs: Vec<(&DiscoveredStagelFile, &String)> =
        files.iter().zip(formatted_sources.iter()).collect();
    let idempotency_checks =
        parallel_map_slice(&pairs, |(f, first_fmt)| -> Result<()> {
            let second_fmt = if f.psr4_rel_path.ends_with(".em3") {
                (*first_fmt).clone()
            } else if f.psr4_rel_path.ends_with(".sr3") {
                format_sr3_source_strict(first_fmt)?
            } else {
                format_sl3_source_strict(first_fmt)?
            };
            if *first_fmt != &second_fmt {
                let mut diff_detail = String::from("trailing newline mismatch");
                for (idx, (l1, l2)) in
                    first_fmt.lines().zip(second_fmt.lines()).enumerate()
                {
                    if l1 != l2 {
                        diff_detail = format!(
                            "line {}:\n  pass1: {l1}\n  pass2: {l2}",
                            idx.saturating_add(1)
                        );
                        break;
                    }
                }
                bail!(
                    "Auto-formatter is not idempotent on {} ({diff_detail})",
                    f.repo_rel_path
                );
            }
            Ok(())
        })?;
    for check in idempotency_checks {
        check?;
    }

    let mut changed = 0usize;
    for (f, formatted) in files.iter_mut().zip(formatted_sources.into_iter()) {
        if f.source != formatted {
            changed = changed.saturating_add(1);
            if check_only {
                bail!(
                    "{} is not formatted according to strict <=70-col SL3/SR3 rules (run validate-data-tables --format-stagel)",
                    f.repo_rel_path
                );
            }
            std::fs::write(&f.disk_path, formatted.as_bytes()).with_context(
                || format!("Failed to write formatted {}", f.repo_rel_path),
            )?;
            f.source = formatted;
        }
    }
    Ok(changed)
}

/// Allocates permanent System-block `l<id>` entity nodes (`586 615 <class>`) for any
/// unassigned standalone `@converts(...)` files and top-level declarations in
/// `stage_1_impls/**/*.sl3` and `impls/**/*.sl3`, writing `@dc l<id>` directives back to disk.
pub fn assign_and_update_stagel_dc_ids(
    repo_root: &Path,
) -> Result<StagelAllocStats> {
    let conv_stats = assign_and_update_standalone_converter_dc_ids(repo_root)?;
    let data_dir = repo_root.join("src/formats/dcdata/data-src");
    let mut files = discover_stagel_namespace_files(&data_dir)?;
    if files.is_empty() {
        return Ok(conv_stats);
    }

    let mut total_entities_allocated = 0usize;
    let mut touched_file_indices = BTreeSet::new();
    let mut validated_current = false;

    // Allocate positional `struct` entities first so any unassigned `TopDecl::Value`
    // whose type references a new struct encodes `[303 l<struct_id>]` in its entity class.
    for only_structs in [true, false] {
        if !validated_current {
            let _workspace = parse_validate_and_test_stagel_files(&files)?;
            validated_current = true;
        }
        let unassigned = scan_unassigned_via_bridge(&files, only_structs)?;
        if unassigned.is_empty() {
            continue;
        }

        // Dry-run inserting placeholder System-region `: @dc l<id>` directives and
        // re-validating every `.sl3` file in memory BEFORE committing permanent entity
        // nodes into `.ctbnodes` so syntax/directive errors never leave unreferenced nodes.
        {
            let mut dry_insertions: BTreeMap<usize, BTreeMap<usize, u128>> =
                BTreeMap::new();
            for (idx, site) in unassigned.iter().enumerate() {
                let placeholder_id =
                    SYSTEM_REGION_END.saturating_sub(u128::try_from(idx)?);
                dry_insertions
                    .entry(site.file_idx)
                    .or_default()
                    .insert(site.one_based_line, placeholder_id);
            }
            let mut dry_files = files.clone();
            for (&fidx, line_map) in &dry_insertions {
                let fmeta =
                    dry_files.get_mut(fidx).context("Invalid file index")?;
                let preview =
                    insert_dc_directives_into_source(&fmeta.source, line_map)?;
                fmeta.source = preview;
                fmeta.raw_bytes = fmeta.source.as_bytes().to_vec();
            }
            let _dry_ws = parse_validate_and_test_stagel_files(&dry_files)?;
            let dry_rem = scan_unassigned_via_bridge(&dry_files, only_structs)?;
            ensure!(
                dry_rem.is_empty(),
                "Internal error: {} StageL items remained unassigned in dry-run ': @dc' insertion",
                dry_rem.len()
            );
        }

        let specs: Vec<(ValueSpec, String)> = unassigned
            .iter()
            .map(|u| (u.class_spec.clone(), u.label.clone()))
            .collect();
        let allocated_ids =
            allocate_stagel_entities_in_repo(repo_root, &specs)?;
        ensure!(
            allocated_ids.len() == unassigned.len(),
            "Allocated entity count {} did not match unassigned StageL item count {}",
            allocated_ids.len(),
            unassigned.len()
        );

        let mut per_file_insertions: BTreeMap<usize, BTreeMap<usize, u128>> =
            BTreeMap::new();
        for (site, &entity_id) in unassigned.iter().zip(allocated_ids.iter()) {
            per_file_insertions
                .entry(site.file_idx)
                .or_default()
                .insert(site.one_based_line, entity_id);
        }

        let mut updated_sources: BTreeMap<usize, String> = BTreeMap::new();
        for (&fidx, line_map) in &per_file_insertions {
            let fmeta = files.get(fidx).context("Invalid file index")?;
            let new_src =
                insert_dc_directives_into_source(&fmeta.source, line_map)?;
            updated_sources.insert(fidx, new_src);
        }

        // Re-parse and re-validate all updated `.sl3` sources in memory BEFORE writing to disk.
        for (&fidx, new_src) in &updated_sources {
            if let Some(fmeta) = files.get_mut(fidx) {
                fmeta.source.clone_from(new_src);
                fmeta.raw_bytes = new_src.as_bytes().to_vec();
            }
            touched_file_indices.insert(fidx);
        }
        let _revalidated_ws = parse_validate_and_test_stagel_files(&files)?;
        validated_current = true;
        let remaining = scan_unassigned_via_bridge(&files, only_structs)?;
        ensure!(
            remaining.is_empty(),
            "Internal error: {} StageL items remained unassigned after ': @dc' insertion",
            remaining.len()
        );

        for &fidx in updated_sources.keys() {
            let fmeta = files.get(fidx).context("Invalid file index")?;
            std::fs::write(&fmeta.disk_path, &fmeta.raw_bytes).with_context(
                || {
                    format!(
                        "Failed to write updated StageL file {}",
                        fmeta.repo_rel_path
                    )
                },
            )?;
        }
        total_entities_allocated =
            total_entities_allocated.saturating_add(allocated_ids.len());
    }

    Ok(StagelAllocStats {
        entities_allocated: conv_stats
            .entities_allocated
            .saturating_add(total_entities_allocated),
        files_updated: conv_stats
            .files_updated
            .saturating_add(touched_file_indices.len()),
    })
}

/// In-memory equivalent of [`assign_and_update_stagel_dc_ids`] for unit tests.
pub fn assign_stagel_dc_ids_in_memory(
    mut existing_nodes: Vec<LedgerNode>,
    files: &mut [DiscoveredStagelFile],
) -> Result<(Vec<LedgerNode>, StagelAllocStats)> {
    let mut total_entities_allocated = 0usize;
    let mut touched_file_indices = BTreeSet::new();
    let mut validated_current = false;

    for only_structs in [true, false] {
        if !validated_current {
            let _workspace = parse_validate_and_test_stagel_files(files)?;
            validated_current = true;
        }
        let unassigned = scan_unassigned_via_bridge(files, only_structs)?;
        if unassigned.is_empty() {
            continue;
        }

        let specs: Vec<(ValueSpec, String)> = unassigned
            .iter()
            .map(|u| (u.class_spec.clone(), u.label.clone()))
            .collect();
        let (updated_nodes, allocated_ids) =
            allocate_stagel_entities_in_memory(existing_nodes, &specs)?;
        existing_nodes = updated_nodes;

        let mut per_file_insertions: BTreeMap<usize, BTreeMap<usize, u128>> =
            BTreeMap::new();
        for (site, &entity_id) in unassigned.iter().zip(allocated_ids.iter()) {
            per_file_insertions
                .entry(site.file_idx)
                .or_default()
                .insert(site.one_based_line, entity_id);
        }

        for (fidx, line_map) in per_file_insertions {
            let fmeta = files.get_mut(fidx).context("Invalid file index")?;
            let new_src =
                insert_dc_directives_into_source(&fmeta.source, &line_map)?;
            fmeta.source = new_src;
            fmeta.raw_bytes = fmeta.source.as_bytes().to_vec();
            touched_file_indices.insert(fidx);
        }
        validated_current = false;
        total_entities_allocated =
            total_entities_allocated.saturating_add(allocated_ids.len());
    }
    if !validated_current {
        let _workspace = parse_validate_and_test_stagel_files(files)?;
    }

    Ok((
        existing_nodes,
        StagelAllocStats {
            entities_allocated: total_entities_allocated,
            files_updated: touched_file_indices.len(),
        },
    ))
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
    use crate::dc::{DC_SUPERSEDES, DC_WASM_START};
    use crate::global_graph_layout::SYSTEM_REGION_START;
    use crate::graph_ledger::encode_statement_tokens;
    use crate::stagel3::ast::{RoutineDecl, TopDecl};
    use crate::stagel3::dc_tokens::{
        decode_anon_routine_from_dc_tokens_at_line, format_top_decl_to_sl3,
    };

    fn make_mem_file(
        stage: ImplStage,
        psr4_rel: &str,
        src: &str,
    ) -> DiscoveredStagelFile {
        DiscoveredStagelFile {
            stage,
            disk_path: PathBuf::from(psr4_rel),
            repo_rel_path: format!(
                "src/formats/dcdata/data-src/{}/{psr4_rel}",
                stage.dir_name()
            ),
            psr4_rel_path: psr4_rel.to_owned(),
            raw_bytes: src.as_bytes().to_vec(),
            source: src.to_owned(),
        }
    }


    #[crate::ctb_test]
    fn test_stagel_dc_alloc_idempotence_supersession_rename_and_retraction()
    -> Result<()> {
        let scripts = BTreeSet::new();
        let mut files = vec![
            make_mem_file(
                ImplStage::Stage1,
                "std/demo/base.sl3",
                concat!(
                    "ns std/demo/base.\n\n",
                    ": Helper constant\n",
                    "pub i32/OFFSET i32:10.\n\n",
                    "v/i32/double i32/x } mul i32/x i32:2.\n\n",
                    "pub v/i32/compute i32/x\n",
                    "    test\n",
                    "        in i32:4\n",
                    "        out i32:18\n",
                    "    add double i32/x } i32/OFFSET.\n",
                ),
            ),
            make_mem_file(
                ImplStage::Stage1,
                "std/demo/caller.sl3",
                concat!(
                    "ns std/demo/caller.\n",
                    "use std/demo/base: compute OFFSET }.\n\n",
                    "pub v/i32/run i32/n\n",
                    "    test\n",
                    "        in i32:3\n",
                    "        out i32:26\n",
                    "    add compute i32/n } i32/OFFSET.\n",
                ),
            ),
        ];

        // 1. Initial auto-allocation + ledger reconciliation
        let (nodes1, alloc1, stats1) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc1.entities_allocated, 4);
        assert_eq!(alloc1.files_updated, 2);
        assert!(files[0].source.contains(": @dc l"));
        assert!(files[1].source.contains(": @dc l"));
        assert!(stats1.nodes_appended > 0);
        assert_eq!(stats1.nodes_superseded, 0);
        assert_eq!(stats1.nodes_retracted, 0);

        // 2. Second run with `: @dc l<id>` already written must be a 100% no-op!
        let (nodes2, alloc2, stats2) = reconcile_stagel_and_csv_in_memory(
            nodes1.clone(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        assert_eq!(alloc2.files_updated, 0);
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(stats2.nodes_superseded, 0);
        assert_eq!(stats2.nodes_retracted, 0);
        assert_eq!(nodes1, nodes2);

        // Verify SeedGraphIndex resolves exports and self-contained Token-Dc bodies
        let single_props = single_valued_property_set();
        let idx1 = SeedGraphIndex::from_nodes_with_single_props(
            nodes2.clone(),
            &single_props,
        );
        let base_exports = idx1.resolve_stagel_namespace_exports(&[
            "std".to_owned(),
            "demo".to_owned(),
            "base".to_owned(),
        ])?;
        assert_eq!(base_exports.len(), 2);
        let compute_sh = *base_exports
            .get("compute")
            .and_then(|v| v.first())
            .context("missing compute")?;
        let offset_sh = *base_exports
            .get("OFFSET")
            .and_then(|v| v.first())
            .context("missing OFFSET")?;
        let (_, compute_tokens) = idx1
            .resolve_stagel_decomposition_tokens(compute_sh)?
            .unwrap();
        assert_eq!(
            compute_tokens.first().copied(),
            Some(crate::dc::DC_BEGIN_ROUTINE)
        );
        let decoded_anon =
            decode_anon_routine_from_dc_tokens_at_line(&compute_tokens, 1)?;
        let compute_meta = idx1.resolve_stagel_routine_metadata(compute_sh)?;
        assert!(compute_meta.is_pub);
        assert_eq!(compute_meta.name.as_deref(), Some("compute"));
        assert!(compute_meta.test_suite_tokens.is_some());
        let formatted_compute =
            format_top_decl_to_sl3(&TopDecl::Routine(RoutineDecl {
                comments_before: Vec::new(),
                is_pub: compute_meta.is_pub,
                pub_dc_syntax: false,
                dc_id: None,
                return_type: decoded_anon.return_type,
                name: String::from("compute"),
                params: decoded_anon.params,
                inline_body: false,
                tests: Vec::new(),
                body: decoded_anon.body,
                span: crate::stagel3::ast::Span { line: 1, col: 1 },
            }))?;
        // Peer call `double` and constant `OFFSET` were rewritten to `dc/l<id>`!
        assert!(formatted_compute.contains(&format!("i32/dc/{offset_sh}")));
        assert!(formatted_compute.contains("dc/l"));

        // 3. Edit `compute`'s body (keeping its `: @dc l<id>`) -> supersedes only `Dc 610` (`Has value`) via `Dc 591`!
        let pin_before_edit = idx1.system_block_most_recent_node_id().unwrap();
        files[0].source = files[0].source.replace("i32:18", "i32:19").replace(
            "add double i32/x } i32/OFFSET.",
            "add add double i32/x } i32/OFFSET } i32:1.",
        );
        files[0].raw_bytes = files[0].source.as_bytes().to_vec();
        files[1].source = files[1].source.replace("i32:26", "i32:27");
        files[1].raw_bytes = files[1].source.as_bytes().to_vec();

        let (nodes3, alloc3, stats3) = reconcile_stagel_and_csv_in_memory(
            nodes2,
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc3.entities_allocated, 0);
        assert!(stats3.nodes_superseded >= 1);
        assert_eq!(stats3.nodes_retracted, 0);
        assert!(
            nodes3
                .iter()
                .any(|n| n.tokens.first() == Some(&sh(DC_SUPERSEDES)))
        );

        // Historical snapshot pinned at `pin_before_edit` still resolves the OLD `compute` body!
        let pinned_idx = SeedGraphIndex::from_nodes_at_most_recent(
            nodes3.clone(),
            pin_before_edit,
        );
        let (_, old_tokens) = pinned_idx
            .resolve_stagel_decomposition_tokens(compute_sh)?
            .unwrap();
        assert_eq!(old_tokens, compute_tokens);

        // 4. Rename `run` -> `execute` (keeping `: @dc`) and delete `caller` file's export if removed:
        files[1].source = files[1]
            .source
            .replace("pub v/i32/run", "pub v/i32/execute");
        files[1].raw_bytes = files[1].source.as_bytes().to_vec();
        let (nodes4, alloc4, stats4) = reconcile_stagel_and_csv_in_memory(
            nodes3,
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc4.entities_allocated, 0);
        assert!(stats4.nodes_superseded >= 1);
        let idx4 = SeedGraphIndex::from_nodes_with_single_props(
            nodes4.clone(),
            &single_props,
        );
        let caller_exports = idx4.resolve_stagel_namespace_exports(&[
            "std".to_owned(),
            "demo".to_owned(),
            "caller".to_owned(),
        ])?;
        assert!(!caller_exports.contains_key("run"));
        let execute_sh = *caller_exports
            .get("execute")
            .and_then(|v| v.first())
            .context("missing execute")?;

        // 5. Delete `caller.sl3` completely -> retracts `execute_sh` via `Dc 592`!
        files.pop();
        let (nodes5, _, stats5) = reconcile_stagel_and_csv_in_memory(
            nodes4,
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert!(stats5.nodes_retracted >= 1);
        let idx5 =
            SeedGraphIndex::from_nodes_with_single_props(nodes5, &single_props);
        assert!(
            idx5.resolve_stagel_decomposition_tokens(execute_sh)
                .is_err()
        );

        Ok(())
    }


    #[crate::ctb_test]
    fn test_stagel_dc_alloc_and_seed_linker_with_structs_and_tuples()
    -> Result<()> {
        let scripts = BTreeSet::new();
        let mut files = vec![
            make_mem_file(
                ImplStage::Stage1,
                "std/geo/types.sl3",
                concat!(
                    "ns std/geo/types.\n\n",
                    "pub struct point: i32 i32.\n",
                    "pub struct tree: point l/tree.\n",
                    "pub point/ORIGIN structNew point: i32:0 i32:0 ::.\n",
                ),
            ),
            make_mem_file(
                ImplStage::Stage1,
                "std/geo/ops.sl3",
                concat!(
                    "ns std/geo/ops.\n",
                    "use std/geo/types: point as pt tree ORIGIN ::.\n\n",
                    "pub v/i32/sumTree tree/node\n",
                    "    test baseCase\n",
                    "        in structNew tree: /ORIGIN l/tree: } }\n",
                    "        out i32:0\n",
                    "    let i32/acc add field field /node u32:0 } u32:0 } field field /node u32:0 } u32:1.\n",
                    "    foreach tree/ch: field /node u32:1\n",
                    "        set /acc add /acc sumTree /ch.\n",
                    "    /acc.\n\n",
                    "pub v/pt/translate pt/p tup: i32 i32 }/delta\n",
                    "    with with /p u32:0 add field /p u32:0 } field /delta u32:0 } } } u32:1 add field /p u32:1 } field /delta u32:1.\n",
                ),
            ),
        ];

        // 1. Allocate permanent Dcs (two-pass struct-first) and reconcile ledger
        let (nodes1, alloc1, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc1.entities_allocated, 5);
        assert_eq!(alloc1.files_updated, 2);

        // 2. Second reconciliation is 100% idempotent (entity classes match `[303 l<point_id>]`!)
        let (nodes2, alloc2, stats2) = reconcile_stagel_and_csv_in_memory(
            nodes1.clone(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(stats2.nodes_superseded, 0);
        assert_eq!(nodes1, nodes2);

        // 3. Link & evaluate an external caller module against `SeedGraphIndex`!
        let single_props = single_valued_property_set();
        let idx =
            SeedGraphIndex::from_nodes_with_single_props(nodes2, &single_props);
        let caller_src = r#"ns app/check.
use std/geo/types: point as vec2 tree ORIGIN }.
use std/geo/ops: sumTree translate }.

pub v/b/runCheck
    test linkedGraphStructs
        in
        out true
    const vec2/p1 translate /ORIGIN tupNew: i32:4 i32:6 }.
    const tree/child structNew tree: /p1 l/tree: } }.
    const tree/root structNew tree: structNew vec2: i32:1 i32:2 } l/tree: /child } }.
    eq sumTree /root } i32:13.
"#;
        let report =
            crate::stagel3::seed_linker::eval_sl3_inline_tests_with_seed_graph(
                caller_src, &idx,
            )?;
        assert_eq!(report.ensure_all_passed()?, 1);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_stager3_dc_alloc_and_stage_gating() -> Result<()> {
        let scripts = BTreeSet::new();
        let mut files = vec![make_mem_file(
            ImplStage::Stage2,
            "impls_demo/model.sr3",
            concat!(
                "ns impls_demo/model.\n\n",
                "pub brand u64/meter.\n",
                "pub type u64/nonZero.\n",
                "pub struct rect: meter/w meter/h.\n",
                "pub enum shape:\n",
                "    :empty.\n",
                "    rect/boxShape.\n\n",
                "pub rect/UNIT_SQUARE structNew rect: w: wrap meter: u64:1 } h: wrap meter: u64:1 } }.\n\n",
                "pub v/result/nonZero/mkNz u64/n\n",
                "    if eq /n u64:0\n",
                "        result/nonZero:err error:parseFailure.\n",
                "    else\n",
                "        result/nonZero:ok wrap nonZero: /n.\n\n",
                "pub v/u64/area shape/sh\n",
                "    test computes box area\n",
                "        in shape:boxShape structNew rect: w: wrap meter: u64:3 } h: wrap meter: u64:4 } }\n",
                "        out u64:12\n",
                "    match /sh\n",
                "        case empty: u64:0.\n",
                "        case boxShape rect/r: wrapMul unwrap field /r w: } } unwrap field /r h:.\n",
            ),
        )];

        // 1. Two-pass assignment puts `: @dc l<id>` on every StageR decl (`brand`, `type`, `struct`, `enum`, const, routine)
        let (nodes1, alloc1) =
            assign_stagel_dc_ids_in_memory(Vec::new(), &mut files)?;
        assert_eq!(alloc1.entities_allocated, 7);
        assert_eq!(alloc1.files_updated, 1);
        assert_eq!(files[0].source.matches(": @dc l").count(), 7);

        // 2. Initial full reconciliation appends statement/decomposition nodes with zero new entity IDs;
        //    re-running reconciliation on the resulting state is a 100% no-op.
        let (nodes2, alloc2, stats2) = reconcile_stagel_and_csv_in_memory(
            nodes1,
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        assert_eq!(alloc2.files_updated, 0);
        assert!(stats2.nodes_appended > 0);

        let (nodes3, alloc3, stats3) = reconcile_stagel_and_csv_in_memory(
            nodes2.clone(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc3.entities_allocated, 0);
        assert_eq!(alloc3.files_updated, 0);
        assert_eq!(stats3.nodes_appended, 0);
        assert_eq!(stats3.nodes_superseded, 0);
        assert_eq!(stats3.nodes_retracted, 0);
        assert_eq!(nodes2, nodes3);

        let mut desired = DesiredDatasetState::default();
        compile_stagel_files_into_desired_state(&files, &mut desired)?;
        assert!(
            desired.multi_properties.keys().any(|(_, prop, spec)| {
                *prop == sh(DC_CANONICAL_DECOMPOSITION)
                    && matches!(
                        spec,
                        ValueSpec::ValueNode { tokens, .. }
                            if tokens.contains(&crate::DcShorthand::Short(2224))
                    )
            }),
            "Expected compiled StageR 3 named struct Token-Dc decomposition (Dc 2224)"
        );
        let mod_tokens =
            crate::stagel3::dc_tokens::sr3_to_dc_tokens(&files[0].source)?;
        assert_eq!(
            mod_tokens.first(),
            Some(&crate::dc::DC_BEGIN_STAGER_MODULE)
        );

        // 3. Reconstructed SeedGraphIndex links and executes an external `.sr3` caller
        let single_props = single_valued_property_set();
        let idx =
            SeedGraphIndex::from_nodes_with_single_props(nodes3, &single_props);
        let caller_sr3 = r#"ns app/use_model.
use impls_demo/model: nonZero rect shape UNIT_SQUARE area mkNz }.

pub v/result/u64/runCheck
    test links graph StageR nominal types
        in
        out result/u64:ok u64:2
    const nonZero/_nz mkNz? u64:5.
    const shape/sq shape:boxShape /UNIT_SQUARE.
    result/u64:ok wrapAdd area /sq } u64:1.
"#;
        let report =
            crate::stagel3::seed_linker::eval_sr3_inline_tests_with_seed_graph(
                caller_sr3, &idx,
            )?;
        assert_eq!(report.ensure_all_passed()?, 1);

        // 4. Stage 1 (`stage_1_impls/`) must reject `.sr3` files!
        let mut stage1_bad = vec![make_mem_file(
            ImplStage::Stage1,
            "bad/stage1.sr3",
            "ns bad/stage1.\npub brand u32/m.\n",
        )];
        assert!(
            assign_stagel_dc_ids_in_memory(Vec::new(), &mut stage1_bad)
                .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_em3_dc_alloc_and_system_graph_reconciliation() -> Result<()> {
        let scripts = BTreeSet::new();
        let mut files = vec![make_mem_file(
            ImplStage::Impls,
            "impls_demo/em3_seed.em3",
            concat!(
                "@EM3Syntax(Default 3.0)\n",
                "ns impls_demo/em3_seed;\n\n",
                ": Constant offset.\n",
                "pub const u32 $OFFSET = 7_u32;\n\n",
                ": Adds the constant offset to `$x`.\n",
                "pub fn addOffset(u32 $x): u32 {\n",
                "    test adds_offset\n",
                "        in 5_u32\n",
                "        out 12_u32\n",
                "    return wrapAdd($x, $OFFSET);\n",
                "}\n",
            ),
        )];

        let (nodes1, alloc1, stats1) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc1.entities_allocated, 2);
        assert_eq!(alloc1.files_updated, 1);
        assert!(files[0].source.contains("// @dc l"));
        assert!(stats1.nodes_appended > 0);
        assert_eq!(stats1.nodes_superseded, 0);

        // Second reconciliation pass must be 100% idempotent.
        let (nodes2, alloc2, stats2) = reconcile_stagel_and_csv_in_memory(
            nodes1.clone(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        assert_eq!(alloc2.files_updated, 0);
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(stats2.nodes_superseded, 0);
        assert_eq!(nodes1, nodes2);

        // External `.sr3` caller must resolve and link the `.em3` module's exports.
        let single_props = single_valued_property_set();
        let idx =
            SeedGraphIndex::from_nodes_with_single_props(nodes2, &single_props);
        let caller_sr3 = concat!(
            "ns app/use_em3.\n",
            "use impls_demo/em3_seed: addOffset OFFSET }.\n\n",
            "pub v/u32/run\n",
            "    test calls_em3_export\n",
            "        in\n",
            "        out u32:27\n",
            "    wrapAdd addOffset u32:13 } /OFFSET.\n",
        );
        let report =
            crate::stagel3::seed_linker::eval_sr3_inline_tests_with_seed_graph(
                caller_sr3, &idx,
            )?;
        assert_eq!(report.ensure_all_passed()?, 1);
        Ok(())
    }
}
