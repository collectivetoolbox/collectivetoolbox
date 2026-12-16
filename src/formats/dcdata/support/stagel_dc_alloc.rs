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
    DC_IN_CONTEXT_OF, DC_IS_ASSOCIATED_WITH, DC_PROGRAMMATIC_IDENTIFIER,
    DC_ROUTINE_TEST_SUITE, DC_SEMANTIC_DECOMPOSITION, DC_TYPE_ROUTINE, DcChar,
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
    ScannedTokenModule, is_stager_path, parse_and_scan_source_cached,
    run_prevalidated_stager_or_mixed_workspace_inline_tests,
    run_stager_or_mixed_workspace_inline_tests, topo_sort_dag,
    validate_stager_or_mixed_workspace,
};
use crate::stagel3::validator::ModuleInput;
pub use crate::wat::ImplStage;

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
            ImplStage::Stage2 | ImplStage::Impls => {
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
                format!("Expected .sl3 or .sr3 suffix on '{}'", f.repo_rel_path)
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
            let is_sr = is_stager_path(Some(f.repo_rel_path.as_str()), false);
            parse_and_scan_source_cached(&f.source, is_sr)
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
        if f.psr4_rel_path.ends_with(".sr3") {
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
            let second_fmt = if f.psr4_rel_path.ends_with(".sr3") {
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

fn decode_dctf_to_shorthands(bytes: &[u8]) -> Result<Vec<DcShorthand>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let tail = bytes.get(pos..).context("DcTF slice out of bounds")?;
        let (cp, used) = crate::dctf::decode_dctf_buf(tail)
            .with_context(|| format!("Invalid DcTF at byte {pos}"))?;
        out.push(DcShorthand::from_global_id(cp));
        pos = pos.checked_add(used).context("DcTF offset overflow")?;
    }
    Ok(out)
}

fn format_type_shorthands_at(
    toks: &[DcShorthand],
    pos: usize,
) -> Result<(String, usize)> {
    let cur = *toks.get(pos).context("Unexpected end of type Token Dcs")?;
    let next = pos.checked_add(1).context("Type index overflow")?;
    match cur {
        DcShorthand::Format(1424) => Ok((String::from("b"), next)),
        DcShorthand::Format(203) => Ok((String::from("u8"), next)),
        DcShorthand::Format(208) => Ok((String::from("i32"), next)),
        DcShorthand::Format(207) => Ok((String::from("u32"), next)),
        DcShorthand::Format(210) => Ok((String::from("i64"), next)),
        DcShorthand::Format(209) => Ok((String::from("u64"), next)),
        DcShorthand::Format(212) => Ok((String::from("i128"), next)),
        DcShorthand::Format(211) => Ok((String::from("u128"), next)),
        DcShorthand::Format(199) => Ok((String::from("int"), next)),
        DcShorthand::Format(345) => Ok((String::from("rat"), next)),
        DcShorthand::Format(484) => Ok((String::from("s"), next)),
        DcShorthand::Format(1425) => Ok((String::from("void"), next)),
        DcShorthand::Format(1426) => Ok((String::from("never"), next)),
        DcShorthand::Short(640) => Ok((String::from("dc"), next)),
        DcShorthand::Short(264) => Ok((String::from("dcs"), next)),
        DcShorthand::Short(2676) => Ok((String::from("error"), next)),
        DcShorthand::Short(2677) => Ok((String::from("view"), next)),
        DcShorthand::Short(2678) => Ok((String::from("cursor"), next)),
        DcShorthand::Short(2576) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("l/{inner}"), p2))
        }
        DcShorthand::Short(2577) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("buf/{inner}"), p2))
        }
        DcShorthand::Short(2674) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("option/{inner}"), p2))
        }
        DcShorthand::Short(2675) => {
            let (inner, p2) = format_type_shorthands_at(toks, next)?;
            Ok((format!("result/{inner}"), p2))
        }
        DcShorthand::Short(2673 | 2679) => {
            let target = *toks
                .get(next)
                .context("Missing target Dc after struct/nominal type tag")?;
            let p2 = next.checked_add(1).context("Type index overflow")?;
            Ok((format!("dc/{target}"), p2))
        }
        DcShorthand::Short(2672) => {
            // `2672 310 262 275 263 [t0 (312 ti)*] 311`
            let mut cur_p = pos.checked_add(5).context("Tuple header overflow")?;
            let mut elems = Vec::new();
            while let Some(&t) = toks.get(cur_p) {
                if t == DcShorthand::Short(311) {
                    let end_p = cur_p.checked_add(1).context("Tuple end overflow")?;
                    if elems.is_empty() {
                        return Ok((String::from("tup: }"), end_p));
                    }
                    return Ok((format!("tup: {} }}", elems.join(" ")), end_p));
                }
                if !elems.is_empty() && t == DcShorthand::Short(312) {
                    cur_p = cur_p.checked_add(1).context("Tuple sep overflow")?;
                }
                let (es, next_p) = format_type_shorthands_at(toks, cur_p)?;
                elems.push(es);
                cur_p = next_p;
            }
            bail!("Unclosed tuple type Token Dc sequence")
        }
        other => bail!("Unsupported type shorthand {other} in class_tokens"),
    }
}

pub(crate) fn class_value_spec_from_shorthands(
    shorthands: Vec<DcShorthand>,
) -> Result<ValueSpec> {
    if shorthands.len() == 1
        && let Some(&only) = shorthands.first()
    {
        Ok(ValueSpec::Direct(only))
    } else {
        let (disp, _) = format_type_shorthands_at(&shorthands, 0)?;
        Ok(ValueSpec::ValueNode {
            tokens: shorthands,
            comment: format!("StageL type {disp}"),
        })
    }
}

/// Compiles `files` into `desired` by delegating to the transpiled in-graph
/// `std/formats/stager/graph::compileValidatedWorkspaceArtifacts` implementation.
pub(crate) fn compile_stagel_files_into_desired_state(
    files: &[DiscoveredStagelFile],
    desired: &mut DesiredDatasetState,
) -> Result<()> {
    compile_stagel_files_into_desired_state_with_options(files, desired, true)
}

fn compile_stagel_files_into_desired_state_with_options(
    files: &[DiscoveredStagelFile],
    desired: &mut DesiredDatasetState,
    run_inline_tests: bool,
) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }
    if run_inline_tests {
        let _workspace = parse_validate_and_test_stagel_files(files)?;
    }
    let artifacts = compile_artifacts_via_bridge(files)?;

    for art in artifacts.iter() {
        ensure!(
            art.len() == 11,
            "Expected 11-slot artifact from bridgeCompileArtifacts, found {}",
            art.len()
        );
        let subj_shs = decode_dctf_to_shorthands(
            art.first().context("Missing slot 0")?.as_ref(),
        )?;
        let subj_sh = *subj_shs.first().context("Empty subject Dc slot")?;
        let ns_key = String::from_utf8(
            art.get(1).context("Missing slot 1")?.to_vec(),
        )?;
        let fp_shorthands = decode_dctf_to_shorthands(
            art.get(2).context("Missing slot 2")?.as_ref(),
        )?;
        let ns_ctx_spec = ValueSpec::ValueNode {
            tokens: fp_shorthands,
            comment: format!("EM3 Module Path {ns_key:?}"),
        };
        let item_name = String::from_utf8(
            art.get(3).context("Missing slot 3")?.to_vec(),
        )?;
        let label = String::from_utf8(
            art.get(4).context("Missing slot 4")?.to_vec(),
        )?;
        let flags = *art
            .get(5)
            .and_then(|s| s.first())
            .context("Missing flags byte in slot 5")?;
        let is_pub = (flags & 1) != 0;
        let pub_dc_syntax = (flags & 2) != 0;
        let is_routine = (flags & 4) != 0;
        let has_doc = (flags & 8) != 0;
        let has_suite = (flags & 16) != 0;

        let class_shorthands = decode_dctf_to_shorthands(
            art.get(6).context("Missing slot 6")?.as_ref(),
        )?;
        let doc_text = String::from_utf8(
            art.get(7).context("Missing slot 7")?.to_vec(),
        )?;
        let pred_shs = decode_dctf_to_shorthands(
            art.get(8).context("Missing slot 8")?.as_ref(),
        )?;
        let decomp_pred_sh = *pred_shs.first().context("Empty decomp pred slot")?;
        let decomp_shorthands = decode_dctf_to_shorthands(
            art.get(9).context("Missing slot 9")?.as_ref(),
        )?;
        let suite_bytes = art.get(10).context("Missing slot 10")?.as_ref();

        if !pub_dc_syntax {
            let DcShorthand::Long(entity_id) = subj_sh else {
                bail!("Expected Long entity ID for {label}, found {subj_sh}");
            };
            let class_spec = class_value_spec_from_shorthands(class_shorthands)?;
            desired
                .allocated_entities
                .insert(entity_id, (class_spec, label.clone()));

            if is_pub {
                let prop_key = (subj_sh, sh(DC_PROGRAMMATIC_IDENTIFIER));
                desired.single_properties.insert(
                    prop_key,
                    (
                        make_string_value_spec(&item_name),
                        format!(
                            "{subj_sh} StageL export {item_name:?} in {ns_key}"
                        ),
                    ),
                );
                desired.single_property_contexts.insert(
                    (prop_key, ns_ctx_spec.clone()),
                    format!("In context of ({ns_key})"),
                );
            } else if is_routine {
                let prop_key = (subj_sh, sh(DC_PROGRAMMATIC_IDENTIFIER));
                desired.single_properties.insert(
                    prop_key,
                    (
                        make_string_value_spec(&item_name),
                        format!(
                            "{subj_sh} StageL private routine {item_name:?}"
                        ),
                    ),
                );
                desired.direct_statements.insert(
                    (sh(DC_IS_ASSOCIATED_WITH), subj_sh, ns_ctx_spec),
                    format!("{subj_sh} associated with module ({ns_key})"),
                );
            }

            if is_routine && has_doc {
                desired.single_properties.insert(
                    (subj_sh, sh(DC_DESCRIPTION)),
                    (
                        make_string_value_spec(&doc_text),
                        format!("{subj_sh} description ({label})"),
                    ),
                );
            }
        }

        if is_routine && has_suite {
            let suite_shorthands = decode_dctf_to_shorthands(suite_bytes)?;
            let suite_spec = ValueSpec::ValueNode {
                tokens: suite_shorthands,
                comment: format!("StageL 3 test suite {label}"),
            };
            desired.multi_properties.insert(
                (subj_sh, sh(DC_ROUTINE_TEST_SUITE), suite_spec),
                format!("{subj_sh} routine test suite ({label})"),
            );
        }

        let body_comment = if is_routine {
            format!("StageL 3 routine {label}")
        } else {
            format!("StageL 3 Token-Dc {label}")
        };
        let body_spec = ValueSpec::ValueNode {
            tokens: decomp_shorthands,
            comment: body_comment,
        };
        desired.multi_properties.insert(
            (subj_sh, decomp_pred_sh, body_spec),
            format!("{subj_sh} StageL 3 decomposition ({label})"),
        );
    }

    Ok(())
}

/// Emits standalone `@converts(<src> <dst>)` routine entities (`Dc 280 "Built-in type identifier: Routine"`)
/// and their `Dc 595 "Data format or type description"` `[Dc 302 "Type conversion" <src> <dst>]`
/// and `.WASM` / Token-Dc decompositions into `desired`.
pub(crate) fn compile_standalone_staged_impls_into_desired_state(
    staged_impls: &[crate::wat::StagedDcImpl],
    desired: &mut DesiredDatasetState,
) -> Result<()> {
    for staged in staged_impls {
        let (DcShorthand::Long(entity_id), Some((src_sh, dst_sh))) =
            (staged.target, staged.converts)
        else {
            continue;
        };
        if let Some((existing_spec, prev_label)) =
            desired.allocated_entities.get(&entity_id)
            && *existing_spec != ValueSpec::Direct(sh(DC_TYPE_ROUTINE))
        {
            bail!(
                "Entity ID l{entity_id} in {} conflicts with '{prev_label}'",
                staged.rel_path
            );
        }
        let label =
            format!("{} (@converts {src_sh} -> {dst_sh})", staged.rel_path);
        desired.allocated_entities.insert(
            entity_id,
            (ValueSpec::Direct(sh(DC_TYPE_ROUTINE)), label.clone()),
        );

        let subj_sh = DcShorthand::Long(entity_id);
        let fmt_expr = FormatExpr::Convert(
            Box::new(FormatExpr::Dc(src_sh)),
            Box::new(FormatExpr::Dc(dst_sh)),
        );
        desired.single_properties.insert(
            (subj_sh, sh(DC_DATA_FORMAT_DESCRIPTION)),
            (
                ValueSpec::FormatExprNode {
                    expr: Box::new(fmt_expr),
                    raw_comment: format!(
                        "{subj_sh} format spec {src_sh} > {dst_sh}"
                    ),
                },
                format!("Format spec ({subj_sh}: {src_sh} > {dst_sh})"),
            ),
        );

        let decomp_dc = if staged.decomp_tag == "equiv" {
            DC_CANONICAL_DECOMPOSITION
        } else {
            DC_SEMANTIC_DECOMPOSITION
        };
        let val_spec = if staged.tokens.len() == 1
            && let Some(&only) = staged.tokens.first()
        {
            ValueSpec::Direct(only)
        } else {
            ValueSpec::ValueNode {
                tokens: staged.tokens.clone(),
                comment: format!(
                    "<{}> {} ({src_sh} > {dst_sh})",
                    staged.decomp_tag, staged.rel_path
                ),
            }
        };
        if !staged.context_tokens.is_empty() {
            let ctx_spec = if staged.context_tokens.len() == 1
                && let Some(&only_ctx) = staged.context_tokens.first()
            {
                ValueSpec::Direct(only_ctx)
            } else {
                let joined: Vec<String> = staged
                    .context_tokens
                    .iter()
                    .map(ToString::to_string)
                    .collect();
                ValueSpec::ValueNode {
                    tokens: staged.context_tokens.clone(),
                    comment: format!("context {}", joined.join(" ")),
                }
            };
            desired.multi_property_contexts.insert(
                ((subj_sh, sh(decomp_dc), val_spec.clone()), ctx_spec),
                format!("{subj_sh} <{}> context", staged.decomp_tag),
            );
        }
        desired.multi_properties.insert(
            (subj_sh, sh(decomp_dc), val_spec),
            format!("{subj_sh} <{}> ({label})", staged.decomp_tag),
        );
    }
    Ok(())
}

/// Discovers `.sl3` namespace modules and standalone `@converts(...)` converter files under
/// `data_dir`, records their SHA-256 digests in `pinned_input_sha256s`, and compiles their
/// System-graph entities and decompositions into `desired`.
pub(crate) fn compile_repo_stagel_into_desired_state(
    data_dir: &Path,
    desired: &mut DesiredDatasetState,
    pinned_input_sha256s: &mut BTreeMap<String, String>,
) -> Result<()> {
    let (staged_impls, _) = crate::wat::load_staged_dc_impls(data_dir)?;
    compile_standalone_staged_impls_into_desired_state(&staged_impls, desired)?;
    let files = discover_stagel_namespace_files(data_dir)?;
    for f in &files {
        pinned_input_sha256s.insert(
            f.repo_rel_path.clone(),
            crate::graph_ledger::sha256_bytes_hex(&f.raw_bytes),
        );
    }
    compile_stagel_files_into_desired_state(&files, desired)
}

/// Convenience helper for in-memory tests: runs StageL `: @dc` allocation + full CSV/StageL
/// ledger reconciliation in memory.
pub fn reconcile_stagel_and_csv_in_memory(
    existing_nodes: Vec<LedgerNode>,
    files: &mut [DiscoveredStagelFile],
    dc_defns: &[crate::dc_def::DcDefn],
    format_defns: &[crate::dc_def::DcDefn],
    known_scripts: &BTreeSet<String>,
    named_types_bytes: Option<&[u8]>,
) -> Result<(Vec<LedgerNode>, StagelAllocStats, LedgerUpdateStats)> {
    let base_count = existing_nodes.len();
    let (after_alloc_nodes, alloc_stats) =
        assign_stagel_dc_ids_in_memory(existing_nodes, files)?;
    let alloc_appended = after_alloc_nodes.len().saturating_sub(base_count);
    let (final_nodes, mut ledger_stats) =
        crate::graph_ledger::update_ledger_in_memory_with_extra_state(
            after_alloc_nodes,
            crate::graph_ledger::NodeProvenanceMap::default(),
            dc_defns,
            format_defns,
            known_scripts,
            named_types_bytes,
            |desired| {
                compile_stagel_files_into_desired_state_with_options(
                    files, desired, false,
                )
            },
        )?;
    ledger_stats.nodes_appended =
        ledger_stats.nodes_appended.saturating_add(alloc_appended);
    Ok((final_nodes, alloc_stats, ledger_stats))
}

/// Validates Gate 4 `.WASM` System-graph boundaries and lossless StageL Token-Dc roundtrips
/// across `index`, given the set of allowed Stage 0 `.wat` targets (`stage0_targets`).
pub fn validate_system_graph_wasm_and_stagel_boundaries(
    index: &SeedGraphIndex,
    stage0_targets: &HashSet<DcShorthand>,
    source_path_label: &str,
    report: &mut ValidationReport,
) {
    let sh_begin_wasm = sh(DC_BEGIN_WASM_PROGRAM);
    let sh_in_ctx = sh(DC_IN_CONTEXT_OF);

    let mut stagel_roundtrip_by_node: BTreeMap<
        u128,
        (Vec<DcShorthand>, &[DcShorthand]),
    > = BTreeMap::new();

    for prop_dc in [
        DC_CANONICAL_DECOMPOSITION,
        DC_DECOMPOSITION,
        DC_SEMANTIC_DECOMPOSITION,
    ] {
        let prop_sh = sh(prop_dc);
        let mut keys: Vec<(DcShorthand, DcShorthand)> = index
            .multi_props_by_subj_prop
            .keys()
            .filter(|&&(_, p)| p == prop_sh)
            .copied()
            .collect();
        keys.sort_unstable();

        for (subj, _) in keys {
            for entry in index.get_multi_properties(subj, prop_sh) {
                let DcShorthand::Long(val_node_id) = entry.value else {
                    continue;
                };
                let Some(val_node) = index.get_active_node(val_node_id) else {
                    continue;
                };

                // 1. Gate 4 `.WASM` boundary check: `.WASM` (`Dc 1927` / `wasm_routine`)
                // may ONLY appear on Stage 0 `.wat` targets (never on `Long(_)` Stage 1/2
                // entities or non-Stage-0 Dcs).
                let is_wasm = val_node.tokens.first() == Some(&sh_begin_wasm)
                    || index
                        .tokens_are_wasm_helper_or_definition(&val_node.tokens);
                let is_stagel =
                    index.tokens_are_stagel_item_or_module(&val_node.tokens);
                if (is_wasm || is_stagel)
                    && matches!(subj, DcShorthand::Format(_))
                    && !index.is_transformation_format_subject(subj)
                {
                    report.add_error(
                        source_path_label,
                        None,
                        Some("Format implementation"),
                        format!(
                            "System-graph Format Dc {subj} owns an executable decomposition (l{val_node_id}), but direct implementations on formats are restricted to document transformations (.Formats:transformation)"
                        ),
                        Some(
                            "Implement non-transformation format converters as separate verbs or document transformations referencing the format",
                        ),
                    );
                }
                if is_wasm && !stage0_targets.contains(&subj) {
                    let ctxs = index.get_direct_objects(
                        sh_in_ctx,
                        DcShorthand::Long(entry.has_a_id),
                    );
                    report.add_error(
                        source_path_label,
                        None,
                        Some("WASM boundary"),
                        format!(
                            "System-graph subject {subj} (contexts: {ctxs:?}) owns a .WASM decomposition (l{val_node_id}), but .WASM in the System graph is restricted to Stage 0 stage_0_impls/*.wat targets"
                        ),
                        Some("Emit Stage 1 and Stage 2 implementations as lossless StageL/StageR Token Dcs rather than compiled .WASM"),
                    );
                }

                if is_stagel {
                    let entry_slot = stagel_roundtrip_by_node
                        .entry(val_node_id)
                        .or_insert_with(|| {
                            (Vec::new(), val_node.tokens.as_slice())
                        });
                    if !entry_slot.0.contains(&subj) {
                        entry_slot.0.push(subj);
                    }
                }
            }
        }
    }

    let stagel_roundtrip_items: Vec<(u128, Vec<DcShorthand>, &[DcShorthand])> =
        stagel_roundtrip_by_node
            .into_iter()
            .map(|(nid, (subjs, toks))| (nid, subjs, toks))
            .collect();

    // 2. StageL/StageR Token-Dc lossless roundtrip check via transpiled stager_host_bridge.
    match parallel_map_slice(
        &stagel_roundtrip_items,
        |(val_node_id, subjs, tokens)| -> Option<(Vec<DcShorthand>, u128, String)> {
            let expanded = index.expand_interned_string_nodes(tokens);
            let roundtrip_res: Result<()> = (|| {
                let mut chars = Vec::with_capacity(expanded.len());
                let mut dctf =
                    Vec::with_capacity(expanded.len().saturating_mul(4));
                for t in expanded {
                    let gid = t.to_global_id().with_context(|| {
                        format!("Invalid DcShorthand {t}")
                    })?;
                    chars.push(DcChar::from_u128(gid));
                    dctf.extend_from_slice(&crate::dctf::encode_dctf(gid));
                }
                let stripped =
                    crate::stagel3::dc_tokens::strip_comment_frames(&chars);
                if let Some(first) = stripped.first().copied() {
                    let u = first.to_u128();
                    let (ok, out) = if index.token_fills_canonical_or_equiv_role(
                        u,
                        crate::syntax::DcRole::BeginModule,
                    ) {
                        stager_host_bridge::format_module_dc_tokens(
                            &dctf, false, false,
                        )
                    } else if index.token_fills_canonical_or_equiv_role(
                        u,
                        crate::syntax::DcRole::BeginStagerModule,
                    ) {
                        stager_host_bridge::format_module_dc_tokens(
                            &dctf, true, false,
                        )
                    } else if index.token_fills_canonical_or_equiv_role(
                        u,
                        crate::syntax::DcRole::BeginRoutine,
                    ) {
                        stager_host_bridge::format_routine_decomp_dc_tokens(
                            &dctf, b"__anon", true, false, &[], false,
                        )
                    } else {
                        let is_sr =
                            stager_host_bridge::top_decl_uses_stager(&dctf)?;
                        stager_host_bridge::format_top_decl_dc_tokens(
                            &dctf, is_sr,
                        )
                    };
                    ensure!(ok, "{}", String::from_utf8_lossy(&out));
                    Ok(())
                } else {
                    bail!("Empty StageL/StageR Token-Dc decomposition node");
                }
            })();
            roundtrip_res
                .err()
                .map(|e| (subjs.clone(), *val_node_id, format!("{e:#}")))
        },
    ) {
        Ok(outcomes) => {
            for (subjs, val_node_id, err_msg) in outcomes.into_iter().flatten()
            {
                for subj in subjs {
                    report.add_error(
                        source_path_label,
                        None,
                        Some("StageL Token-Dc"),
                        format!(
                            "StageL/StageR Token-Dc decomposition l{val_node_id} on {subj} failed lossless .sl3/.sr3 roundtrip: {err_msg}"
                        ),
                        Some("Re-run validate-data-tables --write to regenerate valid StageL/StageR Token Dcs"),
                    );
                }
            }
        }
        Err(err) => {
            report.add_error(
                source_path_label,
                None,
                Some("StageL Token-Dc"),
                format!("Parallel StageL Token-Dc roundtrip worker failed: {err:#}"),
                None,
            );
        }
    }

    let suite_prop_sh = sh(DC_ROUTINE_TEST_SUITE);
    let mut suite_keys: Vec<(DcShorthand, DcShorthand)> = index
        .multi_props_by_subj_prop
        .keys()
        .filter(|&&(_, p)| p == suite_prop_sh)
        .copied()
        .collect();
    suite_keys.sort_unstable();
    let mut suite_by_node: BTreeMap<u128, (Vec<DcShorthand>, &[DcShorthand])> =
        BTreeMap::new();
    for (subj, _) in suite_keys {
        for entry in index.get_multi_properties(subj, suite_prop_sh) {
            let DcShorthand::Long(val_node_id) = entry.value else {
                continue;
            };
            let Some(val_node) = index.get_active_node(val_node_id) else {
                continue;
            };
            let slot = suite_by_node
                .entry(val_node_id)
                .or_insert_with(|| (Vec::new(), val_node.tokens.as_slice()));
            if !slot.0.contains(&subj) {
                slot.0.push(subj);
            }
        }
    }
    let suite_items: Vec<(u128, Vec<DcShorthand>, &[DcShorthand])> =
        suite_by_node
            .into_iter()
            .map(|(nid, (subjs, toks))| (nid, subjs, toks))
            .collect();
    match parallel_map_slice(
        &suite_items,
        |(val_node_id, subjs, tokens)| -> Option<(Vec<DcShorthand>, u128, String)> {
            let expanded = index.expand_interned_string_nodes(tokens);
            let suite_res: Result<()> = (|| {
                let mut dctf =
                    Vec::with_capacity(expanded.len().saturating_mul(4));
                for t in expanded {
                    let gid = t
                        .to_global_id()
                        .with_context(|| format!("Invalid DcShorthand {t}"))?;
                    dctf.extend_from_slice(&crate::dctf::encode_dctf(gid));
                }
                let (ok, reenc) =
                    stager_host_bridge::roundtrip_test_suite_dc_tokens(&dctf);
                ensure!(ok, "{}", String::from_utf8_lossy(&reenc));
                Ok(())
            })();
            suite_res
                .err()
                .map(|e| (subjs.clone(), *val_node_id, format!("{e:#}")))
        },
    ) {
        Ok(outcomes) => {
            for (subjs, val_node_id, err_msg) in outcomes.into_iter().flatten()
            {
                for subj in subjs {
                    report.add_error(
                        source_path_label,
                        None,
                        Some("StageL Test Suite"),
                        format!(
                            "Routine test suite l{val_node_id} on {subj} failed Token-Dc decode: {err_msg}"
                        ),
                        Some("Re-run validate-data-tables --write to regenerate valid Dc 1942 routine test suites"),
                    );
                }
            }
        }
        Err(err) => {
            report.add_error(
                source_path_label,
                None,
                Some("StageL Test Suite"),
                format!("Parallel StageL test-suite worker failed: {err:#}"),
                None,
            );
        }
    }
}

/// Validates all StageL 3 namespace files under `data_src_dir` and checks System-graph
/// Validates all `.sl3` files under `data_src_dir/{stage_1_impls,impls}` and verifies
/// Gate 4 `.WASM` / StageL Token-Dc invariants against `repo_root/assets/data/graph`.
pub fn validate_stagel_and_system_graph_in_repo(
    repo_root: &Path,
    data_src_dir: &Path,
    known_dc_ids: &HashSet<u32>,
    known_format_ids: &HashSet<usize>,
    format_registry: Option<&crate::syntax::FormatValidationRegistry>,
    report: &mut ValidationReport,
) {
    validate_stagel_and_system_graph_in_repo_with_options(
        repo_root,
        data_src_dir,
        known_dc_ids,
        known_format_ids,
        format_registry,
        true,
        report,
    );
}

/// Validates all `.sl3` files under `data_src_dir/{stage_1_impls,impls}`, optionally
/// verifying on-disk `repo_root/assets/data/graph/*.ctbnodes` synchronization (`check_ledger_sync`).
pub fn validate_stagel_and_system_graph_in_repo_with_options(
    repo_root: &Path,
    data_src_dir: &Path,
    known_dc_ids: &HashSet<u32>,
    known_format_ids: &HashSet<usize>,
    format_registry: Option<&crate::syntax::FormatValidationRegistry>,
    check_ledger_sync: bool,
    report: &mut ValidationReport,
) {
    let files = match discover_stagel_namespace_files(data_src_dir) {
        Ok(f) => f,
        Err(err) => {
            report.add_error(
                &data_src_dir.display().to_string(),
                None,
                Some("StageL"),
                format!("Failed to discover StageL namespace modules: {err:#}"),
                Some("Check file extensions and directory layout in stage_1_impls/ and impls/"),
            );
            return;
        }
    };

    if let Err(err) = parse_validate_and_test_stagel_files(&files) {
        report.add_error(
            &data_src_dir.display().to_string(),
            None,
            Some("StageL"),
            format!("StageL namespace validation or inline test failed: {err:#}"),
            Some("Fix syntax, type, PSR-4 path, or inline test errors in .sl3 files"),
        );
        return;
    }

    match scan_unassigned_via_bridge(&files, false) {
        Ok(unassigned) => {
            for site in unassigned {
                // Reason for fallback: site.file_idx was constructed from files indices.
                let path_label = files
                    .get(site.file_idx)
                    .map_or("stage_1_impls", |f| f.repo_rel_path.as_str());
                report.add_error(
                    path_label,
                    Some(site.one_based_line),
                    Some("@dc"),
                    format!(
                        "StageL top-level declaration '{}' is missing ': @dc l<id>'",
                        site.label
                    ),
                    Some("Run ./scripts/validate-data-tables to allocate a permanent System-block Dc"),
                );
            }
        }
        Err(err) => {
            report.add_error(
                &data_src_dir.display().to_string(),
                None,
                Some("@dc"),
                format!(
                    "Invalid StageL ': @dc' / 'pub dc/' assignment: {err:#}"
                ),
                Some(
                    "Ensure every ': @dc' ID is unique and in the System block",
                ),
            );
        }
    }

    // Verify `pub dc/<short_or_format>` targets exist in CSV definitions.
    for f in &files {
        for (idx, line) in f.source.lines().enumerate() {
            let Some(after_pub_dc) = line.strip_prefix("pub dc/") else {
                continue;
            };
            let Some(sh_word) = after_pub_dc.split_whitespace().next() else {
                continue;
            };
            let Ok(dc) = parse_dc_shorthand(sh_word) else {
                continue;
            };
            let one_based = idx.saturating_add(1);
            match DcShorthand::from_global_id(dc.to_u128()) {
                DcShorthand::Short(sid) if !known_dc_ids.contains(&sid) => {
                    report.add_error(
                        &f.repo_rel_path,
                        Some(one_based),
                        Some("pub dc"),
                        format!("'pub dc/{sid}' targets unknown Short Dc {sid}"),
                        Some("Define the target Short Dc in categories/*.csv"),
                    );
                }
                DcShorthand::Format(fid) => {
                    if !known_format_ids.contains(&fid) {
                        report.add_error(
                            &f.repo_rel_path,
                            Some(one_based),
                            Some("pub dc"),
                            format!(
                                "'pub dc/f{fid}' targets unknown Format Dc f{fid}"
                            ),
                            Some(
                                "Define the target Format Dc in categories/formats/*.csv",
                            ),
                        );
                    } else if let Some(reg) = format_registry
                        && !reg.is_transformation_format(fid)
                    {
                        report.add_error(
                            &f.repo_rel_path,
                            Some(one_based),
                            Some("pub dc"),
                            format!(
                                "'pub dc/f{fid}' cannot attach an implementation directly to non-transformation format f{fid}"
                            ),
                            Some(
                                "Only document transformations (.Formats:transformation) may own direct implementations; implement format converters as verbs/transformations referencing the format instead",
                            ),
                        );
                    }
                }
                _ => {}
            }
        }
    }

    if !check_ledger_sync {
        return;
    }

    let graph_dir = repo_root.join("assets/data/graph");
    if !graph_dir.is_dir() {
        return;
    }
    let Ok(nodes) = load_ledger_nodes_from_dir(&graph_dir) else {
        return;
    };
    let single_props = single_valued_property_set();
    let index =
        SeedGraphIndex::from_nodes_with_single_props(nodes, &single_props);

    // Verify every assigned `: @dc l<id>` in `.sl3` / `.sr3` exists as an active entity in `assets/data/graph`.
    for f in &files {
        for (idx, line) in f.source.lines().enumerate() {
            let Some(raw_id) = line.trim_end().strip_prefix(": @dc l") else {
                continue;
            };
            let Ok(entity_id) = raw_id.parse::<u128>() else {
                continue;
            };
            if index.get_entity_class(entity_id).is_none() {
                report.add_error(
                    &f.repo_rel_path,
                    Some(idx.saturating_add(1)),
                    Some("@dc"),
                    format!(
                        "StageL entity ': @dc l{entity_id}' does not exist as an active entity node in assets/data/graph/*.ctbnodes"
                    ),
                    Some("Run ./scripts/validate-data-tables to reconcile the System graph ledger"),
                );
            }
        }
    }

    let mut stage0_targets = HashSet::new();
    if let Ok((staged_impls, _)) =
        crate::wat::load_staged_dc_impls(data_src_dir)
    {
        for imp in staged_impls {
            if let DcShorthand::Long(entity_id) = imp.target
                && imp.converts.is_some()
                && index.get_entity_class(entity_id)
                    != Some(sh(DC_TYPE_ROUTINE))
            {
                report.add_error(
                    &imp.rel_path,
                    None,
                    Some("@dc"),
                    format!(
                        "Standalone converter '@dc l{entity_id}' does not exist as an active Routine (Dc 280) entity node in assets/data/graph/*.ctbnodes"
                    ),
                    Some("Run ./scripts/validate-data-tables to reconcile the System graph ledger"),
                );
            }
            if imp.stage == ImplStage::Stage0 {
                stage0_targets.insert(imp.target);
            }
        }
    }
    validate_system_graph_wasm_and_stagel_boundaries(
        &index,
        &stage0_targets,
        "assets/data/graph",
        report,
    );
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
    fn test_gate4_wasm_boundary_validator_rejects_stage1_wasm() {
        let single_props = single_valued_property_set();
        let entity_id = SYSTEM_REGION_START;
        let wasm_val_id = SYSTEM_REGION_START + 1;
        let has_a_id = SYSTEM_REGION_START + 2;
        let has_val_id = SYSTEM_REGION_START + 3;
        let nodes = vec![
            LedgerNode {
                id: entity_id,
                tokens: encode_statement_tokens(
                    sh(crate::dc::DC_IS_INSTANCE_OF),
                    sh(crate::dc::DC_ENCLOSING_DOCUMENT),
                    sh(DC_TYPE_ROUTINE),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: wasm_val_id,
                tokens: vec![
                    sh(DC_BEGIN_WASM_PROGRAM),
                    sh(DC_WASM_START),
                    sh(crate::dc::DC_END_WASM_PROGRAM),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: has_a_id,
                tokens: encode_statement_tokens(
                    sh(crate::dc::DC_HAS_A),
                    DcShorthand::Long(entity_id),
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: has_val_id,
                tokens: encode_statement_tokens(
                    sh(crate::dc::DC_HAS_VALUE),
                    DcShorthand::Long(has_a_id),
                    DcShorthand::Long(wasm_val_id),
                ),
                comment: String::new(),
                created_ns: None,
            },
        ];
        let index =
            SeedGraphIndex::from_nodes_with_single_props(nodes, &single_props);
        let mut report = ValidationReport::new();
        validate_system_graph_wasm_and_stagel_boundaries(
            &index,
            &HashSet::new(),
            "test-graph",
            &mut report,
        );
        assert!(report.has_errors());
        assert!(report.format_report().contains("WASM boundary"));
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
    fn test_format_implementation_linter_rejects_non_transformation_formats()
    -> Result<()> {
        // Verify `pub dc/f1681` on a `.Formats:transformation` entry passes, whereas
        // attaching an implementation to a non-transformation format (`f656`, `.Formats:programming`) fails.
        let sg = SeedGraphIndex::shared()?;
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1680)
        ));
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1681)
        ));
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1683)
        ));
        assert!(sg.is_transformation_format_subject(
            crate::DcShorthand::Format(1684)
        ));
        assert!(
            !sg.is_transformation_format_subject(crate::DcShorthand::Format(
                656
            ))
        );
        assert!(
            !sg.is_transformation_format_subject(crate::DcShorthand::Format(0))
        );

        // Reconciling a Stage 1 `pub dc/f1681` routine against the real format CSV rows
        // must pass `validate_system_graph_wasm_and_stagel_boundaries`, while `pub dc/f656` must fail!
        let repo_root = crate::find_repository_root()?;
        let mut fmt_report = ValidationReport::default();
        let format_rows = crate::format::validate_all_format_files_from_disk(
            &repo_root.join("src/formats/dcdata/data-src/categories/formats"),
            None,
            &mut fmt_report,
        );
        let scripts = BTreeSet::new();

        let mut ok_files = vec![make_mem_file(
            ImplStage::Stage1,
            "std/ok_xform.sl3",
            "ns std/ok_xform.\npub dc/f1681 v/l/u8/xform l/u8/input :: l/u8/input.\n",
        )];
        let (ok_nodes, _, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut ok_files,
            &[],
            &format_rows,
            &scripts,
            None,
        )?;
        let single_props = single_valued_property_set();
        let ok_index = SeedGraphIndex::from_nodes_with_single_props(
            ok_nodes,
            &single_props,
        );
        let mut ok_report = ValidationReport::default();
        let (staged_impls, _) = crate::wat::load_staged_dc_impls(
            &repo_root.join("src/formats/dcdata/data-src"),
        )?;
        let stage0_targets: HashSet<_> = staged_impls
            .into_iter()
            .filter(|imp| imp.stage == ImplStage::Stage0)
            .map(|imp| imp.target)
            .collect();
        validate_system_graph_wasm_and_stagel_boundaries(
            &ok_index,
            &stage0_targets,
            "in-memory",
            &mut ok_report,
        );
        assert!(
            !ok_report.has_errors(),
            "Expected transformation format f1681 implementation to pass, got: {}",
            ok_report.format_report()
        );

        let mut bad_files = vec![make_mem_file(
            ImplStage::Stage1,
            "std/bad_fmt.sl3",
            "ns std/bad_fmt.\npub dc/f656 v/l/u8/bad l/u8/input :: l/u8/input.\n",
        )];
        let (bad_nodes, _, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut bad_files,
            &[],
            &format_rows,
            &scripts,
            None,
        )?;
        let bad_index = SeedGraphIndex::from_nodes_with_single_props(
            bad_nodes,
            &single_props,
        );
        let mut bad_report = ValidationReport::default();
        validate_system_graph_wasm_and_stagel_boundaries(
            &bad_index,
            &HashSet::new(),
            "in-memory",
            &mut bad_report,
        );
        assert!(bad_report.has_errors());
        assert!(
            bad_report.format_report().contains(
                "System-graph Format Dc f656 owns an executable decomposition"
            ),
            "Got: {}",
            bad_report.format_report()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_stage2_multi_stratum_reconcile_and_cross_stratum_collisions()
    -> Result<()> {
        let scripts = BTreeSet::new();
        let mut ok_files = vec![
            make_mem_file(
                ImplStage::Stage1,
                "std/ovl.sl3",
                concat!(
                    "ns std/ovl.\n",
                    "pub v/u32/addOne u32/x :: add /x u32:1.\n",
                ),
            ),
            make_mem_file(
                ImplStage::Stage2,
                "std/ovl.sr3",
                concat!(
                    "ns std/ovl.\n",
                    "use std/ovl: addOne ::.\n",
                    "pub type u32/opaqueTag.\n",
                    "pub enum mode: :fast :safe.\n",
                    "pub v/result/u32/safeAddOne u32/x\n",
                    "    test\n",
                    "        in u32:4\n",
                    "        out result/u32:ok u32:5.\n",
                    "    result/u32:ok addOne /x.\n",
                ),
            ),
            make_mem_file(
                ImplStage::Stage2,
                "app/useovl.sr3",
                concat!(
                    "ns app/useovl.\n",
                    "use std/ovl: addOne safeAddOne opaqueTag mode ::.\n",
                    "pub v/b/checkOvl\n",
                    "    test\n",
                    "        in.\n",
                    "        out true.\n",
                    "    const u32/a addOne u32:2.\n",
                    "    const u32/b unwrapOr safeAddOne u32:2 } u32:0.\n",
                    "    eq /a /b.\n",
                ),
            ),
        ];

        let (nodes1, alloc1, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut ok_files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc1.entities_allocated, 5);
        assert_eq!(alloc1.files_updated, 3);

        let (nodes2, alloc2, stats2) = reconcile_stagel_and_csv_in_memory(
            nodes1.clone(),
            &mut ok_files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        assert_eq!(stats2.nodes_appended, 0);
        assert_eq!(nodes1, nodes2);

        // Negative: cross-stratum `pub` collision must be rejected by ledger reconciliation.
        let mut col_files = vec![
            make_mem_file(
                ImplStage::Stage1,
                "std/dup.sl3",
                "ns std/dup.\npub v/u32/f u32/x :: /x.\n",
            ),
            make_mem_file(
                ImplStage::Stage2,
                "std/dup.sr3",
                "ns std/dup.\npub v/u32/f u32/x :: /x.\n",
            ),
        ];
        assert!(
            reconcile_stagel_and_csv_in_memory(
                Vec::new(),
                &mut col_files,
                &[],
                &[],
                &scripts,
                None,
            )
            .is_err(),
            "Ledger reconciliation must reject cross-stratum pub routine collisions"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_anon_routine_value_node_deduplication_metadata_and_call_equivalence()
    -> Result<()> {
        let scripts = BTreeSet::new();
        let mut files = vec![make_mem_file(
            ImplStage::Stage1,
            "std/demo/dedup.sl3",
            concat!(
                "ns std/demo/dedup.\n\n",
                "pub i32/UNIT i32:1.\n\n",
                ": Public factorial doc line 1\n",
                ": Public factorial doc line 2\n",
                "pub v/i32/factPub i32/n\n",
                "    test\n",
                "        in i32:5\n",
                "        out i32:120\n",
                "    if le /n i32:1\n",
                "        i32:1.\n",
                "    else\n",
                "        wrapMul /n factPub wrapSub /n i32:1.\n\n",
                ": Private helper factorial\n",
                "v/i32/factPriv i32/n\n",
                "    if le /n i32:1\n",
                "        i32:1.\n",
                "    else\n",
                "        wrapMul /n factPriv wrapSub /n i32:1.\n",
            ),
        )];

        let (nodes1, alloc1, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc1.entities_allocated, 3);

        let single_props = single_valued_property_set();
        let idx1 = SeedGraphIndex::from_nodes_with_single_props(
            nodes1.clone(),
            &single_props,
        );

        let ns_segs =
            vec!["std".to_owned(), "demo".to_owned(), "dedup".to_owned()];
        let exports = idx1.resolve_stagel_namespace_exports(&ns_segs)?;
        assert_eq!(exports.len(), 2);
        assert!(exports.contains_key("factPub"));
        assert!(!exports.contains_key("factPriv"));

        let pub_sh = exports["factPub"][0];
        let priv_sh_str = files[0]
            .source
            .lines()
            .collect::<Vec<_>>()
            .windows(2)
            .find_map(|w| {
                w[1].trim_start()
                    .starts_with("v/i32/factPriv")
                    .then(|| w[0].trim().strip_prefix(": @dc "))
                    .flatten()
            })
            .context("missing @dc on factPriv")?;
        let priv_dc =
            crate::stagel3::ast::parse_dc_shorthand(priv_dc_str(priv_sh_str))?;
        let priv_sh = DcShorthand::from_global_id(priv_dc.to_u128());

        // 1. Both routines (despite different names, doc comments, test suites, and visibility)
        //    resolve to the EXACT SAME pure `Dc 2240..2241` value node ID!
        let (val_id_pub, pub_tokens) = idx1
            .resolve_stagel_decomposition_tokens(pub_sh)?
            .context("pub decomp")?;
        let (val_id_priv, priv_tokens) = idx1
            .resolve_stagel_decomposition_tokens(priv_sh)?
            .context("priv decomp")?;
        assert_eq!(val_id_pub, val_id_priv);
        assert_eq!(pub_tokens, priv_tokens);
        assert_eq!(
            pub_tokens.first().copied(),
            Some(crate::dc::DC_BEGIN_ROUTINE)
        );
        assert!(pub_tokens.contains(&crate::dc::DC_ENCLOSING_ROUTINE));

        // 2. Verify decoupled metadata on both `pub` and `private` routines.
        let pub_meta = idx1.resolve_stagel_routine_metadata(pub_sh)?;
        assert!(pub_meta.is_pub);
        assert_eq!(pub_meta.name.as_deref(), Some("factPub"));
        assert_eq!(pub_meta.home_namespace.as_ref(), Some(&ns_segs));
        assert_eq!(
            pub_meta.description.as_deref(),
            Some("Public factorial doc line 1\nPublic factorial doc line 2")
        );
        assert!(pub_meta.test_suite_tokens.is_some());

        let priv_meta = idx1.resolve_stagel_routine_metadata(priv_sh)?;
        assert!(!priv_meta.is_pub);
        assert_eq!(priv_meta.name.as_deref(), Some("factPriv"));
        assert_eq!(priv_meta.home_namespace.as_ref(), Some(&ns_segs));
        assert_eq!(
            priv_meta.description.as_deref(),
            Some("Private helper factorial")
        );
        assert!(priv_meta.test_suite_tokens.is_none());
        assert_eq!(idx1.resolve_stagel_entity_namespace(priv_sh)?, None);

        // 3. Verify `call(R_pub, args) == call(R_priv, args) == call(V, args) == call(inline(V), args)`!
        let caller = format!(
            concat!(
                "ns app/check_eq.\n",
                "use std/demo/dedup: factPub }}.\n\n",
                "pub v/b/verifyEquiv i32/x\n",
                "    test all four invocation forms evaluate identically\n",
                "        in i32:6\n",
                "        out true\n",
                "    const i32/a factPub /x.\n",
                "    const i32/bVal dc/{pub_sh} /x.\n",
                "    const i32/c dc/{priv_sh} /x.\n",
                "    const i32/d dc/l{val_id} /x.\n",
                "    const i32/e v/i32 i32/n }} if le /n i32:1 }} i32:1 else wrapMul /n rec wrapSub /n i32:1. }} /x.\n",
                "    and eq /a i32:720 }} and eq /a /bVal }} and eq /a /c }} and eq /a /d }} eq /a /e.\n",
            ),
            pub_sh = pub_sh,
            priv_sh = priv_sh,
            val_id = val_id_pub,
        );
        let report =
            crate::stagel3::seed_linker::eval_sr3_inline_tests_with_seed_graph(
                &caller, &idx1,
            )?;
        assert_eq!(report.ensure_all_passed()?, 1);

        // 4. Editing doc comments, name, and test cases on `factPub` leaves `val_id_pub` untouched!
        files[0].source = files[0]
            .source
            .replace("Public factorial doc line 1", "Updated doc comment")
            .replace("pub v/i32/factPub", "pub v/i32/factorialRenamed")
            .replace("factPub wrapSub", "factorialRenamed wrapSub")
            .replace(
                "in i32:5\n        out i32:120",
                "in i32:4\n        out i32:24",
            );
        files[0].raw_bytes = files[0].source.as_bytes().to_vec();
        let (nodes2, alloc2, _) = reconcile_stagel_and_csv_in_memory(
            nodes1,
            &mut files,
            &[],
            &[],
            &scripts,
            None,
        )?;
        assert_eq!(alloc2.entities_allocated, 0);
        let idx2 =
            SeedGraphIndex::from_nodes_with_single_props(nodes2, &single_props);
        let (val_id_after, _) = idx2
            .resolve_stagel_decomposition_tokens(pub_sh)?
            .context("pub decomp after meta edit")?;
        assert_eq!(
            val_id_after, val_id_pub,
            "Metadata-only edits (rename, doc comment, test suite) must reuse the exact same Dc 2240..2241 routine value node"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_full_repo_stagel_reconcile_and_gate4_in_memory() -> Result<()> {
        let handle = std::thread::Builder::new()
            .name(String::from("full_repo_stagel_reconcile"))
            .stack_size(64 * 1024 * 1024)
            .spawn(run_full_repo_stagel_reconcile_and_gate4_in_memory)?;
        handle
            .join()
            .map_err(|_| anyhow::anyhow!("full_repo_stagel_reconcile panicked"))?
    }

    fn run_full_repo_stagel_reconcile_and_gate4_in_memory() -> Result<()> {
        let _full_repo_guard = crate::lock_full_repo_graph_test();
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let repo_root = manifest_dir
            .parent()
            .and_then(Path::parent)
            .and_then(Path::parent)
            .context("Failed to locate repository root")?;
        let data_src_dir = manifest_dir.join("data-src");
        let categories_dir = data_src_dir.join("categories");
        let formats_dir = categories_dir.join("formats");
        let graph_dir = repo_root.join("assets/data/graph");
        let existing_nodes = load_ledger_nodes_from_dir(&graph_dir)?;
        let mut files = discover_stagel_namespace_files(&data_src_dir)?;

        let mut csv_report = ValidationReport::new();
        let scripts_bytes =
            std::fs::read(data_src_dir.join("README.scripts.csv"))?;
        let known_scripts_set = crate::validation::validate_scripts_table(
            &scripts_bytes,
            "README.scripts.csv",
            &mut csv_report,
        );
        let scripts: BTreeSet<String> =
            known_scripts_set.iter().cloned().collect();
        let named_types_bytes =
            std::fs::read(data_src_dir.join("README-named-types.csv"))?;
        let known_named_types =
            crate::validation::extract_named_type_names(&named_types_bytes);

        let format_files_data =
            crate::updater::load_format_category_csvs_with_assigned_ids(
                &formats_dir,
            )?;
        let format_files_iter: Vec<(&str, &[u8])> = format_files_data
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        let fmt_records = crate::format::validate_format_files_data(
            format_files_iter,
            "formats",
            Some(&known_scripts_set),
            &mut csv_report,
        );
        let format_ids: HashSet<usize> =
            fmt_records.iter().filter_map(|d| d.short_id).collect();
        let format_syntax_ids: HashSet<usize> = fmt_records
            .iter()
            .filter(|d| d.syntax.is_some())
            .filter_map(|d| d.short_id)
            .collect();
        let format_registry =
            crate::syntax::build_format_validation_registry(&fmt_records);
        let dc_files_data =
            crate::updater::load_dc_category_csvs_with_assigned_ids(
                &categories_dir,
            )?;
        let dc_files_iter: Vec<(&str, &[u8])> = dc_files_data
            .iter()
            .map(|(name, bytes)| (name.as_str(), bytes.as_slice()))
            .collect();
        let dc_records = crate::validation::validate_dc_files_data(
            dc_files_iter,
            "categories",
            &format_ids,
            None,
            Some(&known_named_types),
            Some(&known_scripts_set),
            Some(&format_syntax_ids),
            Some(&format_registry),
            &mut csv_report,
        );
        assert!(
            !csv_report.has_errors(),
            "CSV precheck failed:\n{}",
            csv_report.format_report()
        );

        let (reconciled_nodes, alloc_stats, ledger_stats) =
            reconcile_stagel_and_csv_in_memory(
                existing_nodes,
                &mut files,
                &dc_records,
                &fmt_records,
                &scripts,
                Some(&named_types_bytes),
            )?;
        println!(
            "In-memory full-repo reconcile: allocated {} new StageL entities across {} file(s); ledger total={} (appended={}, superseded={}, retracted={})",
            alloc_stats.entities_allocated,
            alloc_stats.files_updated,
            ledger_stats.total_nodes,
            ledger_stats.nodes_appended,
            ledger_stats.nodes_superseded,
            ledger_stats.nodes_retracted,
        );
        // Verify second pass on reconciled_nodes + updated files is a 100% no-op!
        let (_, alloc_stats2, ledger_stats2) =
            reconcile_stagel_and_csv_in_memory(
                reconciled_nodes.clone(),
                &mut files,
                &dc_records,
                &fmt_records,
                &scripts,
                Some(&named_types_bytes),
            )?;
        assert_eq!(alloc_stats2.entities_allocated, 0);
        assert_eq!(alloc_stats2.files_updated, 0);
        assert_eq!(ledger_stats2.nodes_appended, 0);
        assert_eq!(ledger_stats2.nodes_superseded, 0);
        assert_eq!(ledger_stats2.nodes_retracted, 0);

        let single_props = single_valued_property_set();
        let idx = SeedGraphIndex::from_nodes_with_single_props(
            reconciled_nodes,
            &single_props,
        );
        let mut stage0_targets = HashSet::new();
        if let Ok((staged_impls, _)) =
            crate::wat::load_staged_dc_impls(&data_src_dir)
        {
            for imp in staged_impls {
                stage0_targets.insert(imp.target);
            }
        }
        let mut report = ValidationReport::new();
        validate_system_graph_wasm_and_stagel_boundaries(
            &idx,
            &stage0_targets,
            "in-memory-reconcile",
            &mut report,
        );
        assert!(
            !report.has_errors(),
            "Gate 4 boundary validation failed on in-memory reconciled graph:\n{}",
            report.format_report()
        );

        let f1681_dc = DcChar::from_u128(
            ctb_utilities::format_id::FormatId::StageR3ToStageL3
                .dc_id()
                .context("Missing StageR3ToStageL3 dc_id")?,
        );
        let f1681_entry =
            crate::stagel3::seed_linker::build_entry_module_for_graph_routine_dc(
                f1681_dc, &idx,
            )?;
        let f1681_bundled =
            crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                &f1681_entry,
                &idx,
            )?;
        assert!(
            !crate::stagel3::dc_tokens::decode_modules_from_dc_tokens(
                &f1681_bundled
            )?
            .is_empty()
        );

        let conv2608_entry =
            crate::stagel3::seed_linker::build_stager_dcs_entry_module_for_graph_routine_dc(
                crate::dc::DC_CONVERT_DC_STRING_TO_WASM,
                &idx,
            )?;
        let conv2608_bundled =
            crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                &conv2608_entry,
                &idx,
            )?;
        assert!(
            !crate::stagel3::stager_runner::split_token_dc_modules(
                &conv2608_bundled
            )?
            .is_empty()
        );
        Ok(())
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
