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

//! Host `SharedWasmTaskQuota` state, `tinywasm` continuation yield-stub wiring,
//! and bridge to the in-graph Stage 1 compute-quota instrumenter
//! (`std/runtime/wasm_quota_v3::instrumentWasmModuleMailbox`).
//!
//! Note: `SharedWasmTaskQuota` and `build_suspendable_tinywasm_module` are
//! retained from the retired host `wasm_quota.rs` module while all V2 and V3
//! WebAssembly bytecode instrumentation runs from unlowered System-graph source.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use anyhow::anyhow;
use ctb_formats_dcdata::syntax::SyntaxRuleResolver;
use ctb_formats_dcdata::tinywasm::types::{
    ConstInstruction, DataKind, ElementItem, Export, ExternalKind, FuncType,
    Global, GlobalType, Import, ImportKind, Instruction, MemoryArch,
    TinyWasmModule, ValType,
};
use sha2::{Digest, Sha256};

use crate::BootstrapKernelVersion;

use super::{
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    WasmBytesStepOutcome, WasmResourceInterruption,
};

/// Exported `i64` global holding the remaining portable compute quota units.
pub const CTB_QUOTA_REMAINING_EXPORT: &str = "__ctb_quota_remaining";
/// Exported `i64` global holding the compute quota units consumed in the current run.
pub const CTB_QUOTA_CONSUMED_EXPORT: &str = "__ctb_quota_consumed";
/// Exported `i32` global indicating interruption status:
/// `0 = none`, `1 = ComputeQuotaExhausted`, `2 = MemoryLimitExceeded`, `3 = TableLimitExceeded`.
pub const CTB_EXHAUSTED_EXPORT: &str = "__ctb_exhausted";
/// Exported `i64` global recording the 1-based ordinal of the interrupted operation
/// (or requested total pages/elements on physical growth exhaustion).
pub const CTB_INTERRUPTED_OP_EXPORT: &str = "__ctb_interrupted_op";
/// Exported `i64` global recording the compute cost required by the interrupted operation.
pub const CTB_REQUIRED_COST_EXPORT: &str = "__ctb_required_cost";
/// Exported `i64` global tracking the 1-based ordinal of metered operations executed.
pub const CTB_OP_ORDINAL_EXPORT: &str = "__ctb_op_ordinal";
/// Exported `i64` global tracking total allocated 64 KiB pages across all module memories.
pub const CTB_TOTAL_MEM_PAGES_EXPORT: &str = "__ctb_total_mem_pages";
/// Exported `i64` global holding the logical maximum 64 KiB pages (`max_memory_pages`).
pub const CTB_MAX_MEM_PAGES_EXPORT: &str = "__ctb_max_mem_pages";
/// Exported `i64` global holding the physical host allocation cap in 64 KiB pages.
pub const CTB_PHYS_MAX_MEM_PAGES_EXPORT: &str = "__ctb_phys_max_mem_pages";
/// Exported `i64` global tracking total allocated elements across all module tables.
pub const CTB_TOTAL_TABLE_ELEMS_EXPORT: &str = "__ctb_total_table_elems";
/// Exported `i64` global holding the logical maximum table elements (`max_table_elements`).
pub const CTB_MAX_TABLE_ELEMS_EXPORT: &str = "__ctb_max_table_elems";
/// Exported `i64` global holding the physical host allocation cap in table elements.
pub const CTB_PHYS_MAX_TABLE_ELEMS_EXPORT: &str = "__ctb_phys_max_table_elems";
/// Exported `i64` global specifying the 1-based operation ordinal at which portable
/// single-threaded continuation replay begins charging quota (`0` = charge from op 1).
pub const CTB_RESUME_TARGET_OP_EXPORT: &str = "__ctb_resume_target_op";
/// Exported function name used when a module's `Start` section (`section 8`) is hoisted
/// for explicit metered execution.
pub const CTB_WASM_START_EXPORT: &str = "__ctb_wasm_start";
/// Internal host import module name used by [`DcWasmSession`] to suspend and resume
/// live intra-step continuations on compute-quota exhaustion and host capability requests.
pub const CTB_HOST_IMPORT_MODULE: &str = "__ctb_host";
/// Internal host import function name used to suspend on compute-quota exhaustion.
pub const CTB_HOST_SUSPEND_IMPORT_NAME: &str = "__ctb_suspend_on_quota";
/// Internal host import function name used to suspend for a mid-step host capability request.
pub const CTB_HOST_CAPABILITY_IMPORT_NAME: &str = "__ctb_request_capability";
/// Internal host import function name used to check and suspend on deterministic or asynchronous intra-step push preemption.
pub const CTB_HOST_PREEMPT_IMPORT_NAME: &str = "__ctb_preempt_check";
/// Internal `parsed_suspendable` mutable `i64` global holding the active preemption target `op_ordinal` (`0` = disarmed, `u64::MAX` = poll async flag).
pub const CTB_PREEMPT_TARGET_OP_EXPORT: &str = "__ctb_preempt_target_op";
/// Optional guest `() -> ()` stub export rewritten in `parsed_suspendable` to invoke
/// [`CTB_HOST_CAPABILITY_IMPORT_NAME`], keeping standard modules zero-import `.wasm`.
pub const CTB_CAPABILITY_YIELD_EXPORT: &str = "__ctb_capability_yield";
/// Guest `() -> ()` stub export emitted by both V2 (`wasm_quota_v2.sl3`) and V3
/// (`f1680` / `wasm_quota_v3.sl3`) instrumented modules and rewritten in
/// `parsed_suspendable` to invoke [`CTB_HOST_SUSPEND_IMPORT_NAME`].
pub const CTB_SUSPEND_YIELD_EXPORT: &str = "__ctb_suspend_yield";
/// Exported `(i64) -> ()` V3 quota deduction helper emitted by `f1680`.
pub const CTB_V3_DEDUCT_EXPORT: &str = "__ctb_v3_deduct";
/// Exported `() -> ()` V3 1-unit quota deduction helper emitted by `f1680`.
pub const CTB_V3_DEDUCT_1_EXPORT: &str = "__ctb_v3_deduct_1";

/// Permanent System-block entity ID for `std/runtime/wasm_quota_v3::instrumentWasmModuleMailbox`.
const DEFAULT_INSTRUMENT_MAILBOX_DC_ID: u128 = 8_590_058_656;
/// Fallback System-block revision where `std/runtime/wasm_quota_v3::instrumentWasmModuleMailbox`
/// (`l8590058656`) was wired into the graph, used only if `kernel_pin.sr3` is unavailable in a
/// synthetic test graph.
const FALLBACK_FIRST_IN_GRAPH_QUOTA_INSTRUMENTER_PIN: u128 = 8_590_060_388;

/// Metadata and instrumented `.wasm` bytes produced by [`instrument_wasm_module_bytes`].
#[derive(Debug, Clone)]
pub struct InstrumentedWasmModule {
    /// Standard WebAssembly binary with embedded portable compute-quota and
    /// logical/physical memory & table growth accounting.
    pub wasm_bytes: Vec<u8>,
    /// Validated `TinyWasmModule` parsed from [`Self::wasm_bytes`].
    pub parsed_instrumented: TinyWasmModule,
    /// `TinyWasmModule` with [`CTB_SUSPEND_YIELD_EXPORT`] and [`CTB_CAPABILITY_YIELD_EXPORT`]
    /// patched to invoke host continuation imports.
    pub parsed_suspendable: TinyWasmModule,
    /// Whether the original module contained a `Start` section (hoisted to
    /// [`CTB_WASM_START_EXPORT`]).
    pub has_start_func: bool,
    /// Sum of initial 64 KiB pages declared across all memories in the module.
    pub initial_memory_pages: usize,
    /// Sum of initial elements declared across all tables in the module.
    pub initial_table_elements: usize,
    /// Highest byte offset covered by active data segments on memory 0.
    pub static_data_end: usize,
    /// Number of guest-defined globals (before the 13 appended `__ctb_*` globals).
    pub num_guest_globals: usize,
    /// Number of linear memories declared in the module.
    pub num_memories: usize,
    /// Number of tables declared in the module.
    pub num_tables: usize,
}

/// Mutable state inside a [`SharedWasmTaskQuota`].
#[derive(Debug, Clone)]
pub struct SharedWasmTaskQuotaState {
    /// Active compiled supervisor resource limits for the current task boundary.
    pub active_limits: DcWasmResourceLimits,
    /// Staged supervisor resource limits waiting to take effect at the next explicit
    /// task or step boundary (never applied mid-execution).
    pub staged_boundary_limits: Option<DcWasmResourceLimits>,
    /// Monotonically increasing epoch ordering quota grants, boundary updates,
    /// and child-task quota allocations/reclamations.
    pub grant_epoch: u64,
    /// Remaining compute quota units available across the shared task.
    pub remaining_compute_quota: u64,
    /// Active compute quota limit (initial limit plus any granted increases).
    pub current_compute_quota_limit: u64,
    /// Optional outer (`HEAD`) supervisor cumulative compute-quota ceiling
    /// enforced mid-step across all sessions attached to this shared task.
    pub outer_compute_quota_limit: Option<u64>,
    /// Total compute quota units executed across all sessions attached to this task.
    pub total_instructions_executed: u64,
    /// Cumulative output bytes emitted across all sessions attached to this task.
    pub cumulative_output_bytes: usize,
    /// Maximum cumulative output bytes allowed across the shared task.
    pub max_session_output_bytes: usize,
    /// Most recent resource interruption raised by any session attached to this task.
    pub last_resource_interruption: Option<WasmResourceInterruption>,
}

/// Shared task-level compute and output quota tracker used to ensure that
/// repeated or nested helper invocations within a single document evaluation task
/// deduct from one shared allowance rather than silently replenishing quotas.
#[derive(Debug, Clone)]
pub struct SharedWasmTaskQuota {
    inner: Arc<Mutex<SharedWasmTaskQuotaState>>,
}

impl SharedWasmTaskQuota {
    /// Creates a new [`SharedWasmTaskQuota`] initialized from `limits`.
    #[must_use]
    pub fn new(limits: DcWasmResourceLimits) -> Self {
        Self {
            inner: Arc::new(Mutex::new(SharedWasmTaskQuotaState {
                active_limits: limits,
                staged_boundary_limits: None,
                grant_epoch: 0,
                remaining_compute_quota: limits.max_instructions_per_step,
                current_compute_quota_limit: limits.max_instructions_per_step,
                outer_compute_quota_limit: None,
                total_instructions_executed: 0,
                cumulative_output_bytes: 0,
                max_session_output_bytes: limits.max_session_output_bytes,
                last_resource_interruption: None,
            })),
        }
    }

    /// Returns a snapshot of the active [`DcWasmResourceLimits`] enforced by this shared task quota.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn active_limits(&self) -> Result<DcWasmResourceLimits> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        Ok(guard.active_limits)
    }

    /// Increases the shared compute quota by `additional_units` and advances `grant_epoch`.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn increase_compute_quota(&self, additional_units: u64) -> Result<u64> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        guard.remaining_compute_quota = guard
            .remaining_compute_quota
            .saturating_add(additional_units);
        guard.current_compute_quota_limit = guard
            .current_compute_quota_limit
            .saturating_add(additional_units);
        guard.active_limits.max_instructions_per_step =
            guard.current_compute_quota_limit;
        guard.grant_epoch = guard.grant_epoch.saturating_add(1);
        Ok(guard.grant_epoch)
    }

    /// Configures or clears the optional outer (`HEAD`) supervisor cumulative
    /// compute-quota ceiling on this shared task.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn set_outer_compute_quota_limit(
        &self,
        limit: Option<u64>,
    ) -> Result<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        guard.outer_compute_quota_limit = limit;
        guard.grant_epoch = guard.grant_epoch.saturating_add(1);
        Ok(())
    }

    /// Increases the active outer (`HEAD`) supervisor compute-quota ceiling by
    /// `additional_units` (when configured) and advances `grant_epoch`.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn increase_outer_compute_quota(
        &self,
        additional_units: u64,
    ) -> Result<Option<u64>> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        if let Some(cur) = guard.outer_compute_quota_limit {
            let next = cur.saturating_add(additional_units);
            guard.outer_compute_quota_limit = Some(next);
            guard.grant_epoch = guard.grant_epoch.saturating_add(1);
            Ok(Some(next))
        } else {
            Ok(None)
        }
    }

    /// Stages updated [`DcWasmResourceLimits`] to be applied at the next explicit
    /// task or step boundary via [`Self::apply_staged_boundary_limits`].
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn stage_boundary_limits(
        &self,
        next_limits: DcWasmResourceLimits,
    ) -> Result<()> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        guard.staged_boundary_limits = Some(next_limits);
        Ok(())
    }

    /// Applies any staged [`DcWasmResourceLimits`] at an explicit task or step boundary.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn apply_staged_boundary_limits(
        &self,
    ) -> Result<Option<(DcWasmResourceLimits, u64)>> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        let Some(next_limits) = guard.staged_boundary_limits.take() else {
            return Ok(None);
        };
        guard.active_limits = next_limits;
        guard.current_compute_quota_limit =
            next_limits.max_instructions_per_step;
        guard.remaining_compute_quota = next_limits
            .max_instructions_per_step
            .saturating_sub(guard.total_instructions_executed);
        guard.max_session_output_bytes = next_limits.max_session_output_bytes;
        guard.grant_epoch = guard.grant_epoch.saturating_add(1);
        Ok(Some((next_limits, guard.grant_epoch)))
    }

    /// Deterministically carves out a child [`SharedWasmTaskQuota`] from this parent task's
    /// remaining compute and output allowance at a task boundary, advancing `grant_epoch`.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn allocate_child_task_quota(
        &self,
        requested_compute_quota: u64,
        requested_output_bytes: usize,
    ) -> Result<(Self, u64)> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        let base_granted =
            requested_compute_quota.min(guard.remaining_compute_quota);
        let granted_compute =
            if let Some(outer_lim) = guard.outer_compute_quota_limit {
                let outer_rem =
                    outer_lim.saturating_sub(guard.total_instructions_executed);
                base_granted.min(outer_rem)
            } else {
                base_granted
            };
        let remaining_output_budget = guard
            .max_session_output_bytes
            .saturating_sub(guard.cumulative_output_bytes);
        let granted_output =
            requested_output_bytes.min(remaining_output_budget);

        guard.remaining_compute_quota = guard
            .remaining_compute_quota
            .saturating_sub(granted_compute);
        guard.grant_epoch = guard.grant_epoch.saturating_add(1);
        let epoch = guard.grant_epoch;

        let child_limits = guard
            .active_limits
            .with_max_instructions_per_step(granted_compute)
            .with_max_session_output_bytes(granted_output);
        Ok((Self::new(child_limits), epoch))
    }

    /// Reclaims unconsumed compute quota from a completed or interrupted child task
    /// back into this parent task and advances `grant_epoch`.
    ///
    /// # Errors
    /// Returns an error if either shared quota mutex is poisoned.
    pub fn reclaim_child_task_quota(&self, child: &Self) -> Result<u64> {
        let (child_remaining, child_executed, child_output, child_interruption) = {
            let mut child_guard = child.inner.lock().map_err(|_| {
                anyhow!("Child SharedWasmTaskQuota mutex poisoned")
            })?;
            let rem = child_guard.remaining_compute_quota;
            let exec = child_guard.total_instructions_executed;
            let out = child_guard.cumulative_output_bytes;
            let intr = child_guard.last_resource_interruption.clone();
            child_guard.remaining_compute_quota = 0;
            (rem, exec, out, intr)
        };
        let mut guard = self.inner.lock().map_err(|_| {
            anyhow!("Parent SharedWasmTaskQuota mutex poisoned")
        })?;
        guard.remaining_compute_quota = guard
            .remaining_compute_quota
            .saturating_add(child_remaining);
        guard.total_instructions_executed = guard
            .total_instructions_executed
            .saturating_add(child_executed);
        guard.cumulative_output_bytes =
            guard.cumulative_output_bytes.saturating_add(child_output);
        if let Some(intr) = child_interruption {
            guard.last_resource_interruption = Some(intr);
        }
        guard.grant_epoch = guard.grant_epoch.saturating_add(1);
        Ok(guard.grant_epoch)
    }

    /// Returns a snapshot of the current [`SharedWasmTaskQuotaState`].
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned.
    pub fn snapshot(&self) -> Result<SharedWasmTaskQuotaState> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        Ok(guard.clone())
    }

    pub(crate) fn with_lock<T>(
        &self,
        f: impl FnOnce(&mut SharedWasmTaskQuotaState) -> T,
    ) -> Result<T> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| anyhow!("SharedWasmTaskQuota mutex poisoned"))?;
        Ok(f(&mut guard))
    }
}

thread_local! {
    static IN_COLD_BOOT_INSTRUMENTER: Cell<bool> = const { Cell::new(false) };
}

struct ColdBootInstrumenterGuard;

impl Drop for ColdBootInstrumenterGuard {
    fn drop(&mut self) {
        IN_COLD_BOOT_INSTRUMENTER.with(|c| c.set(false));
    }
}

fn eval_const_offset(
    instr: &ConstInstruction,
    globals: &[Global],
) -> Option<usize> {
    match instr {
        ConstInstruction::I32Const(v) => {
            usize::try_from(u32::from_le_bytes(v.to_le_bytes())).ok()
        }
        ConstInstruction::I64Const(v) => {
            usize::try_from(u64::from_le_bytes(v.to_le_bytes())).ok()
        }
        ConstInstruction::GlobalGet(idx) => {
            let g_idx = usize::try_from(*idx).ok()?;
            let g = globals.get(g_idx)?;
            eval_const_offset(&g.init, globals)
        }
        _ => None,
    }
}

fn compute_static_data_end(parsed: &TinyWasmModule) -> usize {
    let mut max_end = 0usize;
    for seg in &parsed.data {
        if let DataKind::Active { mem: 0, offset } = &seg.kind
            && !seg.data.is_empty()
            && let Some(start) = eval_const_offset(offset, &parsed.globals)
        {
            let end = start.saturating_add(seg.data.len());
            max_end = max_end.max(end);
        }
    }
    max_end
}

fn ensure_tinywasm_valtype_deterministic(
    vt: ValType,
    resolver: Option<&dyn ctb_formats_dcdata::syntax::SyntaxRuleResolver>,
) -> Result<()> {
    let byte = match vt {
        ValType::I32 => 0x7F,
        ValType::I64 => 0x7E,
        ValType::F32 => 0x7D,
        ValType::F64 => 0x7C,
        ValType::V128 => 0x7B,
        ValType::RefFunc => 0x70,
        ValType::RefExtern => 0x6F,
    };
    BootstrapKernelVersion::V1
        .ensure_wasm_valtype_byte_supported_with_resolver(byte, resolver)
}

fn validate_module_determinism_surface(
    parsed: &TinyWasmModule,
    resolver: Option<&dyn ctb_formats_dcdata::syntax::SyntaxRuleResolver>,
) -> Result<()> {
    ensure!(
        parsed.imports.is_empty(),
        "WebAssembly host imports are not supported"
    );
    for ft in &parsed.func_types {
        for &vt in ft.params.iter().chain(ft.results.iter()) {
            ensure_tinywasm_valtype_deterministic(vt, resolver)?;
        }
    }
    for glob in &parsed.globals {
        ensure_tinywasm_valtype_deterministic(glob.ty.ty, resolver)?;
        ensure!(
            !matches!(
                glob.init,
                ConstInstruction::F32Const(_) | ConstInstruction::F64Const(_)
            ),
            "Non-deterministic floating-point global initializer is prohibited in BootstrapKernelVersion::V1"
        );
    }
    for func in &parsed.funcs {
        for &vt in func.ty.params.iter().chain(func.ty.results.iter()) {
            ensure_tinywasm_valtype_deterministic(vt, resolver)?;
        }
    }
    ensure!(
        parsed
            .memory_types
            .iter()
            .all(|memory| memory.arch == MemoryArch::I32),
        "WebAssembly memory64 is not supported"
    );
    Ok(())
}

fn splice_preempt_check_into_deduct(
    func: &mut ctb_formats_dcdata::tinywasm::types::WasmFunction,
    expected_params: &[ValType],
    op_ordinal_global_idx: Option<u32>,
    preempt_global_idx: u32,
    host_preempt_func_idx: u32,
    cost_push_instr: Instruction,
) {
    if func.ty.params.as_ref() != expected_params || !func.ty.results.is_empty()
    {
        return;
    }
    let Some(&[
        Instruction::GlobalGet(g1),
        Instruction::I64Const(1),
        Instruction::I64Add,
        Instruction::GlobalSet64(g2),
        Instruction::GlobalGet(g3),
        Instruction::GlobalGet(_),
        Instruction::I64LtU,
        Instruction::If(0, 2),
        Instruction::Return,
        Instruction::EndBlockFrame,
    ]) = func.instructions.get(0..10)
    else {
        return;
    };
    if !op_ordinal_global_idx.is_none_or(|og| g1 == og && g2 == og && g3 == og)
    {
        return;
    }
    let old = func.instructions.clone().into_vec();
    let mut patched = Vec::with_capacity(old.len().saturating_add(7));
    if let Some(prefix) = old.get(..10) {
        patched.extend_from_slice(prefix);
    }
    patched.extend_from_slice(&[
        Instruction::GlobalGet(preempt_global_idx),
        Instruction::I64Const(0),
        Instruction::I64Ne,
        Instruction::If(0, 3),
        cost_push_instr,
        Instruction::Call(host_preempt_func_idx),
        Instruction::EndBlockFrame,
    ]);
    if let Some(suffix) = old.get(10..) {
        patched.extend_from_slice(suffix);
    }
    func.instructions = patched.into_boxed_slice();
}

fn build_suspendable_tinywasm_module(
    parsed_instrumented: &TinyWasmModule,
) -> Result<TinyWasmModule> {
    let mut module = parsed_instrumented.clone();
    let mut func_types = module.func_types.into_vec();
    let suspend_type_idx = u32::try_from(func_types.len())?;
    func_types.push(FuncType {
        params: Box::new([]),
        results: Box::new([]),
    });
    let preempt_type_idx = u32::try_from(func_types.len())?;
    func_types.push(FuncType {
        params: Box::new([ValType::I64]),
        results: Box::new([]),
    });
    module.func_types = func_types.into_boxed_slice();

    let host_suspend_func_idx = 0u32;
    let host_capability_func_idx = 1u32;
    let host_preempt_func_idx = 2u32;
    let import_shift = 3u32;
    let mut imports = module.imports.into_vec();
    imports.push(Import {
        module: Box::from(CTB_HOST_IMPORT_MODULE),
        name: Box::from(CTB_HOST_SUSPEND_IMPORT_NAME),
        kind: ImportKind::Function(suspend_type_idx),
    });
    imports.push(Import {
        module: Box::from(CTB_HOST_IMPORT_MODULE),
        name: Box::from(CTB_HOST_CAPABILITY_IMPORT_NAME),
        kind: ImportKind::Function(suspend_type_idx),
    });
    imports.push(Import {
        module: Box::from(CTB_HOST_IMPORT_MODULE),
        name: Box::from(CTB_HOST_PREEMPT_IMPORT_NAME),
        kind: ImportKind::Function(preempt_type_idx),
    });
    module.imports = imports.into_boxed_slice();

    if let Some(start) = &mut module.start_func {
        *start = start.saturating_add(import_shift);
    }
    let mut exports = module.exports.into_vec();
    let mut suspend_yield_def_idx: Option<u32> = None;
    let mut capability_yield_def_idx: Option<u32> = None;
    let mut v3_deduct_def_idx: Option<u32> = None;
    let mut v3_deduct_1_def_idx: Option<u32> = None;
    let mut op_ordinal_global_idx: Option<u32> = None;
    for exp in &mut exports {
        if exp.name.as_ref() == CTB_SUSPEND_YIELD_EXPORT {
            ensure!(
                exp.kind == ExternalKind::Func,
                "Reserved export '{}' must be a function",
                CTB_SUSPEND_YIELD_EXPORT
            );
            suspend_yield_def_idx = Some(exp.index);
        } else if exp.name.as_ref() == CTB_CAPABILITY_YIELD_EXPORT {
            ensure!(
                exp.kind == ExternalKind::Func,
                "Reserved export '{}' must be a function",
                CTB_CAPABILITY_YIELD_EXPORT
            );
            capability_yield_def_idx = Some(exp.index);
        } else if exp.name.as_ref() == CTB_V3_DEDUCT_EXPORT
            && exp.kind == ExternalKind::Func
        {
            v3_deduct_def_idx = Some(exp.index);
        } else if exp.name.as_ref() == CTB_V3_DEDUCT_1_EXPORT
            && exp.kind == ExternalKind::Func
        {
            v3_deduct_1_def_idx = Some(exp.index);
        } else if exp.name.as_ref() == CTB_OP_ORDINAL_EXPORT
            && exp.kind == ExternalKind::Global
        {
            op_ordinal_global_idx = Some(exp.index);
        }
        if exp.kind == ExternalKind::Func {
            exp.index = exp.index.saturating_add(import_shift);
        }
    }

    let mut globals = module.globals.into_vec();
    for glob in &mut globals {
        if let ConstInstruction::RefFunc(idx) = &mut glob.init {
            *idx = idx.saturating_add(import_shift);
        }
    }
    let preempt_global_idx = u32::try_from(globals.len())?;
    globals.push(Global {
        ty: GlobalType {
            mutable: true,
            ty: ValType::I64,
        },
        init: ConstInstruction::I64Const(0),
    });
    exports.push(Export {
        name: Box::from(CTB_PREEMPT_TARGET_OP_EXPORT),
        kind: ExternalKind::Global,
        index: preempt_global_idx,
    });
    module.exports = exports.into_boxed_slice();
    module.globals = globals.into_boxed_slice();

    let mut elements = module.elements.into_vec();
    for elem in &mut elements {
        let mut items = elem.items.clone().into_vec();
        for item in &mut items {
            match item {
                ElementItem::Func(idx)
                | ElementItem::Expr(ConstInstruction::RefFunc(idx)) => {
                    *idx = idx.saturating_add(import_shift);
                }
                _ => {}
            }
        }
        elem.items = items.into_boxed_slice();
    }
    module.elements = elements.into_boxed_slice();

    let mut funcs = module.funcs.into_vec();
    for func in &mut funcs {
        let mut instrs = func.instructions.clone().into_vec();
        for instr in &mut instrs {
            match instr {
                Instruction::Call(idx)
                | Instruction::ReturnCall(idx)
                | Instruction::RefFunc(idx) => {
                    *idx = idx.saturating_add(import_shift);
                }
                _ => {}
            }
        }
        func.instructions = instrs.into_boxed_slice();
    }

    if let Some(y_idx) = suspend_yield_def_idx {
        let yield_def = funcs.get_mut(usize::try_from(y_idx)?).context(
            "Missing $__ctb_suspend_yield function in instrumented module",
        )?;
        ensure!(
            yield_def.ty.params.is_empty() && yield_def.ty.results.is_empty(),
            "Reserved export '{}' must have WebAssembly signature () -> ()",
            CTB_SUSPEND_YIELD_EXPORT
        );
        yield_def.instructions = Box::new([
            Instruction::Call(host_suspend_func_idx),
            Instruction::Return,
        ]);
    }

    if let Some(y_idx) = capability_yield_def_idx {
        let yield_def = funcs.get_mut(usize::try_from(y_idx)?).context(
            "Missing $__ctb_capability_yield function in instrumented module",
        )?;
        ensure!(
            yield_def.ty.params.is_empty() && yield_def.ty.results.is_empty(),
            "Reserved export '{}' must have WebAssembly signature () -> ()",
            CTB_CAPABILITY_YIELD_EXPORT
        );
        yield_def.instructions = Box::new([
            Instruction::Call(host_capability_func_idx),
            Instruction::Return,
        ]);
    }

    let deduct_def_opt = v3_deduct_def_idx
        .or_else(|| suspend_yield_def_idx.and_then(|y| y.checked_add(1)));
    let deduct_1_def_opt = v3_deduct_1_def_idx
        .or_else(|| suspend_yield_def_idx.and_then(|y| y.checked_add(2)));
    if let Some(d_idx) = deduct_def_opt
        && let Some(func) = usize::try_from(d_idx)
            .ok()
            .and_then(|i| funcs.get_mut(i))
    {
        splice_preempt_check_into_deduct(
            func,
            &[ValType::I64],
            op_ordinal_global_idx,
            preempt_global_idx,
            host_preempt_func_idx,
            Instruction::LocalGet64(0),
        );
    }
    if let Some(d1_idx) = deduct_1_def_opt
        && let Some(func) = usize::try_from(d1_idx)
            .ok()
            .and_then(|i| funcs.get_mut(i))
    {
        splice_preempt_check_into_deduct(
            func,
            &[],
            op_ordinal_global_idx,
            preempt_global_idx,
            host_preempt_func_idx,
            Instruction::I64Const(1),
        );
    }
    module.funcs = funcs.into_boxed_slice();

    Ok(module)
}

fn build_instrumented_record_from_bytes(
    instrumented_bytes: Vec<u8>,
    resolver: Option<&dyn ctb_formats_dcdata::syntax::SyntaxRuleResolver>,
) -> Result<InstrumentedWasmModule> {
    let parsed_instrumented =
        ctb_formats_dcdata::tinywasm::parser::Parser::new()
            .parse_module_bytes(&instrumented_bytes)
            .map_err(|error| {
                anyhow!(
                    "Failed to validate instrumented WebAssembly module: {error:?}"
                )
            })?;
    validate_module_determinism_surface(&parsed_instrumented, resolver)?;
    let initial_memory_pages = parsed_instrumented
        .memory_types
        .iter()
        .try_fold(0usize, |total: usize, memory| -> Result<usize> {
            total
                .checked_add(usize::try_from(memory.page_count_initial)?)
                .context("Initial WASM memory page count overflow")
        })?;
    let initial_table_elements = parsed_instrumented
        .table_types
        .iter()
        .try_fold(0usize, |total: usize, table| -> Result<usize> {
            total
                .checked_add(usize::try_from(table.size_initial)?)
                .context("Initial WASM table element count overflow")
        })?;
    let static_data_end = compute_static_data_end(&parsed_instrumented);
    let num_guest_globals =
        parsed_instrumented.globals.len().saturating_sub(13);
    let num_memories = parsed_instrumented.memory_types.len();
    let num_tables = parsed_instrumented.table_types.len();
    let has_start_func = parsed_instrumented
        .exports
        .iter()
        .any(|exp| exp.name.as_ref() == CTB_WASM_START_EXPORT);
    let parsed_suspendable =
        build_suspendable_tinywasm_module(&parsed_instrumented)?;
    Ok(InstrumentedWasmModule {
        wasm_bytes: instrumented_bytes,
        parsed_instrumented,
        parsed_suspendable,
        has_start_func,
        initial_memory_pages,
        initial_table_elements,
        static_data_end,
        num_guest_globals,
        num_memories,
        num_tables,
    })
}

/// Minimal `TinyWasmModule` global-export shim used strictly during the 1-time
/// pure-TinyWasm cold-boot of `f1683` and `f1680` to compile
/// `std/runtime/wasm_quota_v3::instrumentWasmModuleMailbox` from unlowered source.
fn build_cold_boot_tinywasm_module(
    wasm_bytes: &[u8],
    resolver: Option<&dyn ctb_formats_dcdata::syntax::SyntaxRuleResolver>,
) -> Result<InstrumentedWasmModule> {
    let mut parsed = ctb_formats_dcdata::tinywasm::parser::Parser::new()
        .parse_module_bytes(wasm_bytes)
        .map_err(|error| {
            anyhow!("Failed to parse cold-boot WebAssembly module: {error:?}")
        })?;
    validate_module_determinism_surface(&parsed, resolver)?;
    let initial_memory_pages = parsed.memory_types.iter().try_fold(
        0usize,
        |total: usize, memory| -> Result<usize> {
            total
                .checked_add(usize::try_from(memory.page_count_initial)?)
                .context("Initial WASM memory page count overflow")
        },
    )?;
    let initial_table_elements = parsed.table_types.iter().try_fold(
        0usize,
        |total: usize, table| -> Result<usize> {
            total
                .checked_add(usize::try_from(table.size_initial)?)
                .context("Initial WASM table element count overflow")
        },
    )?;
    let has_quota_globals = parsed
        .exports
        .iter()
        .any(|exp| exp.name.as_ref() == CTB_QUOTA_REMAINING_EXPORT);
    let num_guest_globals = if has_quota_globals {
        parsed.globals.len().saturating_sub(13)
    } else {
        let base = parsed.globals.len();
        let mut globals = parsed.globals.into_vec();
        let mut exports = parsed.exports.into_vec();
        let specs: [(&str, ValType, ConstInstruction); 13] = [
            (
                CTB_QUOTA_REMAINING_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(0),
            ),
            (
                CTB_QUOTA_CONSUMED_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(0),
            ),
            (
                CTB_EXHAUSTED_EXPORT,
                ValType::I32,
                ConstInstruction::I32Const(0),
            ),
            (
                CTB_INTERRUPTED_OP_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(0),
            ),
            (
                CTB_REQUIRED_COST_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(0),
            ),
            (
                CTB_OP_ORDINAL_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(0),
            ),
            (
                CTB_TOTAL_MEM_PAGES_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(i64::try_from(initial_memory_pages)?),
            ),
            (
                CTB_MAX_MEM_PAGES_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(65_536),
            ),
            (
                CTB_PHYS_MAX_MEM_PAGES_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(65_536),
            ),
            (
                CTB_TOTAL_TABLE_ELEMS_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(i64::try_from(
                    initial_table_elements,
                )?),
            ),
            (
                CTB_MAX_TABLE_ELEMS_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(10_000_000),
            ),
            (
                CTB_PHYS_MAX_TABLE_ELEMS_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(10_000_000),
            ),
            (
                CTB_RESUME_TARGET_OP_EXPORT,
                ValType::I64,
                ConstInstruction::I64Const(0),
            ),
        ];
        for (name, ty, init) in specs {
            let idx = u32::try_from(globals.len())?;
            globals.push(Global {
                ty: GlobalType { mutable: true, ty },
                init,
            });
            exports.push(Export {
                name: Box::from(name),
                kind: ExternalKind::Global,
                index: idx,
            });
        }
        parsed.globals = globals.into_boxed_slice();
        parsed.exports = exports.into_boxed_slice();
        base
    };
    let static_data_end = compute_static_data_end(&parsed);
    let num_memories = parsed.memory_types.len();
    let num_tables = parsed.table_types.len();
    let has_start_func = parsed.start_func.is_some();
    let parsed_suspendable = build_suspendable_tinywasm_module(&parsed)?;
    Ok(InstrumentedWasmModule {
        wasm_bytes: wasm_bytes.to_vec(),
        parsed_instrumented: parsed,
        parsed_suspendable,
        has_start_func,
        initial_memory_pages,
        initial_table_elements,
        static_data_end,
        num_guest_globals,
        num_memories,
        num_tables,
    })
}

fn unpack_instrumenter_mailbox_output(out: &[u8]) -> Result<Vec<u8>> {
    let (&tag, payload) = out.split_first().context(
        "In-graph wasm_quota_v3::instrumentWasmModuleMailbox returned empty output",
    )?;
    if tag == 1 {
        Ok(payload.to_vec())
    } else {
        bail!(
            "{}",
            String::from_utf8_lossy(payload)
        )
    }
}

fn resolve_instrumenter_dc_id(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> u128 {
    type Key = (u64, Option<u128>);
    static CACHE: OnceLock<Mutex<HashMap<Key, u128>>> = OnceLock::new();

    let key: Key = (sg.instance_id(), sg.system_block_most_recent_node_id());
    let map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = map.lock()
        && let Some(&cached) = guard.get(&key)
    {
        return cached;
    }

    let ns = [
        "std".to_owned(),
        "runtime".to_owned(),
        "wasm_quota_v3".to_owned(),
    ];
    let dc_id = sg
        .resolve_stagel_namespace_exports(&ns)
        .ok()
        .and_then(|exports| {
            exports
                .get("instrumentWasmModuleMailbox")
                .and_then(|v| v.first().copied())
                .and_then(|sh| sh.to_global_id().ok())
        })
        // Reason for fallback: permanent allocated entity ID of
        // `std/runtime/wasm_quota_v3::instrumentWasmModuleMailbox` in the bundled seed graph.
        .unwrap_or(DEFAULT_INSTRUMENT_MAILBOX_DC_ID);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 128 {
            guard.clear();
        }
        guard.insert(key, dc_id);
    }
    dc_id
}

pub(super) fn is_stage1_quota_instrumenter_routine_dc(
    routine_dc: crate::DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> bool {
    let gid = routine_dc.to_u128();
    gid == DEFAULT_INSTRUMENT_MAILBOX_DC_ID
        || gid == resolve_instrumenter_dc_id(sg)
}

fn resolve_instrumenter_target(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
    use ctb_formats_dcdata::seed_graph::{
        SystemWasmSubstituteTarget, SystemWasmSubstituteTargetKind,
    };
    use ctb_storage_minimal::shorthand::DcShorthand;

    let dc_id = resolve_instrumenter_dc_id(sg);
    SystemWasmSubstituteTarget {
        subject: DcShorthand::from_global_id(dc_id),
        global_id: dc_id,
        defining_node_id: 0,
        kind: SystemWasmSubstituteTargetKind::StageLRoutineBytes,
    }
}

fn cold_boot_self_finalized_instrumenter(
    resolver: &dyn ctb_formats_dcdata::syntax::SyntaxRuleResolver,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    sub_target: &ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget,
    limits: DcWasmResourceLimits,
) -> Result<(Vec<u8>, Arc<InstrumentedWasmModule>)> {
    static COLD_BOOT_INSTRUMENTER: OnceLock<
        Mutex<
            HashMap<
                (Option<u128>, u128),
                (Vec<u8>, Arc<InstrumentedWasmModule>),
            >,
        >,
    > = OnceLock::new();

    let watermark = sg.system_block_most_recent_node_id();
    let cache_key = (watermark, sub_target.defining_node_id);
    let cold_cache =
        COLD_BOOT_INSTRUMENTER.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(guard) = cold_cache.lock()
        && let Some((bytes, module)) = guard.get(&cache_key)
    {
        return Ok((bytes.clone(), Arc::clone(module)));
    }

    IN_COLD_BOOT_INSTRUMENTER.with(|c| c.set(true));
    let _guard = ColdBootInstrumenterGuard;

    let raw_wasm =
        super::compile_system_substitute_target_wasm_bytes(sub_target, resolver)
            .context(
                "Failed to cold-boot in-graph wasm_quota_v3::instrumentWasmModuleMailbox from unlowered source",
            )?;
    let empty_doc = crate::DcMstring::new();
    let mut self_session = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &raw_wasm,
        &empty_doc,
        watermark,
        limits,
        DcWasmExecutionBackend::ForceTinyWasm,
    )?;
    self_session.provide_input_bytes(&raw_wasm)?;
    let WasmBytesStepOutcome::Complete(self_out) = self_session.step_bytes()?
    else {
        bail!(
            "Cold-boot self-finalization of wasm_quota_v3::instrumentWasmModuleMailbox did not complete in 1 step"
        );
    };
    let finalized_bytes = unpack_instrumenter_mailbox_output(&self_out)?;
    let finalized_module = Arc::new(build_instrumented_record_from_bytes(
        finalized_bytes.clone(),
        Some(resolver),
    )?);
    drop(_guard);

    if let Ok(mut guard) = cold_cache.lock() {
        if guard.len() >= 16 {
            guard.clear();
        }
        guard.insert(cache_key, (finalized_bytes.clone(), Arc::clone(&finalized_module)));
    }
    Ok((finalized_bytes, finalized_module))
}

/// Validates and instruments a standard WebAssembly module binary with portable
/// `deduct-before-effect` compute-quota accounting and logical/physical memory
/// and table growth guards by invoking the in-graph Stage 1
/// `std/runtime/wasm_quota_v3::instrumentWasmModuleMailbox` routine at `HEAD`.
///
/// # Errors
/// Returns an error if `wasm_bytes` is not a valid WebAssembly module, declares
/// host imports or `memory64`, declares any reserved `"__ctb_*"` export, or uses
/// unsupported non-deterministic opcodes.
pub fn instrument_wasm_module_bytes(
    wasm_bytes: &[u8],
) -> Result<InstrumentedWasmModule> {
    instrument_wasm_module_bytes_with_resolver(wasm_bytes, None)
}

/// Validates and instruments a standard WebAssembly module binary using the
/// pinned `std/runtime/wasm_quota_v3::instrumentWasmModuleMailbox` routine and
/// `@deterministic()` allowlist from `resolver` (clamped to
/// `FIRST_IN_GRAPH_QUOTA_INSTRUMENTER_PIN` for pre-instrumenter snapshots).
///
/// # Errors
/// Returns an error if `wasm_bytes` is not a valid WebAssembly module, declares
/// host imports or `memory64`, declares any reserved `"__ctb_*"` export, or uses
/// unsupported non-deterministic opcodes.
pub fn instrument_wasm_module_bytes_with_resolver(
    wasm_bytes: &[u8],
    resolver: Option<&dyn ctb_formats_dcdata::syntax::SyntaxRuleResolver>,
) -> Result<InstrumentedWasmModule> {
    const MAX_CACHED_MODULE_BYTES: usize = 16 * 1024 * 1024;
    const MAX_CACHE_ENTRIES: usize = if cfg!(target_pointer_width = "32") {
        16
    } else {
        128
    };
    static CACHE: OnceLock<
        Mutex<
            HashMap<(Option<u128>, u128, [u8; 32]), Arc<InstrumentedWasmModule>>,
        >,
    > = OnceLock::new();

    if IN_COLD_BOOT_INSTRUMENTER.with(Cell::get) {
        return build_cold_boot_tinywasm_module(wasm_bytes, resolver);
    }

    // Reason for fallback: `kernel_pin_constant_u128` reads `std/runtime/kernel_pin` from the
    // bundled seed graph; fallback preserves unit tests running without the bundled snapshot.
    let first_in_graph_quota_instrumenter_pin = super::kernel_pin_constant_u128(
        "firstInGraphQuotaInstrumenterPin",
    )
    .unwrap_or(FALLBACK_FIRST_IN_GRAPH_QUOTA_INSTRUMENTER_PIN);

    let held_res;
    let eff_res: &dyn ctb_formats_dcdata::syntax::SyntaxRuleResolver =
        if let Some(res) = resolver {
            if let Some(sg) = res.seed_graph() {
                let wm = sg.system_block_most_recent_node_id();
                let probe = resolve_instrumenter_target(sg);
                let probe_exceeds_wm = probe
                    .subject
                    .to_global_id()
                    .ok()
                    .zip(wm)
                    .is_some_and(|(pid, w)| pid > w);
                if probe_exceeds_wm
                    || (sg.is_pure_bundled_system_snapshot()
                        && wm.is_some_and(|w| {
                            w < first_in_graph_quota_instrumenter_pin
                        }))
                {
                    held_res = ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                        first_in_graph_quota_instrumenter_pin,
                    )?;
                    held_res.as_ref()
                } else if sg
                    .resolve_stagel_decomposition_tokens(probe.subject)?
                    .is_some()
                {
                    res
                } else {
                    held_res = ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                        first_in_graph_quota_instrumenter_pin,
                    )?;
                    held_res.as_ref()
                }
            } else {
                held_res = ctb_formats_dcdata::syntax::default_syntax_resolver()
                    .clone();
                held_res.as_ref()
            }
        } else {
            held_res = ctb_formats_dcdata::syntax::default_syntax_resolver()
                .clone();
            held_res.as_ref()
        };

    let sg = eff_res
        .seed_graph()
        .context("Syntax resolver missing SeedGraphIndex")?;
    let watermark = sg.system_block_most_recent_node_id();
    let mut sub_target = resolve_instrumenter_target(sg);
    let (defining_node_id, _) = sg
        .resolve_stagel_decomposition_tokens(sub_target.subject)?
        .context(
            "Missing StageL decomposition for wasm_quota_v3::instrumentWasmModuleMailbox",
        )?;
    sub_target.defining_node_id = defining_node_id;

    let cache_map = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let opt_key = (wasm_bytes.len() <= MAX_CACHED_MODULE_BYTES).then(|| {
        let sha: [u8; 32] = Sha256::digest(wasm_bytes).into();
        (watermark, defining_node_id, sha)
    });
    if let Some(key) = opt_key
        && let Ok(guard) = cache_map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok((**hit).clone());
    }

    let instrumenter_limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(2_000_000_000)
        .with_max_memory_pages(8192)
        .with_max_step_output_bytes(64 * 1024 * 1024)
        .with_max_session_output_bytes(64 * 1024 * 1024);

    let backend =
        super::effective_wasm_execution_backend(DcWasmExecutionBackend::Auto);
    let sub_desc = if backend == DcWasmExecutionBackend::Auto {
        #[cfg(any(test, feature = "wasm-substitutes"))]
        ctb_wasm_substitutes::ensure_registered();
        super::lookup_cached_graph_target_substitute(sg, &sub_target)
            .ok()
            .flatten()
    } else {
        None
    };

    let empty_doc = crate::DcMstring::new();
    let mut session = if let Some(desc) = sub_desc {
        DcWasmSession::from_substitute_descriptor_with_limits(
            desc,
            &empty_doc,
            watermark,
            instrumenter_limits,
        )?
    } else {
        let (finalized_bytes, finalized_mod) =
            cold_boot_self_finalized_instrumenter(
                eff_res,
                sg,
                &sub_target,
                instrumenter_limits,
            )?;
        let self_key = (
            watermark,
            defining_node_id,
            Sha256::digest(&finalized_bytes).into(),
        );
        if let Ok(mut guard) = cache_map.lock() {
            guard.insert(self_key, finalized_mod);
        }
        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            &finalized_bytes,
            &empty_doc,
            watermark,
            instrumenter_limits,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?
    };

    session.provide_input_bytes(wasm_bytes)?;
    let WasmBytesStepOutcome::Complete(out) = session.step_bytes()? else {
        bail!(
            "In-graph wasm_quota_v3::instrumentWasmModuleMailbox did not return Complete"
        );
    };
    let instrumented_bytes = unpack_instrumenter_mailbox_output(&out)?;
    let built = Arc::new(build_instrumented_record_from_bytes(
        instrumented_bytes,
        Some(eff_res),
    )?);

    if let Some(key) = opt_key
        && let Ok(mut guard) = cache_map.lock()
    {
        if guard.len() >= MAX_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&built));
    }
    Ok((*built).clone())
}
