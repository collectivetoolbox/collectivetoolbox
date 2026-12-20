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

//! Command-line runner for data table validation, automatic ID assignment,
//! and merged dataset generation.

use ctb_formats_dcdata::{
    assign_and_update_dc_categories, assign_and_update_format_categories,
    assign_and_update_stagel_dc_ids, check_category_csvs_need_no_id_updates,
    check_stagel_files_need_no_dc_updates, find_repository_root,
    format_all_stagel_files_in_repo, generate_merged_csvs,
    validate_all_data_tables, validate_all_data_tables_from_repo,
    validate_category_allocations,
};
use std::path::PathBuf;
use std::process::ExitCode;

#[cfg(all(not(target_family = "wasm"), not(miri)))]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let mut write_mode = false;
    let mut process_inbox = false;
    let mut dry_run = false;
    let mut format_stagel = false;
    let mut check_stagel_format = false;
    let mut plan_reconciliation_manifest: Option<PathBuf> = None;
    let mut require_manifest: Option<PathBuf> = None;

    let mut i = 1usize;
    while i < args.len() {
        let Some(arg) = args.get(i).map(String::as_str) else {
            break;
        };
        match arg {
            "--write" | "-w" => {
                write_mode = true;
            }
            "--process-inbox" => {
                process_inbox = true;
            }
            "--dry-run" => {
                dry_run = true;
            }
            "--format-stagel" => {
                format_stagel = true;
            }
            "--check-stagel-format" => {
                check_stagel_format = true;
            }
            "--plan-reconciliation-manifest" => {
                i = i.saturating_add(1);
                let Some(val) = args.get(i) else {
                    eprintln!(
                        "Error: --plan-reconciliation-manifest requires a <path> argument"
                    );
                    return ExitCode::FAILURE;
                };
                plan_reconciliation_manifest = Some(PathBuf::from(val));
            }
            "--require-manifest" => {
                i = i.saturating_add(1);
                let Some(val) = args.get(i) else {
                    eprintln!(
                        "Error: --require-manifest requires a <path> argument"
                    );
                    return ExitCode::FAILURE;
                };
                require_manifest = Some(PathBuf::from(val));
            }
            other => {
                eprintln!("Error: Unknown flag '{other}'");
                return ExitCode::FAILURE;
            }
        }
        i = i.saturating_add(1);
    }

    if format_stagel || check_stagel_format {
        let repo_root = match find_repository_root() {
            Ok(path) => path,
            Err(e) => {
                eprintln!(
                    "Error: Could not determine repository root for StageL/StageR formatting ({e})"
                );
                return ExitCode::FAILURE;
            }
        };
        match format_all_stagel_files_in_repo(&repo_root, check_stagel_format) {
            Ok(updated) => {
                if check_stagel_format {
                    println!("All StageL 3 / StageR 3 namespace files satisfy strict <=70-col formatting.");
                } else {
                    println!("Formatted {updated} StageL 3 / StageR 3 namespace file(s).");
                }
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("Error formatting StageL 3 / StageR 3 files: {e:#}");
                return ExitCode::FAILURE;
            }
        }
    }

    if let Some(manifest_out_path) = plan_reconciliation_manifest {
        let repo_root = match find_repository_root() {
            Ok(path) => path,
            Err(e) => {
                eprintln!(
                    "Error: Could not determine repository root for --plan-reconciliation-manifest ({e})"
                );
                return ExitCode::FAILURE;
            }
        };
        if let Err(e) = check_category_csvs_need_no_id_updates(&repo_root) {
            eprintln!("Error checking category CSV IDs: {e:#}");
            return ExitCode::FAILURE;
        }
        if let Err(e) = check_stagel_files_need_no_dc_updates(&repo_root) {
            eprintln!("Error checking StageL 3 @dc annotations: {e:#}");
            return ExitCode::FAILURE;
        }
        let report = validate_all_data_tables_from_repo(&repo_root);
        if report.has_errors() {
            println!("{}", report.format_report());
            return ExitCode::FAILURE;
        }
        // Reason for fallback: manifest output filename stem defaults to "step3-reconcile-csv-graph".
        let manifest_id = manifest_out_path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("step3-reconcile-csv-graph")
            .replace('_', "-");
        match ctb_formats_dcdata::graph_ledger::plan_csv_reconciliation_manifest(
            &repo_root,
            &manifest_id,
            &manifest_out_path,
        ) {
            Ok(manifest) => {
                println!(
                    "Planned CSV reconciliation manifest {} ({} items, baseline l{} -> final l{}, {} total nodes).",
                    manifest_out_path.display(),
                    manifest.planned_items.len(),
                    manifest.baseline_last_id,
                    manifest.final_last_id,
                    manifest.final_node_count,
                );
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("Error planning CSV reconciliation manifest: {e:#}");
                return ExitCode::FAILURE;
            }
        }
    }

    if process_inbox {
        let repo_root = match find_repository_root() {
            Ok(path) => path,
            Err(e) => {
                eprintln!(
                    "Error: Could not determine repository root for --process-inbox ({e})"
                );
                return ExitCode::FAILURE;
            }
        };
        match ctb_formats_dcdata::graph_ledger::process_inbox_nodes(
            &repo_root,
            require_manifest.as_deref(),
            dry_run,
        ) {
            Ok(outcome) => {
                println!(
                    "Inbox Nodes{}: {} appended ({} total nodes, {} chunk files touched).",
                    if dry_run { " (dry-run)" } else { "" },
                    outcome.appended_count,
                    outcome.total_nodes,
                    outcome.files_written,
                );
                return ExitCode::SUCCESS;
            }
            Err(e) => {
                eprintln!("Error processing inbox nodes: {e:#}");
                return ExitCode::FAILURE;
            }
        }
    }

    if !write_mode {
        // Work entirely in memory using the compiled-in asset bundle
        let report = validate_all_data_tables();
        println!("{}", report.format_report());

        if report.has_errors() {
            return ExitCode::FAILURE;
        }

        return ExitCode::SUCCESS;
    }

    // Write mode: Read and write directly from the filesystem
    let repo_root = match find_repository_root() {
        Ok(path) => path,
        Err(e) => {
            eprintln!(
                "Error: Could not determine repository root for --write mode ({e})"
            );
            return ExitCode::FAILURE;
        }
    };

    if require_manifest.is_some() || dry_run {
        if let Err(e) = check_category_csvs_need_no_id_updates(&repo_root) {
            eprintln!("Error checking category CSV IDs: {e:#}");
            return ExitCode::FAILURE;
        }
        if let Err(e) = check_stagel_files_need_no_dc_updates(&repo_root) {
            eprintln!("Error checking StageL 3 @dc annotations: {e:#}");
            return ExitCode::FAILURE;
        }
    } else {
        if let Err(error) = validate_category_allocations(&repo_root) {
            eprintln!("Error validating ID allocations: {error:#}");
            return ExitCode::FAILURE;
        }
        match assign_and_update_dc_categories(&repo_root) {
            Ok(stats) => {
                if stats.new_ids_assigned > 0 || stats.dc_ids_recalculated > 0 {
                    println!(
                        "Dc Tables: assigned {} new IDs, recalculated {} Dc IDs (max Short ID: {}).",
                        stats.new_ids_assigned,
                        stats.dc_ids_recalculated,
                        stats.max_short_id
                    );
                }
            }
            Err(e) => {
                eprintln!("Error assigning Dc IDs: {e}");
                return ExitCode::FAILURE;
            }
        }

        match assign_and_update_format_categories(&repo_root) {
            Ok(stats) => {
                if stats.new_ids_assigned > 0 || stats.dc_ids_recalculated > 0 {
                    println!(
                        "Format Tables: assigned {} new IDs, recalculated {} Dc IDs (max Short ID: {}).",
                        stats.new_ids_assigned,
                        stats.dc_ids_recalculated,
                        stats.max_short_id
                    );
                }
            }
            Err(e) => {
                eprintln!("Error assigning Format IDs: {e}");
                return ExitCode::FAILURE;
            }
        }

        let pre_index = match ctb_build_support::graph_index::BuildGraphIndex::from_repo_root(&repo_root) {
            Ok(idx) => idx,
            Err(e) => {
                eprintln!(
                    "Error loading system graph index before @dc ID assignment: {e}"
                );
                return ExitCode::FAILURE;
            }
        };
        let (dc_pre_res, fmt_pre_res, wasm_pre_res) = std::thread::scope(|scope| {
            let h_dc = scope.spawn(|| {
                ctb_build_support::dc_codegen::generate_stagel_dc_file_with_pending_csv_from_index(
                    &repo_root,
                    &pre_index,
                )
            });
            let h_fmt = scope.spawn(|| {
                ctb_build_support::dc_codegen::generate_stagel_format_file_with_pending_csv_from_index(
                    &repo_root,
                    &pre_index,
                )
            });
            let h_wasm = scope.spawn(|| {
                ctb_build_support::dc_codegen::generate_stagel_wasm_file_with_pending_csv_from_index(
                    &repo_root,
                    &pre_index,
                )
            });
            (h_dc.join(), h_fmt.join(), h_wasm.join())
        });
        match dc_pre_res {
            Ok(Ok(updated)) => {
                if updated {
                    println!(
                        "Refreshed stage_1_impls/std/dc.generated.sl3 before @dc ID assignment."
                    );
                }
            }
            Ok(Err(e)) => {
                eprintln!(
                    "Error refreshing stage_1_impls/std/dc.generated.sl3: {e}"
                );
                return ExitCode::FAILURE;
            }
            Err(_) => {
                eprintln!(
                    "Error: pre-assignment dc.generated.sl3 worker thread panicked"
                );
                return ExitCode::FAILURE;
            }
        }
        match fmt_pre_res {
            Ok(Ok(updated)) => {
                if updated {
                    println!(
                        "Refreshed stage_1_impls/std/format.generated.sl3 before @dc ID assignment."
                    );
                }
            }
            Ok(Err(e)) => {
                eprintln!(
                    "Error refreshing stage_1_impls/std/format.generated.sl3: {e}"
                );
                return ExitCode::FAILURE;
            }
            Err(_) => {
                eprintln!(
                    "Error: pre-assignment format.generated.sl3 worker thread panicked"
                );
                return ExitCode::FAILURE;
            }
        }
        match wasm_pre_res {
            Ok(Ok(updated)) => {
                if updated {
                    println!(
                        "Refreshed stage_1_impls/std/wasm.generated.sl3 before @dc ID assignment."
                    );
                }
            }
            Ok(Err(e)) => {
                eprintln!(
                    "Error refreshing stage_1_impls/std/wasm.generated.sl3: {e}"
                );
                return ExitCode::FAILURE;
            }
            Err(_) => {
                eprintln!(
                    "Error: pre-assignment wasm.generated.sl3 worker thread panicked"
                );
                return ExitCode::FAILURE;
            }
        }

        match assign_and_update_stagel_dc_ids(&repo_root) {
            Ok(stats) => {
                if stats.entities_allocated > 0 || stats.files_updated > 0 {
                    println!(
                        "StageL 3 Files: assigned {} new @dc IDs across {} file(s).",
                        stats.entities_allocated, stats.files_updated
                    );
                }
            }
            Err(e) => {
                eprintln!("Error assigning StageL 3 @dc IDs: {e:#}");
                return ExitCode::FAILURE;
            }
        }
    }

    let check_ledger_pre = dry_run || require_manifest.is_some();
    let report =
        ctb_formats_dcdata::validate_all_data_tables_from_repo_with_options(
            &repo_root,
            check_ledger_pre,
        );
    if check_ledger_pre || report.has_errors() {
        println!("{}", report.format_report());
    }

    if report.has_errors() {
        return ExitCode::FAILURE;
    }

    // Execute or dry-run the durable graph ledger reconciliation BEFORE mutating merged CSVs
    // or .generated.rs files so any manifest mismatch or prevalidation failure leaves zero files modified (R7-F3).
    match ctb_formats_dcdata::graph_ledger::update_system_graph_ledger_with_options(
        &repo_root,
        require_manifest.as_deref(),
        dry_run,
        None,
    ) {
        Ok(stats) => {
            println!(
                "System Graph Ledger{}: {} total nodes ({} appended, {} superseded, {} retracted, {} chunk files updated).",
                if dry_run { " (dry-run)" } else { "" },
                stats.total_nodes,
                stats.nodes_appended,
                stats.nodes_superseded,
                stats.nodes_retracted,
                stats.files_written
            );
        }
        Err(e) => {
            eprintln!("Error updating System graph ledger (assets/data/graph/*.ctbnodes): {e:#}");
            return ExitCode::FAILURE;
        }
    }

    if dry_run {
        return ExitCode::SUCCESS;
    }

    if !check_ledger_pre {
        let post_report = validate_all_data_tables_from_repo(&repo_root);
        println!("{}", post_report.format_report());
        if post_report.has_errors() {
            return ExitCode::FAILURE;
        }
    }

    let codegen_index = match ctb_build_support::graph_index::BuildGraphIndex::from_repo_root(&repo_root) {
        Ok(idx) => idx,
        Err(e) => {
            eprintln!("Error loading system graph index for code generation: {e}");
            return ExitCode::FAILURE;
        }
    };

    let (
        merged_res,
        fmt_id_res,
        dc_res,
        stagel_dc_res,
        stagel_fmt_res,
        stagel_wasm_res,
        role_res,
        ext_res,
        enc_res,
        fmt_sup_res,
    ) = std::thread::scope(|scope| {
        let h_merged = scope.spawn(|| generate_merged_csvs(&repo_root));
        let h_fmt_id = scope.spawn(|| {
            ctb_formats_dcdata::updater::generate_format_id_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_dc = scope.spawn(|| {
            ctb_build_support::dc_codegen::generate_dc_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_stagel_dc = scope.spawn(|| {
            ctb_build_support::dc_codegen::generate_stagel_dc_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_stagel_fmt = scope.spawn(|| {
            ctb_build_support::dc_codegen::generate_stagel_format_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_stagel_wasm = scope.spawn(|| {
            ctb_build_support::dc_codegen::generate_stagel_wasm_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_role = scope.spawn(|| {
            ctb_build_support::dc_codegen::generate_role_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_ext = scope.spawn(|| {
            ctb_build_support::extension_codegen::generate_extension_data_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_enc = scope.spawn(|| {
            ctb_build_support::encoding_codegen::generate_encoding_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        let h_fmt_sup = scope.spawn(|| {
            ctb_build_support::format_support_codegen::generate_format_support_file_from_index(
                &repo_root,
                &codegen_index,
            )
        });
        (
            h_merged.join(),
            h_fmt_id.join(),
            h_dc.join(),
            h_stagel_dc.join(),
            h_stagel_fmt.join(),
            h_stagel_wasm.join(),
            h_role.join(),
            h_ext.join(),
            h_enc.join(),
            h_fmt_sup.join(),
        )
    });

    match merged_res {
        Ok(Ok(stats)) => {
            println!(
                "Successfully generated DcList.generated.csv ({} records), formats.generated.csv ({} records), unicode.generated.csv ({} records), and all.generated.csv ({} records).",
                stats.dc_records_merged,
                stats.format_records_merged,
                stats.unicode_records_merged,
                stats.total_records_merged
            );
        }
        Ok(Err(e)) => {
            eprintln!("Error generating merged CSV tables: {e}");
            return ExitCode::FAILURE;
        }
        Err(_) => {
            eprintln!("Error: merged CSV generation worker thread panicked");
            return ExitCode::FAILURE;
        }
    }

    for (label, res, msg) in [
        (
            "format_id.generated.rs",
            fmt_id_res,
            "Successfully updated format_id.generated.rs from system graph.",
        ),
        (
            "dcdata/dc.generated.rs",
            dc_res,
            "Successfully updated dcdata/dc.generated.rs from system graph.",
        ),
        (
            "stage_1_impls/std/dc.generated.sl3",
            stagel_dc_res,
            "Successfully updated stage_1_impls/std/dc.generated.sl3 from system graph.",
        ),
        (
            "stage_1_impls/std/format.generated.sl3",
            stagel_fmt_res,
            "Successfully updated stage_1_impls/std/format.generated.sl3 from system graph.",
        ),
        (
            "stage_1_impls/std/wasm.generated.sl3",
            stagel_wasm_res,
            "Successfully updated stage_1_impls/std/wasm.generated.sl3 from system graph.",
        ),
        (
            "dcdata/syntax/role.generated.rs",
            role_res,
            "Successfully updated dcdata/syntax/role.generated.rs from system graph.",
        ),
        (
            "extension_data.generated.rs",
            ext_res,
            "Successfully updated extension_data.generated.rs from system graph.",
        ),
        (
            "encoding.generated.rs",
            enc_res,
            "Successfully updated encoding.generated.rs from system graph.",
        ),
        (
            "format_support.generated.rs",
            fmt_sup_res,
            "Successfully updated format_support.generated.rs from system graph.",
        ),
    ] {
        match res {
            Ok(Ok(updated)) => {
                if updated {
                    println!("{msg}");
                }
            }
            Ok(Err(e)) => {
                eprintln!("Error generating {label}: {e}");
                return ExitCode::FAILURE;
            }
            Err(_) => {
                eprintln!("Error: codegen worker thread for {label} panicked");
                return ExitCode::FAILURE;
            }
        }
    }

    if repo_root.join("built/ctoolbox.rsrc").is_file() {
        let options = ctb_build_support::asset_packer::PrepareOptions {
            prepare_runtime_bundle: true,
            prepare_minimal_assets: false,
            include_rust_docs: false,
            archive_source: false,
            write_debug_stubs: true,
        };
        if let Err(e) = ctb_build_support::asset_packer::prepare_assets(
            &repo_root, &options,
        ) {
            eprintln!(
                "Error repacking runtime resource bundles (built/ctoolbox.rsrc): {e}"
            );
            return ExitCode::FAILURE;
        }
    }

    ExitCode::SUCCESS
}
