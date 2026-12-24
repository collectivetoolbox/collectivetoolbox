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

//! Dc routine invocation profiler, graph StageR routine execution, and System WASM substitute compilation.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;
use std::sync::Arc;

/// Aggregated call statistics and return tokens recorded for a Dc routine invocation
/// when opt-in profiling ([`set_dc_routine_profiling_enabled`]) is active.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DcRoutineProfileEntry {
    /// Invoked routine Document Character.
    pub routine_dc: DcChar,
    /// Active `Dc 641` System-block snapshot pin, if any.
    pub most_recent_node_id: Option<u128>,
    /// Exact input / call parameter tokens supplied to the routine.
    pub call_tokens: Vec<DcChar>,
    /// Deterministic return tokens emitted by the routine.
    pub return_tokens: Vec<DcChar>,
    /// Number of invocations observed with these exact inputs.
    pub call_count: u64,
    /// Cumulative wall-clock execution time in nanoseconds across all observed calls.
    pub total_duration_ns: u128,
    /// Portable V2 compute units consumed by a single invocation, if known.
    pub executed_instructions: u64,
}

static DC_ROUTINE_PROFILING_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

static DC_ROUTINE_PROFILE_MAP: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<[u8; 32], DcRoutineProfileEntry>,
    >,
> = std::sync::OnceLock::new();

/// Enables or disables opt-in Dc routine invocation profiling for harvesting
/// frequent and expensive pure routine calls.
pub fn set_dc_routine_profiling_enabled(enabled: bool) {
    DC_ROUTINE_PROFILING_ENABLED
        .store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// Returns `true` when opt-in Dc routine invocation profiling is enabled.
#[must_use]
pub fn is_dc_routine_profiling_enabled() -> bool {
    DC_ROUTINE_PROFILING_ENABLED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Drains and returns all recorded [`DcRoutineProfileEntry`] items sorted by
/// descending cumulative execution time (`total_duration_ns`).
#[must_use]
pub fn take_dc_routine_profile_snapshot() -> Vec<DcRoutineProfileEntry> {
    let Some(lock) = DC_ROUTINE_PROFILE_MAP.get() else {
        return Vec::new();
    };
    let Ok(mut guard) = lock.lock() else {
        return Vec::new();
    };
    let mut entries: Vec<DcRoutineProfileEntry> =
        guard.drain().map(|(_, v)| v).collect();
    entries.sort_by(|a, b| {
        b.total_duration_ns
            .cmp(&a.total_duration_ns)
            .then_with(|| b.call_count.cmp(&a.call_count))
    });
    entries
}

/// Records a single Dc routine invocation into the opt-in profiler table.
pub fn record_dc_routine_invocation_profile(
    routine_dc: DcChar,
    most_recent_node_id: Option<u128>,
    call_tokens: &[DcChar],
    return_tokens: &[DcChar],
    duration_ns: u128,
    executed_instructions: u64,
) {
    if !is_dc_routine_profiling_enabled() {
        return;
    }
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-dc-routine-prof-v1");
    hasher.update(routine_dc.to_u128().to_le_bytes());
    match most_recent_node_id {
        Some(pin) => {
            hasher.update([1u8]);
            hasher.update(pin.to_le_bytes());
        }
        None => hasher.update([0u8]),
    }
    for &tok in call_tokens {
        hasher.update(tok.to_u128().to_le_bytes());
    }
    let key: [u8; 32] = hasher.finalize().into();
    let map = DC_ROUTINE_PROFILE_MAP.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(mut guard) = map.lock() {
        if let Some(existing) = guard.get_mut(&key) {
            existing.call_count = existing.call_count.saturating_add(1);
            existing.total_duration_ns =
                existing.total_duration_ns.saturating_add(duration_ns);
            if executed_instructions > 0 {
                existing.executed_instructions = executed_instructions;
            }
        } else if guard.len() < 4096 {
            guard.insert(
                key,
                DcRoutineProfileEntry {
                    routine_dc,
                    most_recent_node_id,
                    call_tokens: call_tokens.to_vec(),
                    return_tokens: return_tokens.to_vec(),
                    call_count: 1,
                    total_duration_ns: duration_ns,
                    executed_instructions,
                },
            );
        }
    }
}

/// Instantiates a [`DcWasmSession`] for a standalone computable Dc document
/// character/entity (`doc_dc`, such as `idiomatic-hello-world` `l8590053886`),
/// preferring the registered `ComputableDcDocument` native substitute when
/// `backend` resolves to `Auto` and lowering via `f1682 -> f1681 -> f1680` when
/// `ForceTinyWasm` is requested.
///
/// # Errors
/// Returns an error if `doc_dc` is not a computable Dc document in `resolver`
/// or if lowering/instantiation fails.
pub fn instantiate_graph_computable_dc_document_session_with_limits_and_backend(
    doc_dc: DcChar,
    input_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
    backend: DcWasmExecutionBackend,
) -> Result<Option<DcWasmSession>> {
    use ctb_formats_dcdata::seed_graph::{
        SystemWasmSubstituteTarget, SystemWasmSubstituteTargetKind,
    };
    use ctb_storage_minimal::shorthand::DcShorthand;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let subj = DcShorthand::from_global_id(doc_dc.to_u128());
    let Some((def_node_id, _)) =
        sg.resolve_computable_dc_document_decomposition_tokens(subj)?
    else {
        return Ok(None);
    };
    let most_recent = sg.system_block_most_recent_node_id();
    let backend = effective_wasm_execution_backend(backend);
    let target = SystemWasmSubstituteTarget {
        subject: subj,
        global_id: doc_dc.to_u128(),
        defining_node_id: def_node_id,
        kind: SystemWasmSubstituteTargetKind::ComputableDcDocument,
    };
    if backend == DcWasmExecutionBackend::Auto
        && let Ok(Some(desc)) = lookup_cached_graph_target_substitute(sg, &target)
    {
        // Reason for fallback: callers holding an unregistered stack-local SeedGraphIndex still need an owned Arc for lazy fallback compilation.
        let sg_clone = sg
            .try_upgrade_arc()
            .unwrap_or_else(|| Arc::new(sg.clone()));
        let lazy_target = target.clone();
        let loader: Arc<dyn Fn() -> Result<Vec<u8>> + Send + Sync> =
            Arc::new(move || {
                let res = ctb_formats_dcdata::syntax::DatasetRuleResolver::from_seed_graph_arc(
                    Arc::clone(&sg_clone),
                )?;
                compile_system_substitute_target_wasm_bytes(&lazy_target, &res)
            });
        return Ok(Some(
            DcWasmSession::from_substitute_descriptor_with_limits(
                desc,
                input_doc,
                most_recent,
                limits,
            )?
            .with_lazy_raw_wasm_loader(loader),
        ));
    }
    let wasm_bytes = compile_system_substitute_target_wasm_bytes(&target, resolver)?;
    Ok(Some(DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &wasm_bytes,
        input_doc,
        most_recent,
        limits,
        backend,
    )?))
}

/// Instantiates a [`DcWasmSession`] for a System-graph StageR 3 `(dcs -> dcs)`
/// routine (`routine_dc`, such as `Dc 1937 "Collective Toolbox Workspace"` or
/// `Dc 2608 "Convert Dc string to WASM"`), preferring the registered
/// precompiled substitute when available and falling back to pure-graph WASM
/// compilation.
///
/// Returns `Ok(None)` when `resolver` carries no [`SeedGraphIndex`] snapshot or
/// the snapshot predates `routine_dc` having an active StageL/StageR
/// decomposition.
///
/// # Errors
/// Returns an error if compiling or instantiating `routine_dc` fails.
pub fn instantiate_graph_stager_dcs_routine_session_with_limits(
    routine_dc: DcChar,
    input_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
) -> Result<Option<DcWasmSession>> {
    instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
        routine_dc,
        input_doc,
        resolver,
        limits,
        DcWasmExecutionBackend::Auto,
    )
}

/// Same as [`instantiate_graph_stager_dcs_routine_session_with_limits`],
/// selecting `backend` (`Auto` prefers registered native substitutes;
/// `ForceTinyWasm` forces bytecode execution in TinyWasm).
///
/// # Errors
/// Returns an error if compiling or instantiating `routine_dc` fails.
pub fn instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
    routine_dc: DcChar,
    input_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
    backend: DcWasmExecutionBackend,
) -> Result<Option<DcWasmSession>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let routine_sh = DcShorthand::from_global_id(routine_dc.to_u128());
    if sg
        .resolve_stagel_decomposition_tokens(routine_sh)?
        .is_none()
    {
        return Ok(None);
    }
    let most_recent = sg.system_block_most_recent_node_id();
    let backend = effective_wasm_execution_backend(backend);
    if backend == DcWasmExecutionBackend::Auto {
        let graph_target =
            ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
                subject: routine_sh,
                global_id: routine_dc.to_u128(),
                defining_node_id: 0,
                kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::StageRRoutineDcs,
            };
        if let Ok(Some(desc)) =
            lookup_cached_graph_target_substitute(sg, &graph_target)
        {
            // Reason for fallback: callers holding an unregistered stack-local SeedGraphIndex still need an owned Arc for lazy fallback compilation.
            let sg_clone = sg
                .try_upgrade_arc()
                .unwrap_or_else(|| Arc::new(sg.clone()));
            let loader: Arc<dyn Fn() -> Result<Vec<u8>> + Send + Sync> =
                Arc::new(move || {
                    let res = ctb_formats_dcdata::syntax::DatasetRuleResolver::from_seed_graph_arc(
                        Arc::clone(&sg_clone),
                    )?;
                    compile_and_cache_graph_stager_dcs_routine_to_wasm_bytes(
                        routine_dc,
                        sg_clone.as_ref(),
                        &res,
                    )?
                    .map(|arc| (*arc).clone())
                    .with_context(|| {
                        format!(
                            "Lazy WASM compilation for routine {} returned None",
                            routine_dc
                        )
                    })
                });
            return Ok(Some(
                DcWasmSession::from_substitute_descriptor_with_limits(
                    desc,
                    input_doc,
                    most_recent,
                    limits,
                )?
                .with_lazy_raw_wasm_loader(loader),
            ));
        }
    }
    let Some(wasm_bytes) =
        compile_and_cache_graph_stager_dcs_routine_to_wasm_bytes(
            routine_dc, sg, resolver,
        )?
    else {
        return Ok(None);
    };
    Ok(Some(DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        wasm_bytes.as_slice(),
        input_doc,
        most_recent,
        limits,
        backend,
    )?))
}

/// Executes a System-graph StageR 3 `(dcs -> dcs)` routine (`routine_dc`, such as
/// `Dc 2608 "Convert Dc string to WASM"` or `f19 "Semantic Dcs to text"`) via
/// [`DcWasmSession`] with Option B capability support (`Dc 1939` / `Dc 1940`),
/// charging runtime execution to `shared_quota`.
///
/// Returns `Ok(None)` when `resolver` carries no `SeedGraphIndex` snapshot or
/// the pinned snapshot predates `routine_dc` having an active StageR 3
/// decomposition, allowing callers to fall back strictly for pre-migration pins.
///
/// # Errors
/// Returns an error on bootstrap compilation failure, quota exhaustion
/// (`WasmResourceInterruption`), WASM runtime traps, or `Dc 552..Dc 553` error
/// records emitted by `routine_dc`.
pub fn run_graph_stager_dcs_routine_with_quota(
    routine_dc: DcChar,
    input_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<Option<DcMstring>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    static PURE_STAGER_DCS_ROUTINE_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<[u8; 32], CachedPureWasmConversion>,
        >,
    > = std::sync::OnceLock::new();

    const DIRECT_STAGER_DCS_MAX_INSTRUCTIONS: u64 = 4_000_000_000;
    const DIRECT_STAGER_DCS_MAX_MEMORY_PAGES: usize = 32768;
    const DIRECT_STAGER_DCS_MAX_STEP_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
    const DIRECT_STAGER_DCS_MAX_SESSION_OUTPUT_BYTES: usize = 64 * 1024 * 1024;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let routine_sh = DcShorthand::from_global_id(routine_dc.to_u128());
    if sg
        .resolve_stagel_decomposition_tokens(routine_sh)?
        .is_none()
    {
        return Ok(None);
    }

    let prof_start =
        is_dc_routine_profiling_enabled().then(std::time::Instant::now);

    let mut input_doc = DcMstring::new();
    for &tok in input_tokens {
        input_doc.push_char(tok);
    }
    let most_recent = sg.system_block_most_recent_node_id();
    // Reason for fallback: Direct un-metered host calls allocate a bounded
    // routine-step quota sufficient for self-hosted `f1680`/`f1681` and `Dc 1939` queries.
    let active_quota = shared_quota.unwrap_or_else(|| {
        SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(
                    DIRECT_STAGER_DCS_MAX_INSTRUCTIONS,
                )
                .with_max_memory_pages(DIRECT_STAGER_DCS_MAX_MEMORY_PAGES)
                .with_max_step_output_bytes(
                    DIRECT_STAGER_DCS_MAX_STEP_OUTPUT_BYTES,
                )
                .with_max_session_output_bytes(
                    DIRECT_STAGER_DCS_MAX_SESSION_OUTPUT_BYTES,
                )
                .with_max_capability_payload_bytes(
                    DIRECT_STAGER_DCS_MAX_STEP_OUTPUT_BYTES,
                ),
        )
    });
    let before_snap = active_quota.snapshot()?;
    let mut limits = before_snap.active_limits;
    limits.max_capability_payload_bytes = limits
        .max_capability_payload_bytes
        .max(limits.max_step_output_bytes);

    let cache_key = (input_doc.as_bytes().len()
        <= MAX_MEMOIZED_PURE_INPUT_BYTES)
        .then(|| {
            let mut hasher = Sha256::new();
            hasher.update(b"ctb-stager-dcs-routine-v1");
            hasher.update(WASM_RESOURCE_ACCOUNTING_VERSION.to_le_bytes());
            hasher.update(sg.instance_id().to_le_bytes());
            match most_recent {
                Some(pin) => {
                    hasher.update([1u8]);
                    hasher.update(pin.to_le_bytes());
                }
                None => hasher.update([0u8]),
            }
            hasher.update(routine_dc.to_u128().to_le_bytes());
            hasher.update(input_doc.as_bytes());
            let key: [u8; 32] = hasher.finalize().into();
            key
        });

    if let Some(ref key) = cache_key {
        let map_lock = PURE_STAGER_DCS_ROUTINE_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let cached_opt = map_lock.lock().ok().and_then(|g| g.get(key).cloned());
        if let Some(entry) = cached_opt
            && let Some(hit) = try_charge_cached_pure_conversion(
                &entry,
                &limits,
                Some(&active_quota),
            )?
        {
            if let Some(t0) = prof_start
                && let Ok(ret_str) = hit.to_dc_string()
            {
                let ret_chars: Vec<DcChar> = ret_str.chars().collect();
                record_dc_routine_invocation_profile(
                    routine_dc,
                    most_recent,
                    input_tokens,
                    &ret_chars,
                    t0.elapsed().as_nanos(),
                    entry.executed_instructions,
                );
            }
            if let Some(err_msg) =
                decode_dc_error_record_if_present(&hit, resolver)?
            {
                if routine_dc
                    == ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM
                {
                    bail!(
                        "Dc 2608 Convert Dc string to WASM failed: {err_msg}"
                    );
                }
                bail!("StageR 3 graph routine {routine_sh} failed: {err_msg}");
            }
            return Ok(Some(hit));
        }
    }

    let Some(mut session) =
        instantiate_graph_stager_dcs_routine_session_with_limits(
            routine_dc, &input_doc, resolver, limits,
        )?
    else {
        return Ok(None);
    };
    session.set_shared_task_quota(active_quota.clone())?;
    let output = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(active_quota.clone()),
    )?;
    let after_snap = active_quota.snapshot()?;
    let delta_instructions = after_snap
        .total_instructions_executed
        .saturating_sub(before_snap.total_instructions_executed);
    let delta_output_bytes = after_snap
        .cumulative_output_bytes
        .saturating_sub(before_snap.cumulative_output_bytes);
    if let Some(key) = cache_key
        && output.as_bytes().len() <= MAX_MEMOIZED_PURE_OUTPUT_BYTES
        && let Ok(peak_mem) = session.current_memory_pages()
    {
        let out_payload_len =
            output.as_bytes().len().saturating_sub(DCMM_HEADER_LEN);
        let entry = CachedPureWasmConversion {
            output_doc_bytes: std::sync::Arc::new(output.as_bytes().to_vec()),
            executed_instructions: delta_instructions,
            peak_memory_pages: peak_mem.max(64),
            peak_table_elements: session.current_table_elements(),
            max_step_output_bytes: out_payload_len.max(delta_output_bytes),
            total_output_payload_bytes: delta_output_bytes,
        };
        let map_lock = PURE_STAGER_DCS_ROUTINE_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        if let Ok(mut guard) = map_lock.lock() {
            if guard.len() >= MAX_MEMOIZED_PURE_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(key, entry);
        }
    }
    if let Some(t0) = prof_start
        && let Ok(ret_str) = output.to_dc_string()
    {
        let ret_chars: Vec<DcChar> = ret_str.chars().collect();
        record_dc_routine_invocation_profile(
            routine_dc,
            most_recent,
            input_tokens,
            &ret_chars,
            t0.elapsed().as_nanos(),
            delta_instructions,
        );
    }
    if let Some(err_msg) = decode_dc_error_record_if_present(&output, resolver)?
    {
        if routine_dc == ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM {
            bail!("Dc 2608 Convert Dc string to WASM failed: {err_msg}");
        }
        bail!("StageR 3 graph routine {routine_sh} failed: {err_msg}");
    }
    Ok(Some(output))
}

/// Reads a `u128` historical pin-floor constant (`firstStagerDc2608Pin`,
/// `firstGraphRuntimeDisplayPin`, `firstGraphRendererPin`,
/// `preDc2608BootstrapPin`, `firstStableBundlerPin`, `firstV3AccountingPin`)
/// directly from `std/runtime/kernel_pin` in the bundled System graph so the
/// graph remains the single source of truth with zero duplicate host constants.
///
/// # Errors
/// Returns an error if the bundled System graph cannot be loaded or `name` is
/// missing or not a `u128` literal routine in `std/runtime/kernel_pin`.
pub fn kernel_pin_constant_u128(name: &str) -> Result<u128> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<String, u128>>,
    > = std::sync::OnceLock::new();

    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(&cached) = guard.get(name)
    {
        return Ok(cached);
    }

    let sg = ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()?;
    let direct_id = match name {
        "firstStagerDc2608Pin" => Some(8_590_058_665_u128),
        "firstGraphRuntimeDisplayPin" => Some(8_590_058_666_u128),
        "firstGraphRendererPin" => Some(8_590_058_667_u128),
        "preDc2608BootstrapPin" => Some(8_590_058_668_u128),
        "firstStableBundlerPin" => Some(8_590_058_669_u128),
        "firstV3AccountingPin" => Some(8_590_058_670_u128),
        "firstInGraphDc1939Pin" => Some(8_590_064_678_u128),
        "firstInGraphQuotaInstrumenterPin" => Some(8_590_064_679_u128),
        "firstDcMixed3Pin" => Some(8_590_065_908_u128),
        _ => None,
    };
    let subj_sh = if let Some(id) = direct_id
        && sg
            .resolve_stagel_decomposition_tokens(DcShorthand::from_global_id(id))
            .ok()
            .flatten()
            .is_some()
    {
        DcShorthand::from_global_id(id)
    } else {
        let ns = [
            "std".to_owned(),
            "runtime".to_owned(),
            "kernel_pin".to_owned(),
        ];
        let exports = sg.resolve_stagel_namespace_exports(&ns)?;
        *exports
            .get(name)
            .and_then(|v| v.first())
            .with_context(|| {
                format!("Missing std/runtime/kernel_pin::{name} in System graph")
            })?
    };
    let (_, expanded) = sg
        .resolve_stagel_decomposition_tokens(subj_sh)?
        .with_context(|| {
            format!(
                "Missing StageR decomposition for std/runtime/kernel_pin::{name}"
            )
        })?;
    let mut idx = 0usize;
    let mut found: Option<u128> = None;
    while let Some(&tok) = expanded.get(idx) {
        if tok == DcChar::from_short(6) {
            idx = idx.saturating_add(2); // skip `Dc 6` and format tag (`f211`)
            let mut acc = 0u128;
            let mut saw_digit = false;
            while let Some(&dtok) = expanded.get(idx) {
                if dtok == DcChar::from_short(7) {
                    if saw_digit {
                        found = Some(acc);
                    }
                    break;
                }
                if let DcShorthand::Short(d @ 127..=190) =
                    DcShorthand::from_global_id(dtok.to_u128())
                {
                    acc = (acc << 6) | u128::from(d.saturating_sub(127));
                    saw_digit = true;
                }
                idx = idx.saturating_add(1);
            }
            if found.is_some() {
                break;
            }
        }
        idx = idx.saturating_add(1);
    }
    let val = found.with_context(|| {
        format!(
            "Failed to decode u128 constant from std/runtime/kernel_pin::{name}"
        )
    })?;
    if let Ok(mut guard) = map.lock() {
        guard.insert(name.to_owned(), val);
    }
    Ok(val)
}

/// Loads the frozen [`DatasetRuleResolver`](ctb_formats_dcdata::syntax::DatasetRuleResolver)
/// at `std/runtime/kernel_pin::preDc2608BootstrapPin`.
pub fn pre_dc_2608_bootstrap_syntax_resolver()
-> Result<std::sync::Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>> {
    ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
        kernel_pin_constant_u128("preDc2608BootstrapPin")?,
    )
}

/// Executes the System-graph StageR 3 implementation of `Dc 2608`
/// (`Convert Dc string to WASM`) via [`DcWasmSession`] with Option B
/// capability support (`Dc 1939` / `Dc 1940`), charging runtime execution to
/// `shared_quota`.
///
/// When `resolver`'s snapshot predates `Dc 2608` having an active StageR 3
/// decomposition, instantiates the frozen `Dc 2608` WASM at
/// `std/runtime/kernel_pin::preDc2608BootstrapPin` while executing all
/// `Dc 1939` / `Dc 1940` capabilities strictly against `resolver`.
///
/// # Errors
/// Returns an error on bootstrap compilation failure, quota exhaustion
/// (`WasmResourceInterruption`), WASM runtime traps, or `Dc 552..Dc 553` error
/// records emitted by `Dc 2608`.
pub fn run_graph_stager_dc_2608_with_quota(
    call_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<Option<DcMstring>> {
    const BOOTSTRAP_DC_2608_MAX_INSTRUCTIONS: u64 = 4_000_000_000;
    const BOOTSTRAP_DC_2608_MAX_MEMORY_PAGES: usize = 32768;
    const BOOTSTRAP_DC_2608_MAX_STEP_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
    const BOOTSTRAP_DC_2608_MAX_SESSION_OUTPUT_BYTES: usize = 64 * 1024 * 1024;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let first_stager_dc_2608_pin =
        kernel_pin_constant_u128("firstStagerDc2608Pin")?;
    let dc2608 = ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM;
    if sg
        .system_block_most_recent_node_id()
        .is_none_or(|pin| pin >= first_stager_dc_2608_pin)
    {
        if let Some(wasm_shorthands) =
            resolver.resolve_wasm_definition_tokens(dc2608.to_u128())
        {
            let output = run_graph_wasm_tokens_on_dc_slice_with_quota(
                wasm_shorthands,
                call_tokens,
                resolver,
                shared_quota,
            )?;
            if let Some(err_msg) =
                decode_dc_error_record_if_present(&output, resolver)?
            {
                bail!("Dc 2608 Convert Dc string to WASM failed: {err_msg}");
            }
            return Ok(Some(output));
        }
        return run_graph_stager_dcs_routine_with_quota(
            dc2608,
            call_tokens,
            resolver,
            shared_quota,
        );
    }

    let boot_res = pre_dc_2608_bootstrap_syntax_resolver()?;
    let mut input_doc = DcMstring::new();
    for &tok in call_tokens {
        input_doc.push_char(tok);
    }
    // Reason for fallback: Direct un-metered host calls allocate a bounded
    // routine-step quota sufficient for frozen `Dc 2608` bootstrap execution.
    let active_quota = shared_quota.unwrap_or_else(|| {
        SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(
                    BOOTSTRAP_DC_2608_MAX_INSTRUCTIONS,
                )
                .with_max_memory_pages(BOOTSTRAP_DC_2608_MAX_MEMORY_PAGES)
                .with_max_step_output_bytes(
                    BOOTSTRAP_DC_2608_MAX_STEP_OUTPUT_BYTES,
                )
                .with_max_session_output_bytes(
                    BOOTSTRAP_DC_2608_MAX_SESSION_OUTPUT_BYTES,
                )
                .with_max_capability_payload_bytes(
                    BOOTSTRAP_DC_2608_MAX_STEP_OUTPUT_BYTES,
                ),
        )
    });
    let mut limits = active_quota.snapshot()?.active_limits;
    limits.max_capability_payload_bytes = limits
        .max_capability_payload_bytes
        .max(limits.max_step_output_bytes);
    let mut session = instantiate_graph_stager_dcs_routine_session_with_limits(
        ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM,
        &input_doc,
        boot_res.as_ref(),
        limits,
    )?
    .context("Missing Dc 2608 routine at PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID")?;
    session.set_shared_task_quota(active_quota.clone())?;
    let output = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(active_quota),
    )?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&output, boot_res.as_ref())?
    {
        bail!("Dc 2608 Convert Dc string to WASM failed: {err_msg}");
    }
    Ok(Some(output))
}

/// Lowers and assembles the uninstrumented canonical `.wasm` bytes for a
/// discovered [`ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget`].
///
/// # Errors
/// Returns an error if `resolver` lacks a `SeedGraphIndex` or lowering/assembling
/// `target` fails.
pub fn compile_system_substitute_target_wasm_bytes(
    target: &ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    use ctb_formats_dcdata::seed_graph::{
        ActiveConverterBody, SystemWasmSubstituteTargetKind,
    };
    use ctb_storage_minimal::shorthand::DcShorthand;

    let sg = resolver
        .seed_graph()
        .context("Active SyntaxRuleResolver has no SeedGraphIndex")?;
    let target_dc = DcChar::from_u128(target.global_id);
    let wasm_bytes = match &target.kind {
        SystemWasmSubstituteTargetKind::SupervisorKernel => {
            let resolved = sg
                .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                    target.subject,
                ])?;
            let mut sup_doc = DcMstring::new();
            for tok in &resolved.definition_tokens {
                sup_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
            }
            dcmstring_to_wasm_with_resolver(&sup_doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StandaloneWasm => {
            let (_, tokens) = sg
                .resolve_wasm_helper_shorthand(target.subject)?
                .with_context(|| {
                    format!(
                        "Target {} (l{}) missing active standalone WASM decomposition",
                        target.subject, target.defining_node_id
                    )
                })?;
            let doc =
                expand_graph_wasm_shorthands_to_dcmstring(tokens, resolver)?;
            dcmstring_to_wasm_with_resolver(&doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StandaloneWasmValueNode { node_id } => {
            let node = sg.get_active_node(*node_id).with_context(|| {
                format!(
                    "Standalone WASM value node l{node_id} missing from snapshot"
                )
            })?;
            let doc = expand_graph_wasm_shorthands_to_dcmstring(
                &node.tokens,
                resolver,
            )?;
            let boot_res;
            let asm_res: &dyn SyntaxRuleResolver =
                if resolver.resolve_named_type("Routine").is_some() {
                    resolver
                } else {
                    boot_res =
                        super::pre_dc_2608_bootstrap_syntax_resolver()?;
                    boot_res.as_ref()
                };
            dcmstring_to_wasm_with_resolver(&doc, asm_res)
        }
        SystemWasmSubstituteTargetKind::WasmConverter { src, dst } => {
            let steps = sg.list_all_active_converter_steps()?;
            let step = steps
                .into_iter()
                .find(|s| s.subject == target.subject)
                .with_context(|| {
                    format!(
                        "WASM converter {} ({} -> {}, l{}) missing from System graph",
                        target.subject, src, dst, target.defining_node_id
                    )
                })?;
            let ActiveConverterBody::Wasm(tokens) = step.body else {
                bail!(
                    "Converter {} (l{}) is not a .WASM implementation",
                    target.subject,
                    target.defining_node_id
                );
            };
            let doc =
                expand_graph_wasm_shorthands_to_dcmstring(tokens, resolver)?;
            dcmstring_to_wasm_with_resolver(&doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StageLConverter { .. }
        | SystemWasmSubstituteTargetKind::StageLRoutineBytes => {
            let stagel_src_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
            );
            let wasm_dst_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
            let bundled = cached_bundle_stagel_converter_entry_for_wasm(
                target_dc, sg, resolver,
            )?;
            let Some((_, stagel_to_wasm_tokens)) = sg
                .resolve_active_converter_routine(stagel_src_sh, wasm_dst_sh)?
            else {
                bail!(
                    "Missing active StageL -> WASM converter routine f1680 in System graph"
                );
            };
            let raw_wasm_doc = run_graph_wasm_tokens_on_dc_slice_with_quota(
                stagel_to_wasm_tokens,
                &bundled,
                resolver,
                Some(default_substitute_compiler_quota()),
            )?;
            assemble_compiled_wasm_doc(&raw_wasm_doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StageRConverter { .. }
        | SystemWasmSubstituteTargetKind::StageRRoutineBytes => {
            let stager_src_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
            );
            let wasm_dst_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
            let chain = sg
                .resolve_active_converter_chain(stager_src_sh, wasm_dst_sh)?
                .context(
                    "Missing active StageR 3 -> WASM converter chain in System graph",
                )?;
            let bundled_entry = bundle_routine_entry_in_graph(
                target_dc,
                Some(ctb_formats_dcdata::dc::DC_STAGEL_LIST_TYPE),
                sg,
                resolver,
            )?;
            let raw_wasm_doc =
                run_graph_converter_chain_on_prebundled_dc_slice_with_quota(
                    &chain,
                    &bundled_entry,
                    sg,
                    resolver,
                    None,
                )?;
            assemble_compiled_wasm_doc(&raw_wasm_doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StageLRoutineDcs
        | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
            let compiled =
                compile_and_cache_graph_stager_dcs_routine_to_wasm_bytes(
                    target_dc,
                    sg,
                    resolver,
                )?
                .with_context(|| {
                    format!(
                        "Routine {} (l{}) missing active decomposition in System graph",
                        target.subject, target.defining_node_id
                    )
                })?;
            Ok(compiled.as_ref().clone())
        }
        SystemWasmSubstituteTargetKind::ComputableDcDocument => {
            let (_, doc_chars) = sg
                .resolve_computable_dc_document_decomposition_tokens(
                    target.subject,
                )?
                .with_context(|| {
                    format!(
                        "Computable Dc document {} (l{}) missing active decomposition in System graph",
                        target.subject, target.defining_node_id
                    )
                })?;
            let f1682_dc =
                DcChar::from_u128(DcShorthand::Format(1682).to_global_id()?);
            let sr3_mstr = run_graph_stager_dcs_routine_with_quota(
                f1682_dc,
                &doc_chars,
                resolver,
                None,
            )?
            .context(
                "Missing active f1682 (Dc string to StageR 3 Dcs) routine in System graph",
            )?;
            let sr3_chars: Vec<DcChar> =
                sr3_mstr.to_dc_string()?.chars().collect();
            let stager_src_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
            );
            let wasm_dst_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
            let chain = sg
                .resolve_active_converter_chain(stager_src_sh, wasm_dst_sh)?
                .context(
                    "Missing active StageR 3 -> WASM converter chain in System graph",
                )?;
            let raw_wasm_doc = run_graph_converter_chain_on_dc_slice_with_quota(
                &chain,
                &sr3_chars,
                sg,
                resolver,
                None,
            )?;
            assemble_compiled_wasm_doc(&raw_wasm_doc, resolver)
        }
    }?;
    #[cfg(any(test, feature = "wasm-substitutes"))]
    if let Ok(Some(desc)) = lookup_graph_target_substitute_any_backend(sg, target)
    {
        let wasm_sha256: [u8; 32] = Sha256::digest(&wasm_bytes).into();
        ctb_wasm_substitute_rt::register_substitute_wasm_sha256_alias(
            desc,
            wasm_sha256,
        );
    }
    Ok(wasm_bytes)
}

/// Purely assembles any active `.WASM` converters (`f1680`) and standalone `.WASM`
/// helpers (`f1683`) in `resolver`'s seed graph once per graph snapshot so their
/// `.wasm` SHA-256 aliases are registered before `Dc 1940` or shorthand execution.
pub(crate) fn maybe_hydrate_pure_wasm_converter_substitutes_for_resolver(
    resolver: &dyn SyntaxRuleResolver,
) {
    #[cfg(not(any(test, feature = "wasm-substitutes")))]
    {
        let _ = resolver;
    }

    #[cfg(any(test, feature = "wasm-substitutes"))]
    {
        use ctb_formats_dcdata::seed_graph::{
            ActiveConverterBody, SystemWasmSubstituteTarget,
            SystemWasmSubstituteTargetKind,
        };
        use ctb_storage_minimal::shorthand::DcShorthand;

        static HYDRATED_SNAPSHOTS: std::sync::OnceLock<
            std::sync::Mutex<std::collections::HashSet<(u64, u128)>>,
        > = std::sync::OnceLock::new();

        let Some(sg) = resolver.seed_graph() else {
            return;
        };
        let sg_id = seed_graph_cache_identity(sg);
        let seen = HYDRATED_SNAPSHOTS.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashSet::new())
        });
        let already = if let Ok(mut guard) = seen.lock() {
            if guard.len() >= 512 {
                guard.clear();
            }
            !guard.insert(sg_id)
        } else {
            true
        };
        if already {
            return;
        }

        if let Ok(steps) = sg.list_all_active_converter_steps() {
            for step in steps {
                let ActiveConverterBody::Wasm(tokens) = step.body else {
                    continue;
                };
                let Ok(gid) = step.subject.to_global_id() else {
                    continue;
                };
                let target = SystemWasmSubstituteTarget {
                    subject: step.subject,
                    global_id: gid,
                    defining_node_id: 0,
                    kind: SystemWasmSubstituteTargetKind::WasmConverter {
                        src: step.src,
                        dst: step.dst,
                    },
                };
                if let Ok(Some(desc)) =
                    lookup_graph_target_substitute_any_backend(sg, &target)
                    && let Ok(doc) = expand_graph_wasm_shorthands_to_dcmstring(
                        tokens, resolver,
                    )
                    && let Ok(wasm_bytes) =
                        dcmstring_to_wasm_with_resolver(&doc, resolver)
                {
                    let wasm_sha256: [u8; 32] =
                        Sha256::digest(&wasm_bytes).into();
                    ctb_wasm_substitute_rt::register_substitute_wasm_sha256_alias(
                        desc,
                        wasm_sha256,
                    );
                }
            }
        }

        if let Some(f1683_gid) =
            ctb_utilities::format_id::FormatId::BootstrapBundleStage1ForWasm
                .dc_id()
        {
            let f1683_sh = DcShorthand::from_global_id(f1683_gid);
            let target = SystemWasmSubstituteTarget {
                subject: f1683_sh,
                global_id: f1683_gid,
                defining_node_id: 0,
                kind: SystemWasmSubstituteTargetKind::StandaloneWasm,
            };
            if let Ok(Some(desc)) =
                lookup_graph_target_substitute_any_backend(sg, &target)
                && let Ok(Some((_, tokens))) =
                    sg.resolve_wasm_helper_shorthand(f1683_sh)
                && let Ok(doc) =
                    expand_graph_wasm_shorthands_to_dcmstring(tokens, resolver)
                && let Ok(wasm_bytes) =
                    dcmstring_to_wasm_with_resolver(&doc, resolver)
            {
                let wasm_sha256: [u8; 32] = Sha256::digest(&wasm_bytes).into();
                ctb_wasm_substitute_rt::register_substitute_wasm_sha256_alias(
                    desc,
                    wasm_sha256,
                );
            }
        }
    }
}

/// Inspects the trailing entry module of a bundled StageL 3 input stream passed
/// to an in-graph `Dc 1940` compiler call (such as `f1680`) and ensures any
/// referenced System-graph routine substitute at `resolver` has its authentic
/// `.wasm` bytecode SHA-256 alias registered before subsequent `Dc 1940`
/// execution of the compiled bytes.
pub(crate) fn maybe_hydrate_substitute_wasm_sha256_for_stagel_input(
    raw_child_input: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) {
    maybe_hydrate_pure_wasm_converter_substitutes_for_resolver(resolver);
    #[cfg(not(any(test, feature = "wasm-substitutes")))]
    {
        let _ = (raw_child_input, resolver);
    }

    #[cfg(any(test, feature = "wasm-substitutes"))]
    {
        use ctb_formats_dcdata::dc::{
            DC_BEGIN_MODULE, DC_BEGIN_ROUTINE_CALL, DC_END_MODULE, DC_ESCAPE,
        };
        use ctb_formats_dcdata::seed_graph::{
            SystemWasmSubstituteTarget, SystemWasmSubstituteTargetKind,
        };
        use ctb_storage_minimal::shorthand::DcShorthand;

        std::thread_local! {
            static IN_HYDRATION: std::cell::Cell<bool> =
                const { std::cell::Cell::new(false) };
        }
        struct HydrationGuard;
        impl Drop for HydrationGuard {
            fn drop(&mut self) {
                IN_HYDRATION.with(|f| f.set(false));
            }
        }
        static HYDRATED_TARGETS: std::sync::OnceLock<
            std::sync::Mutex<std::collections::HashSet<((u64, u128), u128)>>,
        > = std::sync::OnceLock::new();
        static MODULE_DELIM_BYTES: std::sync::OnceLock<(Vec<u8>, Vec<u8>)> =
            std::sync::OnceLock::new();

        if IN_HYDRATION.with(std::cell::Cell::get) {
            return;
        }
        let Some(sg) = resolver.seed_graph() else {
            return;
        };
        let payload = raw_child_input.payload_bytes();
        let (begin_bytes, end_bytes) = MODULE_DELIM_BYTES.get_or_init(|| {
            let mut b_str = DcString::new();
            b_str.push(DC_BEGIN_MODULE);
            let mut e_str = DcString::new();
            e_str.push(DC_END_MODULE);
            (b_str.as_bytes().to_vec(), e_str.as_bytes().to_vec())
        });
        if begin_bytes.is_empty() || !payload.ends_with(end_bytes.as_slice()) {
            return;
        }
        let search_start = payload.len().saturating_sub(4096);
        let Some(window_slice) = payload.get(search_start..) else {
            return;
        };
        let Some(rel_pos) = window_slice
            .windows(begin_bytes.len())
            .rposition(|w| w == begin_bytes.as_slice())
        else {
            return;
        };
        let Some(tail_bytes) = window_slice.get(rel_pos..) else {
            return;
        };
        let Ok(tail_str) = DcStr::from_bytes(tail_bytes) else {
            return;
        };

        let sg_id = seed_graph_cache_identity(sg);
        let hydrated_set = HYDRATED_TARGETS.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashSet::new())
        });

        let mut iter = tail_str.chars();
        while let Some(tok) = iter.next() {
            if tok != DC_BEGIN_ROUTINE_CALL {
                continue;
            }
            let Some(mut cand_dc) = iter.next() else {
                break;
            };
            if cand_dc == DC_ESCAPE {
                let Some(escaped) = iter.next() else {
                    break;
                };
                cand_dc = escaped;
            }
            let cand_gid = cand_dc.to_u128();
            let cand_sh = DcShorthand::from_global_id(cand_gid);
            if !matches!(
                cand_sh,
                DcShorthand::Short(_)
                    | DcShorthand::Format(_)
                    | DcShorthand::Long(8_589_934_592..=17_179_869_183)
            ) {
                continue;
            }
            let already_tried = if let Ok(mut guard) = hydrated_set.lock() {
                if guard.len() >= 4096 {
                    guard.clear();
                }
                !guard.insert((sg_id, cand_gid))
            } else {
                true
            };
            if already_tried {
                continue;
            }
            if !matches!(
                sg.resolve_stagel_decomposition_tokens(cand_sh),
                Ok(Some(_))
            ) {
                continue;
            }
            for kind in [
                SystemWasmSubstituteTargetKind::StageLRoutineBytes,
                SystemWasmSubstituteTargetKind::StageRRoutineDcs,
                SystemWasmSubstituteTargetKind::StageRRoutineBytes,
            ] {
                let cand_target = SystemWasmSubstituteTarget {
                    subject: cand_sh,
                    global_id: cand_gid,
                    defining_node_id: 0,
                    kind,
                };
                if let Ok(Some(desc)) =
                    lookup_graph_target_substitute_any_backend(sg, &cand_target)
                {
                    IN_HYDRATION.with(|f| f.set(true));
                    let _guard = HydrationGuard;
                    let _ = compile_system_substitute_target_wasm_bytes(
                        &cand_target,
                        resolver,
                    );
                    if super::bootstrap_bundler::has_distinct_alternate_primary_bundler(sg) {
                        super::bootstrap_bundler::with_alternate_primary_bundler(|| {
                            let _ = compile_system_substitute_target_wasm_bytes(
                                &cand_target,
                                resolver,
                            );
                        });
                    }
                    if matches!(
                        cand_target.kind,
                        SystemWasmSubstituteTargetKind::StageLRoutineBytes
                    ) && let Ok(Some(alt_wasm)) =
                        super::bootstrap_bundler::compile_primary_bundled_seed_stagel_routine_wasm_bytes_if_applicable(
                            DcChar::from_u128(cand_gid),
                            sg,
                            resolver,
                        )
                    {
                        let alt_sha256: [u8; 32] =
                            Sha256::digest(alt_wasm.as_slice()).into();
                        ctb_wasm_substitute_rt::register_substitute_wasm_sha256_alias(
                            desc,
                            alt_sha256,
                        );
                    }
                    break;
                }
            }
        }
    }
}

/// Lowers and assembles the uninstrumented canonical `.wasm` bytes for a
/// discovered [`ctb_formats_dcdata::seed_graph::GraphWasmSubstituteSnapshot`]
/// reconstructed at `snapshot.pin_node_id` from an ordered `GraphNode` slice.
///
/// If `snapshot.is_head` is `false` and a superseded/retracted historical draft
/// fails compilation, logs a warning and returns `Ok(None)` rather than failing
/// the entire substitute bundle.
///
/// # Errors
/// Returns an error if `snapshot.is_head` fails compilation or if reconstructing
/// the base resolver fails.
pub fn compile_graph_substitute_snapshot_wasm_bytes(
    ordered_nodes: &[ctb_formats_dcdata::graph_store::GraphNode],
    snapshot: &ctb_formats_dcdata::seed_graph::GraphWasmSubstituteSnapshot,
) -> Result<Option<Vec<u8>>> {
    let mut cache = std::collections::BTreeMap::new();
    compile_graph_substitute_snapshot_wasm_bytes_with_cache(
        ordered_nodes,
        snapshot,
        &mut cache,
    )
}

/// Like [`compile_graph_substitute_snapshot_wasm_bytes`], reusing reconstructed
/// `SeedGraphIndex` + `DatasetRuleResolver` snapshots across calls that share `pin_node_id`.
///
/// # Errors
/// Returns an error if `snapshot.is_head` fails compilation or if reconstructing
/// the base resolver fails.
pub fn compile_graph_substitute_snapshot_wasm_bytes_with_cache(
    ordered_nodes: &[ctb_formats_dcdata::graph_store::GraphNode],
    snapshot: &ctb_formats_dcdata::seed_graph::GraphWasmSubstituteSnapshot,
    resolver_cache: &mut std::collections::BTreeMap<
        u128,
        Option<std::sync::Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>>,
    >,
) -> Result<Option<Vec<u8>>> {
    use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
    use ctb_formats_dcdata::syntax::DatasetRuleResolver;
    use ctb_storage_minimal::global_graph_layout::{
        SYSTEM_REGION_END, SYSTEM_REGION_START,
    };

    let resolver_arc = if let Some(cached) =
        resolver_cache.get(&snapshot.pin_node_id)
    {
        match cached {
            Some(r) => std::sync::Arc::clone(r),
            None => return Ok(None),
        }
    } else if ordered_nodes.last().map(|n| n.id) == Some(snapshot.pin_node_id)
        && let Ok(shared_sg) = SeedGraphIndex::shared()
        && shared_sg.system_block_most_recent_node_id()
            == Some(snapshot.pin_node_id)
    {
        let arc = std::sync::Arc::clone(
            ctb_formats_dcdata::syntax::default_syntax_resolver(),
        );
        resolver_cache
            .insert(snapshot.pin_node_id, Some(std::sync::Arc::clone(&arc)));
        arc
    } else {
        let prefix_end =
            ordered_nodes.partition_point(|n| n.id <= snapshot.pin_node_id);
        let prefix = ordered_nodes
            .get(..prefix_end)
            .context("Snapshot pin_node_id partition_point out of bounds")?
            .to_vec();
        let sg = if (SYSTEM_REGION_START..=SYSTEM_REGION_END)
            .contains(&snapshot.pin_node_id)
        {
            SeedGraphIndex::from_bundled_nodes_at_most_recent(
                prefix,
                snapshot.pin_node_id,
            )
        } else {
            SeedGraphIndex::from_nodes_at_most_recent(
                prefix,
                snapshot.pin_node_id,
            )
        };
        let sg_arc = std::sync::Arc::new(sg);
        let wasm_begin_sh =
            ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
        let resolver_res: Result<DatasetRuleResolver> =
            match sg_arc.decode_syntax_rule_for_subject(wasm_begin_sh) {
                Ok(Some(_)) => DatasetRuleResolver::from_seed_graph_arc(
                    std::sync::Arc::clone(&sg_arc),
                ),
                Ok(None) => {
                    let mut base = DatasetRuleResolver::load_from_seed_graph()?;
                    base.set_seed_graph(std::sync::Arc::clone(&sg_arc));
                    Ok(base)
                }
                Err(err) => Err(err),
            };
        match resolver_res {
            Ok(r) => {
                const MAX_LIVE_CACHED_RESOLVERS: usize =
                    if cfg!(target_pointer_width = "32") {
                        1
                    } else {
                        2
                    };
                while resolver_cache.values().filter(|v| v.is_some()).count()
                    >= MAX_LIVE_CACHED_RESOLVERS
                {
                    let evict_key = resolver_cache
                        .iter()
                        .filter(|&(&k, v)| {
                            v.is_some() && k != snapshot.pin_node_id
                        })
                        .max_by_key(|&(&k, _)| k.abs_diff(snapshot.pin_node_id))
                        .map(|(&k, _)| k);
                    let Some(key) = evict_key else {
                        break;
                    };
                    resolver_cache.remove(&key);
                }
                let arc = std::sync::Arc::new(r);
                resolver_cache.insert(
                    snapshot.pin_node_id,
                    Some(std::sync::Arc::clone(&arc)),
                );
                arc
            }
            Err(err) if !snapshot.is_head => {
                warn_fmt!(
                    "Skipping historical substitute snapshot {} at l{}: resolver build failed: {err:#}",
                    snapshot.target.subject,
                    snapshot.pin_node_id
                );
                resolver_cache.insert(snapshot.pin_node_id, None);
                return Ok(None);
            }
            Err(err) => return Err(err),
        }
    };
    match compile_system_substitute_target_wasm_bytes(
        &snapshot.target,
        resolver_arc.as_ref(),
    ) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if !snapshot.is_head => {
            warn_fmt!(
                "Skipping historical substitute snapshot {} at l{}: {err:#}",
                snapshot.target.subject,
                snapshot.pin_node_id
            );
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

/// Lowers and assembles the uninstrumented canonical `.wasm` bytes for a
/// System-graph substitute target identified by its [`ctb_storage_minimal::shorthand::DcShorthand`].
///
/// # Errors
/// Returns an error if `subject` is not a discovered runnable target in `resolver`,
/// `resolver` lacks a `SeedGraphIndex`, or lowering/assembling the target fails.
pub fn compile_system_subject_wasm_bytes(
    subject: ctb_storage_minimal::shorthand::DcShorthand,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    let sg = resolver
        .seed_graph()
        .context("Active SyntaxRuleResolver has no SeedGraphIndex")?;
    let matched = sg
        .discover_system_wasm_substitute_target_for_subject(subject)?
        .with_context(|| {
            format!("Unknown System WASM substitute subject {subject}")
        })?;
    compile_system_substitute_target_wasm_bytes(&matched, resolver)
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
    fn test_pure_wasm_memoization_quota_fidelity_and_routine_profiler()
    -> Result<()> {
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (func (export "step") (result i32)
                (local $i i32)
                (loop $l
                  (local.set $i (i32.add (local.get $i) (i32.const 1)))
                  (br_if $l (i32.lt_u (local.get $i) (i32.const 8))))
                (i32.store8 (i32.const 512) (i32.const 0x20))
                (i32.store8 (i32.const 513) (i32.const 0x41))
                (i32.store (i32.const 8) (i32.const 512))
                (i32.store (i32.const 12) (i32.const 2))
                (i32.const 0)))
        "#;
        let wasm_bytes = crate::converters::wat::wat_to_wasm(wat)?;
        let mut input = DcMstring::new();
        input.push_char(DcChar::from_unicode(u32::from(b'x'))?);

        let q1 = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(10_000),
        );
        let out1 = run_wasm_bytes_pure_conversion_with_quota(
            &wasm_bytes,
            &input,
            None,
            Some(q1.clone()),
        )?;
        let snap1 = q1.snapshot()?;
        assert!(snap1.total_instructions_executed > 1);

        // Second call hits PURE_WASM_CONVERSION_CACHE and charges identical compute/output units.
        let q2 = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(10_000),
        );
        let out2 = run_wasm_bytes_pure_conversion_with_quota(
            &wasm_bytes,
            &input,
            None,
            Some(q2.clone()),
        )?;
        let snap2 = q2.snapshot()?;
        assert_eq!(out1, out2);
        assert_eq!(
            snap1.total_instructions_executed,
            snap2.total_instructions_executed
        );
        assert_eq!(
            snap1.cumulative_output_bytes,
            snap2.cumulative_output_bytes
        );

        // Tighter quota than cached cost falls through to VM execution and exhausts cleanly.
        let q_tight = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default().with_max_instructions_per_step(2),
        );
        assert!(
            run_wasm_bytes_pure_conversion_with_quota(
                &wasm_bytes,
                &input,
                None,
                Some(q_tight),
            )
            .is_err()
        );

        // Verify opt-in Dc routine invocation profiler aggregation.
        let _ = take_dc_routine_profile_snapshot();
        set_dc_routine_profiling_enabled(true);
        let routine_dc = DcChar::from_short(2608);
        let params = vec![DcChar::from_unicode(u32::from(b'a'))?];
        let ret = vec![DcChar::from_unicode(u32::from(b'A'))?];
        record_dc_routine_invocation_profile(
            routine_dc,
            Some(8_589_934_592),
            &params,
            &ret,
            1_500,
            42,
        );
        record_dc_routine_invocation_profile(
            routine_dc,
            Some(8_589_934_592),
            &params,
            &ret,
            2_500,
            42,
        );
        set_dc_routine_profiling_enabled(false);
        let entries = take_dc_routine_profile_snapshot();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].call_count, 2);
        assert_eq!(entries[0].total_duration_ns, 4_000);
        assert_eq!(entries[0].executed_instructions, 42);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_compile_system_dc_2608_head_and_earliest_stager_pin() -> Result<()>
    {
        use ctb_storage_minimal::shorthand::DcShorthand;

        let head_res = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let head_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Short(2608),
            head_res.as_ref(),
        )?;
        assert!(
            head_wasm.starts_with(b"\0asm"),
            "Expected valid WASM header for HEAD Dc 2608"
        );

        let early_res =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                8_589_993_361,
            )?;
        let early_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Short(2608),
            early_res.as_ref(),
        )?;
        assert!(
            early_wasm.starts_with(b"\0asm"),
            "Expected valid WASM header for earliest StageR Dc 2608 (l8589993361)"
        );

        // Commits `0c62a50a4`..`8853f856e` (`2026-11-21`, superseded in
        // `fe9d129bf` at `l8589997484`) left `dc:260` unclosed, authentically
        // failing `Dc 2608` compilation at `l8589995915`.
        let broken_res =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                8_589_995_915,
            )?;
        assert!(
            compile_system_subject_wasm_bytes(
                DcShorthand::Short(2608),
                broken_res.as_ref(),
            )
            .is_err(),
            "Expected authentic historic failure for StageR Dc 2608 at l8589995915"
        );

        let repaired_res =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                8_589_997_484,
            )?;
        let repaired_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Short(2608),
            repaired_res.as_ref(),
        )?;
        assert!(
            repaired_wasm.starts_with(b"\0asm"),
            "Expected valid WASM header for StageR Dc 2608 at l8589997484 (fe9d129bf)"
        );
        Ok(())
    }
}
