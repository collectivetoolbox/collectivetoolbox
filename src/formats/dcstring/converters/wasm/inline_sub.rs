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

//! Zero-thread synchronous [`WasmSubstituteDescriptor`] execution for non-suspending
//! pure capability and bundler runs (`Dc 1939` / `Dc 1940` / StageR `(dcs -> dcs)`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::worker::{
    HostLinearMemory, align_up_8, apply_capability_response_on_memory,
    configure_vm_limits, last_nonzero_memory_end_on_slice,
    map_start_section_error, read_output_mailbox_header_from_mem,
    write_input_on_memory,
};
use super::*;

struct NoSuspendStartHost;

impl WasmSubstituteHost for NoSuspendStartHost {
    fn suspend_on_quota(
        &mut self,
        _vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        Err(WasmTrap::HostAbort)
    }

    fn request_capability(
        &mut self,
        _vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        Err(WasmTrap::HostAbort)
    }
}

struct InlineSubstituteCapabilityHost<'a, F>
where
    F: FnMut(&[u8]) -> Result<Vec<u8>>,
{
    mem_export_idx: Option<usize>,
    base_io_offset: usize,
    limits: DcWasmResourceLimits,
    on_capability: &'a mut F,
    host_error: Option<anyhow::Error>,
}

impl<F> WasmSubstituteHost for InlineSubstituteCapabilityHost<'_, F>
where
    F: FnMut(&[u8]) -> Result<Vec<u8>>,
{
    fn suspend_on_quota(
        &mut self,
        _vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        Err(WasmTrap::HostAbort)
    }

    fn request_capability(
        &mut self,
        vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        vm.sync_fast_budget();
        let mem_idx = self.mem_export_idx.ok_or(WasmTrap::HostAbort)?;
        let req_bytes = {
            let mem = vm.memory(mem_idx).ok_or(WasmTrap::HostAbort)?;
            let (out_ptr, out_len) = read_output_mailbox_header_from_mem(mem)
                .map_err(|e| {
                    self.host_error = Some(e);
                    WasmTrap::HostAbort
                })?;
            if out_len > self.limits.max_capability_payload_bytes {
                self.host_error = Some(anyhow::Error::new(
                    WasmResourceInterruption::CapabilityPayloadTooLarge {
                        payload_bytes: out_len,
                        max_capability_payload_bytes: self
                            .limits
                            .max_capability_payload_bytes,
                    },
                ));
                return Err(WasmTrap::HostAbort);
            }
            mem.mem_load(out_ptr, out_len).map_err(|e| {
                self.host_error = Some(e);
                WasmTrap::HostAbort
            })?
        };

        let response_bytes = (self.on_capability)(&req_bytes).map_err(|e| {
            self.host_error = Some(e);
            WasmTrap::HostAbort
        })?;
        if response_bytes.len() > self.limits.max_capability_payload_bytes {
            self.host_error = Some(anyhow::Error::new(
                WasmResourceInterruption::CapabilityPayloadTooLarge {
                    payload_bytes: response_bytes.len(),
                    max_capability_payload_bytes: self
                        .limits
                        .max_capability_payload_bytes,
                },
            ));
            return Err(WasmTrap::HostAbort);
        }

        let heap_ptr_usize = if vm.has_heap_ptr {
            usize::try_from(vm.heap_ptr).map_err(|_| WasmTrap::HostAbort)?
        } else {
            0
        };
        let total_store_pages = usize::try_from(vm.total_mem_pages)
            .map_err(|_| WasmTrap::HostAbort)?;
        let max_allowed_pages = self
            .limits
            .max_memory_pages
            .min(self.limits.physical_max_memory_pages);
        let mem = vm.memory_mut(mem_idx).ok_or(WasmTrap::HostAbort)?;
        let (new_total_pages_opt, resp_end_aligned) =
            match apply_capability_response_on_memory(
                mem,
                self.base_io_offset,
                &response_bytes,
                heap_ptr_usize,
                total_store_pages,
                max_allowed_pages,
            ) {
                Ok(res) => res,
                Err(Some(new_total)) => {
                    vm.exhausted = 2;
                    vm.interrupted_op = new_total;
                    return Err(WasmTrap::HostAbort);
                }
                Err(None) => return Err(WasmTrap::HostAbort),
            };
        if let Some(new_total) = new_total_pages_opt {
            vm.total_mem_pages =
                u64::try_from(new_total).map_err(|_| WasmTrap::HostAbort)?;
        }
        if vm.has_heap_ptr {
            vm.heap_ptr = i32::try_from(resp_end_aligned)
                .map_err(|_| WasmTrap::HostAbort)?;
        }
        vm.rearm_fast_budget();
        Ok(())
    }
}

pub(crate) fn try_lookup_stager_dcs_routine_substitute(
    routine_dc: DcChar,
    resolver: &dyn SyntaxRuleResolver,
    backend: DcWasmExecutionBackend,
) -> Option<(WasmSubstituteDescriptor, Option<u128>)> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    if effective_wasm_execution_backend(backend) != DcWasmExecutionBackend::Auto
    {
        return None;
    }
    let sg = resolver.seed_graph()?;
    let routine_sh = DcShorthand::from_global_id(routine_dc.to_u128());
    let _ = sg.resolve_stagel_decomposition_tokens(routine_sh).ok()??;
    let target = ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
        subject: routine_sh,
        global_id: routine_dc.to_u128(),
        defining_node_id: 0,
        kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::StageRRoutineDcs,
    };
    let desc = lookup_cached_graph_target_substitute(sg, &target).ok()??;
    Some((desc, sg.system_block_most_recent_node_id()))
}

pub(crate) fn run_substitute_descriptor_inline_with_capability_fn<F>(
    desc: WasmSubstituteDescriptor,
    input_payload: &[u8],
    most_recent_node_id: Option<u128>,
    limits: DcWasmResourceLimits,
    on_capability: &mut F,
) -> Result<(Vec<u8>, u64, usize, usize)>
where
    F: FnMut(&[u8]) -> Result<Vec<u8>>,
{
    let effective_max_mem =
        limits.max_memory_pages.min(limits.physical_max_memory_pages);
    let effective_max_tbl = limits
        .max_table_elements
        .min(limits.physical_max_table_elements);
    if desc.meta.initial_memory_pages > effective_max_mem {
        return Err(anyhow::Error::new(
            WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: desc.meta.initial_memory_pages,
                max_pages: effective_max_mem,
            },
        ));
    }
    if desc.meta.initial_table_elements > effective_max_tbl {
        return Err(anyhow::Error::new(
            WasmResourceInterruption::TableLimitExceeded {
                requested_elements: desc.meta.initial_table_elements,
                max_elements: effective_max_tbl,
            },
        ));
    }

    let mut inst = (desc.instantiate)();
    let meta = inst.meta();
    let mem_export_idx = inst.exported_memory_index();
    {
        let vm = inst.vm_mut();
        configure_vm_limits(vm, &limits);
        vm.quota_remaining = limits.max_instructions_per_step;
        vm.quota_consumed = 0;
        vm.exhausted = 0;
        vm.interrupted_op = 0;
        vm.required_cost = 0;
        vm.op_ordinal = 0;
        vm.resume_target_op = 0;
    }

    if meta.has_start_func {
        let mut start_host = NoSuspendStartHost;
        if let Err(err) = inst.call_start(&mut start_host) {
            return Err(map_start_section_error(
                inst.vm().exhausted,
                inst.vm().interrupted_op,
                limits.max_instructions_per_step,
                effective_max_mem,
                effective_max_tbl,
                format_args!("{err}"),
            ));
        }
    }

    // Reason for fallback: modules without `__heap_base`/`__data_end` contribute 0.
    let exported_heap_bound = ["__heap_base", "__data_end"]
        .into_iter()
        .filter_map(|name| {
            inst.exported_global_i32(name)
                .and_then(|v| usize::try_from(v).ok())
        })
        .max()
        .unwrap_or(0);
    let mem_idx =
        mem_export_idx.context("WebAssembly module is missing exported 'memory'")?;
    let base_io_offset = {
        let mem = inst
            .vm()
            .memory(mem_idx)
            .context("WASM exported memory index out of bounds")?;
        let last_nonzero_end = last_nonzero_memory_end_on_slice(mem.as_slice());
        let reserved_end = meta
            .static_data_end
            .max(exported_heap_bound)
            .max(last_nonzero_end)
            .max(DC_WASM_MIN_IO_BUFFER_OFFSET);
        align_up_8(reserved_end)?
    };

    let input_len = input_payload.len();
    let after_input = base_io_offset
        .checked_add(input_len)
        .context("WASM input buffer end offset overflow")?;
    let default_output_ptr = align_up_8(after_input)?;
    let min_output_reserve = input_len.saturating_mul(2).max(4096);
    let required_mem_bytes = default_output_ptr
        .checked_add(min_output_reserve)
        .context("WASM required linear memory size overflow")?;
    // Reason for fallback: 65_536 is a non-zero constant divisor.
    let required_pages = required_mem_bytes
        .saturating_add(65_535)
        .checked_div(65_536)
        .unwrap_or(1);

    let total_store_pages = usize::try_from(inst.vm().total_mem_pages)
        .context("WASM total_mem_pages overflow")?;
    let exported_pages = inst
        .vm()
        .memory(mem_idx)
        .context("WASM exported memory index out of bounds")?
        .page_count();
    let other_mem_pages = total_store_pages.saturating_sub(exported_pages);
    let required_total_pages =
        other_mem_pages.saturating_add(required_pages.max(exported_pages));
    if required_total_pages > effective_max_mem {
        return Err(anyhow::Error::new(
            WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: required_total_pages,
                max_pages: effective_max_mem,
            },
        ));
    }

    let in_ptr_u32 = u32::try_from(base_io_offset)?;
    let in_len_u32 = u32::try_from(input_len)?;
    let out_ptr_u32 = u32::try_from(default_output_ptr)?;
    // Reason for fallback: when no Dc 641 watermark is bound, the mailbox slot is 0.
    let watermark = most_recent_node_id.unwrap_or(0);
    let mut header = [0u8; 32];
    header[0..4].copy_from_slice(&in_ptr_u32.to_le_bytes());
    header[4..8].copy_from_slice(&in_len_u32.to_le_bytes());
    header[8..12].copy_from_slice(&out_ptr_u32.to_le_bytes());
    header[16..32].copy_from_slice(&watermark.to_le_bytes());

    {
        let vm = inst.vm_mut();
        let mem = vm
            .memory_mut(mem_idx)
            .context("WASM exported memory index out of bounds")?;
        let new_total = write_input_on_memory(
            mem,
            base_io_offset,
            input_payload,
            &header,
            required_mem_bytes,
            total_store_pages,
            other_mem_pages,
            effective_max_mem,
        )?;
        vm.total_mem_pages = u64::try_from(new_total)?;
    }

    let in_ptr_i32 = i32::from_le_bytes(in_ptr_u32.to_le_bytes());
    let in_len_i32 = i32::from_le_bytes(in_len_u32.to_le_bytes());
    let mut host = InlineSubstituteCapabilityHost {
        mem_export_idx,
        base_io_offset,
        limits,
        on_capability,
        host_error: None,
    };
    let raw_status = match inst.call_entry(in_ptr_i32, in_len_i32, &mut host) {
        Ok(code) => code,
        Err(trap) => {
            if let Some(err) = host.host_error.take() {
                return Err(err);
            }
            let vm = inst.vm();
            return match vm.exhausted {
                1 => Err(anyhow::Error::new(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: limits.max_instructions_per_step,
                    },
                )),
                2 => {
                    // Reason for fallback: on 32-bit hosts, >usize::MAX requested pages saturate to usize::MAX.
                    let requested_pages =
                        usize::try_from(vm.interrupted_op).unwrap_or(usize::MAX);
                    Err(anyhow::Error::new(
                        WasmResourceInterruption::MemoryLimitExceeded {
                            requested_pages,
                            max_pages: effective_max_mem,
                        },
                    ))
                }
                3 => {
                    // Reason for fallback: on 32-bit hosts, >usize::MAX requested elements saturate to usize::MAX.
                    let requested_elements =
                        usize::try_from(vm.interrupted_op).unwrap_or(usize::MAX);
                    Err(anyhow::Error::new(
                        WasmResourceInterruption::TableLimitExceeded {
                            requested_elements,
                            max_elements: effective_max_tbl,
                        },
                    ))
                }
                _ => bail!(
                    "WASM execution trapped in '{}': {trap:?}",
                    meta.entry_func_name
                ),
            };
        }
    };

    let status = WasmStepStatus::from_i32(raw_status)?;
    ensure!(
        status == WasmStepStatus::Complete,
        "Inline substitute routine '{}' returned non-Complete status {status:?}",
        meta.entry_func_name
    );
    let mem = inst
        .vm()
        .memory(mem_idx)
        .context("WASM exported memory index out of bounds")?;
    let (out_ptr, out_len) = read_output_mailbox_header_from_mem(mem)?;
    if out_len > limits.max_step_output_bytes {
        return Err(anyhow::Error::new(
            WasmResourceInterruption::StepOutputSliceTooLarge {
                output_bytes: out_len,
                max_step_output_bytes: limits.max_step_output_bytes,
            },
        ));
    }
    if out_len > limits.max_session_output_bytes {
        return Err(anyhow::Error::new(
            WasmResourceInterruption::SessionOutputBudgetExceeded {
                cumulative_output_bytes: out_len,
                max_session_output_bytes: limits.max_session_output_bytes,
            },
        ));
    }
    let out_bytes = mem.mem_load(out_ptr, out_len)?;
    let vm = inst.vm();
    // Reason for fallback: on 32-bit hosts, >usize::MAX pages/elements saturate to usize::MAX.
    let peak_mem = usize::try_from(vm.total_mem_pages).unwrap_or(usize::MAX);
    // Reason for fallback: on 32-bit hosts, >usize::MAX elements saturate to usize::MAX.
    let peak_tbl = usize::try_from(vm.total_table_elems).unwrap_or(usize::MAX);
    Ok((out_bytes, vm.quota_consumed, peak_mem, peak_tbl))
}
