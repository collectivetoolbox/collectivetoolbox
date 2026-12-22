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

//! StageL 3 `: @dc l<id>` ledger auto-allocator, System-graph Token-Dc compiler,
//! and Gate 4 `.WASM` boundary validator for `stage_1_impls/` and `impls/`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};

use ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_END;
use ctb_storage_minimal::shorthand::DcShorthand;

use crate::dc::{
    DC_BEGIN_WASM_PROGRAM, DC_CANONICAL_DECOMPOSITION,
    DC_DATA_FORMAT_DESCRIPTION, DC_DECOMPOSITION, DC_DESCRIPTION,
    DC_IN_CONTEXT_OF, DC_IS_ASSOCIATED_WITH, DC_IS_MEMBER_OF,
    DC_PROGRAMMATIC_IDENTIFIER, DC_ROUTINE_TEST_SUITE,
    DC_SEMANTIC_DECOMPOSITION, DC_STAGE_L_INTERNAL_ITEM, DC_TYPE_ROUTINE,
    DcChar,
};
use crate::format_spec::FormatExpr;
use crate::graph_ledger::{
    DesiredDatasetState, LedgerNode, LedgerUpdateStats, ValueSpec,
    allocate_stagel_entities_in_memory, allocate_stagel_entities_in_repo,
    load_ledger_nodes_from_dir, make_string_value_spec,
    single_valued_property_set,
};
use crate::report::ValidationReport;
use crate::seed_graph::SeedGraphIndex;
use crate::stagel3::ast::parse_dc_shorthand;
use crate::stagel3::dc_tokens::{
    format_sl3_source_strict, format_sr3_source_strict,
};
use crate::stagel3::eval::EvalConfig;
use crate::stagel3::stager_host_bridge;
use crate::stagel3::stager_runner::{
    ScannedTokenModule, dialect_for_path,
    parse_and_scan_source_cached_with_dialect,
    run_prevalidated_stager_or_mixed_workspace_inline_tests,
    run_stager_or_mixed_workspace_inline_tests, topo_sort_dag,
    validate_stager_or_mixed_workspace,
};
use crate::stagel3::validator::ModuleInput;
pub use crate::wat::ImplStage;

mod assign_ids;
pub use assign_ids::*;
mod graph_reconcile;
pub use graph_reconcile::*;

#[must_use]
fn sh(dc: DcChar) -> DcShorthand {
    DcShorthand::from_global_id(dc.to_u128())
}

pub(crate) fn parallel_map_slice<T, R, F>(
    items: &[T],
    worker_fn: F,
) -> Result<Vec<R>>
where
    T: Sync,
    R: Send,
    F: Fn(&T) -> R + Sync,
{
    if items.len() <= 1 {
        return Ok(items.iter().map(worker_fn).collect());
    }
    #[cfg(target_pointer_width = "32")]
    let worker_count = 1usize;
    #[cfg(not(target_pointer_width = "32"))]
    // Reason for fallback: defaults to single-threaded execution if OS parallelism query fails.
    let worker_count = std::thread::available_parallelism()
        .map(std::num::NonZeroUsize::get)
        .unwrap_or(1)
        .min(items.len());

    if worker_count <= 1 {
        return Ok(items.iter().map(worker_fn).collect());
    }

    let next_idx = std::sync::atomic::AtomicUsize::new(0);
    let results: std::sync::Mutex<Vec<(usize, R)>> =
        std::sync::Mutex::new(Vec::with_capacity(items.len()));

    std::thread::scope(|scope| -> Result<()> {
        let mut handles = Vec::with_capacity(worker_count);
        for _ in 0..worker_count {
            let next_ref = &next_idx;
            let results_ref = &results;
            let fn_ref = &worker_fn;
            handles.push(
                std::thread::Builder::new()
                    .stack_size(16 * 1024 * 1024)
                    .spawn_scoped(scope, move || {
                        let mut local = Vec::new();
                        loop {
                            let idx = next_ref.fetch_add(
                                1,
                                std::sync::atomic::Ordering::Relaxed,
                            );
                            let Some(item) = items.get(idx) else {
                                break;
                            };
                            local.push((idx, fn_ref(item)));
                        }
                        if !local.is_empty()
                            && let Ok(mut guard) = results_ref.lock()
                        {
                            guard.extend(local);
                        }
                    })
                    .context("Failed to spawn parallel StageL worker thread")?,
            );
        }
        for h in handles {
            if h.join().is_err() {
                bail!("Parallel StageL worker thread panicked");
            }
        }
        Ok(())
    })?;

    let mut collected = results
        .into_inner()
        .map_err(|_| anyhow::anyhow!("Parallel StageL results mutex poisoned"))?;
    collected.sort_by_key(|(idx, _)| *idx);
    ensure!(
        collected.len() == items.len(),
        "Parallel StageL worker produced {} results for {} items",
        collected.len(),
        items.len()
    );
    Ok(collected.into_iter().map(|(_, r)| r).collect())
}

/// Statistics returned by [`assign_and_update_stagel_dc_ids`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct StagelAllocStats {
    /// Number of new System-block `l<id>` entity nodes allocated and written as `: @dc l<id>`.
    pub entities_allocated: usize,
    /// Number of `.sl3` files updated on disk.
    pub files_updated: usize,
}

/// One discovered `.sl3` / `.sr3` PSR-4 namespace file under `stage_1_impls/`,
/// `stage_2_impls/`, or `impls/`.
#[derive(Debug, Clone)]
pub struct DiscoveredStagelFile {
    /// Stage (`Stage1`, `Stage2`, or `Impls`).
    pub stage: ImplStage,
    /// Absolute filesystem path to the `.sl3` / `.sr3` file.
    pub disk_path: PathBuf,
    /// Repository-relative path (`src/formats/dcdata/data-src/<stage>/<subpath>.sl3`).
    pub repo_rel_path: String,
    /// Stage-relative PSR-4 path (`<subpath>.sl3`, e.g. `std/math.sl3`).
    pub psr4_rel_path: String,
    /// Raw file bytes.
    pub raw_bytes: Vec<u8>,
    /// UTF-8 file contents.
    pub source: String,
}

fn collect_subdir_files_recursive(
    stage: ImplStage,
    stage_root: &Path,
    cur_dir: &Path,
    out: &mut Vec<DiscoveredStagelFile>,
) -> Result<()> {
    let mut entries: Vec<_> = std::fs::read_dir(cur_dir)
        .with_context(|| {
            format!("Failed to read directory {}", cur_dir.display())
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    entries.sort_by_key(std::fs::DirEntry::file_name);

    for entry in entries {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            collect_subdir_files_recursive(stage, stage_root, &path, out)?;
            continue;
        }
        if name.ends_with(".md") {
            continue;
        }
        // Reason for fallback: extensionless files map to "" and fail the stage extension check below.
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        ensure!(
            ext != "wat",
            "{} file '{}' cannot be a .wat file (.wat is restricted to stage_0_impls/)",
            stage.dir_name(),
            path.display()
        );
        match stage {
            ImplStage::Stage0 => {
                bail!(
                    "Unexpected Stage0 subdirectory scan in {}",
                    path.display()
                )
            }
            ImplStage::Stage1 => {
                ensure!(
                    ext == "sl3",
                    "Unsupported file extension '.{ext}' in {}: expected .sl3 in stage_1_impls/ namespace directories",
                    path.display()
                );
            }
            ImplStage::Stage2 => {
                ensure!(
                    ext == "sl3" || ext == "sr3",
                    "Unsupported file extension '.{ext}' in {}: expected .sl3 or .sr3 namespace modules in {}/",
                    path.display(),
                    stage.dir_name()
                );
            }
            ImplStage::Impls => {
                // `.em3` files in `impls/` are editing-convenience source files
                // that must never be compiled, lowered, or allocated directly to
                // StageR 3; skip them here until EM3 Short Dcs and lossless
                // `.em3 <-> Dc` round-tripping exist.
                if ext == "em3" {
                    continue;
                }
                ensure!(
                    ext == "sl3" || ext == "sr3",
                    "Unsupported file extension '.{ext}' in {}: expected .sl3 or .sr3 namespace modules in {}/",
                    path.display(),
                    stage.dir_name()
                );
            }
        }

        let rel_to_stage = path
            .strip_prefix(stage_root)
            .with_context(|| {
                format!(
                    "Path {} is not inside {}",
                    path.display(),
                    stage_root.display()
                )
            })?
            .to_str()
            .with_context(|| format!("Non-UTF-8 path {}", path.display()))?
            .replace('\\', "/");
        let repo_rel_path = format!(
            "src/formats/dcdata/data-src/{}/{rel_to_stage}",
            stage.dir_name()
        );
        let raw_bytes = std::fs::read(&path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let source =
            String::from_utf8(raw_bytes.clone()).with_context(|| {
                format!("StageL file {repo_rel_path} is not valid UTF-8")
            })?;
        out.push(DiscoveredStagelFile {
            stage,
            disk_path: path,
            repo_rel_path,
            psr4_rel_path: rel_to_stage,
            raw_bytes,
            source,
        });
    }
    Ok(())
}

/// Discovers all PSR-4 StageL 3 / StageR 3 namespace files under
/// subdirectories of `data_src_dir/stage_1_impls/`,
/// `data_src_dir/stage_2_impls/`, and `data_src_dir/impls/`.
pub fn discover_stagel_namespace_files(
    data_src_dir: &Path,
) -> Result<Vec<DiscoveredStagelFile>> {
    let mut files = Vec::new();
    for stage in ImplStage::NAMESPACE_STAGES {
        let stage_root = data_src_dir.join(stage.dir_name());
        if !stage_root.exists() {
            continue;
        }
        let mut entries: Vec<_> = std::fs::read_dir(&stage_root)
            .with_context(|| {
                format!("Failed to read {}", stage_root.display())
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        entries.sort_by_key(std::fs::DirEntry::file_name);
        for entry in entries {
            let path = entry.path();
            let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if !name.starts_with('.') && path.is_dir() {
                collect_subdir_files_recursive(
                    stage,
                    &stage_root,
                    &path,
                    &mut files,
                )?;
            }
        }
    }
    Ok(files)
}

type CompiledArtifactsList =
    std::sync::Arc<[std::sync::Arc<[std::sync::Arc<[u8]>]>]>;

#[derive(Default)]
struct StagelWorkspaceMemo {
    validated_ok: HashSet<String>,
    unassigned: HashMap<(String, bool), Vec<UnassignedDeclSite>>,
    compiled_artifacts: HashMap<String, CompiledArtifactsList>,
}

fn stagel_workspace_memo() -> &'static std::sync::Mutex<StagelWorkspaceMemo> {
    static MEMO: std::sync::OnceLock<std::sync::Mutex<StagelWorkspaceMemo>> =
        std::sync::OnceLock::new();
    MEMO.get_or_init(|| std::sync::Mutex::new(StagelWorkspaceMemo::default()))
}

fn compute_stagel_files_cache_key(
    files: &[DiscoveredStagelFile],
) -> Result<String> {
    let mut buf = Vec::with_capacity(files.len().saturating_mul(128));
    let count_u64 =
        u64::try_from(files.len()).context("StageL file count exceeds u64")?;
    buf.extend_from_slice(&count_u64.to_le_bytes());
    for f in files {
        buf.extend_from_slice(f.stage.dir_name().as_bytes());
        buf.push(0);
        buf.extend_from_slice(f.psr4_rel_path.as_bytes());
        buf.push(0);
        buf.extend_from_slice(f.repo_rel_path.as_bytes());
        buf.push(0);
        let file_sha = crate::graph_ledger::sha256_bytes_hex(&f.raw_bytes);
        buf.extend_from_slice(file_sha.as_bytes());
        buf.push(b'\n');
    }
    Ok(crate::graph_ledger::sha256_bytes_hex(&buf))
}

struct StagelFileShard {
    included_files: Vec<usize>,
    target_files: HashSet<usize>,
    target_ns_keys: HashSet<String>,
}

fn validate_psr4_file_headers(
    files: &[DiscoveredStagelFile],
) -> Result<Vec<String>> {
    let mut seen_stage_ns: HashMap<(ImplStage, String), usize> =
        HashMap::with_capacity(files.len());
    let mut expected_namespaces = Vec::with_capacity(files.len());

    for (file_idx, f) in files.iter().enumerate() {
        if f.stage == ImplStage::Stage1 {
            ensure!(
                f.psr4_rel_path.ends_with(".sl3"),
                "Stage 1 module '{}' must be a StageL 3 .sl3 file",
                f.repo_rel_path
            );
        }
        let expected_ns = f
            .psr4_rel_path
            .strip_suffix(".generated.sl3")
            .or_else(|| f.psr4_rel_path.strip_suffix(".generated.sr3"))
            .or_else(|| f.psr4_rel_path.strip_suffix(".sl3"))
            .or_else(|| f.psr4_rel_path.strip_suffix(".sr3"))
            .with_context(|| {
                format!(
                    "Expected .sl3 or .sr3 suffix on '{}'",
                    f.repo_rel_path
                )
            })?
            .to_owned();
        if let Some(prev_idx) =
            seen_stage_ns.insert((f.stage, expected_ns.clone()), file_idx)
        {
            let prev_path = &files
                .get(prev_idx)
                .context(
                    "Missing previous file metadata for duplicate namespace",
                )?
                .repo_rel_path;
            bail!(
                "Duplicate namespace '{expected_ns}' within stage '{}' ({} and {})",
                f.stage.dir_name(),
                prev_path,
                f.repo_rel_path
            );
        }
        let has_ns_header = f.source.lines().any(|line| {
            let trimmed = line.trim_start();
            trimmed.starts_with("ns ") || trimmed.starts_with("ns\r")
        });
        ensure!(
            has_ns_header,
            "StageL file '{}' in namespace subdirectory must declare 'ns <path>.'",
            f.repo_rel_path
        );
        expected_namespaces.push(expected_ns);
    }
    Ok(expected_namespaces)
}

fn scan_stagel_files_parallel(
    files: &[DiscoveredStagelFile],
) -> Result<Vec<std::sync::Arc<ScannedTokenModule>>> {
    let scanned_res = parallel_map_slice(
        files,
        |f| -> Result<std::sync::Arc<ScannedTokenModule>> {
            let dialect =
                dialect_for_path(Some(f.repo_rel_path.as_str()), false);
            parse_and_scan_source_cached_with_dialect(&f.source, dialect)
        },
    )?;
    let mut scanned = Vec::with_capacity(scanned_res.len());
    for res in scanned_res {
        scanned.push(res?);
    }
    Ok(scanned)
}

/// Builds dependency-closed compilation/scan shards for `files` so independent
/// namespaces compile/validate concurrently across worker threads while preserving
/// cross-stage overlays, Stage 1 carrier bridging, and duplicate-`: @dc` detection.
/// Returns `Ok(None)` when cross-file duplicate `: @dc` definitions exist (forcing
/// a single-shard bridge call so the bridge emits its verbatim diagnostic).
fn build_stagel_file_shards(
    files: &[DiscoveredStagelFile],
    scanned: &[std::sync::Arc<ScannedTokenModule>],
) -> Result<Option<Vec<StagelFileShard>>> {
    let mut dc_owner: HashMap<DcChar, usize> = HashMap::new();
    let mut ns_strata: HashMap<String, Vec<usize>> = HashMap::new();

    for (idx, (f, sc)) in files.iter().zip(scanned.iter()).enumerate() {
        let Some(ref segs) = sc.namespace else {
            return Ok(None);
        };
        let ns_key = segs.join("/");
        if super::super::stagel3::validator::verify_psr4_path(
            &f.repo_rel_path,
            &ns_key,
        )
        .is_err()
        {
            return Ok(None);
        }
        ns_strata.entry(ns_key).or_default().push(idx);
        for &dc in &sc.defined_dcs {
            if dc_owner.insert(dc, idx).is_some() {
                // Fall back to single unsharded call so bridge reports exact duplicate-Dc message.
                return Ok(None);
            }
        }
    }

    for strata in ns_strata.values_mut() {
        let mut keyed = Vec::with_capacity(strata.len());
        for &i in strata.iter() {
            let f = files
                .get(i)
                .context("Stratum file index out of bounds")?;
            let sc_item = scanned
                .get(i)
                .context("Stratum scanned module index out of bounds")?;
            let stage_rank = match f.stage {
                ImplStage::Stage0 => 0u8,
                ImplStage::Stage1 => 1,
                ImplStage::Stage2 => 2,
                ImplStage::Impls => 3,
            };
            keyed.push(((stage_rank, u8::from(sc_item.is_stager), i), i));
        }
        keyed.sort_by_key(|&(key, _)| key);
        strata.clear();
        strata.extend(keyed.into_iter().map(|(_, i)| i));
    }

    let mut labels = Vec::with_capacity(files.len());
    let mut deps = Vec::with_capacity(files.len());
    for (idx, (f, sc)) in files.iter().zip(scanned.iter()).enumerate() {
        let ns_key = sc
            .namespace
            .as_ref()
            .context("Verified namespace present during stratum discovery")?
            .join("/");
        labels.push(format!("{} ({ns_key})", f.repo_rel_path));
        let cur_rank = match f.stage {
            ImplStage::Stage0 => 0u8,
            ImplStage::Stage1 => 1,
            ImplStage::Stage2 => 2,
            ImplStage::Impls => 3,
        };
        let mut d = Vec::new();
        if let Some(strata) = ns_strata.get(&ns_key)
            && let Some(pos) = strata.iter().position(|&s| s == idx)
            && pos > 0
            && let Some(&prev) = strata.get(pos.saturating_sub(1))
        {
            d.push(prev);
        }
        for u in &sc.uses {
            let u_key = u.join("/");
            let Some(cand) = ns_strata.get(&u_key) else {
                // Unknown namespace import: let bridge report verbatim diagnostic.
                return Ok(None);
            };
            let self_pos = if ns_key == u_key {
                cand.iter().position(|&s| s == idx)
            } else {
                None
            };
            let has_sl3 = cand
                .iter()
                .any(|&ci| scanned.get(ci).is_some_and(|s| !s.is_stager));
            for (pos, &dep_i) in cand.iter().enumerate() {
                if let Some(sp) = self_pos
                    && pos >= sp
                {
                    continue;
                }
                let df = files
                    .get(dep_i)
                    .context("Stratum dependency file index out of bounds")?;
                let dep_rank = match df.stage {
                    ImplStage::Stage0 => 0u8,
                    ImplStage::Stage1 => 1,
                    ImplStage::Stage2 => 2,
                    ImplStage::Impls => 3,
                };
                if dep_rank > cur_rank {
                    continue;
                }
                let dep_sr = scanned.get(dep_i).is_some_and(|s| s.is_stager);
                if !sc.is_stager && has_sl3 && dep_sr {
                    continue;
                }
                if dep_i != idx && !d.contains(&dep_i) {
                    d.push(dep_i);
                }
            }
        }
        for &r_dc in &sc.referenced_dcs {
            if let Some(&owner_i) = dc_owner.get(&r_dc)
                && owner_i != idx
                && !d.contains(&owner_i)
            {
                d.push(owner_i);
            }
        }
        deps.push(d);
    }

    let order = topo_sort_dag(&labels, &deps)?;

    // Always seed small Stage 1 carrier-type stdlib files (`assert`, `bytes`, `u128`, `i128`,
    // `bigint`, `rat`, `dc_val`, `dcs`) onto each shard's dependency traversal stack so StageR
    // carrier bridging is present in every shard (along with their own transitive dependencies).
    let mut base_stage1_indices = Vec::new();
    for (idx, f) in files.iter().enumerate() {
        if f.stage == ImplStage::Stage1
            && matches!(
                f.psr4_rel_path.as_str(),
                "std/assert.sl3"
                    | "std/bytes.sl3"
                    | "std/map.sl3"
                    | "std/u128.sl3"
                    | "std/i128.sl3"
                    | "std/bigint.sl3"
                    | "std/rat.sl3"
                    | "std/dc_val.sl3"
                    | "std/dcs.sl3"
            )
        {
            base_stage1_indices.push(idx);
        }
    }

    let compute_closure = |seed_files: &[usize]| -> HashSet<usize> {
        let mut closure = HashSet::new();
        let mut stack: Vec<usize> =
            Vec::with_capacity(seed_files.len().saturating_add(base_stage1_indices.len()));
        stack.extend_from_slice(&base_stage1_indices);
        stack.extend_from_slice(seed_files);
        while let Some(cur) = stack.pop() {
            if closure.insert(cur) {
                if let Some(ds) = deps.get(cur) {
                    for &d in ds {
                        if !closure.contains(&d) {
                            stack.push(d);
                        }
                    }
                }
                if let Some(sc) = scanned.get(cur)
                    && let Some(ref segs) = sc.namespace
                    && let Some(strata) = ns_strata.get(&segs.join("/"))
                {
                    for &sib in strata {
                        if !closure.contains(&sib) {
                            stack.push(sib);
                        }
                    }
                }
            }
        }
        closure
    };

    struct PendingShard {
        target_ns_keys: HashSet<String>,
        target_files: Vec<usize>,
        closure: HashSet<usize>,
    }

    let mut pending_shards: Vec<PendingShard> = Vec::new();
    let mut visited_ns: HashSet<String> = HashSet::new();
    for &ord_idx in &order {
        let Some(sc) = scanned.get(ord_idx) else {
            continue;
        };
        let Some(ref segs) = sc.namespace else {
            continue;
        };
        let ns_key = segs.join("/");
        if !visited_ns.insert(ns_key.clone()) {
            continue;
        }
        let Some(strata) = ns_strata.get(&ns_key) else {
            continue;
        };
        let closure = compute_closure(strata);
        let mut target_ns_keys = HashSet::new();
        target_ns_keys.insert(ns_key);
        pending_shards.push(PendingShard {
            target_ns_keys,
            target_files: strata.clone(),
            closure,
        });
    }

    // Greedily merge shards whose non-Stage-1-stdlib dependency closures share > 96 KiB
    // (or tiny shards whose combined non-stdlib size is <= 40 KiB) so deep chains like
    // `std/formats/stager/*` never re-compile heavy shared foundation modules repeatedly,
    // while independent subtrees (`stager3_to_stagel3.sl3`, Stage 1 parsers, `em3/*`, etc.)
    // execute concurrently across CPU cores.
    const NON_STDLIB_OVERLAP_MERGE_BYTES: usize = 98_304;
    const SMALL_NON_STDLIB_UNION_BYTES: usize = 40_960;

    let is_shared_stage1_stdlib = |fi: usize| -> bool {
        files.get(fi).is_some_and(|fm| {
            fm.stage == ImplStage::Stage1
                && !fm.psr4_rel_path.starts_with("std/formats/")
                && !fm.psr4_rel_path.ends_with("stager3_to_stagel3.sl3")
        })
    };
    let non_stdlib_byte_size = |set: &HashSet<usize>| -> usize {
        let mut total = 0usize;
        for &fi in set {
            if !is_shared_stage1_stdlib(fi)
                && let Some(fm) = files.get(fi)
            {
                total = total.saturating_add(fm.source.len());
            }
        }
        total
    };

    loop {
        let mut best_pair: Option<(usize, usize, usize)> = None;
        for i in 0..pending_shards.len() {
            for j in i.saturating_add(1)..pending_shards.len() {
                let (Some(sa), Some(sb)) =
                    (pending_shards.get(i), pending_shards.get(j))
                else {
                    continue;
                };
                let mut non_stdlib_overlap = 0usize;
                for &fi in &sa.closure {
                    if !is_shared_stage1_stdlib(fi)
                        && sb.closure.contains(&fi)
                        && let Some(fm) = files.get(fi)
                    {
                        non_stdlib_overlap =
                            non_stdlib_overlap.saturating_add(fm.source.len());
                    }
                }
                let non_stdlib_union = non_stdlib_byte_size(&sa.closure)
                    .saturating_add(non_stdlib_byte_size(&sb.closure))
                    .saturating_sub(non_stdlib_overlap);
                if non_stdlib_overlap > NON_STDLIB_OVERLAP_MERGE_BYTES
                    || non_stdlib_union <= SMALL_NON_STDLIB_UNION_BYTES
                {
                    let should_take = match best_pair {
                        None => true,
                        Some((_, _, best_ov)) => non_stdlib_overlap > best_ov,
                    };
                    if should_take {
                        best_pair = Some((i, j, non_stdlib_overlap));
                    }
                }
            }
        }
        let Some((i, j, _)) = best_pair else {
            break;
        };
        let sb = pending_shards.remove(j);
        if let Some(sa) = pending_shards.get_mut(i) {
            sa.target_ns_keys.extend(sb.target_ns_keys);
            sa.target_files.extend(sb.target_files);
            sa.closure.extend(sb.closure);
        }
    }

    let mut shards = Vec::with_capacity(pending_shards.len());
    for ps in pending_shards {
        let target_files: HashSet<usize> =
            ps.target_files.into_iter().collect();
        let mut included_files: Vec<usize> = ps.closure.into_iter().collect();
        included_files.sort_unstable();
        shards.push(StagelFileShard {
            included_files,
            target_files,
            target_ns_keys: ps.target_ns_keys,
        });
    }

    Ok(Some(shards))
}

fn compile_artifacts_via_bridge(
    files: &[DiscoveredStagelFile],
) -> Result<CompiledArtifactsList> {
    let cache_key = compute_stagel_files_cache_key(files)?;
    if let Ok(guard) = stagel_workspace_memo().lock()
        && let Some(cached) = guard.compiled_artifacts.get(&cache_key)
    {
        return Ok(std::sync::Arc::clone(cached));
    }

    let built: CompiledArtifactsList = if files.len() <= 4 {
        let raw_files: Vec<(std::sync::Arc<[u8]>, std::sync::Arc<[u8]>)> =
            files
                .iter()
                .map(|f| {
                    (
                        std::sync::Arc::from(f.repo_rel_path.as_bytes()),
                        std::sync::Arc::from(f.source.as_bytes()),
                    )
                })
                .collect();
        let (ok, res, err_utf8) =
            stager_host_bridge::compile_artifacts(&raw_files);
        if !ok {
            bail!("{}", String::from_utf8_lossy(&err_utf8));
        }
        res
    } else {
        let scanned = scan_stagel_files_parallel(files)?;
        if let Some(shards) = build_stagel_file_shards(files, &scanned)? {
            let shard_outputs = parallel_map_slice(
                &shards,
                |shard| -> Result<Vec<std::sync::Arc<[std::sync::Arc<[u8]>]>>> {
                    let mut shard_raw =
                        Vec::with_capacity(shard.included_files.len());
                    for &fidx in &shard.included_files {
                        let f = files
                            .get(fidx)
                            .context("Shard file index out of bounds")?;
                        shard_raw.push((
                            std::sync::Arc::from(f.repo_rel_path.as_bytes()),
                            std::sync::Arc::from(f.source.as_bytes()),
                        ));
                    }
                    let (ok, arts, err_utf8) =
                        stager_host_bridge::compile_artifacts(&shard_raw);
                    if !ok {
                        bail!("{}", String::from_utf8_lossy(&err_utf8));
                    }
                    let mut kept = Vec::new();
                    for art in arts.iter() {
                        let ns_bytes = art
                            .get(1)
                            .context("Missing slot 1 (nsKey) in artifact")?
                            .as_ref();
                        let ns_str = std::str::from_utf8(ns_bytes)
                            .context("Non-UTF-8 nsKey in compiled artifact")?;
                        if shard.target_ns_keys.contains(ns_str) {
                            kept.push(std::sync::Arc::clone(art));
                        }
                    }
                    Ok(kept)
                },
            )?;
            let mut combined = Vec::new();
            let mut seen_subjects: HashMap<DcShorthand, String> = HashMap::new();
            for shard_res in shard_outputs {
                for art in shard_res? {
                    let subj_shs = decode_dctf_to_shorthands(
                        art.first().context("Missing slot 0")?.as_ref(),
                    )?;
                    let subj_sh =
                        *subj_shs.first().context("Empty subject Dc slot")?;
                    let label = String::from_utf8(
                        art.get(4).context("Missing slot 4")?.to_vec(),
                    )?;
                    if let Some(prev_label) =
                        seen_subjects.insert(subj_sh, label.clone())
                    {
                        bail!(
                            "Duplicate StageL Dc identity '{subj_sh}' shared by {prev_label} and {label}"
                        );
                    }
                    combined.push(art);
                }
            }
            std::sync::Arc::from(combined)
        } else {
            let raw_files: Vec<(std::sync::Arc<[u8]>, std::sync::Arc<[u8]>)> =
                files
                    .iter()
                    .map(|f| {
                        (
                            std::sync::Arc::from(f.repo_rel_path.as_bytes()),
                            std::sync::Arc::from(f.source.as_bytes()),
                        )
                    })
                    .collect();
            let (ok, res, err_utf8) =
                stager_host_bridge::compile_artifacts(&raw_files);
            if !ok {
                bail!("{}", String::from_utf8_lossy(&err_utf8));
            }
            res
        }
    };

    if let Ok(mut guard) = stagel_workspace_memo().lock() {
        if guard.compiled_artifacts.len() >= 2 {
            guard.compiled_artifacts.clear();
        }
        guard
            .compiled_artifacts
            .insert(cache_key.clone(), std::sync::Arc::clone(&built));
        if guard.unassigned.len() >= 8 {
            guard.unassigned.clear();
        }
        guard
            .unassigned
            .insert((cache_key.clone(), false), Vec::new());
        guard.unassigned.insert((cache_key, true), Vec::new());
    }
    Ok(built)
}

fn parse_validate_and_test_stagel_files(
    files: &[DiscoveredStagelFile],
) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }

    let cache_key = compute_stagel_files_cache_key(files)?;
    if let Ok(guard) = stagel_workspace_memo().lock()
        && guard.validated_ok.contains(&cache_key)
    {
        return Ok(());
    }

    let _ = validate_psr4_file_headers(files)?;
    let scanned = scan_stagel_files_parallel(files)?;
    let any_unassigned = scanned.iter().any(|sc| sc.has_unassigned_decl);

    let inputs: Vec<ModuleInput<'_>> = files
        .iter()
        .map(|f| ModuleInput {
            source: f.source.as_str(),
            source_path: Some(f.repo_rel_path.as_str()),
        })
        .collect();

    let report = if !any_unassigned && files.len() > 4 {
        // Compile & validate all workspace modules + `: @dc` directives across parallel
        // low-overlap macro-shards first (populating `StagelWorkspaceMemo` without oversubscribing
        // CPU cores), then run parallel lowering and parallel VM tests across all cores.
        let _ = compile_artifacts_via_bridge(files)?;
        run_prevalidated_stager_or_mixed_workspace_inline_tests(
            &inputs,
            false,
            EvalConfig::default(),
        )
        .context("Inline contract test or validation failed in staged StageL/StageR library")?
    } else {
        run_stager_or_mixed_workspace_inline_tests(
            &inputs,
            false,
            EvalConfig::default(),
        )
        .context("Inline contract test or validation failed in staged StageL/StageR library")?
    };
    report.ensure_all_passed()?;
    if let Ok(mut guard) = stagel_workspace_memo().lock() {
        if guard.validated_ok.len() >= 8 {
            guard.validated_ok.clear();
        }
        guard.validated_ok.insert(cache_key);
    }
    Ok(())
}

#[derive(Debug, Clone)]
struct UnassignedDeclSite {
    file_idx: usize,
    one_based_line: usize,
    class_spec: ValueSpec,
    label: String,
}

fn scan_unassigned_via_bridge(
    files: &[DiscoveredStagelFile],
    only_structs: bool,
) -> Result<Vec<UnassignedDeclSite>> {
    let cache_key = compute_stagel_files_cache_key(files)?;
    if let Ok(guard) = stagel_workspace_memo().lock()
        && let Some(cached) =
            guard.unassigned.get(&(cache_key.clone(), only_structs))
    {
        return Ok(cached.clone());
    }

    let mut out = if files.len() > 4
        && let Ok(scanned) = scan_stagel_files_parallel(files)
        && let Ok(Some(shards)) = build_stagel_file_shards(files, &scanned)
    {
        let shard_sites = parallel_map_slice(
            &shards,
            |shard| -> Result<Vec<UnassignedDeclSite>> {
                let mut shard_raw =
                    Vec::with_capacity(shard.included_files.len());
                for &fidx in &shard.included_files {
                    let f = files
                        .get(fidx)
                        .context("Shard file index out of bounds")?;
                    shard_raw.push((
                        std::sync::Arc::from(f.repo_rel_path.as_bytes()),
                        std::sync::Arc::from(f.source.as_bytes()),
                    ));
                }
                let (ok, unassigned, err_utf8) =
                    stager_host_bridge::scan_unassigned(
                        &shard_raw,
                        only_structs,
                    );
                if !ok {
                    bail!("{}", String::from_utf8_lossy(&err_utf8));
                }
                let mut local_out = Vec::new();
                for (local_fidx_u64, line_u64, class_dctf, label_utf8) in
                    unassigned.iter()
                {
                    let local_fidx = usize::try_from(*local_fidx_u64)
                        .context("Local file index exceeds usize")?;
                    let orig_fidx = *shard
                        .included_files
                        .get(local_fidx)
                        .context("Shard local file index out of bounds")?;
                    if !shard.target_files.contains(&orig_fidx) {
                        continue;
                    }
                    let one_based_line = usize::try_from(*line_u64)
                        .context("Line number exceeds usize")?;
                    let class_shs = decode_dctf_to_shorthands(class_dctf)?;
                    let class_spec = class_value_spec_from_shorthands(class_shs)?;
                    let label = String::from_utf8(label_utf8.to_vec())?;
                    local_out.push(UnassignedDeclSite {
                        file_idx: orig_fidx,
                        one_based_line,
                        class_spec,
                        label,
                    });
                }
                Ok(local_out)
            },
        )?;
        let mut merged = Vec::new();
        for res in shard_sites {
            merged.extend(res?);
        }
        merged.sort_by(|a, b| {
            a.file_idx
                .cmp(&b.file_idx)
                .then_with(|| a.one_based_line.cmp(&b.one_based_line))
        });
        merged
    } else {
        let raw_files: Vec<(std::sync::Arc<[u8]>, std::sync::Arc<[u8]>)> =
            files
                .iter()
                .map(|f| {
                    (
                        std::sync::Arc::from(f.repo_rel_path.as_bytes()),
                        std::sync::Arc::from(f.source.as_bytes()),
                    )
                })
                .collect();
        let (ok, unassigned, err_utf8) =
            stager_host_bridge::scan_unassigned(&raw_files, only_structs);
        if !ok {
            bail!("{}", String::from_utf8_lossy(&err_utf8));
        }
        let mut single_out = Vec::with_capacity(unassigned.len());
        for (fidx_u64, line_u64, class_dctf, label_utf8) in unassigned.iter() {
            let file_idx = usize::try_from(*fidx_u64)
                .context("File index exceeds usize")?;
            let one_based_line = usize::try_from(*line_u64)
                .context("Line number exceeds usize")?;
            let class_shs = decode_dctf_to_shorthands(class_dctf)?;
            let class_spec = class_value_spec_from_shorthands(class_shs)?;
            let label = String::from_utf8(label_utf8.to_vec())?;
            single_out.push(UnassignedDeclSite {
                file_idx,
                one_based_line,
                class_spec,
                label,
            });
        }
        single_out
    };
    if let Ok(mut guard) = stagel_workspace_memo().lock() {
        if guard.unassigned.len() >= 8 {
            guard.unassigned.clear();
        }
        guard
            .unassigned
            .insert((cache_key.clone(), only_structs), out.clone());
        if !only_structs && out.is_empty() {
            guard.unassigned.insert((cache_key, true), Vec::new());
        }
    }
    let _ = &mut out;
    Ok(out)
}

fn insert_dc_directives_into_source(
    original: &str,
    insertions_one_based_line_to_id: &BTreeMap<usize, u128>,
) -> Result<String> {
    if insertions_one_based_line_to_id.is_empty() {
        return Ok(original.to_owned());
    }
    let mut ins_vec = Vec::with_capacity(insertions_one_based_line_to_id.len());
    for (&ln, &eid) in insertions_one_based_line_to_id {
        let ln_u64 = u64::try_from(ln).context("Line number exceeds u64")?;
        ins_vec.push((ln_u64, std::sync::Arc::from(eid.to_string().into_bytes())));
    }
    let (ok, upd_bytes) = stager_host_bridge::insert_dc_directives(
        original.as_bytes(),
        &ins_vec,
    );
    if !ok {
        bail!("{}", String::from_utf8_lossy(&upd_bytes));
    }
    String::from_utf8(upd_bytes.to_vec())
        .context("Updated source after ': @dc' insertion is not valid UTF-8")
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


    fn priv_dc_str(s: &str) -> &str {
        s
    }

    #[crate::ctb_test]
    fn test_parallel_sharded_compile_artifacts_matches_unsharded() -> Result<()> {
        let mk_file = |stage: ImplStage, rel: &str, src: &str| DiscoveredStagelFile {
            stage,
            disk_path: PathBuf::from(format!(
                "src/formats/dcdata/data-src/{}/{rel}",
                stage.dir_name()
            )),
            repo_rel_path: format!(
                "src/formats/dcdata/data-src/{}/{rel}",
                stage.dir_name()
            ),
            psr4_rel_path: rel.to_string(),
            raw_bytes: src.as_bytes().to_vec(),
            source: src.to_string(),
        };
        // Pad comments > 40 KiB on two independent subtrees so the non-stdlib overlap
        // merger keeps multiple parallel shards instead of merging tiny test files.
        let big_comment = format!(": {}\n", "x".repeat(45_000));
        let files = vec![
            mk_file(
                ImplStage::Stage1,
                "demo/base.sl3",
                "ns demo/base.\n: @dc l8590900001\npub struct pair: u32 u32.\n: @dc l8590900002\npub v/u32/inc u32/x\n    add /x u32:1.\n",
            ),
            mk_file(
                ImplStage::Stage2,
                "demo/base.sr3",
                &format!(
                    "{big_comment}ns demo/base.\nuse demo/base: inc }}.\n: @dc l8590900003\npub v/u32/inc2 u32/x\n    inc inc /x.\n"
                ),
            ),
            mk_file(
                ImplStage::Impls,
                "demo/brancha.sr3",
                &format!(
                    "{big_comment}ns demo/brancha.\nuse demo/base: inc2 }}.\n: @dc l8590900004\npub v/u32/runA u32/v\n    inc2 /v.\n"
                ),
            ),
            mk_file(
                ImplStage::Impls,
                "demo/branchb.sr3",
                &format!(
                    "{big_comment}ns demo/branchb.\nuse demo/base: inc }}.\n: @dc l8590900005\npub v/u32/runB u32/v\n    inc /v.\n"
                ),
            ),
            mk_file(
                ImplStage::Impls,
                "demo/indepc.sr3",
                &format!(
                    "{big_comment}ns demo/indepc.\n: @dc l8590900006\npub v/u64/doubleC u64/n\n    wrapAdd /n /n.\n"
                ),
            ),
            mk_file(
                ImplStage::Impls,
                "demo/indepd.sr3",
                &format!(
                    "{big_comment}ns demo/indepd.\nuse demo/indepc: doubleC }}.\n: @dc l8590900007\npub v/u64/quadD u64/n\n    doubleC doubleC /n.\n"
                ),
            ),
        ];

        let scanned = scan_stagel_files_parallel(&files)?;
        let built_shards = build_stagel_file_shards(&files, &scanned)?
            .context("Expected parallel shards for multi-branch workspace")?;
        assert!(
            built_shards.len() >= 2,
            "Expected >= 2 parallel shards, got {}",
            built_shards.len()
        );

        if let Ok(mut guard) = stagel_workspace_memo().lock() {
            guard.compiled_artifacts.clear();
        }
        let sharded = compile_artifacts_via_bridge(&files)?;

        let raw_files: Vec<(std::sync::Arc<[u8]>, std::sync::Arc<[u8]>)> =
            files
                .iter()
                .map(|f| {
                    (
                        std::sync::Arc::from(f.repo_rel_path.as_bytes()),
                        std::sync::Arc::from(f.source.as_bytes()),
                    )
                })
                .collect();
        let (ok, unsharded, err_utf8) =
            stager_host_bridge::compile_artifacts(&raw_files);
        ensure!(ok, "{}", String::from_utf8_lossy(&err_utf8));

        assert_eq!(sharded.len(), unsharded.len());

        let mut sharded_by_subj: BTreeMap<Vec<u8>, Vec<Vec<u8>>> =
            BTreeMap::new();
        for art in sharded.iter() {
            let slots: Vec<Vec<u8>> =
                art.iter().map(|s| s.as_ref().to_vec()).collect();
            sharded_by_subj.insert(slots[0].clone(), slots);
        }
        let mut unsharded_by_subj: BTreeMap<Vec<u8>, Vec<Vec<u8>>> =
            BTreeMap::new();
        for art in unsharded.iter() {
            let slots: Vec<Vec<u8>> =
                art.iter().map(|s| s.as_ref().to_vec()).collect();
            unsharded_by_subj.insert(slots[0].clone(), slots);
        }
        assert_eq!(
            sharded_by_subj, unsharded_by_subj,
            "Parallel sharded compile_artifacts must produce byte-for-byte identical 11-slot artifacts for every declaration"
        );
        Ok(())
    }
}
