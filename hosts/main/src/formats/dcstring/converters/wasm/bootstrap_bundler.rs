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

//! Stage 0 (`f1683`) and Stage 1 (`f1684`) in-graph bootstrap bundler execution and StageR compilation cache.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

fn format_dc_gid(fmt: ctb_utilities::format_id::FormatId) -> Result<u128> {
    fmt.dc_id().with_context(|| {
        format!("FormatId::{} has no assigned Document Character ID", fmt.ident())
    })
}

std::thread_local! {
    static BOOTSTRAP_BUNDLER_DEPTH: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

struct BootstrapBundlerDepthGuard {
    active: bool,
}

impl Drop for BootstrapBundlerDepthGuard {
    fn drop(&mut self) {
        if self.active {
            BOOTSTRAP_BUNDLER_DEPTH.with(|d| {
                d.set(d.get().saturating_sub(1));
            });
        }
    }
}

fn with_bootstrap_bundler_depth_if<R>(
    enable: bool,
    run: impl FnOnce() -> R,
) -> R {
    if enable {
        BOOTSTRAP_BUNDLER_DEPTH.with(|d| {
            d.set(d.get().saturating_add(1));
        });
    }
    let _guard = BootstrapBundlerDepthGuard { active: enable };
    run()
}

fn in_bootstrap_bundler_depth() -> bool {
    BOOTSTRAP_BUNDLER_DEPTH.with(std::cell::Cell::get) != 0
}

std::thread_local! {
    static FORCE_ALTERNATE_PRIMARY_BUNDLER: std::cell::Cell<bool> =
        const { std::cell::Cell::new(false) };
}

struct AlternatePrimaryBundlerGuard(bool);

impl Drop for AlternatePrimaryBundlerGuard {
    fn drop(&mut self) {
        FORCE_ALTERNATE_PRIMARY_BUNDLER.with(|f| f.set(self.0));
    }
}

pub(super) fn with_alternate_primary_bundler<R>(run: impl FnOnce() -> R) -> R {
    let prev = FORCE_ALTERNATE_PRIMARY_BUNDLER.with(|f| {
        let old = f.get();
        f.set(true);
        old
    });
    let _guard = AlternatePrimaryBundlerGuard(prev);
    run()
}

fn force_alternate_primary_bundler() -> bool {
    FORCE_ALTERNATE_PRIMARY_BUNDLER.with(std::cell::Cell::get)
}

pub(super) fn has_distinct_alternate_primary_bundler(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> bool {
    if !sg.is_pure_bundled_system_snapshot() {
        return false;
    }
    let Ok(head_sg) = ctb_formats_dcdata::SeedGraphIndex::shared() else {
        return false;
    };
    if sg.system_block_most_recent_node_id()
        == head_sg.system_block_most_recent_node_id()
    {
        return false;
    }
    matches!(resolve_primary_bundler_exports_from_sg(sg), Ok(Some(_)))
}

#[derive(Debug, Clone, Copy)]
struct PrimaryBundlerExports {
    for_wasm_converter: DcChar,
    module_deps: DcChar,
    routine_entry: DcChar,
}

fn resolve_primary_bundler_exports_from_sg(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> Result<Option<PrimaryBundlerExports>> {
    type CacheKey = (u64, u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<CacheKey, Option<PrimaryBundlerExports>>,
        >,
    > = std::sync::OnceLock::new();

    let key: CacheKey = seed_graph_cache_identity(sg);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(&cached) = guard.get(&key)
    {
        return Ok(cached);
    }
    let exports = sg.resolve_stagel_namespace_exports(&[
        String::from("std"),
        String::from("formats"),
        String::from("dcstring"),
        String::from("bundler_entry"),
    ])?;
    let lookup_dc = |name: &str| -> Result<Option<DcChar>> {
        let Some(&sh) = exports.get(name).and_then(|v| v.first()) else {
            return Ok(None);
        };
        Ok(Some(DcChar::from_u128(sh.to_global_id()?)))
    };
    let resolved = match (
        lookup_dc("bundleModuleForWasmConverterDcs")?,
        lookup_dc("bundleModuleDepsDcs")?,
        lookup_dc("bundleRoutineEntryForWasmDcs")?,
    ) {
        (Some(for_wasm_converter), Some(module_deps), Some(routine_entry)) => {
            Some(PrimaryBundlerExports {
                for_wasm_converter,
                module_deps,
                routine_entry,
            })
        }
        _ => None,
    };
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 128 {
            guard.clear();
        }
        guard.insert(key, resolved);
    }
    Ok(resolved)
}

fn resolve_kernel_entry_routines_from_sg(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> Result<(Option<DcChar>, Option<DcChar>)> {
    type CacheKey = (u64, u128);
    type CacheVal = (Option<DcChar>, Option<DcChar>);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<CacheKey, CacheVal>>,
    > = std::sync::OnceLock::new();

    let key: CacheKey = seed_graph_cache_identity(sg);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(&cached) = guard.get(&key)
    {
        return Ok(cached);
    }
    let exports = sg.resolve_stagel_namespace_exports(&[
        String::from("std"),
        String::from("runtime"),
        String::from("kernel_entry"),
    ])?;
    let dcs_dc = match exports.get("kernelEntryDcs").and_then(|v| v.first()) {
        Some(&sh) => Some(DcChar::from_u128(sh.to_global_id()?)),
        None => None,
    };
    let dcmm_dc = match exports.get("kernelEntryDcmm").and_then(|v| v.first())
    {
        Some(&sh) => Some(DcChar::from_u128(sh.to_global_id()?)),
        None => None,
    };
    let resolved = (dcs_dc, dcmm_dc);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 128 {
            guard.clear();
        }
        guard.insert(key, resolved);
    }
    Ok(resolved)
}

fn is_stage1_bytes_seed_routine(
    routine_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> bool {
    use ctb_utilities::format_id::FormatId;

    let gid = routine_dc.to_u128();
    FormatId::BootstrapStageR3ToStageL3.dc_id() == Some(gid)
        || FormatId::BootstrapBundleStageRBootstrap.dc_id() == Some(gid)
        || super::quota_state::is_stage1_quota_instrumenter_routine_dc(
            routine_dc, sg,
        )
}

fn is_bootstrap_infrastructure_routine(
    routine_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> bool {
    use ctb_utilities::format_id::FormatId;

    let gid = routine_dc.to_u128();
    if gid == ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY.to_u128()
        || FormatId::BootstrapBundleStage1ForWasm.dc_id() == Some(gid)
        || is_stage1_bytes_seed_routine(routine_dc, sg)
    {
        return true;
    }
    if let Ok((k_dcs, k_dcmm)) = resolve_kernel_entry_routines_from_sg(sg)
        && (Some(routine_dc) == k_dcs || Some(routine_dc) == k_dcmm)
    {
        return true;
    }
    if let Ok(Some(ex)) = resolve_primary_bundler_exports_from_sg(sg)
        && (routine_dc == ex.for_wasm_converter
            || routine_dc == ex.module_deps
            || routine_dc == ex.routine_entry)
    {
        return true;
    }
    if let Ok(head_sg) = ctb_formats_dcdata::SeedGraphIndex::shared() {
        if let Ok((k_dcs, k_dcmm)) =
            resolve_kernel_entry_routines_from_sg(head_sg)
            && (Some(routine_dc) == k_dcs || Some(routine_dc) == k_dcmm)
        {
            return true;
        }
        if let Ok(Some(ex)) = resolve_primary_bundler_exports_from_sg(head_sg)
            && (routine_dc == ex.for_wasm_converter
                || routine_dc == ex.module_deps
                || routine_dc == ex.routine_entry)
        {
            return true;
        }
    }
    false
}

fn default_bootstrap_bundler_limits() -> DcWasmResourceLimits {
    DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(32768)
        .with_max_step_output_bytes(128 * 1024 * 1024)
        .with_max_session_output_bytes(256 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024)
}

fn push_ascii_ident_tokens(out: &mut Vec<DcChar>, ascii: &[u8]) {
    out.push(ctb_formats_dcdata::dc::DC_BEGIN_IDENTIFIER);
    for &b in ascii {
        out.push(DcChar::from_u128(u128::from(b)));
    }
    out.push(ctb_formats_dcdata::dc::DC_END_IDENTIFIER);
}

fn build_stage1_bytes_entry_module_tokens(
    routine_dc: DcChar,
) -> Result<Vec<DcChar>> {
    use ctb_formats_dcdata::dc::{
        DC_BEGIN_MODULE, DC_BEGIN_ROUTINE_CALL, DC_BEGIN_ROUTINE_DECL,
        DC_BOOLEAN_FALSE, DC_END_MODULE, DC_END_ROUTINE_CALL,
        DC_END_ROUTINE_DECL, DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM,
        DC_OPTIONAL_ABSENT, DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_ROUTINE_PARAM,
        DC_STAGEL_LIST_TYPE, DC_START_ENCAPSULATION_BINARY, DC_TYPED_VALUE_REF,
    };

    let fmt_u8 = DcChar::from_u128(format_dc_gid(
        ctb_utilities::format_id::FormatId::U8,
    )?);
    let mut out = Vec::with_capacity(32);
    out.push(DC_BEGIN_MODULE);
    out.push(DC_OPTIONAL_ABSENT);
    out.push(DC_BEGIN_ROUTINE_DECL);
    out.push(DC_BOOLEAN_FALSE);
    out.push(DC_OPTIONAL_ABSENT);
    out.push(DC_STAGEL_LIST_TYPE);
    out.push(fmt_u8);
    push_ascii_ident_tokens(&mut out, b"step");
    out.push(DC_ROUTINE_PARAM);
    out.push(DC_STAGEL_LIST_TYPE);
    out.push(fmt_u8);
    push_ascii_ident_tokens(&mut out, b"input");
    out.push(DC_BEGIN_ROUTINE_CALL);
    if routine_dc == DC_START_ENCAPSULATION_BINARY
        || routine_dc == DC_ESCAPE
        || routine_dc == DC_EVALUATE_VALUE_AS_ATOM
        || routine_dc == DC_QUOTE_FOLLOWING_DC_AS_ATOM
    {
        out.push(DC_ESCAPE);
    }
    out.push(routine_dc);
    out.push(DC_TYPED_VALUE_REF);
    out.push(DC_OPTIONAL_ABSENT);
    push_ascii_ident_tokens(&mut out, b"input");
    out.push(DC_END_ROUTINE_CALL);
    out.push(DC_END_ROUTINE_DECL);
    out.push(DC_END_MODULE);
    Ok(out)
}

fn snapshot_has_stable_bootstrap_bundlers(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> bool {
    let Ok(floor) = super::kernel_pin_constant_u128("firstStableBundlerPin")
    else {
        return false;
    };
    sg.system_block_most_recent_node_id()
        .is_none_or(|pin| pin >= floor)
}

pub(super) fn seed_graph_cache_identity(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> (u64, u128) {
    // Reason for fallback: Unpinned snapshots use `u128::MAX` as their full-graph sentinel.
    let pin = sg.system_block_most_recent_node_id().unwrap_or(u128::MAX);
    if sg.is_pure_bundled_system_snapshot() {
        (0, pin)
    } else {
        (sg.instance_id(), pin)
    }
}

fn compile_and_cache_stage0_f1683_wasm_bytes(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<(
    std::sync::Arc<Vec<u8>>,
    Option<WasmSubstituteDescriptor>,
)> {
    use ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind;
    use ctb_storage_minimal::shorthand::DcShorthand;

    type Key = (u64, u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();

    let f1683_gid = format_dc_gid(
        ctb_utilities::format_id::FormatId::BootstrapBundleStage1ForWasm,
    )?;
    let f1683_sh = DcShorthand::from_global_id(f1683_gid);
    let head_res_holder;
    let (boot_sg, boot_res): (
        &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
        &dyn SyntaxRuleResolver,
    ) = if snapshot_has_stable_bootstrap_bundlers(sg)
        && sg.resolve_wasm_helper_shorthand(f1683_sh)?.is_some()
    {
        (sg, resolver)
    } else {
        head_res_holder =
            ctb_formats_dcdata::syntax::default_syntax_resolver();
        let head_sg = head_res_holder
            .seed_graph()
            .context("Default syntax resolver missing SeedGraphIndex")?;
        (head_sg, head_res_holder.as_ref())
    };

    let sub_target =
        ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
            subject: f1683_sh,
            global_id: f1683_gid,
            defining_node_id: 0,
            kind: SystemWasmSubstituteTargetKind::StandaloneWasm,
        };
    let sub_desc =
        lookup_cached_graph_target_substitute(boot_sg, &sub_target)
            .ok()
            .flatten();
    if let Some(desc) = sub_desc {
        return Ok((std::sync::Arc::new(Vec::new()), Some(desc)));
    }

    let key: Key = seed_graph_cache_identity(boot_sg);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok((std::sync::Arc::clone(hit), sub_desc));
    }

    let (_, wasm_tokens) = boot_sg
        .resolve_wasm_helper_shorthand(f1683_sh)?
        .context("Missing Stage 0 f1683 (BootstrapBundleStage1ForWasm) .WASM in System graph")?;
    let doc =
        expand_graph_wasm_shorthands_to_dcmstring(wasm_tokens, boot_res)?;
    let bytes =
        std::sync::Arc::new(dcmstring_to_wasm_with_resolver(&doc, boot_res)?);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 32 {
            guard.clear();
        }
        guard.insert(key, std::sync::Arc::clone(&bytes));
    }
    Ok((bytes, sub_desc))
}

fn run_stage0_f1683_bundler(
    stagel_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let (wasm_bytes, sub_desc) =
        compile_and_cache_stage0_f1683_wasm_bytes(sg, resolver)?;
    let mut input_doc = DcMstring::new();
    for &tok in stagel_tokens {
        input_doc.push_char(tok);
    }
    let limits = default_bootstrap_bundler_limits();
    let quota = SharedWasmTaskQuota::new(limits);
    let most_recent = sg.system_block_most_recent_node_id();
    let mut session = if let Some(desc) = sub_desc {
        DcWasmSession::from_substitute_descriptor_with_limits(
            desc,
            &input_doc,
            most_recent,
            limits,
        )?
    } else {
        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            wasm_bytes.as_slice(),
            &input_doc,
            most_recent,
            limits,
            DcWasmExecutionBackend::Auto,
        )?
    };
    session.set_shared_task_quota(quota.clone())?;
    let out_doc = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(quota),
    )
    .context("Stage 0 f1683 (BootstrapBundleStage1ForWasm) execution failed")?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&out_doc, resolver)?
    {
        bail!("Stage 0 f1683 (BootstrapBundleStage1ForWasm) failed: {err_msg}");
    }
    Ok(out_doc.to_dc_string()?.chars().collect())
}

fn compile_and_cache_stage1_f1684_wasm_bytes(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<(
    std::sync::Arc<Vec<u8>>,
    Option<WasmSubstituteDescriptor>,
)> {
    use ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind;
    use ctb_storage_minimal::shorthand::DcShorthand;

    type Key = (u64, u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();
    static COMPILE_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> =
        std::sync::OnceLock::new();

    let f1684_gid = format_dc_gid(
        ctb_utilities::format_id::FormatId::BootstrapBundleStageRBootstrap,
    )?;
    let f1684_sh = DcShorthand::from_global_id(f1684_gid);
    let head_res_holder;
    let (boot_sg, boot_res): (
        &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
        &dyn SyntaxRuleResolver,
    ) = if snapshot_has_stable_bootstrap_bundlers(sg)
        && sg.resolve_stagel_decomposition_tokens(f1684_sh)?.is_some()
    {
        (sg, resolver)
    } else {
        head_res_holder =
            ctb_formats_dcdata::syntax::default_syntax_resolver();
        let head_sg = head_res_holder
            .seed_graph()
            .context("Default syntax resolver missing SeedGraphIndex")?;
        (head_sg, head_res_holder.as_ref())
    };

    let sub_target =
        ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
            subject: f1684_sh,
            global_id: f1684_gid,
            defining_node_id: 0,
            kind: SystemWasmSubstituteTargetKind::StageLRoutineBytes,
        };
    let sub_desc =
        lookup_cached_graph_target_substitute(boot_sg, &sub_target)
            .ok()
            .flatten();
    if let Some(desc) = sub_desc {
        return Ok((std::sync::Arc::new(Vec::new()), Some(desc)));
    }

    let key: Key = seed_graph_cache_identity(boot_sg);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok((std::sync::Arc::clone(hit), None));
    }

    let _compile_guard = COMPILE_LOCK
        .get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .map_err(|_| anyhow!("f1684 compile mutex poisoned"))?;
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok((std::sync::Arc::clone(hit), None));
    }

    let bytes = with_bootstrap_bundler_depth_if(true, || -> Result<std::sync::Arc<Vec<u8>>> {
        let entry_mod = build_stage1_bytes_entry_module_tokens(
            DcChar::from_u128(f1684_gid),
        )?;
        let bundled = run_stage0_f1683_bundler(&entry_mod, boot_sg, boot_res)?;
        let stagel_src_sh = DcShorthand::from_global_id(
            ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
        );
        let wasm_dst_sh = DcShorthand::from_global_id(
            ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
        );
        let (_, stagel_to_wasm_tokens) = boot_sg
            .resolve_active_converter_routine(stagel_src_sh, wasm_dst_sh)?
            .context("Missing Stage 0 f1680 (StageL3ToWasm) while compiling f1684")?;
        let raw_wasm_doc = run_graph_wasm_tokens_on_dc_slice_with_quota(
            stagel_to_wasm_tokens,
            &bundled,
            boot_res,
            Some(SharedWasmTaskQuota::new(default_bootstrap_bundler_limits())),
        )
        .with_context(|| {
            format!(
                "Stage 0 f1680 compilation of Stage 1 f1684 failed (bundled_len={}, boot_pin={:?}, boot_from_bundle={}, entry_mod_len={})",
                bundled.len(),
                boot_sg.system_block_most_recent_node_id(),
                boot_sg.is_from_asset_bundle(),
                entry_mod.len(),
            )
        })?;
        Ok(std::sync::Arc::new(assemble_compiled_wasm_doc(
            &raw_wasm_doc,
            boot_res,
        )?))
    })?;
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 16 {
            guard.clear();
        }
        guard.insert(key, std::sync::Arc::clone(&bytes));
    }
    Ok((bytes, None))
}

fn run_stage1_f1684_bundler(
    req_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let (wasm_bytes, sub_desc) =
        compile_and_cache_stage1_f1684_wasm_bytes(sg, resolver)?;
    let mut input_doc = DcMstring::new();
    for &tok in req_tokens {
        input_doc.push_char(tok);
    }
    let limits = default_bootstrap_bundler_limits();
    let quota = SharedWasmTaskQuota::new(limits);
    let most_recent = sg.system_block_most_recent_node_id();
    let mut session = if let Some(desc) = sub_desc {
        DcWasmSession::from_substitute_descriptor_with_limits(
            desc,
            &input_doc,
            most_recent,
            limits,
        )?
    } else {
        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            wasm_bytes.as_slice(),
            &input_doc,
            most_recent,
            limits,
            DcWasmExecutionBackend::Auto,
        )?
    };
    session.set_shared_task_quota(quota.clone())?;
    let out_doc = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(quota),
    )
    .context("Stage 1 f1684 (BootstrapBundleStageRBootstrap) execution failed")?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&out_doc, resolver)?
    {
        bail!("Stage 1 f1684 (BootstrapBundleStageRBootstrap) failed: {err_msg}");
    }
    Ok(out_doc.to_dc_string()?.chars().collect())
}

/// Runs the Stage 0 `.WASM` seed bundler (`FormatId::BootstrapBundleStage1ForWasm`, `f1683`)
/// directly on a StageL 3 [`DcMstr`] under `resolver`.
///
/// # Errors
/// Returns an error if `resolver` has no seed graph or if `f1683` execution fails.
pub fn run_stage0_f1683_on_dcmstr(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let sg = resolver
        .seed_graph()
        .context("Stage 0 f1683 (BootstrapBundleStage1ForWasm) requires a SeedGraphIndex on resolver")?;
    let tokens: Vec<DcChar> = doc
        .to_dc_string_with_policy_and_resolver(
            &DcProjectionPolicy::strict(),
            resolver,
        )?
        .chars()
        .collect();
    let bundled = run_stage0_f1683_bundler(&tokens, sg, resolver)?;
    let mut out = DcMstring::new();
    for tok in bundled {
        out.push_char(tok);
    }
    Ok(out)
}

/// Runs the Stage 1 bootstrap bundler (`FormatId::BootstrapBundleStageRBootstrap`, `f1684`)
/// directly on a StageR 3 module stream or routine-entry request [`DcMstr`] under `resolver`.
///
/// # Errors
/// Returns an error if `resolver` has no seed graph or if `f1684` execution fails.
pub fn run_stage1_f1684_on_dcmstr(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let sg = resolver
        .seed_graph()
        .context("Stage 1 f1684 (BootstrapBundleStageRBootstrap) requires a SeedGraphIndex on resolver")?;
    let tokens: Vec<DcChar> = doc
        .to_dc_string_with_policy_and_resolver(
            &DcProjectionPolicy::strict(),
            resolver,
        )?
        .chars()
        .collect();
    let bundled = run_stage1_f1684_bundler(&tokens, sg, resolver)?;
    let mut out = DcMstring::new();
    for tok in bundled {
        out.push_char(tok);
    }
    Ok(out)
}

fn run_primary_bundler_dcs_routine(
    select: impl FnOnce(PrimaryBundlerExports) -> DcChar,
    req_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Option<Vec<DcChar>>> {
    let head_res_holder;
    let use_sg_bundler = if force_alternate_primary_bundler() {
        !snapshot_has_stable_bootstrap_bundlers(sg)
    } else {
        snapshot_has_stable_bootstrap_bundlers(sg)
    };
    let (routine_dc, compile_res): (DcChar, &dyn SyntaxRuleResolver) =
        if use_sg_bundler
            && let Some(ex) = resolve_primary_bundler_exports_from_sg(sg)?
        {
            (select(ex), resolver)
        } else {
            head_res_holder =
                ctb_formats_dcdata::syntax::default_syntax_resolver();
            let Some(head_sg) = head_res_holder.seed_graph() else {
                return Ok(None);
            };
            let Some(ex) = resolve_primary_bundler_exports_from_sg(head_sg)?
            else {
                return Ok(None);
            };
            (select(ex), head_res_holder.as_ref())
        };

    let mut input_doc = DcMstring::new();
    for &tok in req_tokens {
        input_doc.push_char(tok);
    }
    let limits = default_bootstrap_bundler_limits();
    let Some(mut session) = with_bootstrap_bundler_depth_if(true, || {
        instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            routine_dc,
            &input_doc,
            compile_res,
            limits,
            DcWasmExecutionBackend::Auto,
        )
    })?
    else {
        return Ok(None);
    };
    let quota = SharedWasmTaskQuota::new(limits);
    session.set_shared_task_quota(quota.clone())?;
    let out_doc = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(quota),
    )?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&out_doc, resolver)?
    {
        bail!("Primary StageR 3 bundler failed: {err_msg}");
    }
    Ok(Some(out_doc.to_dc_string()?.chars().collect()))
}

pub(super) fn bundle_stage1_for_wasm_in_graph(
    stagel_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    if !in_bootstrap_bundler_depth()
        && let Some(out) = run_primary_bundler_dcs_routine(
            |ex| ex.for_wasm_converter,
            stagel_tokens,
            sg,
            resolver,
        )?
    {
        return Ok(out);
    }
    run_stage0_f1683_bundler(stagel_tokens, sg, resolver)
}

pub(super) fn bundle_module_deps_in_graph(
    module_tokens: &[DcChar],
    allow_stager: Option<bool>,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    if !in_bootstrap_bundler_depth() {
        let mut req = Vec::with_capacity(module_tokens.len().saturating_add(1));
        if let Some(allow) = allow_stager {
            req.push(if allow {
                ctb_formats_dcdata::dc::DC_BOOLEAN_TRUE
            } else {
                ctb_formats_dcdata::dc::DC_BOOLEAN_FALSE
            });
        }
        req.extend_from_slice(module_tokens);
        if let Some(out) = run_primary_bundler_dcs_routine(
            |ex| ex.module_deps,
            &req,
            sg,
            resolver,
        )? {
            return Ok(out);
        }
    }
    run_stage1_f1684_bundler(module_tokens, sg, resolver)
}

pub(super) fn bundle_routine_entry_in_graph(
    routine_dc: DcChar,
    abi_tag: Option<DcChar>,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    if is_stage1_bytes_seed_routine(routine_dc, sg) {
        return build_stage1_bytes_entry_module_tokens(routine_dc);
    }

    let mut spec = Vec::with_capacity(3);
    if let Some(tag) = abi_tag {
        spec.push(tag);
    }
    if routine_dc == ctb_formats_dcdata::dc::DC_START_ENCAPSULATION_BINARY
        || routine_dc == ctb_formats_dcdata::dc::DC_ESCAPE
        || routine_dc == ctb_formats_dcdata::dc::DC_EVALUATE_VALUE_AS_ATOM
        || routine_dc == ctb_formats_dcdata::dc::DC_QUOTE_FOLLOWING_DC_AS_ATOM
    {
        spec.push(ctb_formats_dcdata::dc::DC_ESCAPE);
    }
    spec.push(routine_dc);

    let use_bootstrap = in_bootstrap_bundler_depth()
        || is_bootstrap_infrastructure_routine(routine_dc, sg);
    if !use_bootstrap
        && let Some(out) = run_primary_bundler_dcs_routine(
            |ex| ex.routine_entry,
            &spec,
            sg,
            resolver,
        )?
    {
        return Ok(out);
    }
    with_bootstrap_bundler_depth_if(true, || {
        run_stage1_f1684_bundler(&spec, sg, resolver)
    })
}

pub(super) fn cached_bundle_stagel_converter_entry_for_wasm(
    converter_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<std::sync::Arc<Vec<DcChar>>> {
    type Key = ((u64, u128), u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<Vec<DcChar>>>,
        >,
    > = std::sync::OnceLock::new();
    static KEY_LOCKS: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<std::sync::Mutex<()>>>,
        >,
    > = std::sync::OnceLock::new();

    let conv_gid = converter_dc.to_u128();
    let key: Key = (seed_graph_cache_identity(sg), conv_gid);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok(std::sync::Arc::clone(hit));
    }

    let key_mutex = {
        let locks_map = KEY_LOCKS.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let mut guard = locks_map
            .lock()
            .map_err(|_| anyhow!("StageL bundle KEY_LOCKS mutex poisoned"))?;
        std::sync::Arc::clone(
            guard
                .entry(key)
                .or_insert_with(|| std::sync::Arc::new(std::sync::Mutex::new(()))),
        )
    };
    let _key_guard = key_mutex
        .lock()
        .map_err(|_| anyhow!("StageL bundle per-key mutex poisoned"))?;
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok(std::sync::Arc::clone(hit));
    }

    let is_seed = is_stage1_bytes_seed_routine(converter_dc, sg);
    let bundled = with_bootstrap_bundler_depth_if(is_seed, || {
        let entry_or_bundled = bundle_routine_entry_in_graph(
            converter_dc,
            Some(ctb_formats_dcdata::dc::DC_STAGEL_LIST_TYPE),
            sg,
            resolver,
        )?;
        ensure!(
            entry_or_bundled.first().is_some_and(|c| {
                c.fills_role_with(DcRole::BeginModule, resolver)
            }),
            "Graph routine {converter_dc} is not a pure StageL 3 (l/u8 -> l/u8) routine"
        );
        bundle_stage1_for_wasm_in_graph(&entry_or_bundled, sg, resolver)
    })?;
    let arc = std::sync::Arc::new(bundled);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 64 {
            guard.clear();
        }
        guard.insert(key, std::sync::Arc::clone(&arc));
    }
    Ok(arc)
}

pub(super) fn compile_primary_bundled_seed_stagel_routine_wasm_bytes_if_applicable(
    routine_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Option<std::sync::Arc<Vec<u8>>>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    type Key = ((u64, u128), u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, Option<std::sync::Arc<Vec<u8>>>>,
        >,
    > = std::sync::OnceLock::new();

    if !sg.is_pure_bundled_system_snapshot()
        || !is_stage1_bytes_seed_routine(routine_dc, sg)
    {
        return Ok(None);
    }
    let key: Key = (seed_graph_cache_identity(sg), routine_dc.to_u128());
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(cached) = guard.get(&key)
    {
        return Ok(cached.clone());
    }
    let mut spec = Vec::with_capacity(3);
    spec.push(ctb_formats_dcdata::dc::DC_STAGEL_LIST_TYPE);
    spec.push(routine_dc);
    let Some(entry_or_bundled) = run_primary_bundler_dcs_routine(
        |ex| ex.routine_entry,
        &spec,
        sg,
        resolver,
    )?
    else {
        return Ok(None);
    };
    let Some(for_wasm_bundled) = run_primary_bundler_dcs_routine(
        |ex| ex.for_wasm_converter,
        &entry_or_bundled,
        sg,
        resolver,
    )?
    else {
        return Ok(None);
    };
    let stagel_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
    );
    let wasm_dst_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
    );
    let Some((_, stagel_to_wasm_tokens)) =
        sg.resolve_active_converter_routine(stagel_src_sh, wasm_dst_sh)?
    else {
        return Ok(None);
    };
    let raw_wasm_doc = run_graph_wasm_tokens_on_dc_slice_with_quota(
        stagel_to_wasm_tokens,
        &for_wasm_bundled,
        resolver,
        Some(default_substitute_compiler_quota()),
    )?;
    let assembled =
        std::sync::Arc::new(assemble_compiled_wasm_doc(&raw_wasm_doc, resolver)?);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 64 {
            guard.clear();
        }
        guard.insert(key, Some(std::sync::Arc::clone(&assembled)));
    }
    Ok(Some(assembled))
}

fn hash_dc_shorthand_slice(
    hasher: &mut sha2::Sha256,
    tokens: &[ctb_storage_minimal::shorthand::DcShorthand],
) -> Result<()> {
    use sha2::Digest;

    hasher.update(
        u64::try_from(tokens.len())
            .map_err(|_| anyhow!("Token length overflows u64"))?
            .to_le_bytes(),
    );
    for &sh in tokens {
        hasher.update(sh.to_global_id()?.to_le_bytes());
    }
    Ok(())
}

fn hash_dc_char_slice(
    hasher: &mut sha2::Sha256,
    tokens: &[DcChar],
) -> Result<()> {
    use sha2::Digest;

    hasher.update(
        u64::try_from(tokens.len())
            .map_err(|_| anyhow!("DcChar length overflows u64"))?
            .to_le_bytes(),
    );
    for &ch in tokens {
        hasher.update(ch.to_u128().to_le_bytes());
    }
    Ok(())
}

pub(super) fn hash_stagel_converter_cache_key(
    stagel_to_wasm_tokens: &[ctb_storage_minimal::shorthand::DcShorthand],
    bundled_converter_entry: &[DcChar],
) -> Result<[u8; 32]> {
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(b"stagel-converter-v1");
    hash_dc_shorthand_slice(&mut hasher, stagel_to_wasm_tokens)?;
    hash_dc_char_slice(&mut hasher, bundled_converter_entry)?;
    Ok(hasher.finalize().into())
}

fn hash_stager_routine_cache_key(
    bundled_stager_entry: &[DcChar],
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<[u8; 32]> {
    use ctb_formats_dcdata::seed_graph::ActiveConverterBody;
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(b"stager-dcs-routine-v2");
    hash_dc_char_slice(&mut hasher, bundled_stager_entry)?;
    hasher.update(
        u64::try_from(chain.len())
            .map_err(|_| anyhow!("Converter chain length overflows u64"))?
            .to_le_bytes(),
    );
    for step in chain {
        let step_gid = step.subject.to_global_id()?;
        hasher.update(step_gid.to_le_bytes());
        hasher.update(step.src.to_global_id()?.to_le_bytes());
        hasher.update(step.dst.to_global_id()?.to_le_bytes());
        match &step.body {
            ActiveConverterBody::Wasm(toks) => {
                hasher.update([0u8]);
                hash_dc_shorthand_slice(&mut hasher, toks)?;
            }
            ActiveConverterBody::StageL(_) => {
                hasher.update([1u8]);
                let bundled_step = cached_bundle_stagel_converter_entry_for_wasm(
                    DcChar::from_u128(step_gid),
                    sg,
                    resolver,
                )?;
                hash_dc_char_slice(&mut hasher, &bundled_step)?;
            }
        }
    }
    Ok(hasher.finalize().into())
}

pub(super) fn compile_and_cache_graph_stager_dcs_routine_to_wasm_bytes(
    routine_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Option<std::sync::Arc<Vec<u8>>>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    type FastRoutineKey = ((u64, u128), u128, bool);

    static FAST_GRAPH_ROUTINE_WASM_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<FastRoutineKey, std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();
    static GRAPH_STAGER_ROUTINE_WASM_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<[u8; 32], std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();
    static GRAPH_STAGER_ROUTINE_KEY_LOCKS: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<
                FastRoutineKey,
                std::sync::Arc<std::sync::Mutex<()>>,
            >,
        >,
    > = std::sync::OnceLock::new();

    let routine_gid = routine_dc.to_u128();
    let routine_sh = DcShorthand::from_global_id(routine_gid);
    if sg
        .resolve_stagel_decomposition_tokens(routine_sh)?
        .is_none()
    {
        return Ok(None);
    }

    let fast_key: FastRoutineKey = (
        seed_graph_cache_identity(sg),
        routine_gid,
        force_alternate_primary_bundler(),
    );
    let fast_cache = FAST_GRAPH_ROUTINE_WASM_CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Some(hit) = fast_cache
        .lock()
        .map_err(|_| anyhow!("FAST_GRAPH_ROUTINE_WASM_CACHE mutex poisoned"))?
        .get(&fast_key)
        .cloned()
    {
        return Ok(Some(hit));
    }

    let key_mutex = {
        let locks_map = GRAPH_STAGER_ROUTINE_KEY_LOCKS.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let mut guard = locks_map.lock().map_err(|_| {
            anyhow!("GRAPH_STAGER_ROUTINE_KEY_LOCKS mutex poisoned")
        })?;
        std::sync::Arc::clone(
            guard
                .entry(fast_key)
                .or_insert_with(|| std::sync::Arc::new(std::sync::Mutex::new(()))),
        )
    };
    let _compile_guard = key_mutex
        .lock()
        .map_err(|_| anyhow!("StageR routine per-key compile mutex poisoned"))?;
    if let Some(hit) = fast_cache
        .lock()
        .map_err(|_| anyhow!("FAST_GRAPH_ROUTINE_WASM_CACHE mutex poisoned"))?
        .get(&fast_key)
        .cloned()
    {
        return Ok(Some(hit));
    }

    let is_bootstrap_infra = is_bootstrap_infrastructure_routine(routine_dc, sg);
    let bundled_stager_entry = with_bootstrap_bundler_depth_if(
        is_bootstrap_infra,
        || {
            bundle_routine_entry_in_graph(
                routine_dc,
                Some(ctb_formats_dcdata::dc::DC_TYPE_STRING),
                sg,
                resolver,
            )
        },
    )?;

    let stager_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
    );
    let wasm_dst_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
    );
    let Some(chain) =
        sg.resolve_active_converter_chain(stager_src_sh, wasm_dst_sh)?
    else {
        bail!(
            "Cannot compile StageR 3 graph routine {routine_sh}: no active converter chain ([Dc 302 {stager_src_sh} ... {wasm_dst_sh}]) in System graph snapshot"
        );
    };

    let cache_key = hash_stager_routine_cache_key(
        &bundled_stager_entry,
        &chain,
        sg,
        resolver,
    )?;
    let cache = GRAPH_STAGER_ROUTINE_WASM_CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Some(hit) = cache
        .lock()
        .map_err(|_| anyhow!("GRAPH_STAGER_ROUTINE_WASM_CACHE mutex poisoned"))?
        .get(&cache_key)
        .cloned()
    {
        if let Ok(mut fast_guard) = fast_cache.lock() {
            if fast_guard.len() >= 256 {
                fast_guard.clear();
            }
            fast_guard.insert(fast_key, std::sync::Arc::clone(&hit));
        }
        return Ok(Some(hit));
    }

    // Bootstrap lowering of System-graph StageR 3 `(dcs -> dcs)` routines uses
    // the dedicated compiler-step quota rather than charging user documents,
    // and skips re-bundling Step 0 because `bundled_stager_entry` already
    // contains the transitive dependency closure.
    let compiled_wasm_doc = with_bootstrap_bundler_depth_if(
        is_bootstrap_infra,
        || {
            run_graph_converter_chain_on_prebundled_dc_slice_with_quota(
                &chain,
                &bundled_stager_entry,
                sg,
                resolver,
                None,
            )
        },
    )
    .with_context(|| {
        format!(
            "System bootstrap compilation of StageR 3 graph routine {routine_sh} failed"
        )
    })?;

    assemble_compiled_wasm_doc(&compiled_wasm_doc, resolver).map(|bytes| {
        let assembled = std::sync::Arc::new(bytes);
        if let Ok(mut guard) = cache.lock() {
            const MAX_STAGER_ROUTINE_WASM_CACHE_ENTRIES: usize =
                if cfg!(target_pointer_width = "32") {
                    16
                } else {
                    128
                };
            if guard.len() >= MAX_STAGER_ROUTINE_WASM_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(cache_key, std::sync::Arc::clone(&assembled));
        }
        if let Ok(mut fast_guard) = fast_cache.lock() {
            if fast_guard.len() >= 256 {
                fast_guard.clear();
            }
            fast_guard.insert(fast_key, std::sync::Arc::clone(&assembled));
        }
        Some(assembled)
    })
}

pub(super) fn assemble_compiled_wasm_doc(
    compiled_wasm_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    let raw_chars: Vec<DcChar> =
        compiled_wasm_doc.to_dc_string()?.chars().collect();
    let raw_shorthands: Vec<DcShorthand> = raw_chars
        .iter()
        .map(|c| DcShorthand::from_global_id(c.to_u128()))
        .collect();
    let expanded =
        expand_graph_wasm_shorthands_to_dcmstring(&raw_shorthands, resolver)?;
    dcmstring_to_wasm_with_resolver(&expanded, resolver)
}

pub(super) fn default_substitute_compiler_quota() -> SharedWasmTaskQuota {
    SharedWasmTaskQuota::new(
        DcWasmResourceLimits::default()
            .with_max_instructions_per_step(4_000_000_000)
            .with_max_memory_pages(32768)
            .with_max_step_output_bytes(128 * 1024 * 1024)
            .with_max_session_output_bytes(256 * 1024 * 1024),
    )
}

pub(super) fn decode_dc_error_record_if_present(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Option<String>> {
    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let Some(first) = chars.first().copied() else {
        return Ok(None);
    };
    if !first.fills_role_with(DcRole::BeginErrorRecord, resolver) {
        return Ok(None);
    }
    let mut msg = String::new();
    let mut idx = 1usize;
    while let Some(&ch) = chars.get(idx) {
        idx = idx.saturating_add(1);
        if ch.fills_role_with(DcRole::EndErrorRecord, resolver) {
            return Ok(Some(msg));
        }
        let actual = if ch.fills_role_with(DcRole::Escape, resolver) {
            let Some(next) = chars.get(idx).copied() else {
                bail!(
                    "Malformed Dc 552..Dc 553 error record: dangling escape token"
                );
            };
            idx = idx.saturating_add(1);
            next
        } else {
            ch
        };
        if let Some(uc) = u32::try_from(actual.to_u128())
            .ok()
            .and_then(char::from_u32)
        {
            msg.push(uc);
        } else {
            msg.push_str(&format!("<Dc {actual}>"));
        }
    }
    Ok(Some(msg))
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
    use crate::{DcMixedEncode, DcMstring};
    use ctb_formats_dcdata::DcShorthand;
    use ctb_formats_dcdata::tinywasm::{Module, Store};


    #[crate::ctb_test]
    fn test_all_stage_0_wat_builtins_assemble_and_resolve_in_system_graph()
    -> Result<()> {
        use ctb_formats_dcdata::support::wat::{
            ImplStage, load_staged_dc_impls,
        };

        let data_src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../../../..");
        let (staged, _) = load_staged_dc_impls(&data_src_dir)?;
        let resolver = default_syntax_resolver();

        let mut stage0_count = 0usize;
        for item in &staged {
            if item.stage != ImplStage::Stage0 {
                continue;
            }
            stage0_count = stage0_count.saturating_add(1);

            let resolved = if item.context_tokens.is_empty() {
                resolver
                    .resolve_wasm_definition_tokens(item.target.to_global_id()?)
            } else {
                resolver.resolve_wasm_definition_tokens_in_context(
                    item.target.to_global_id()?,
                    &item.context_tokens,
                )
            }
            .with_context(|| {
                format!(
                    "Missing System graph .WASM entry for {} (target={}, ctx={:?})",
                    item.rel_path, item.target, item.context_tokens
                )
            })?;

            let mut raw_doc = DcMstring::new();
            for tok in &item.tokens {
                raw_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
            }
            let raw_wasm_bytes = dcmstring_to_wasm_with_resolver(
                &raw_doc,
                resolver.as_ref(),
            )
            .with_context(|| {
                format!(
                    "Failed to assemble raw Stage 0 .wat entry {} (ctx={:?})",
                    item.rel_path, item.context_tokens
                )
            })?;

            let mut graph_doc = DcMstring::new();
            for tok in resolved {
                graph_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
            }
            let wasm_bytes = dcmstring_to_wasm_with_resolver(
                &graph_doc,
                resolver.as_ref(),
            )
            .with_context(|| {
                format!(
                    "Failed to assemble System graph .WASM entry {} (ctx={:?})",
                    item.rel_path, item.context_tokens
                )
            })?;
            assert_eq!(
                wasm_bytes, raw_wasm_bytes,
                "Assembled .wasm mismatch between System graph and raw .wat for {} (ctx={:?})",
                item.rel_path, item.context_tokens
            );
            let _ =
                crate::converters::wasm::instrument_wasm_module_bytes(
                    &wasm_bytes,
                )
                .with_context(|| {
                    format!(
                        "Quota instrumentation failed for {} (ctx={:?})",
                        item.rel_path, item.context_tokens
                    )
                })?;
            let _ =
                ctb_formats_dcdata::tinywasm::Module::parse_bytes(&wasm_bytes)
                    .map_err(|e| {
                        anyhow!(
                            "tinywasm parse failed for {} (ctx={:?}): {e:?}",
                            item.rel_path,
                            item.context_tokens
                        )
                    })?;
        }
        assert!(
            stage0_count >= 170,
            "Expected >= 170 Stage 0 .wat entries across all 40 files, got {stage0_count}"
        );

        // Verify wildcard prefix resolution (`275` `*`) for polymorphic sequence/nested-list ops.
        let len_l_u8 = resolver.resolve_wasm_definition_tokens_in_context(
            DcChar::from_short(2543).to_u128(),
            &[
                DcShorthand::Short(2576),
                DcShorthand::parse(FormatId::U8.shorthand())?,
            ],
        );
        assert!(
            len_l_u8.is_some(),
            "Dc 2543 (len) must resolve `2576 f203` via `2576 275` wildcard"
        );
        let get_nested_list = resolver
            .resolve_wasm_definition_tokens_in_context(
                DcChar::from_short(2544).to_u128(),
                &[
                    DcShorthand::Short(2576),
                    DcShorthand::Short(2576),
                    DcShorthand::parse(FormatId::I32.shorthand())?,
                ],
            );
        assert!(
            get_nested_list.is_some(),
            "Dc 2544 (get) must resolve `2576 2576 f208` via `2576 2576 275` wildcard"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_deterministic_wasm_allowlist_and_lowered_document_repertoire_filter()
    -> Result<()> {
        use ctb_formats_dcdata::dc::{
            DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_BEGIN_WASM_PROGRAM,
            DC_END_LITERAL, DC_END_TYPE_DEF, DC_END_WASM_PROGRAM, DC_LANG_SAY,
            DC_REQUEST_HOST_CAPABILITY_OP, DC_TYPE_ROUTINE, DC_WASM_I32_CONST,
            DC_WASM_NOP,
        };

        let resolver = default_syntax_resolver();
        let i32_dc = i32_type_dc();

        // 1. Deterministic `.WASM*` ops + `Dc 2616` (`RequestHostCapabilityOp` shorthand expansion) succeed:
        let mut ok_doc = DcMstring::new();
        ok_doc.push_char(DC_BEGIN_LITERAL);
        ok_doc.push_char(DC_BEGIN_TYPE_DEF);
        ok_doc.push_char(DC_TYPE_ROUTINE);
        ok_doc.push_char(i32_dc);
        ok_doc.push_char(DC_END_TYPE_DEF);
        ok_doc.push_char(DC_WASM_NOP);
        ok_doc.push_char(DC_WASM_I32_CONST);
        i32::encode_dc_mixed(&7, &mut ok_doc)?;
        ok_doc.push_char(DC_END_LITERAL);
        assert!(
            dcmstring_to_wasm_with_resolver(&ok_doc, resolver.as_ref())?
                .starts_with(b"\0asm")
        );

        for allowed_cap_dc in [
            ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            ctb_formats_dcdata::dc::DC_EXECUTE_PURE_WASM_PROGRAM,
            DC_REQUEST_HOST_CAPABILITY_OP,
        ] {
            assert!(
                resolver.token_fills_role(
                    allowed_cap_dc.to_u128(),
                    DcRole::AllowedWasmDocumentToken
                ),
                "Host capability Dc {allowed_cap_dc} must be permitted in AllowedWasmDocumentToken"
            );
        }
        let cap_tokens = resolver
            .resolve_wasm_definition_tokens_in_context(
                DC_REQUEST_HOST_CAPABILITY_OP.to_u128(),
                &[
                    ctb_storage_minimal::shorthand::DcShorthand::Short(2576),
                    ctb_storage_minimal::shorthand::DcShorthand::parse(
                        FormatId::U8.shorthand(),
                    )?,
                ],
            )
            .context(
                "Missing System graph .WASM definition for Dc 2616 in context (2576, f203)",
            )?;
        let mut cap_doc = DcMstring::new();
        for tok in cap_tokens {
            cap_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
        }
        assert!(
            dcmstring_to_wasm_with_resolver(&cap_doc, resolver.as_ref())?
                .starts_with(b"\0asm"),
            "Dc 2616 (RequestHostCapabilityOp) in-graph .WASM target must pass the lowered WASM document repertoire filter"
        );

        // 2. Non-deterministic `.WASM*` instructions (float ops, trunc_sat_f*, float SIMD, relaxed SIMD)
        //    and reserved/untagged WASM Dcs are rejected fail-closed:
        for nondet_short in [
            689_u32, // f32.load
            690,     // f64.load
            703,     // f32.store
            704,     // f64.store
            714,     // f32.const
            715,     // f64.const
            738,     // f32.eq
            786,     // f32.abs
            805,     // f64.sqrt
            815,     // i32.trunc_f32_s
            825,     // f32.convert_i32_s
            835,     // i32.reinterpret_f32
            1159,    // i32.trunc_sat_f32_s (0xFC 0x00)
            1161,    // i32.trunc_sat_f64_s (0xFC 0x02)
            1434,    // f32x4.splat (0xFD)
            1480,    // f32x4.eq (0xFD)
            1644,    // f32x4.add (0xFD)
            1654,    // f64x2.sqrt (0xFD)
            1671,    // i8x16.relaxed_swizzle (0xFD 0x100)
            653,     // WASM Reserved 0x06
        ] {
            let mut bad = DcMstring::new();
            bad.push_char(DC_BEGIN_WASM_PROGRAM);
            bad.push_char(DcChar::from_short(nondet_short));
            bad.push_char(DC_END_WASM_PROGRAM);
            assert!(
                dcmstring_to_wasm_with_resolver(&bad, resolver.as_ref())
                    .is_err(),
                "Non-deterministic/untagged WASM Dc {nondet_short} must be rejected"
            );
        }

        // 3. Non-deterministic float Format Dcs (`Float` `f213`, `FloatIeee754` `f348`) are rejected as valtypes:
        for float_fmt in [FormatId::Float, FormatId::FloatIeee754] {
            let fmt_dc = DcChar::from_u128(float_fmt.dc_id().unwrap());
            let mut bad_sig = DcMstring::new();
            bad_sig.push_char(DC_BEGIN_LITERAL);
            bad_sig.push_char(DC_BEGIN_TYPE_DEF);
            bad_sig.push_char(DC_TYPE_ROUTINE);
            bad_sig.push_char(fmt_dc);
            bad_sig.push_char(DC_END_TYPE_DEF);
            bad_sig.push_char(DC_WASM_NOP);
            bad_sig.push_char(DC_END_LITERAL);
            assert!(
                dcmstring_to_wasm_with_resolver(&bad_sig, resolver.as_ref())
                    .is_err(),
                "Float format {:?} must be rejected in WASM signature",
                float_fmt
            );
        }

        // 4. Disallowed non-WASM Dcs (e.g. `Dc 256` `LangSay`) in a lowered WASM document are rejected:
        let mut non_wasm_doc = DcMstring::new();
        non_wasm_doc.push_char(DC_BEGIN_WASM_PROGRAM);
        non_wasm_doc.push_char(DC_LANG_SAY);
        non_wasm_doc.push_char(DC_END_WASM_PROGRAM);
        let non_wasm_err =
            dcmstring_to_wasm_with_resolver(&non_wasm_doc, resolver.as_ref())
                .unwrap_err();
        assert!(
            non_wasm_err.to_string().contains("WASM-lowered document"),
            "Unexpected error for disallowed non-WASM Dc: {non_wasm_err}"
        );

        // 5. Both WAT -> Dc-WASM lowering and raw `.wasm` binaries using `f32`/`f64` opcodes,
        //    `trunc_sat_f*`, or `f32`/`f64` types/locals/globals/blocktypes are rejected:
        for bad_wat in [
            r#"(module (func (export "main") (result i32) (f32.const 1.0) (drop) (i32.const 0)))"#,
            r#"(module (func (export "main") (result i32) (i32.trunc_sat_f64_s (f64.const 0.0))))"#,
            r#"(module (func (export "main") (result i32) (local f32) (i32.const 0)))"#,
            r#"(module (global f64 (f64.const 0.0)) (func (export "main") (result i32) (i32.const 0)))"#,
            r#"(module (func $h (param f32)) (func (export "main") (result i32) (i32.const 0)))"#,
        ] {
            assert!(
                crate::converters::wat::wat_to_wasm(bad_wat).is_err(),
                "WAT module with floating-point type/op must be rejected during Dc-WASM lowering: {bad_wat}"
            );
        }

        // Raw `\0asm` binary cases exercising `instrument_wasm_module_bytes` directly:
        // (a) `f32.const 0.0; drop; i32.const 0` (`0x43 00 00 00 00 1A 41 00 0B`)
        let raw_f32_const_wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07, 0x08, 0x01,
            0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x0a, 0x0c, 0x01, 0x0a,
            0x00, 0x43, 0x00, 0x00, 0x00, 0x00, 0x1a, 0x41, 0x00, 0x0b,
        ];
        // (b) `(local f32); i32.const 0` (`0x01 0x01 0x7D 0x41 0x00 0x0B`)
        let raw_f32_local_wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07, 0x08, 0x01,
            0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x0a, 0x08, 0x01, 0x06,
            0x01, 0x01, 0x7d, 0x41, 0x00, 0x0b,
        ];
        // (c) `(func (result f64) ...)` (`0x60 0x00 0x01 0x7C` in Type section)
        let raw_f64_sig_wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7c, 0x03, 0x02, 0x01, 0x00, 0x0a, 0x0d, 0x01,
            0x0b, 0x00, 0x44, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x0b,
        ];
        for (label, raw_wasm) in [
            ("f32.const", raw_f32_const_wasm),
            ("f32 local", raw_f32_local_wasm),
            ("f64 signature", raw_f64_sig_wasm),
        ] {
            assert!(
                crate::converters::wasm::instrument_wasm_module_bytes(raw_wasm)
                    .is_err(),
                "Raw WASM module ({label}) must be rejected by instrument_wasm_module_bytes"
            );
        }
        Ok(())
    }
}
