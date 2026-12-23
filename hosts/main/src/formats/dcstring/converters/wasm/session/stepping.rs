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

//! Resumable step execution and pure-conversion memoization for [`DcWasmSession`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl DcWasmSession {

    /// Executes one pure-compute quantum by calling the module's exported `"step"` (or `"main"`)
    /// function (or resuming its live suspended continuation after a compute-quota increase)
    /// and decoding the output [`DcMstring`] from linear memory according to the returned
    /// [`WasmStepStatus`].
    ///
    /// # Errors
    /// Returns an error if the WASM function traps, exhausts its portable compute quota,
    /// returns an invalid status code, exceeds single-step or cumulative output byte budgets, or
    /// writes an out-of-bounds or malformed Dc output slice.
    pub fn step(&mut self) -> Result<WasmStepOutcome> {
        match self.step_bytes()? {
            WasmBytesStepOutcome::Complete(out_bytes) => {
                let out_doc = decode_output_bytes_to_dcmstring(&out_bytes)?;
                Ok(WasmStepOutcome::Complete(out_doc))
            }
            WasmBytesStepOutcome::YieldFrame(out_bytes) => {
                let out_doc = decode_output_bytes_to_dcmstring(&out_bytes)?;
                Ok(WasmStepOutcome::YieldFrame(out_doc))
            }
            WasmBytesStepOutcome::RequestCapability(req_doc) => {
                Ok(WasmStepOutcome::RequestCapability(req_doc))
            }
        }
    }

    /// Executes one pure-compute quantum and returns the raw headerless output mailbox
    /// byte slice (`[out_ptr .. out_ptr + out_len)`) without allocating or prepending a
    /// 21-byte `DcMM` file header.
    ///
    /// # Errors
    /// Returns an error if the WASM function traps, exhausts its portable compute quota,
    /// returns an invalid status code, exceeds single-step or cumulative output byte budgets, or
    /// writes an out-of-bounds output slice.
    #[allow(
        clippy::too_many_lines,
        reason = "Coordinates resumable compute quota, mailbox I/O, and shared task budgets"
    )]
    pub fn step_bytes(&mut self) -> Result<WasmBytesStepOutcome> {
        self.last_resource_interruption = None;

        let mut shared_total_executed = None;
        if let Some(shared) = &self.shared_task_quota {
            let _ = shared.apply_staged_boundary_limits()?;
            let snap = shared.snapshot()?;
            if self.paused_on_compute_quota
                && snap.remaining_compute_quota > self.remaining_compute_quota
            {
                self.pending_quota_increase_since_pause =
                    self.pending_quota_increase_since_pause.saturating_add(
                        snap.remaining_compute_quota
                            .saturating_sub(self.remaining_compute_quota),
                    );
            }
            if self.paused_on_outer_compute_quota {
                match snap.outer_compute_quota_limit {
                    None => {
                        self.pending_outer_quota_increase_since_pause = self
                            .pending_outer_quota_increase_since_pause
                            .saturating_add(1);
                    }
                    Some(new_lim) => {
                        // Reason for fallback: when no prior outer limit existed, total executed units is the floor.
                        let prev_floor = self
                            .outer_compute_quota_limit
                            .unwrap_or(snap.total_instructions_executed);
                        if new_lim > prev_floor {
                            self.pending_outer_quota_increase_since_pause = self
                                .pending_outer_quota_increase_since_pause
                                .saturating_add(
                                    new_lim.saturating_sub(prev_floor),
                                );
                        }
                    }
                }
            }
            self.resource_limits = snap.active_limits;
            self.remaining_compute_quota = snap.remaining_compute_quota;
            self.current_compute_quota_limit = snap.current_compute_quota_limit;
            self.outer_compute_quota_limit = snap.outer_compute_quota_limit;
            self.cumulative_output_bytes = snap.cumulative_output_bytes;
            self.resource_limits.max_session_output_bytes =
                snap.max_session_output_bytes;
            shared_total_executed = Some(snap.total_instructions_executed);
        }

        // Reason for fallback: standalone sessions without a SharedWasmTaskQuota track cumulative instructions locally.
        let active_total_executed =
            shared_total_executed.unwrap_or(self.total_instructions_executed);

        if self.paused_on_compute_quota
            && self.pending_quota_increase_since_pause == 0
        {
            let interruption =
                WasmResourceInterruption::ComputeQuotaExhausted {
                    limit: self.current_compute_quota_limit,
                };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }
        if self.paused_on_outer_compute_quota
            && self.pending_outer_quota_increase_since_pause == 0
        {
            // Reason for fallback: if outer limit was cleared concurrently without notifying pending increase, report active total.
            let limit = self
                .outer_compute_quota_limit
                .unwrap_or(active_total_executed);
            return Err(anyhow::Error::new(WasmOuterComputeQuotaExhausted {
                limit,
            }));
        }

        let current_pages = self.current_memory_pages()?;
        let effective_max_pages = self.effective_max_memory_pages();
        if current_pages > effective_max_pages {
            let interruption = WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: current_pages,
                max_pages: effective_max_pages,
            };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }
        let current_table_elems = self.current_table_elements();
        let effective_max_elems = self.effective_max_table_elements();
        if current_table_elems > effective_max_elems {
            let interruption = WasmResourceInterruption::TableLimitExceeded {
                requested_elements: current_table_elems,
                max_elements: effective_max_elems,
            };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }

        let effective_quota_rem = match self.outer_compute_quota_limit {
            Some(outer_lim) => self
                .remaining_compute_quota
                .min(outer_lim.saturating_sub(active_total_executed)),
            None => self.remaining_compute_quota,
        };

        let (consumed_before_call, evt) = if self.paused_on_preempt {
            let push_bytes = self.pending_preempt_push_bytes.take().context(
                "WASM session paused on intra-step push preemption checkpoint without a push event payload; call deliver_push_event first",
            )?;
            let prev_consumed = self.query_worker(|reply| {
                WorkerCommand::ReadQuotaConsumed { reply }
            })?;
            let next_preempt = self.armed_preempt_target_op;
            let guard = self
                .worker
                .lock()
                .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
            guard
                .cmd_tx
                .send(WorkerCommand::ResumePreempt {
                    push_bytes,
                    quota_rem: effective_quota_rem,
                    limits: self.resource_limits,
                    next_preempt_target_op: next_preempt,
                })
                .map_err(|_| {
                    anyhow!(
                        "WASM session continuation worker exited unexpectedly"
                    )
                })?;
            let evt = guard.evt_rx.recv().map_err(|_| {
                anyhow!("WASM session continuation worker failed to respond")
            })?;
            drop(guard);
            (prev_consumed, evt)
        } else if self.paused_on_capability {
            let response_bytes = self
                .pending_capability_response
                .take()
                .context("WASM session paused on capability request without a response; call provide_capability_response first")?;
            let prev_consumed = self.query_worker(|reply| {
                WorkerCommand::ReadQuotaConsumed { reply }
            })?;
            let guard = self
                .worker
                .lock()
                .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
            guard
                .cmd_tx
                .send(WorkerCommand::ResumeCapability {
                    response_bytes,
                    quota_rem: effective_quota_rem,
                    limits: self.resource_limits,
                })
                .map_err(|_| {
                    anyhow!(
                        "WASM session continuation worker exited unexpectedly"
                    )
                })?;
            let evt = guard.evt_rx.recv().map_err(|_| {
                anyhow!("WASM session continuation worker failed to respond")
            })?;
            drop(guard);
            (prev_consumed, evt)
        } else if self.paused_on_compute_quota
            || self.paused_on_outer_compute_quota
        {
            let prev_consumed = self.query_worker(|reply| {
                WorkerCommand::ReadQuotaConsumed { reply }
            })?;
            self.pending_quota_increase_since_pause = 0;
            self.pending_outer_quota_increase_since_pause = 0;
            let guard = self
                .worker
                .lock()
                .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
            guard
                .cmd_tx
                .send(WorkerCommand::ResumeStep {
                    quota_rem: effective_quota_rem,
                    limits: self.resource_limits,
                })
                .map_err(|_| {
                    anyhow!(
                        "WASM session continuation worker exited unexpectedly"
                    )
                })?;
            let evt = guard.evt_rx.recv().map_err(|_| {
                anyhow!("WASM session continuation worker failed to respond")
            })?;
            drop(guard);
            (prev_consumed, evt)
        } else {
            let in_ptr_i32 =
                i32::from_le_bytes(self.current_input_ptr.to_le_bytes());
            let in_len_i32 =
                i32::from_le_bytes(self.current_input_len.to_le_bytes());
            let guard = self
                .worker
                .lock()
                .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
            guard
                .cmd_tx
                .send(WorkerCommand::StartStep {
                    entry_func_name: self.entry_func_name.clone(),
                    in_ptr_i32,
                    in_len_i32,
                    default_output_ptr: self.default_output_ptr,
                    quota_rem: effective_quota_rem,
                    limits: self.resource_limits,
                })
                .map_err(|_| {
                    anyhow!(
                        "WASM session continuation worker exited unexpectedly"
                    )
                })?;
            let evt = guard.evt_rx.recv().map_err(|_| {
                anyhow!("WASM session continuation worker failed to respond")
            })?;
            drop(guard);
            (0u64, evt)
        };

        let raw_status = match evt {
            WorkerEvent::StepPausedOnPreempt {
                consumed,
                remaining: _,
                interrupted_op,
                required_cost,
            } => {
                self.record_step_compute_usage(
                    consumed_before_call,
                    consumed,
                )?;
                self.paused_on_compute_quota = false;
                self.paused_on_outer_compute_quota = false;
                self.paused_on_capability = false;
                self.paused_on_preempt = true;
                if self.armed_preempt_target_op != u64::MAX {
                    self.armed_preempt_target_op = 0;
                }
                self.pending_preempt_push_bytes = None;
                self.pending_capability_request = None;
                self.last_preempted_op_ordinal = Some(interrupted_op);
                self.last_preempted_op_required_cost = Some(required_cost);
                return Err(anyhow::Error::new(WasmPreemptCheckpointReached {
                    op_ordinal: interrupted_op,
                    required_cost,
                }));
            }
            WorkerEvent::StepPausedOnCapability {
                consumed,
                remaining: _,
                out_ptr,
                out_len,
            } => {
                self.record_step_compute_usage(
                    consumed_before_call,
                    consumed,
                )?;
                self.paused_on_compute_quota = false;
                self.paused_on_outer_compute_quota = false;
                self.paused_on_preempt = false;
                self.paused_on_capability = true;
                self.pending_capability_response = None;
                let req_doc =
                    self.read_and_decode_capability_request(out_ptr, out_len)?;
                self.pending_capability_request = Some(req_doc.clone());
                return Ok(WasmBytesStepOutcome::RequestCapability(req_doc));
            }
            WorkerEvent::StepPausedOnQuota {
                consumed,
                remaining: _,
                interrupted_op,
                required_cost,
            } => {
                self.record_step_compute_usage(
                    consumed_before_call,
                    consumed,
                )?;
                self.paused_on_capability = false;
                self.paused_on_preempt = false;
                self.pending_capability_request = None;
                if self.remaining_compute_quota >= required_cost
                    && let Some(outer_lim) = self.outer_compute_quota_limit
                {
                    self.paused_on_compute_quota = false;
                    self.paused_on_outer_compute_quota = true;
                    self.pending_outer_quota_increase_since_pause = 0;
                    return Err(anyhow::Error::new(
                        WasmOuterComputeQuotaExhausted { limit: outer_lim },
                    ));
                }
                self.paused_on_outer_compute_quota = false;
                self.paused_on_compute_quota = true;
                self.pending_quota_increase_since_pause = 0;
                self.last_interrupted_op_ordinal = Some(interrupted_op);
                self.last_interrupted_op_required_cost = Some(required_cost);
                let interruption =
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: self.current_compute_quota_limit,
                    };
                self.last_resource_interruption = Some(interruption.clone());
                if let Some(shared) = &self.shared_task_quota {
                    let _ = shared.with_lock(|state| {
                        state.last_resource_interruption =
                            Some(interruption.clone());
                    });
                }
                return Err(anyhow::Error::new(interruption));
            }
            WorkerEvent::StepFinished {
                call_res,
                consumed,
                remaining: _,
                exhausted,
                interrupted_op,
                required_cost,
            } => {
                self.record_step_compute_usage(
                    consumed_before_call,
                    consumed,
                )?;
                self.paused_on_compute_quota = false;
                self.paused_on_outer_compute_quota = false;
                self.paused_on_capability = false;
                self.paused_on_preempt = false;
                self.pending_preempt_push_bytes = None;
                self.pending_capability_request = None;
                match call_res {
                    Ok(code) => {
                        self.last_interrupted_op_ordinal = None;
                        self.last_interrupted_op_required_cost = None;
                        code
                    }
                    Err(call_err) => match exhausted {
                        1 => {
                            if self.remaining_compute_quota >= required_cost
                                && let Some(outer_lim) =
                                    self.outer_compute_quota_limit
                            {
                                return Err(anyhow::Error::new(
                                    WasmOuterComputeQuotaExhausted {
                                        limit: outer_lim,
                                    },
                                ));
                            }
                            self.last_interrupted_op_ordinal =
                                Some(interrupted_op);
                            self.last_interrupted_op_required_cost =
                                Some(required_cost);
                            let interruption =
                                WasmResourceInterruption::ComputeQuotaExhausted {
                                    limit: self.current_compute_quota_limit,
                                };
                            self.last_resource_interruption =
                                Some(interruption.clone());
                            if let Some(shared) = &self.shared_task_quota {
                                let _ = shared.with_lock(|state| {
                                    state.last_resource_interruption =
                                        Some(interruption.clone());
                                });
                            }
                            return Err(anyhow::Error::new(interruption));
                        }
                        2 => {
                            // Reason for fallback: on 32-bit hosts, a 64-bit requested page count
                            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
                            let requested_pages =
                                usize::try_from(interrupted_op)
                                    .unwrap_or(usize::MAX);
                            let interruption =
                                WasmResourceInterruption::MemoryLimitExceeded {
                                    requested_pages,
                                    max_pages: effective_max_pages,
                                };
                            self.last_resource_interruption =
                                Some(interruption.clone());
                            if let Some(shared) = &self.shared_task_quota {
                                let _ = shared.with_lock(|state| {
                                    state.last_resource_interruption =
                                        Some(interruption.clone());
                                });
                            }
                            return Err(anyhow::Error::new(interruption));
                        }
                        3 => {
                            // Reason for fallback: on 32-bit hosts, a 64-bit requested element count
                            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
                            let requested_elements =
                                usize::try_from(interrupted_op)
                                    .unwrap_or(usize::MAX);
                            let interruption =
                                WasmResourceInterruption::TableLimitExceeded {
                                    requested_elements,
                                    max_elements: effective_max_elems,
                                };
                            self.last_resource_interruption =
                                Some(interruption.clone());
                            if let Some(shared) = &self.shared_task_quota {
                                let _ = shared.with_lock(|state| {
                                    state.last_resource_interruption =
                                        Some(interruption.clone());
                                });
                            }
                            return Err(anyhow::Error::new(interruption));
                        }
                        _ => {
                            bail!(
                                "WASM execution trapped in '{}': {call_err}",
                                self.entry_func_name
                            );
                        }
                    },
                }
            }
        };

        let status = WasmStepStatus::from_i32(raw_status)?;

        let (out_ptr, out_len) = self.query_worker(|reply| {
            WorkerCommand::ReadOutputMailboxHeader { reply }
        })??;

        if status == WasmStepStatus::RequestCapability {
            let req_doc =
                self.read_and_decode_capability_request(out_ptr, out_len)?;
            self.pending_capability_request = Some(req_doc.clone());
            return Ok(WasmBytesStepOutcome::RequestCapability(req_doc));
        }

        if out_len > self.resource_limits.max_step_output_bytes {
            let interruption =
                WasmResourceInterruption::StepOutputSliceTooLarge {
                    output_bytes: out_len,
                    max_step_output_bytes: self
                        .resource_limits
                        .max_step_output_bytes,
                };
            self.last_resource_interruption = Some(interruption.clone());
            if let Some(shared) = &self.shared_task_quota {
                let _ = shared.with_lock(|state| {
                    state.last_resource_interruption =
                        Some(interruption.clone());
                });
            }
            return Err(anyhow::Error::new(interruption));
        }

        let new_cumulative =
            self.cumulative_output_bytes.saturating_add(out_len);
        if new_cumulative > self.resource_limits.max_session_output_bytes {
            let interruption =
                WasmResourceInterruption::SessionOutputBudgetExceeded {
                    cumulative_output_bytes: new_cumulative,
                    max_session_output_bytes: self
                        .resource_limits
                        .max_session_output_bytes,
                };
            self.last_resource_interruption = Some(interruption.clone());
            if let Some(shared) = &self.shared_task_quota {
                let _ = shared.with_lock(|state| {
                    state.last_resource_interruption =
                        Some(interruption.clone());
                });
            }
            return Err(anyhow::Error::new(interruption));
        }

        let out_bytes = self.read_memory(out_ptr, out_len).map_err(|e| {
            anyhow!(
                "WASM output slice ({out_ptr}..{}) is out of linear memory bounds: {e}",
                out_ptr.saturating_add(out_len)
            )
        })?;

        self.cumulative_output_bytes = new_cumulative;
        if let Some(shared) = &self.shared_task_quota {
            shared.with_lock(|state| {
                state.cumulative_output_bytes = new_cumulative;
            })?;
        }
        Ok(match status {
            WasmStepStatus::Complete => WasmBytesStepOutcome::Complete(out_bytes),
            WasmStepStatus::YieldFrame => {
                WasmBytesStepOutcome::YieldFrame(out_bytes)
            }
            WasmStepStatus::RequestCapability => {
                unreachable!("handled immediately above")
            }
        })
    }
}

/// Runs a pure-compute Dc-WASM conversion (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or `wasm_routine`) over `input` using the default syntax resolver.
///
/// Any `2 = RequestCapability` status returned during a pure conversion is immediately denied with
/// an error. If the program emits streaming frames via `1 = YieldFrame`, they are concatenated in
/// order ahead of the final `0 = Complete` document.
///
/// # Errors
/// Returns an error if assembly or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exceeds [`DEFAULT_MAX_PURE_CONVERSION_STEPS`].
pub fn run_dc_wasm_pure_conversion(
    wasm_doc: &DcMstr,
    input: &DcMstr,
) -> Result<DcMstring> {
    let resolver = default_syntax_resolver();
    run_dc_wasm_pure_conversion_with_resolver(
        wasm_doc,
        input,
        resolver.as_ref(),
    )
}

/// Runs a pure-compute Dc-WASM conversion (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or `wasm_routine`) over `input` using the supplied [`SyntaxRuleResolver`].
///
/// # Errors
/// Returns an error if assembly or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exceeds [`DEFAULT_MAX_PURE_CONVERSION_STEPS`].
pub fn run_dc_wasm_pure_conversion_with_resolver(
    wasm_doc: &DcMstr,
    input: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    run_dc_wasm_pure_conversion_with_resolver_and_quota(
        wasm_doc, input, resolver, None,
    )
}

const MAX_MEMOIZED_PURE_WASM_MODULE_BYTES: usize = 8 * 1024 * 1024;
pub(crate) const MAX_MEMOIZED_PURE_INPUT_BYTES: usize = 256 * 1024;
pub(crate) const MAX_MEMOIZED_PURE_OUTPUT_BYTES: usize = 1024 * 1024;
pub(crate) const MAX_MEMOIZED_PURE_CACHE_ENTRIES: usize =
    if cfg!(target_pointer_width = "32") {
        64
    } else {
        512
    };

#[derive(Clone)]
pub(crate) struct CachedPureWasmConversion {
    pub(crate) output_doc_bytes: std::sync::Arc<Vec<u8>>,
    pub(crate) executed_instructions: u64,
    pub(crate) peak_memory_pages: usize,
    pub(crate) peak_table_elements: usize,
    pub(crate) max_step_output_bytes: usize,
    pub(crate) total_output_payload_bytes: usize,
}

static PURE_WASM_CONVERSION_CACHE: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<[u8; 32], CachedPureWasmConversion>,
    >,
> = std::sync::OnceLock::new();

fn hash_pure_wasm_conversion_key(
    wasm_sha256: &[u8; 32],
    most_recent: Option<u128>,
    limits: &DcWasmResourceLimits,
    input_bytes: &[u8],
) -> [u8; 32] {
    // Reason for fallback: on hypothetical >64-bit platforms, usize caps saturate to u64::MAX.
    let u64_of = |v: usize| u64::try_from(v).unwrap_or(u64::MAX);
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-pure-wasm-conv-v2");
    hasher.update(limits.accounting_version.to_le_bytes());
    hasher.update(wasm_sha256);
    match most_recent {
        Some(pin) => {
            hasher.update([1u8]);
            hasher.update(pin.to_le_bytes());
        }
        None => hasher.update([0u8]),
    }
    hasher.update(u64_of(limits.max_memory_pages).to_le_bytes());
    hasher.update(u64_of(limits.physical_max_memory_pages).to_le_bytes());
    hasher.update(u64_of(limits.max_table_elements).to_le_bytes());
    hasher.update(u64_of(limits.physical_max_table_elements).to_le_bytes());
    hasher.update(input_bytes);
    hasher.finalize().into()
}

pub(crate) fn try_charge_cached_pure_conversion(
    entry: &CachedPureWasmConversion,
    limits: &DcWasmResourceLimits,
    shared_quota: Option<&SharedWasmTaskQuota>,
) -> Result<Option<DcMstring>> {
    let eff_mem = limits
        .max_memory_pages
        .min(limits.physical_max_memory_pages);
    let eff_tbl = limits
        .max_table_elements
        .min(limits.physical_max_table_elements);
    if eff_mem < entry.peak_memory_pages
        || eff_tbl < entry.peak_table_elements
        || entry.max_step_output_bytes > limits.max_step_output_bytes
    {
        return Ok(None);
    }
    if let Some(shared) = shared_quota {
        let charged = shared.with_lock(|st| {
            let next_out = st
                .cumulative_output_bytes
                .saturating_add(entry.total_output_payload_bytes);
            let within_outer =
                st.outer_compute_quota_limit.is_none_or(|outer_lim| {
                    st.total_instructions_executed
                        .saturating_add(entry.executed_instructions)
                        <= outer_lim
                });
            if within_outer
                && st.remaining_compute_quota >= entry.executed_instructions
                && next_out <= st.max_session_output_bytes
            {
                st.remaining_compute_quota = st
                    .remaining_compute_quota
                    .saturating_sub(entry.executed_instructions);
                st.total_instructions_executed = st
                    .total_instructions_executed
                    .saturating_add(entry.executed_instructions);
                st.cumulative_output_bytes = next_out;
                true
            } else {
                false
            }
        })?;
        if !charged {
            return Ok(None);
        }
    } else if limits.max_instructions_per_step < entry.executed_instructions
        || entry.total_output_payload_bytes > limits.max_session_output_bytes
    {
        return Ok(None);
    }
    Ok(Some(DcMstring {
        inner: (*entry.output_doc_bytes).clone(),
        tail_state: None,
        ambiguous_error: None,
    }))
}

fn run_pure_conversion_session_and_maybe_cache(
    mut session: DcWasmSession,
    shared_quota: Option<SharedWasmTaskQuota>,
    cache_key: Option<[u8; 32]>,
) -> Result<DcMstring> {
    if let Some(shared) = shared_quota {
        session.set_shared_task_quota(shared)?;
    }
    let mut accumulated = DcMstring::new();
    let mut max_step_out = 0usize;
    for _ in 0..DEFAULT_MAX_PURE_CONVERSION_STEPS {
        match session.step()? {
            WasmStepOutcome::Complete(doc) => {
                let step_payload_len =
                    doc.as_bytes().len().saturating_sub(DCMM_HEADER_LEN);
                max_step_out = max_step_out.max(step_payload_len);
                let final_doc = if accumulated.is_empty() {
                    doc
                } else {
                    if let Some(tail) = doc.as_bytes().get(DCMM_HEADER_LEN..) {
                        accumulated.inner.extend_from_slice(tail);
                    }
                    accumulated
                };
                if let Some(key) = cache_key
                    && final_doc.as_bytes().len()
                        <= MAX_MEMOIZED_PURE_OUTPUT_BYTES
                    && let Ok(peak_mem) = session.current_memory_pages()
                {
                    let entry = CachedPureWasmConversion {
                        output_doc_bytes: std::sync::Arc::new(
                            final_doc.as_bytes().to_vec(),
                        ),
                        executed_instructions: session
                            .total_instructions_executed(),
                        peak_memory_pages: peak_mem,
                        peak_table_elements: session.current_table_elements(),
                        max_step_output_bytes: max_step_out,
                        total_output_payload_bytes: session
                            .cumulative_output_bytes(),
                    };
                    let map_lock =
                        PURE_WASM_CONVERSION_CACHE.get_or_init(|| {
                            std::sync::Mutex::new(
                                std::collections::HashMap::new(),
                            )
                        });
                    if let Ok(mut guard) = map_lock.lock() {
                        if guard.len() >= MAX_MEMOIZED_PURE_CACHE_ENTRIES {
                            guard.clear();
                        }
                        guard.insert(key, entry);
                    }
                }
                return Ok(final_doc);
            }
            WasmStepOutcome::YieldFrame(frame) => {
                let step_payload_len =
                    frame.as_bytes().len().saturating_sub(DCMM_HEADER_LEN);
                max_step_out = max_step_out.max(step_payload_len);
                if let Some(tail) = frame.as_bytes().get(DCMM_HEADER_LEN..) {
                    accumulated.inner.extend_from_slice(tail);
                }
            }
            WasmStepOutcome::RequestCapability(req) => {
                bail!(
                    "Pure Dc-WASM conversion denied capability request: {req}"
                );
            }
        }
    }
    bail!(
        "Pure Dc-WASM conversion exceeded maximum step limit ({DEFAULT_MAX_PURE_CONVERSION_STEPS})"
    )
}

pub(crate) fn run_substitute_descriptor_pure_conversion_with_quota(
    desc: WasmSubstituteDescriptor,
    input: &DcMstr,
    most_recent: Option<u128>,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let limits = if let Some(ref shared) = shared_quota {
        shared.active_limits()?
    } else {
        DcWasmResourceLimits::default()
    };
    let cache_key = (input.as_bytes().len() <= MAX_MEMOIZED_PURE_INPUT_BYTES)
        .then(|| {
            hash_pure_wasm_conversion_key(
                &desc.meta.wasm_sha256,
                most_recent,
                &limits,
                input.as_bytes(),
            )
        });
    if let Some(ref key) = cache_key {
        let map_lock = PURE_WASM_CONVERSION_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let cached_opt = map_lock.lock().ok().and_then(|g| g.get(key).cloned());
        if let Some(entry) = cached_opt
            && let Some(hit) = try_charge_cached_pure_conversion(
                &entry,
                &limits,
                shared_quota.as_ref(),
            )?
        {
            return Ok(hit);
        }
    }
    let session = DcWasmSession::from_substitute_descriptor_with_limits(
        desc,
        input,
        most_recent,
        limits,
    )?;
    run_pure_conversion_session_and_maybe_cache(
        session,
        shared_quota,
        cache_key,
    )
}

/// Runs a pure-compute WebAssembly conversion from pre-assembled `.wasm` bytes over `input`
/// using an optional [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if instantiation or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exhausts its compute/output quota or step limit.
pub fn run_wasm_bytes_pure_conversion_with_quota(
    wasm_bytes: &[u8],
    input: &DcMstr,
    most_recent: Option<u128>,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let limits = if let Some(ref shared) = shared_quota {
        shared.active_limits()?
    } else {
        DcWasmResourceLimits::default()
    };
    let cache_key = (wasm_bytes.len() <= MAX_MEMOIZED_PURE_WASM_MODULE_BYTES
        && input.as_bytes().len() <= MAX_MEMOIZED_PURE_INPUT_BYTES)
        .then(|| {
            let wasm_sha256: [u8; 32] = Sha256::digest(wasm_bytes).into();
            hash_pure_wasm_conversion_key(
                &wasm_sha256,
                most_recent,
                &limits,
                input.as_bytes(),
            )
        });
    if let Some(ref key) = cache_key {
        let map_lock = PURE_WASM_CONVERSION_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let cached_opt = map_lock.lock().ok().and_then(|g| g.get(key).cloned());
        if let Some(entry) = cached_opt
            && let Some(hit) = try_charge_cached_pure_conversion(
                &entry,
                &limits,
                shared_quota.as_ref(),
            )?
        {
            return Ok(hit);
        }
    }
    let session = DcWasmSession::from_wasm_bytes_with_limits(
        wasm_bytes,
        input,
        most_recent,
        limits,
    )?;
    run_pure_conversion_session_and_maybe_cache(
        session,
        shared_quota,
        cache_key,
    )
}

/// Runs a pure-compute Dc-WASM conversion (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or `wasm_routine`) over `input` using `resolver` and an optional [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if assembly or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exhausts its compute/output quota or step limit.
pub fn run_dc_wasm_pure_conversion_with_resolver_and_quota(
    wasm_doc: &DcMstr,
    input: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let most_recent = resolver
        .seed_graph()
        .and_then(ctb_formats_dcdata::seed_graph::SeedGraphIndex::system_block_most_recent_node_id);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(wasm_doc, resolver)?;
    run_wasm_bytes_pure_conversion_with_quota(
        &wasm_bytes,
        input,
        most_recent,
        shared_quota,
    )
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
    fn test_gate2_basic_block_batching_watchdog_capability_and_child_task_quotas()
    -> Result<()> {
        let i32_dc = i32_type_dc();

        // 1. V2 structural checkpoints with mid-block trap safety and straight-line stride splitting:
        // Routine executes 5 pure ops, then `i32.const 0`, then `i32.div_s` (traps), plus trailing ops.
        // Under V2 checkpoints:
        // - checkpoint 1: function entry (`quota = 0` stops BEFORE entry with 0 consumed)
        // - `quota = 20`: `i32.div_s` traps consuming only 1 checkpoint unit (no pre-deduct past trap).
        // Additionally, a straight-line 300-`nop` routine tests the V2_MAX_STRAIGHT_LINE_OPS (256)
        // stride checkpoint (checkpoint 1 at entry, checkpoint 2 after 256 ordinary ops).
        let mut div_trap_doc = DcMstring::new();
        div_trap_doc.push_char(DcChar::from_short(260));
        div_trap_doc.push_char(DcChar::from_short(262));
        div_trap_doc.push_char(DcChar::from_short(280));
        div_trap_doc.push_char(i32_dc);
        div_trap_doc.push_char(DcChar::from_short(263));
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 10
        i32::encode_dc_mixed(&10, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 20
        i32::encode_dc_mixed(&20, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(753)); // i32.add
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 5
        i32::encode_dc_mixed(&5, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(754)); // i32.sub
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(756)); // i32.div_s (traps on / 0!)
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 99
        i32::encode_dc_mixed(&99, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(753)); // i32.add
        div_trap_doc.push_char(DcChar::from_short(673)); // drop
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(261));

        let mut s0 = DcWasmSession::from_dc_wasm(
            &div_trap_doc,
            &DcMstring::new(),
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default().with_max_instructions_per_step(0),
        );
        let err0 = s0.step().expect_err(
            "Quota 0 must exhaust at function entry before i32.div_s",
        );
        assert_eq!(
            err0.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 0 })
        );
        assert_eq!(s0.last_interrupted_op_ordinal(), Some(1));
        assert_eq!(s0.last_interrupted_op_required_cost(), Some(1));
        assert_eq!(s0.last_step_instructions(), 0);
        assert_eq!(s0.remaining_compute_quota(), 0);

        // With quota = 20, `i32.div_s` traps with division by zero after consuming 1 V2 checkpoint.
        let mut trap_s = DcWasmSession::from_dc_wasm(
            &div_trap_doc,
            &DcMstring::new(),
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default().with_max_instructions_per_step(20),
        );
        let trap_err = trap_s.step().expect_err("i32.div_s by zero must trap");
        assert!(
            trap_err
                .downcast_ref::<WasmResourceInterruption>()
                .is_none()
        );
        assert_eq!(trap_s.last_step_instructions(), 1);
        assert_eq!(trap_s.remaining_compute_quota(), 19);

        // Verify straight-line > V2_MAX_STRAIGHT_LINE_OPS (256) inserts deterministic stride checkpoint 2.
        let mut stride_doc = DcMstring::new();
        stride_doc.push_char(DcChar::from_short(260));
        stride_doc.push_char(DcChar::from_short(262));
        stride_doc.push_char(DcChar::from_short(280));
        stride_doc.push_char(i32_dc);
        stride_doc.push_char(DcChar::from_short(263));
        for _ in 0..300 {
            stride_doc.push_char(DcChar::from_short(648)); // nop
        }
        stride_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut stride_doc)?;
        stride_doc.push_char(DcChar::from_short(261));

        let mut stride_pause =
            DcWasmSession::from_dc_wasm(&stride_doc, &DcMstring::new(), None)?
                .with_resource_limits(
                    DcWasmResourceLimits::default()
                        .with_max_instructions_per_step(1),
                );
        let stride_err = stride_pause
            .step()
            .expect_err("300-nop straight-line routine must pause at stride checkpoint 2 under quota 1");
        assert_eq!(
            stride_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 1 })
        );
        assert_eq!(stride_pause.last_interrupted_op_ordinal(), Some(2));
        assert_eq!(stride_pause.last_interrupted_op_required_cost(), Some(1));
        assert_eq!(stride_pause.last_step_instructions(), 1);
        assert_eq!(stride_pause.remaining_compute_quota(), 0);
        stride_pause.increase_compute_quota(1);
        assert!(matches!(stride_pause.step()?, WasmStepOutcome::Complete(_)));
        assert_eq!(stride_pause.total_instructions_executed(), 2);

        // 2. Canonical config byte round-trip and physical watchdog bounds clamping:
        let watchdog = DcWasmWatchdogLimits::default()
            .with_physical_max_memory_pages(4)
            .with_physical_max_table_elements(32);
        let logical = DcWasmResourceLimits::default()
            .with_max_memory_pages(16)
            .with_max_table_elements(128)
            .with_max_instructions_per_step(100_000)
            .with_max_session_output_bytes(65_536)
            .with_max_capability_payload_bytes(64)
            .with_max_trace_bytes(2048);
        let effective = logical.apply_watchdog_bounds(watchdog);
        assert_eq!(effective.max_memory_pages, 16);
        assert_eq!(effective.physical_max_memory_pages, 4);
        assert_eq!(effective.max_table_elements, 128);
        assert_eq!(effective.physical_max_table_elements, 32);
        assert_eq!(effective.max_instructions_per_step, 100_000);
        assert_eq!(effective.max_session_output_bytes, 65_536);
        let encoded_cfg = effective.encode_canonical_config_bytes();
        let decoded_cfg =
            DcWasmResourceLimits::decode_canonical_config_bytes(&encoded_cfg)?;
        assert_eq!(decoded_cfg, effective);

        // 3. Separate capability request/response payload allowance (`max_capability_payload_bytes`):
        // Routine that copies input mailbox (0..8) -> output mailbox (8..16) and returns 2 (`RequestCapability`).
        let mut cap_echo_doc = DcMstring::new();
        cap_echo_doc.push_char(DcChar::from_short(260));
        cap_echo_doc.push_char(DcChar::from_short(262));
        cap_echo_doc.push_char(DcChar::from_short(280));
        cap_echo_doc.push_char(i32_dc);
        cap_echo_doc.push_char(DcChar::from_short(263));
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(261));

        let mut ten_byte_payload = DcMstring::new();
        ten_byte_payload.push_str("0123456789");

        // When `max_capability_payload_bytes == 5`, the 10-byte capability request is rejected
        // before publication with `CapabilityPayloadTooLarge`.
        let mut cap_fail_session = DcWasmSession::from_dc_wasm(
            &cap_echo_doc,
            &ten_byte_payload,
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default()
                .with_max_capability_payload_bytes(5),
        );
        let cap_req_err = cap_fail_session
            .step()
            .expect_err("Oversized capability request must fail");
        assert_eq!(
            cap_req_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::CapabilityPayloadTooLarge {
                payload_bytes: 10,
                max_capability_payload_bytes: 5,
            })
        );

        // When `max_capability_payload_bytes == 12`, the 10-byte capability request succeeds and
        // does NOT consume `cumulative_output_bytes` (which remains 0), while a 20-byte capability
        // response is rejected by `provide_capability_response`.
        let mut cap_ok_session = DcWasmSession::from_dc_wasm(
            &cap_echo_doc,
            &ten_byte_payload,
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default()
                .with_max_capability_payload_bytes(12),
        );
        assert!(matches!(
            cap_ok_session.step()?,
            WasmStepOutcome::RequestCapability(_)
        ));
        assert_eq!(cap_ok_session.cumulative_output_bytes(), 0);
        let mut twenty_byte_resp = DcMstring::new();
        twenty_byte_resp.push_str("01234567890123456789");
        let resp_err = cap_ok_session
            .provide_capability_response(&twenty_byte_resp)
            .expect_err("Oversized capability response must fail");
        assert_eq!(
            resp_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::CapabilityPayloadTooLarge {
                payload_bytes: 20,
                max_capability_payload_bytes: 12,
            })
        );

        // 4. Staged boundary limit updates and deterministic child-task quota allocation/reclamation:
        let parent_quota = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(500)
                .with_max_session_output_bytes(100),
        );
        parent_quota.stage_boundary_limits(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(400)
                .with_max_session_output_bytes(80),
        )?;
        // Staged limits do not alter `remaining_compute_quota` until `apply_staged_boundary_limits`
        assert_eq!(parent_quota.snapshot()?.remaining_compute_quota, 500);
        let (_, epoch_after_stage) = parent_quota
            .apply_staged_boundary_limits()?
            .expect("Expected staged limits");
        assert_eq!(epoch_after_stage, 1);
        assert_eq!(parent_quota.snapshot()?.remaining_compute_quota, 400);

        let (child_quota, epoch_alloc) =
            parent_quota.allocate_child_task_quota(150, 30)?;
        assert_eq!(epoch_alloc, 2);
        assert_eq!(parent_quota.snapshot()?.remaining_compute_quota, 250);
        assert_eq!(child_quota.snapshot()?.remaining_compute_quota, 150);

        // Simulate child consuming 60 compute units and 12 output bytes:
        child_quota.with_lock(|st| {
            st.remaining_compute_quota = 90;
            st.total_instructions_executed = 60;
            st.cumulative_output_bytes = 12;
        })?;
        let epoch_reclaim =
            parent_quota.reclaim_child_task_quota(&child_quota)?;
        assert_eq!(epoch_reclaim, 3);
        let parent_snap = parent_quota.snapshot()?;
        assert_eq!(parent_snap.remaining_compute_quota, 340); // 250 + 90 unused returned
        assert_eq!(parent_snap.total_instructions_executed, 60);
        assert_eq!(parent_snap.cumulative_output_bytes, 12);
        assert_eq!(child_quota.snapshot()?.remaining_compute_quota, 0);

        Ok(())
    }


    #[crate::ctb_test]
    fn test_gate2_mid_step_continuation_preserves_shared_task_quota_and_start_trap()
    -> Result<()> {
        // 1. Module with a `start` function (`func 0`) that increments `mem[40]` by 1
        //    and a `main` function (`func 1`) that increments `mem[32]` 5 times in a loop.
        //    If mid-step resumption ever re-instantiated the module or re-ran the step prefix,
        //    `mem[40]` would become > 1 or `mem[32]` would exceed 5!
        //    Furthermore, while the parent session is paused mid-step on `ComputeQuotaExhausted`,
        //    we allocate a child `SharedWasmTaskQuota` from the parent task quota, run a child
        //    session consuming 6 compute units, reclaim the child task quota into the parent,
        //    grant additional quota to the parent, and resume the parent's mid-step continuation!
        let wasm_with_start_and_loop: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: type 0 = () -> (), type 1 = () -> i32
            0x01, 0x08, 0x02, 0x60, 0x00, 0x00, 0x60, 0x00, 0x01, 0x7f,
            // Function section: func 0 -> type 0 (start), func 1 -> type 1 (main)
            0x03, 0x03, 0x02, 0x00, 0x01,
            // Memory section: 1 memory, min 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" (mem 0), "main" (func 1)
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x01,
            // Start section: func 0
            0x08, 0x01, 0x00,
            // Code section: 1 + 16 + 35 = 52 bytes (0x34)
            0x0a, 0x34, 0x02,
            // Body 0 (start, 15 bytes = 0x0f): mem[40] = mem[40] + 1
            0x0f, 0x00, 0x41, 0x28, // i32.const 40
            0x41, 0x28, // i32.const 40
            0x28, 0x02, 0x00, // i32.load
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x36, 0x02, 0x00, // i32.store
            0x0b,
            // Body 1 (main, 34 bytes = 0x22): 1 local i32 (counter); loop 5x incrementing mem[32]
            0x22, 0x01, 0x01, 0x7f, 0x03, 0x40, // loop
            0x41, 0x20, // i32.const 32
            0x41, 0x20, // i32.const 32
            0x28, 0x02, 0x00, // i32.load
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x36, 0x02, 0x00, // i32.store
            0x20, 0x00, // local.get 0
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x22, 0x00, // local.tee 0
            0x41, 0x05, // i32.const 5
            0x49, // i32.lt_u
            0x0d, 0x00, // br_if 0
            0x0b, // end loop
            0x41, 0x00, // i32.const 0
            0x0b,
        ];

        // Start with parent shared task quota = 4 V2 checkpoint units:
        // - `start` consumes 1 unit (`remaining == 3`)
        // - `main` entry consumes 1 unit (`remaining == 2`)
        // - loop runs 2 iterations (1 unit each, `mem[32] == 2`) and pauses on iteration 3
        //   (`remaining == 0`, checkpoint 5).
        let parent_limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(4);
        let shared_parent = SharedWasmTaskQuota::new(parent_limits);
        let mut parent_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_with_start_and_loop,
            &DcMstring::new(),
            None,
            parent_limits,
        )?
        .with_shared_task_quota(shared_parent.clone())?;
        assert_eq!(parent_session.read_memory(40, 4)?, 1_i32.to_le_bytes());

        let pause_err = parent_session
            .step()
            .expect_err("Parent session must pause mid-step at quota 4");
        assert_eq!(
            pause_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 4 })
        );
        // Verify partial loop progress (`mem[32] == 2`) is live in memory while suspended:
        assert_eq!(parent_session.read_memory(32, 4)?, 2_i32.to_le_bytes());

        // Grant +100 units to the shared parent quota, then while the parent is STILL paused
        // mid-step, allocate a 20-unit child task quota, run a small child helper session
        // (consuming 1 checkpoint unit), and reclaim the unused 19 units back into `shared_parent`!
        shared_parent.increase_compute_quota(100)?;
        let (child_quota, _) =
            shared_parent.allocate_child_task_quota(20, 64)?;
        let mut child_doc = DcMstring::new();
        child_doc.push_char(DcChar::from_short(260));
        child_doc.push_char(DcChar::from_short(262));
        child_doc.push_char(DcChar::from_short(280));
        child_doc.push_char(i32_type_dc());
        child_doc.push_char(DcChar::from_short(263));
        child_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut child_doc)?;
        child_doc.push_char(DcChar::from_short(261));
        let mut child_session =
            DcWasmSession::from_dc_wasm(&child_doc, &DcMstring::new(), None)?
                .with_shared_task_quota(child_quota.clone())?;
        assert!(matches!(
            child_session.step()?,
            WasmStepOutcome::Complete(_)
        ));
        let child_used = child_session.total_instructions_executed();
        assert_eq!(child_used, 1);
        shared_parent.reclaim_child_task_quota(&child_quota)?;
        assert_eq!(
            shared_parent.snapshot()?.total_instructions_executed,
            4 + child_used
        );

        // Now resume the paused parent session (`parent_session.step()`):
        // It must resume its live suspended continuation without re-running `start` (`mem[40] == 1`)
        // or repeating the first 2 loop iterations (`mem[32] == 5`), and preserve the child's
        // 3 consumed units in `shared_parent.snapshot()?.total_instructions_executed`!
        let outcome = parent_session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(
            parent_session.read_memory(40, 4)?,
            1_i32.to_le_bytes(),
            "start section must NOT re-execute on mid-step continuation resume"
        );
        assert_eq!(
            parent_session.read_memory(32, 4)?,
            5_i32.to_le_bytes(),
            "loop prefix must NOT re-execute on mid-step continuation resume"
        );
        let final_parent_snap = shared_parent.snapshot()?;
        assert_eq!(
            final_parent_snap.total_instructions_executed,
            parent_session.total_instructions_executed() + child_used
        );

        // 2. Module whose `start` section traps with `unreachable` (`0x00`) returns `WasmStartSectionTrap`:
        let start_trap_wasm = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01,
            0x60, 0x00, 0x00, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00,
            0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y',
            0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x08, 0x01,
            0x00, 0x0a, 0x05, 0x01, 0x03, 0x00, 0x00, 0x0b,
        ];
        let start_err = DcWasmSession::from_wasm_bytes(
            &start_trap_wasm,
            &DcMstring::new(),
            None,
        )
        .expect_err(
            "Non-resource trap in start section must fail instantiation",
        );
        assert!(
            start_err.downcast_ref::<WasmStartSectionTrap>().is_some(),
            "Expected WasmStartSectionTrap, got {start_err:#}"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_option_b_mid_step_capability_yield_preserves_live_heap_and_quota()
    -> Result<()> {
        let mk_dcmst = |s: &str| -> DcMstring {
            let mut m = DcMstring::new();
            for ch in s.chars() {
                m.push_char(DcChar::from_char(ch));
            }
            m
        };

        // Module with exported `__heap_ptr` and `__ctb_capability_yield`:
        // - Preserves live locals + heap data across two consecutive mid-step yields.
        // - Returns concatenation of (first half of initial input) + resp1 + resp2.
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (global $__heap_ptr (export "__heap_ptr") (mut i32) (i32.const 256))
              (func $__ctb_capability_yield (export "__ctb_capability_yield"))
              (func (export "step") (result i32)
                (local $in_ptr i32)
                (local $in_len i32)
                (local $half i32)
                (local $heap_buf i32)
                (local $req1_ptr i32)
                (local $req2_ptr i32)
                (local $r1_ptr i32)
                (local $r1_len i32)
                (local $r2_ptr i32)
                (local $r2_len i32)
                (local $out_ptr i32)
                (local $out_total i32)

                (local.set $in_ptr (i32.load (i32.const 0)))
                (local.set $in_len (i32.load (i32.const 4)))
                (local.set $half (i32.div_u (local.get $in_len) (i32.const 2)))
                ;; Ensure heap starts strictly above initial input slice (base_io_offset + in_len).
                (local.set $heap_buf (i32.add (local.get $in_ptr) (local.get $in_len)))
                (local.set $heap_buf (i32.and (i32.add (local.get $heap_buf) (i32.const 7)) (i32.const -8)))
                ;; Copy full initial input to $heap_buf as long-lived heap data across yields.
                (memory.copy (local.get $heap_buf) (local.get $in_ptr) (local.get $in_len))
                (local.set $req1_ptr (local.get $heap_buf))
                (local.set $req2_ptr (i32.add (local.get $heap_buf) (local.get $half)))
                (global.set $__heap_ptr (i32.add (local.get $heap_buf) (i32.const 64)))

                ;; Yield 1: send first half of input.
                (i32.store (i32.const 8) (local.get $req1_ptr))
                (i32.store (i32.const 12) (local.get $half))
                (call $__ctb_capability_yield)

                ;; After Resume 1: resp1 must be placed >= old $__heap_ptr ($heap_buf + 64).
                (local.set $r1_ptr (i32.load (i32.const 0)))
                (local.set $r1_len (i32.load (i32.const 4)))
                (if (i32.lt_u (local.get $r1_ptr) (i32.add (local.get $heap_buf) (i32.const 64)))
                  (then (unreachable)))

                ;; Yield 2: send second half from preserved heap buffer.
                (i32.store (i32.const 8) (local.get $req2_ptr))
                (i32.store (i32.const 12) (i32.sub (local.get $in_len) (local.get $half)))
                (call $__ctb_capability_yield)

                ;; After Resume 2: resp2 must not overwrite $heap_buf or $r1_ptr.
                (local.set $r2_ptr (i32.load (i32.const 0)))
                (local.set $r2_len (i32.load (i32.const 4)))
                (if (i32.lt_u (local.get $r2_ptr) (i32.add (local.get $r1_ptr) (local.get $r1_len)))
                  (then (unreachable)))

                ;; Write combined output above $__heap_ptr: [req1][r1][r2].
                (local.set $out_ptr (global.get $__heap_ptr))
                (memory.copy (local.get $out_ptr) (local.get $req1_ptr) (local.get $half))
                (memory.copy (i32.add (local.get $out_ptr) (local.get $half)) (local.get $r1_ptr) (local.get $r1_len))
                (memory.copy
                  (i32.add (local.get $out_ptr) (i32.add (local.get $half) (local.get $r1_len)))
                  (local.get $r2_ptr)
                  (local.get $r2_len))
                (local.set $out_total
                  (i32.add (local.get $half) (i32.add (local.get $r1_len) (local.get $r2_len))))
                (i32.store (i32.const 8) (local.get $out_ptr))
                (i32.store (i32.const 12) (local.get $out_total))
                (i32.const 0)))
        "#;
        let wasm_bytes = crate::converters::wat::wat_to_wasm(wat)?;
        let shared = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(50_000),
        );
        let init_doc = mk_dcmst("AABB");
        let mut session =
            DcWasmSession::from_wasm_bytes(&wasm_bytes, &init_doc, None)?
                .with_shared_task_quota(shared.clone())?;

        let WasmStepOutcome::RequestCapability(req1) = session.step()? else {
            bail!("Expected first mid-step capability request");
        };
        assert_eq!(req1, mk_dcmst("AA"));
        session.provide_capability_response(&mk_dcmst("R1"))?;

        let WasmStepOutcome::RequestCapability(req2) = session.step()? else {
            bail!("Expected second mid-step capability request");
        };
        assert_eq!(req2, mk_dcmst("BB"));
        session.provide_capability_response(&mk_dcmst("R2"))?;

        let WasmStepOutcome::Complete(final_doc) = session.step()? else {
            bail!("Expected completion after two capability resumes");
        };
        assert_eq!(final_doc, mk_dcmst("AAR1R2"));
        let snap = shared.snapshot()?;
        assert!(snap.total_instructions_executed > 0);
        assert_eq!(
            snap.total_instructions_executed,
            session.total_instructions_executed()
        );

        // Reserved `__ctb_capability_yield` with wrong signature must be rejected.
        let bad_wat = r#"
            (module
              (func (export "__ctb_capability_yield") (param i32) (result i32)
                (local.get 0))
              (func (export "main") (result i32) (i32.const 0)))
        "#;
        let bad_wasm = crate::converters::wat::wat_to_wasm(bad_wat)?;
        assert!(
            instrument_wasm_module_bytes(&bad_wasm).is_err(),
            "__ctb_capability_yield with non-() signature must fail instrumentation"
        );
        Ok(())
    }
}
