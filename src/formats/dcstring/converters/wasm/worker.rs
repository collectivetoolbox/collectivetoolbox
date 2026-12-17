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

//! Linear-memory mailbox helpers, `tinywasm` and native substitute query handlers, and pooled continuation worker.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(crate) fn align_up_8(val: usize) -> Result<usize> {
    let rem = val & 7;
    if rem == 0 {
        Ok(val)
    } else {
        val.checked_add(8usize.saturating_sub(rem))
            .context("Linear memory offset overflow during 8-byte alignment")
    }
}

pub(crate) fn decode_output_bytes_to_dcmstring(out_bytes: &[u8]) -> Result<DcMstring> {
    if out_bytes.len() >= DCMM_HEADER_LEN
        && out_bytes.get(0..5) == Some(DCMM_MAGIC.as_slice())
    {
        return DcMstring::from_slice(out_bytes).map_err(|e| {
            anyhow!("WASM output buffer contains invalid DcMixed document: {e}")
        });
    }
    let mut full =
        Vec::with_capacity(DCMM_HEADER_LEN.saturating_add(out_bytes.len()));
    full.extend_from_slice(&DCMM_MAGIC);
    full.extend_from_slice(&DCMM_UUID);
    full.extend_from_slice(out_bytes);
    match DcMstring::from_bytes(full) {
        Ok(mst) => Ok(mst),
        Err(mixed_err) => {
            if let Ok(dc_str) = DcStr::from_bytes(out_bytes)
                && let Ok(mst) = DcMstring::from_dc_str(dc_str)
            {
                return Ok(mst);
            }
            Err(anyhow!(
                "WASM output buffer contains invalid DcTF payload: {mixed_err}"
            ))
        }
    }
}

fn read_store_global_u64(store: &Store, addr: u32) -> u64 {
    match store.get_global_val(addr) {
        TinyWasmValue::Value64(v) => v,
        TinyWasmValue::Value32(v) => u64::from(v),
        _ => 0,
    }
}

fn read_store_global_i32(store: &Store, addr: u32) -> i32 {
    match store.get_global_val(addr) {
        TinyWasmValue::Value32(v) => i32::from_le_bytes(v.to_le_bytes()),
        TinyWasmValue::Value64(v) => {
            // Reason for fallback: callers reading i32 globals only pass i32-typed global addresses;
            // out-of-range i64 values cannot arise for valid i32 globals and safely saturate to 0.
            i32::try_from(i64::from_le_bytes(v.to_le_bytes())).unwrap_or(0)
        }
        _ => 0,
    }
}

fn write_store_global_u64(store: &mut Store, addr: u32, val: u64) {
    store.set_global_val(addr, TinyWasmValue::Value64(val));
}

fn write_store_global_i32(store: &mut Store, addr: u32, val: i32) {
    store.set_global_val(
        addr,
        TinyWasmValue::Value32(u32::from_le_bytes(val.to_le_bytes())),
    );
}

fn configure_store_limits(
    store: &mut Store,
    addrs: &CtbGlobalAddrs,
    limits: &DcWasmResourceLimits,
) {
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let max_mem = u64::try_from(limits.max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let phys_max_mem =
        u64::try_from(limits.physical_max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let max_tbl = u64::try_from(limits.max_table_elements).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let phys_max_tbl =
        u64::try_from(limits.physical_max_table_elements).unwrap_or(u64::MAX);
    write_store_global_u64(store, addrs.max_mem_pages, max_mem);
    write_store_global_u64(store, addrs.phys_max_mem_pages, phys_max_mem);
    write_store_global_u64(store, addrs.max_table_elems, max_tbl);
    write_store_global_u64(store, addrs.phys_max_table_elems, phys_max_tbl);
}

pub(super) fn configure_vm_limits(
    vm: &mut SubstituteVm,
    limits: &DcWasmResourceLimits,
) {
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.max_mem_pages =
        u64::try_from(limits.max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.phys_max_mem_pages =
        u64::try_from(limits.physical_max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.max_table_elems =
        u64::try_from(limits.max_table_elements).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.phys_max_table_elems =
        u64::try_from(limits.physical_max_table_elements).unwrap_or(u64::MAX);
}

pub(super) trait HostLinearMemory {
    fn mem_page_count(&mut self) -> usize;
    fn mem_load(&self, offset: usize, len: usize) -> Result<Vec<u8>>;
    fn mem_store(&mut self, offset: usize, bytes: &[u8]) -> Result<()>;
    fn mem_grow(&mut self, delta: i32) -> Option<i32>;
}

impl HostLinearMemory for MemoryRefMut<'_> {
    fn mem_page_count(&mut self) -> usize {
        self.page_count()
    }

    fn mem_load(&self, offset: usize, len: usize) -> Result<Vec<u8>> {
        self.load(offset, len)
            .map(<[u8]>::to_vec)
            .map_err(|e| anyhow!("WASM memory load failed: {e:?}"))
    }

    fn mem_store(&mut self, offset: usize, bytes: &[u8]) -> Result<()> {
        self.store(offset, bytes.len(), bytes)
            .map_err(|e| anyhow!("WASM memory store failed: {e:?}"))
    }

    fn mem_grow(&mut self, delta: i32) -> Option<i32> {
        self.grow(delta)
    }
}

impl HostLinearMemory for WasmLinearMemory {
    fn mem_page_count(&mut self) -> usize {
        self.page_count()
    }

    fn mem_load(&self, offset: usize, len: usize) -> Result<Vec<u8>> {
        self.load_bytes(offset, len)
            .map(<[u8]>::to_vec)
            .map_err(|e| anyhow!("WASM substitute memory load failed: {e}"))
    }

    fn mem_store(&mut self, offset: usize, bytes: &[u8]) -> Result<()> {
        self.store_bytes(offset, bytes)
            .map_err(|e| anyhow!("WASM substitute memory store failed: {e}"))
    }

    fn mem_grow(&mut self, delta: i32) -> Option<i32> {
        let delta_u32 = u32::try_from(delta).ok()?;
        self.grow_host(delta_u32)
    }
}

pub(super) fn read_output_mailbox_header_from_mem<M: HostLinearMemory>(
    mem: &M,
) -> Result<(usize, usize)> {
    let hdr = mem.mem_load(8, 8).map_err(|e| {
        anyhow!("Failed to read WASM output mailbox header at 8..16: {e}")
    })?;
    let hdr_arr: [u8; 8] = hdr.try_into().map_err(|_| {
        anyhow!("WASM output mailbox header slice is not 8 bytes")
    })?;
    let out_ptr = usize::try_from(u32::from_le_bytes([
        hdr_arr[0], hdr_arr[1], hdr_arr[2], hdr_arr[3],
    ]))?;
    let out_len = usize::try_from(u32::from_le_bytes([
        hdr_arr[4], hdr_arr[5], hdr_arr[6], hdr_arr[7],
    ]))?;
    Ok((out_ptr, out_len))
}

#[allow(
    clippy::too_many_arguments,
    reason = "Shared mailbox write and growth helper across WASM and substitute engines"
)]
pub(super) fn write_input_on_memory<M: HostLinearMemory>(
    mem: &mut M,
    input_ptr: usize,
    payload: &[u8],
    header: &[u8; 32],
    required_mem_bytes: usize,
    total_store_pages: usize,
    other_mem_pages: usize,
    effective_max_pages: usize,
) -> Result<usize> {
    let current_pages = mem.mem_page_count();
    let current_bytes = current_pages.saturating_mul(65_536);
    let mut new_total_store_pages = total_store_pages;
    if required_mem_bytes > current_bytes {
        let missing_bytes = required_mem_bytes.saturating_sub(current_bytes);
        // Reason for fallback: 65_536 is a non-zero constant page divisor.
        let extra_pages = missing_bytes
            .saturating_add(65_535)
            .checked_div(65_536)
            .unwrap_or(1);
        let delta = i32::try_from(extra_pages)
            .context("WASM memory page growth exceeds i32")?;
        if mem.mem_grow(delta).is_none() {
            return Err(anyhow::Error::new(
                WasmResourceInterruption::MemoryLimitExceeded {
                    requested_pages: other_mem_pages
                        .saturating_add(current_pages)
                        .saturating_add(extra_pages),
                    max_pages: effective_max_pages,
                },
            ));
        }
        new_total_store_pages = other_mem_pages
            .saturating_add(current_pages.saturating_add(extra_pages));
    }
    if !payload.is_empty() {
        mem.mem_store(input_ptr, payload)?;
    }
    mem.mem_store(0, header)?;
    Ok(new_total_store_pages)
}

pub(super) fn apply_capability_response_on_memory<M: HostLinearMemory>(
    mem: &mut M,
    base_io_offset: usize,
    response_bytes: &[u8],
    heap_ptr: usize,
    total_store_pages: usize,
    max_allowed_pages: usize,
) -> std::result::Result<(Option<usize>, usize), Option<u64>> {
    let hdr = mem.mem_load(0, 16).map_err(|_| None)?;
    let [
        b0,
        b1,
        b2,
        b3,
        b4,
        b5,
        b6,
        b7,
        b8,
        b9,
        b10,
        b11,
        b12,
        b13,
        b14,
        b15,
    ]: [u8; 16] = hdr.try_into().map_err(|_| None)?;
    let prev_in_ptr = usize::try_from(u32::from_le_bytes([b0, b1, b2, b3]))
        .map_err(|_| None)?;
    let prev_in_len = usize::try_from(u32::from_le_bytes([b4, b5, b6, b7]))
        .map_err(|_| None)?;
    let prev_out_ptr = usize::try_from(u32::from_le_bytes([b8, b9, b10, b11]))
        .map_err(|_| None)?;
    let prev_out_len =
        usize::try_from(u32::from_le_bytes([b12, b13, b14, b15]))
            .map_err(|_| None)?;
    let prev_in_end = prev_in_ptr.saturating_add(prev_in_len);
    let prev_out_end = prev_out_ptr.saturating_add(prev_out_len);
    let resp_ptr = align_up_8(
        base_io_offset
            .max(prev_in_end)
            .max(prev_out_end)
            .max(heap_ptr),
    )
    .map_err(|_| None)?;
    let resp_len = response_bytes.len();
    let required_bytes = resp_ptr.checked_add(resp_len).ok_or(None)?;
    let current_pages = mem.mem_page_count();
    let current_bytes = current_pages.saturating_mul(65_536);
    let other_mem_pages = total_store_pages.saturating_sub(current_pages);
    let mut updated_total = None;
    if required_bytes > current_bytes {
        let missing = required_bytes.saturating_sub(current_bytes);
        // Reason for fallback: 65_536 is a non-zero constant page size divisor.
        let extra_pages = missing
            .saturating_add(65_535)
            .checked_div(65_536)
            .unwrap_or(1);
        let new_total = other_mem_pages
            .saturating_add(current_pages.saturating_add(extra_pages));
        if new_total > max_allowed_pages {
            return Err(Some(u64::try_from(new_total).map_err(|_| None)?));
        }
        let delta = i32::try_from(extra_pages).map_err(|_| None)?;
        if mem.mem_grow(delta).is_none() {
            return Err(Some(u64::try_from(new_total).map_err(|_| None)?));
        }
        updated_total = Some(new_total);
    }
    if !response_bytes.is_empty() {
        mem.mem_store(resp_ptr, response_bytes).map_err(|_| None)?;
    }
    let resp_ptr_u32 = u32::try_from(resp_ptr).map_err(|_| None)?;
    let resp_len_u32 = u32::try_from(resp_len).map_err(|_| None)?;
    let mut next_hdr = [0u8; 16];
    next_hdr[0..4].copy_from_slice(&resp_ptr_u32.to_le_bytes());
    next_hdr[4..8].copy_from_slice(&resp_len_u32.to_le_bytes());
    mem.mem_store(0, &next_hdr).map_err(|_| None)?;
    let aligned_end = align_up_8(required_bytes).map_err(|_| None)?;
    Ok((updated_total, aligned_end))
}

fn reset_output_mailbox_on_mem<M: HostLinearMemory>(
    mem: &mut M,
    default_output_ptr: u32,
) {
    let mut out_reset = [0u8; 8];
    out_reset[0..4].copy_from_slice(&default_output_ptr.to_le_bytes());
    out_reset[4..8].copy_from_slice(&0u32.to_le_bytes());
    if let Ok(out_off) = usize::try_from(DC_WASM_MAILBOX_OUTPUT_PTR) {
        let _ = mem.mem_store(out_off, &out_reset);
    }
}

pub(super) fn last_nonzero_memory_end_on_slice(slice: &[u8]) -> usize {
    // Reason for fallback: an all-zero initial memory has 0 nonzero bytes written.
    slice
        .iter()
        .rposition(|&b| b != 0)
        .map_or(0, |idx| idx.saturating_add(1))
}

pub(super) fn map_start_section_error(
    exhausted: i32,
    interrupted_op: u64,
    limit: u64,
    effective_max_mem: usize,
    effective_max_tbl: usize,
    trap_desc: impl std::fmt::Display,
) -> anyhow::Error {
    match exhausted {
        1 => anyhow::Error::new(
            WasmResourceInterruption::ComputeQuotaExhausted { limit },
        ),
        2 => {
            // Reason for fallback: on 32-bit hosts, a 64-bit requested page count
            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
            let requested_pages =
                usize::try_from(interrupted_op).unwrap_or(usize::MAX);
            anyhow::Error::new(WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages,
                max_pages: effective_max_mem,
            })
        }
        3 => {
            // Reason for fallback: on 32-bit hosts, a 64-bit requested element count
            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
            let requested_elements =
                usize::try_from(interrupted_op).unwrap_or(usize::MAX);
            anyhow::Error::new(WasmResourceInterruption::TableLimitExceeded {
                requested_elements,
                max_elements: effective_max_tbl,
            })
        }
        _ => anyhow::Error::new(WasmStartSectionTrap {
            message: format!(
                "Failed to execute WebAssembly start section: {trap_desc}"
            ),
        }),
    }
}

fn tinywasm_handle_query(
    store: &mut Store,
    instance: &ModuleInstance,
    addrs: &CtbGlobalAddrs,
    cmd: WorkerCommand,
) -> Option<WorkerCommand> {
    match cmd {
        WorkerCommand::ConfigureLimits { limits, reply } => {
            configure_store_limits(store, addrs, &limits);
            let _ = reply.send(());
            None
        }
        WorkerCommand::ExportedGlobalI32 { name, reply } => {
            let val = if let Some(ExternVal::Global(addr)) =
                instance.export_addr(&name)
            {
                Some(read_store_global_i32(store, addr))
            } else {
                None
            };
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ExportedGlobalI64 { name, reply } => {
            let val = if let Some(ExternVal::Global(addr)) =
                instance.export_addr(&name)
            {
                let u = read_store_global_u64(store, addr);
                Some(i64::from_le_bytes(u.to_le_bytes()))
            } else {
                None
            };
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ReadMemory { offset, len, reply } => {
            let res = (|| -> Result<Vec<u8>> {
                let mem =
                    instance.exported_memory(store, "memory").map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                mem.load_vec(offset, len).map_err(|e| {
                    anyhow!(
                        "Failed to read WASM memory at {offset}..{}: {e:?}",
                        offset.saturating_add(len)
                    )
                })
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadOutputMailboxHeader { reply } => {
            let res = (|| -> Result<(usize, usize)> {
                let mut mem = instance
                    .exported_memory_mut(store, "memory")
                    .map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                read_output_mailbox_header_from_mem(&mut mem)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let _mem =
                    instance.exported_memory(store, "memory").map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                let total = read_store_global_u64(store, addrs.total_mem_pages);
                Ok(usize::try_from(total)?)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentTableElements { reply } => {
            let total = read_store_global_u64(store, addrs.total_table_elems);
            // Reason for fallback: on 32-bit hosts, a 64-bit table count exceeding usize::MAX
            // saturates to usize::MAX.
            let _ = reply.send(usize::try_from(total).unwrap_or(usize::MAX));
            None
        }
        WorkerCommand::ReadExportedMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let mut mem = instance
                    .exported_memory_mut(store, "memory")
                    .map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                Ok(mem.page_count())
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadQuotaConsumed { reply } => {
            let _ =
                reply.send(read_store_global_u64(store, addrs.quota_consumed));
            None
        }
        WorkerCommand::WriteInput {
            input_ptr,
            payload,
            header,
            required_mem_bytes,
            total_store_pages,
            other_mem_pages,
            effective_max_pages,
            reply,
        } => {
            let res = (|| -> Result<()> {
                let mut mem = instance
                    .exported_memory_mut(store, "memory")
                    .map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                let new_total_store_pages = write_input_on_memory(
                    &mut mem,
                    input_ptr,
                    &payload,
                    &header,
                    required_mem_bytes,
                    total_store_pages,
                    other_mem_pages,
                    effective_max_pages,
                )?;
                drop(mem);
                write_store_global_u64(
                    store,
                    addrs.total_mem_pages,
                    u64::try_from(new_total_store_pages)?,
                );
                Ok(())
            })();
            let _ = reply.send(res);
            None
        }
        other => Some(other),
    }
}

fn read_vm_ctb_global_i32(vm: &SubstituteVm, name: &str) -> Option<i32> {
    if name == CTB_EXHAUSTED_EXPORT {
        Some(vm.exhausted)
    } else {
        None
    }
}

fn read_vm_ctb_global_u64(vm: &SubstituteVm, name: &str) -> Option<u64> {
    match name {
        n if n == CTB_QUOTA_REMAINING_EXPORT => Some(vm.quota_remaining),
        n if n == CTB_QUOTA_CONSUMED_EXPORT => Some(vm.quota_consumed),
        n if n == CTB_INTERRUPTED_OP_EXPORT => Some(vm.interrupted_op),
        n if n == CTB_REQUIRED_COST_EXPORT => Some(vm.required_cost),
        n if n == CTB_OP_ORDINAL_EXPORT => Some(vm.op_ordinal),
        n if n == CTB_TOTAL_MEM_PAGES_EXPORT => Some(vm.total_mem_pages),
        n if n == CTB_MAX_MEM_PAGES_EXPORT => Some(vm.max_mem_pages),
        n if n == CTB_PHYS_MAX_MEM_PAGES_EXPORT => Some(vm.phys_max_mem_pages),
        n if n == CTB_TOTAL_TABLE_ELEMS_EXPORT => Some(vm.total_table_elems),
        n if n == CTB_MAX_TABLE_ELEMS_EXPORT => Some(vm.max_table_elems),
        n if n == CTB_PHYS_MAX_TABLE_ELEMS_EXPORT => {
            Some(vm.phys_max_table_elems)
        }
        n if n == CTB_RESUME_TARGET_OP_EXPORT => Some(vm.resume_target_op),
        _ => None,
    }
}

fn native_vm_handle_query(
    vm: &mut SubstituteVm,
    mem_export_idx: Option<usize>,
    cmd: WorkerCommand,
) -> Option<WorkerCommand> {
    match cmd {
        WorkerCommand::ConfigureLimits { limits, reply } => {
            configure_vm_limits(vm, &limits);
            let _ = reply.send(());
            None
        }
        WorkerCommand::ExportedGlobalI32 { name, reply } => {
            let val = if let Some(v) = read_vm_ctb_global_i32(vm, &name) {
                Some(v)
            } else if name == "__heap_ptr" {
                vm.has_heap_ptr.then_some(vm.heap_ptr)
            } else {
                None
            };
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ExportedGlobalI64 { name, reply } => {
            vm.sync_fast_budget();
            let val = read_vm_ctb_global_u64(vm, &name)
                .map(|u| i64::from_le_bytes(u.to_le_bytes()));
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ReadMemory { offset, len, reply } => {
            let res = (|| -> Result<Vec<u8>> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                mem.load_bytes(offset, len)
                    .map(<[u8]>::to_vec)
                    .map_err(|e| {
                        anyhow!(
                            "Failed to read WASM memory at {offset}..{}: {e}",
                            offset.saturating_add(len)
                        )
                    })
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadOutputMailboxHeader { reply } => {
            let res = (|| -> Result<(usize, usize)> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                read_output_mailbox_header_from_mem(mem)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let _ = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                Ok(usize::try_from(vm.total_mem_pages)?)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentTableElements { reply } => {
            // Reason for fallback: on 32-bit hosts, a 64-bit table count exceeding usize::MAX
            // saturates to usize::MAX.
            let _ = reply.send(
                usize::try_from(vm.total_table_elems).unwrap_or(usize::MAX),
            );
            None
        }
        WorkerCommand::ReadExportedMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                Ok(mem.page_count())
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadQuotaConsumed { reply } => {
            vm.sync_fast_budget();
            let _ = reply.send(vm.quota_consumed);
            None
        }
        WorkerCommand::WriteInput {
            input_ptr,
            payload,
            header,
            required_mem_bytes,
            total_store_pages,
            other_mem_pages,
            effective_max_pages,
            reply,
        } => {
            let res = (|| -> Result<()> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory_mut(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                let new_total_store_pages = write_input_on_memory(
                    mem,
                    input_ptr,
                    &payload,
                    &header,
                    required_mem_bytes,
                    total_store_pages,
                    other_mem_pages,
                    effective_max_pages,
                )?;
                vm.total_mem_pages = u64::try_from(new_total_store_pages)?;
                Ok(())
            })();
            let _ = reply.send(res);
            None
        }
        other => Some(other),
    }
}

struct WorkerSubstituteHost<'a> {
    mem_export_idx: Option<usize>,
    base_io_offset: usize,
    allow_suspend: bool,
    shutdown_requested: &'a mut bool,
    cmd_rx: &'a std::sync::mpsc::Receiver<WorkerCommand>,
    evt_tx: &'a std::sync::mpsc::Sender<WorkerEvent>,
}

impl WasmSubstituteHost for WorkerSubstituteHost<'_> {
    fn suspend_on_quota(
        &mut self,
        vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        if !self.allow_suspend || vm.exhausted != 1 {
            return Err(WasmTrap::HostAbort);
        }
        if self
            .evt_tx
            .send(WorkerEvent::StepPausedOnQuota {
                consumed: vm.quota_consumed,
                remaining: vm.quota_remaining,
                interrupted_op: vm.interrupted_op,
                required_cost: vm.required_cost,
            })
            .is_err()
        {
            *self.shutdown_requested = true;
            return Err(WasmTrap::HostAbort);
        }
        loop {
            let Ok(cmd) = self.cmd_rx.recv() else {
                *self.shutdown_requested = true;
                return Err(WasmTrap::HostAbort);
            };
            let Some(ctrl) =
                native_vm_handle_query(vm, self.mem_export_idx, cmd)
            else {
                continue;
            };
            match ctrl {
                WorkerCommand::ResumeStep { quota_rem, limits } => {
                    configure_vm_limits(vm, &limits);
                    vm.quota_remaining = quota_rem;
                    vm.exhausted = 0;
                    vm.interrupted_op = 0;
                    vm.required_cost = 0;
                    vm.resume_target_op = 0;
                    return Ok(());
                }
                WorkerCommand::Shutdown
                | WorkerCommand::StartStep { .. }
                | WorkerCommand::ResumeCapability { .. } => {
                    *self.shutdown_requested = true;
                    return Err(WasmTrap::HostAbort);
                }
                _ => {}
            }
        }
    }

    fn request_capability(
        &mut self,
        vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        vm.sync_fast_budget();
        if !self.allow_suspend {
            return Err(WasmTrap::HostAbort);
        }
        let mem_idx = self.mem_export_idx.ok_or(WasmTrap::HostAbort)?;
        let (out_ptr, out_len) = {
            let mem = vm.memory(mem_idx).ok_or(WasmTrap::HostAbort)?;
            read_output_mailbox_header_from_mem(mem)
                .map_err(|_| WasmTrap::HostAbort)?
        };
        if self
            .evt_tx
            .send(WorkerEvent::StepPausedOnCapability {
                consumed: vm.quota_consumed,
                remaining: vm.quota_remaining,
                out_ptr,
                out_len,
            })
            .is_err()
        {
            *self.shutdown_requested = true;
            return Err(WasmTrap::HostAbort);
        }
        loop {
            let Ok(cmd) = self.cmd_rx.recv() else {
                *self.shutdown_requested = true;
                return Err(WasmTrap::HostAbort);
            };
            let Some(ctrl) =
                native_vm_handle_query(vm, self.mem_export_idx, cmd)
            else {
                continue;
            };
            match ctrl {
                WorkerCommand::ResumeCapability {
                    response_bytes,
                    quota_rem,
                    limits,
                } => {
                    configure_vm_limits(vm, &limits);
                    vm.quota_remaining = quota_rem;
                    vm.exhausted = 0;
                    vm.interrupted_op = 0;
                    vm.required_cost = 0;
                    vm.resume_target_op = 0;
                    let heap_ptr_usize = if vm.has_heap_ptr {
                        usize::try_from(vm.heap_ptr)
                            .map_err(|_| WasmTrap::HostAbort)?
                    } else {
                        0
                    };
                    let total_store_pages = usize::try_from(vm.total_mem_pages)
                        .map_err(|_| WasmTrap::HostAbort)?;
                    let max_allowed_pages = limits
                        .max_memory_pages
                        .min(limits.physical_max_memory_pages);
                    let mem =
                        vm.memory_mut(mem_idx).ok_or(WasmTrap::HostAbort)?;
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
                        vm.total_mem_pages = u64::try_from(new_total)
                            .map_err(|_| WasmTrap::HostAbort)?;
                    }
                    if vm.has_heap_ptr {
                        vm.heap_ptr = i32::try_from(resp_end_aligned)
                            .map_err(|_| WasmTrap::HostAbort)?;
                    }
                    vm.rearm_fast_budget();
                    return Ok(());
                }
                WorkerCommand::Shutdown
                | WorkerCommand::StartStep { .. }
                | WorkerCommand::ResumeStep { .. } => {
                    *self.shutdown_requested = true;
                    return Err(WasmTrap::HostAbort);
                }
                _ => {}
            }
        }
    }
}

pub(crate) enum WorkerInitBackend {
    TinyWasm {
        parsed_suspendable: ctb_formats_dcdata::tinywasm::types::TinyWasmModule,
        has_start_func: bool,
        static_data_end: usize,
    },
    NativeSubstitute(WasmSubstituteDescriptor),
}

type SessionWorkerJob = Box<dyn FnOnce() + Send + 'static>;

fn dispatch_pooled_wasm_session_worker(job: SessionWorkerJob) -> Result<()> {
    const MAX_IDLE_WASM_SESSION_WORKERS: usize = 32;
    const SESSION_WORKER_STACK_BYTES: usize =
        if cfg!(target_pointer_width = "32") {
            8 * 1024 * 1024
        } else {
            16 * 1024 * 1024
        };

    static IDLE_WASM_SESSION_WORKERS: std::sync::OnceLock<
        std::sync::Mutex<Vec<std::sync::mpsc::Sender<SessionWorkerJob>>>,
    > = std::sync::OnceLock::new();

    let pool = IDLE_WASM_SESSION_WORKERS
        .get_or_init(|| std::sync::Mutex::new(Vec::new()));
    let mut pending_job = Some(job);
    while let Some(idle_tx) = pool.lock().ok().and_then(|mut g| g.pop()) {
        let Some(next_job) = pending_job.take() else {
            break;
        };
        match idle_tx.send(next_job) {
            Ok(()) => return Ok(()),
            Err(send_err) => {
                pending_job = Some(send_err.0);
            }
        }
    }
    let Some(initial_job) = pending_job else {
        return Ok(());
    };

    let (job_tx, job_rx) = std::sync::mpsc::channel::<SessionWorkerJob>();
    job_tx
        .send(initial_job)
        .map_err(|_| anyhow!("Failed to enqueue initial WASM worker job"))?;
    std::thread::Builder::new()
        .name("ctb-wasm-session".to_owned())
        .stack_size(SESSION_WORKER_STACK_BYTES)
        .spawn(move || {
            while let Ok(task) = job_rx.recv() {
                let _ =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
                let returned = IDLE_WASM_SESSION_WORKERS
                    .get_or_init(|| std::sync::Mutex::new(Vec::new()))
                    .lock()
                    .is_ok_and(|mut guard| {
                        if guard.len() < MAX_IDLE_WASM_SESSION_WORKERS {
                            guard.push(job_tx.clone());
                            true
                        } else {
                            false
                        }
                    });
                if !returned {
                    break;
                }
            }
        })
        .map_err(|e| anyhow!("Failed to spawn WASM continuation worker: {e}"))?;
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Coordinates unified continuation worker initialization across TinyWasm and NativeSubstitute backends"
)]
pub(crate) fn spawn_session_worker(
    backend_init: WorkerInitBackend,
    resource_limits: DcWasmResourceLimits,
    effective_max_mem: usize,
    effective_max_tbl: usize,
) -> Result<(SessionWorkerHandle, WorkerInitSuccess)> {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<WorkerCommand>();
    let (evt_tx, evt_rx) = std::sync::mpsc::channel::<WorkerEvent>();
    let (init_tx, init_rx) =
        std::sync::mpsc::channel::<Result<WorkerInitSuccess>>();

    let inherit_force_tinywasm = is_force_tinywasm_backend_active();
    let inherit_forbid_host_bridge =
        ctb_formats_dcdata::stagel3::is_stager_host_bridge_forbidden();

    dispatch_pooled_wasm_session_worker(Box::new(move || {
            let _tw_guard = inherit_force_tinywasm
                .then(push_force_tinywasm_backend_for_worker);
            let _hb_guard = inherit_forbid_host_bridge.then(
                ctb_formats_dcdata::stagel3::push_stager_host_bridge_forbidden_for_worker,
            );
            enum LiveEngine {
                TinyWasm {
                    store: Store,
                    instance: ModuleInstance,
                    addrs: CtbGlobalAddrs,
                    allow_suspend: std::rc::Rc<std::cell::Cell<bool>>,
                    shutdown_requested: std::rc::Rc<std::cell::Cell<bool>>,
                    cmd_rx: std::rc::Rc<std::sync::mpsc::Receiver<WorkerCommand>>,
                    evt_tx: std::rc::Rc<std::sync::mpsc::Sender<WorkerEvent>>,
                },
                NativeSubstitute {
                    inst: Box<dyn WasmSubstituteInstance>,
                    mem_export_idx: Option<usize>,
                    base_io_offset: usize,
                    cmd_rx: std::sync::mpsc::Receiver<WorkerCommand>,
                    evt_tx: std::sync::mpsc::Sender<WorkerEvent>,
                },
            }

            let init_outcome = (|| -> Result<(LiveEngine, WorkerInitSuccess)> {
                match backend_init {
                    WorkerInitBackend::TinyWasm {
                        parsed_suspendable,
                        has_start_func,
                        static_data_end,
                    } => {
                        let allow_suspend =
                            std::rc::Rc::new(std::cell::Cell::new(false));
                        let shutdown_requested =
                            std::rc::Rc::new(std::cell::Cell::new(false));
                        let global_addrs_cell =
                            std::rc::Rc::new(std::cell::Cell::new(None::<CtbGlobalAddrs>));
                        let base_io_offset_cell = std::rc::Rc::new(
                            std::cell::Cell::new(DC_WASM_MIN_IO_BUFFER_OFFSET),
                        );
                        let cmd_rx_rc = std::rc::Rc::new(cmd_rx);
                        let evt_tx_rc = std::rc::Rc::new(evt_tx);

                        let mut imports = Imports::new();
                        let allow_suspend_cb = std::rc::Rc::clone(&allow_suspend);
                        let shutdown_cb = std::rc::Rc::clone(&shutdown_requested);
                        let addrs_cb = std::rc::Rc::clone(&global_addrs_cell);
                        let cmd_rx_cb = std::rc::Rc::clone(&cmd_rx_rc);
                        let evt_tx_cb = std::rc::Rc::clone(&evt_tx_rc);

                        let allow_suspend_cap = std::rc::Rc::clone(&allow_suspend);
                        let shutdown_cap = std::rc::Rc::clone(&shutdown_requested);
                        let addrs_cap = std::rc::Rc::clone(&global_addrs_cell);
                        let base_io_cap = std::rc::Rc::clone(&base_io_offset_cell);
                        let cmd_rx_cap = std::rc::Rc::clone(&cmd_rx_rc);
                        let evt_tx_cap = std::rc::Rc::clone(&evt_tx_rc);

                        imports
                            .define(
                                CTB_HOST_IMPORT_MODULE,
                                CTB_HOST_SUSPEND_IMPORT_NAME,
                                Extern::typed_func(
                                    move |mut ctx: FuncContext<'_>, (): ()| -> std::result::Result<(), ctb_formats_dcdata::tinywasm::Error> {
                                        let Some(addrs) = addrs_cb.get() else {
                                            return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            ));
                                        };
                                        let exhausted = read_store_global_i32(ctx.store(), addrs.exhausted);
                                        if !allow_suspend_cb.get() || exhausted != 1 {
                                            return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            ));
                                        }

                                        let consumed = read_store_global_u64(ctx.store(), addrs.quota_consumed);
                                        let remaining = read_store_global_u64(ctx.store(), addrs.quota_rem);
                                        let interrupted_op =
                                            read_store_global_u64(ctx.store(), addrs.interrupted_op);
                                        let required_cost =
                                            read_store_global_u64(ctx.store(), addrs.required_cost);

                                        if evt_tx_cb
                                            .send(WorkerEvent::StepPausedOnQuota {
                                                consumed,
                                                remaining,
                                                interrupted_op,
                                                required_cost,
                                            })
                                            .is_err()
                                        {
                                            shutdown_cb.set(true);
                                            return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            ));
                                        }

                                        loop {
                                            let Ok(cmd) = cmd_rx_cb.recv() else {
                                                shutdown_cb.set(true);
                                                return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                    ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                                ));
                                            };
                                            let inst = ctx.module();
                                            let Some(ctrl) = tinywasm_handle_query(ctx.store_mut(), &inst, &addrs, cmd) else {
                                                continue;
                                            };
                                            match ctrl {
                                                WorkerCommand::ResumeStep { quota_rem, limits } => {
                                                    configure_store_limits(ctx.store_mut(), &addrs, &limits);
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.quota_rem,
                                                        quota_rem,
                                                    );
                                                    write_store_global_i32(
                                                        ctx.store_mut(),
                                                        addrs.exhausted,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.interrupted_op,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.required_cost,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.resume_target_op,
                                                        0,
                                                    );
                                                    return Ok(());
                                                }
                                                WorkerCommand::Shutdown
                                                | WorkerCommand::StartStep { .. }
                                                | WorkerCommand::ResumeCapability { .. } => {
                                                    shutdown_cb.set(true);
                                                    return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                        ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                                    ));
                                                }
                                                _ => {}
                                            }
                                        }
                                    },
                                ),
                            )
                            .map_err(|e| {
                                anyhow!("Failed to register __ctb_suspend_on_quota host import: {e:?}")
                            })?;

                        imports
                            .define(
                                CTB_HOST_IMPORT_MODULE,
                                CTB_HOST_CAPABILITY_IMPORT_NAME,
                                Extern::typed_func(
                                    move |mut ctx: FuncContext<'_>, (): ()| -> std::result::Result<(), ctb_formats_dcdata::tinywasm::Error> {
                                        let trap = || {
                                            ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            )
                                        };
                                        let Some(addrs) = addrs_cap.get() else {
                                            return Err(trap());
                                        };
                                        if !allow_suspend_cap.get() {
                                            return Err(trap());
                                        }
                                        let (out_ptr, out_len) = {
                                            let mem = ctx
                                                .exported_memory_mut("memory")
                                                .map_err(|_| trap())?;
                                            read_output_mailbox_header_from_mem(&mem)
                                                .map_err(|_| trap())?
                                        };
                                        let consumed = read_store_global_u64(
                                            ctx.store(),
                                            addrs.quota_consumed,
                                        );
                                        let remaining = read_store_global_u64(
                                            ctx.store(),
                                            addrs.quota_rem,
                                        );
                                        if evt_tx_cap
                                            .send(WorkerEvent::StepPausedOnCapability {
                                                consumed,
                                                remaining,
                                                out_ptr,
                                                out_len,
                                            })
                                            .is_err()
                                        {
                                            shutdown_cap.set(true);
                                            return Err(trap());
                                        }

                                        loop {
                                            let Ok(cmd) = cmd_rx_cap.recv() else {
                                                shutdown_cap.set(true);
                                                return Err(trap());
                                            };
                                            let inst = ctx.module();
                                            let Some(ctrl) = tinywasm_handle_query(ctx.store_mut(), &inst, &addrs, cmd) else {
                                                continue;
                                            };
                                            match ctrl {
                                                WorkerCommand::ResumeCapability {
                                                    response_bytes,
                                                    quota_rem,
                                                    limits,
                                                } => {
                                                    configure_store_limits(
                                                        ctx.store_mut(),
                                                        &addrs,
                                                        &limits,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.quota_rem,
                                                        quota_rem,
                                                    );
                                                    write_store_global_i32(
                                                        ctx.store_mut(),
                                                        addrs.exhausted,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.interrupted_op,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.required_cost,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.resume_target_op,
                                                        0,
                                                    );
                                                    let inst = ctx.module();
                                                    let heap_global_addr = inst
                                                        .export_addr("__heap_ptr")
                                                        .and_then(|ev| match ev {
                                                            ExternVal::Global(addr) => {
                                                                Some(addr)
                                                            }
                                                            _ => None,
                                                        });
                                                    let heap_ptr = if let Some(addr) =
                                                        heap_global_addr
                                                    {
                                                        usize::try_from(
                                                            read_store_global_i32(
                                                                ctx.store(),
                                                                addr,
                                                            ),
                                                        )
                                                        .map_err(|_| trap())?
                                                    } else {
                                                        0
                                                    };
                                                    let total_store_pages = usize::try_from(
                                                        read_store_global_u64(
                                                            ctx.store(),
                                                            addrs.total_mem_pages,
                                                        ),
                                                    )
                                                    .map_err(|_| trap())?;
                                                    let max_allowed_pages = limits
                                                        .max_memory_pages
                                                        .min(limits.physical_max_memory_pages);

                                                    let cap_outcome = {
                                                        let mut mem = ctx
                                                            .exported_memory_mut("memory")
                                                            .map_err(|_| trap())?;
                                                        apply_capability_response_on_memory(
                                                            &mut mem,
                                                            base_io_cap.get(),
                                                            &response_bytes,
                                                            heap_ptr,
                                                            total_store_pages,
                                                            max_allowed_pages,
                                                        )
                                                    };
                                                    let (new_total_pages_opt, resp_end_aligned) =
                                                        match cap_outcome {
                                                            Ok(res) => res,
                                                            Err(Some(new_total)) => {
                                                                write_store_global_i32(
                                                                    ctx.store_mut(),
                                                                    addrs.exhausted,
                                                                    2,
                                                                );
                                                                write_store_global_u64(
                                                                    ctx.store_mut(),
                                                                    addrs.interrupted_op,
                                                                    new_total,
                                                                );
                                                                return Err(trap());
                                                            }
                                                            Err(None) => return Err(trap()),
                                                        };

                                                    if let Some(new_total) = new_total_pages_opt {
                                                        write_store_global_u64(
                                                            ctx.store_mut(),
                                                            addrs.total_mem_pages,
                                                            u64::try_from(new_total)
                                                                .map_err(|_| trap())?,
                                                        );
                                                    }
                                                    if let Some(addr) = heap_global_addr {
                                                        let end_i32 = i32::try_from(
                                                            resp_end_aligned,
                                                        )
                                                        .map_err(|_| trap())?;
                                                        write_store_global_i32(
                                                            ctx.store_mut(),
                                                            addr,
                                                            end_i32,
                                                        );
                                                    }
                                                    return Ok(());
                                                }
                                                WorkerCommand::Shutdown
                                                | WorkerCommand::StartStep { .. }
                                                | WorkerCommand::ResumeStep { .. } => {
                                                    shutdown_cap.set(true);
                                                    return Err(trap());
                                                }
                                                _ => {}
                                            }
                                        }
                                    },
                                ),
                            )
                            .map_err(|e| {
                                anyhow!(
                                    "Failed to register __ctb_request_capability host import: {e:?}"
                                )
                            })?;

                        let module = Module::from(parsed_suspendable);
                        let mut store = Store::default();
                        let instance =
                            ModuleInstance::instantiate(&mut store, module, Some(imports))
                                .map_err(|e| {
                                    anyhow!(
                                        "Failed to instantiate WebAssembly module in tinywasm: {e:?}"
                                    )
                                })?;
                        let global_addrs = CtbGlobalAddrs::resolve(&instance)?;
                        global_addrs_cell.set(Some(global_addrs));
                        configure_store_limits(&mut store, &global_addrs, &resource_limits);
                        write_store_global_u64(
                            &mut store,
                            global_addrs.quota_rem,
                            resource_limits.max_instructions_per_step,
                        );
                        write_store_global_u64(&mut store, global_addrs.quota_consumed, 0);
                        write_store_global_i32(&mut store, global_addrs.exhausted, 0);
                        write_store_global_u64(&mut store, global_addrs.interrupted_op, 0);
                        write_store_global_u64(&mut store, global_addrs.required_cost, 0);
                        write_store_global_u64(&mut store, global_addrs.op_ordinal, 0);
                        write_store_global_u64(&mut store, global_addrs.resume_target_op, 0);

                        let mut remaining_compute_quota =
                            resource_limits.max_instructions_per_step;
                        let mut total_instructions_executed = 0u64;

                        if has_start_func {
                            let start_fn = instance
                                .exported_func::<(), ()>(&store, CTB_WASM_START_EXPORT)
                                .map_err(|e| {
                                    anyhow!(
                                        "Failed to resolve hoisted WASM start function: {e:?}"
                                    )
                                })?;
                            if let Err(e) = start_fn.call(&mut store, ()) {
                                let exhausted =
                                    read_store_global_i32(&store, global_addrs.exhausted);
                                let interrupted_op =
                                    read_store_global_u64(&store, global_addrs.interrupted_op);
                                return Err(map_start_section_error(
                                    exhausted,
                                    interrupted_op,
                                    resource_limits.max_instructions_per_step,
                                    effective_max_mem,
                                    effective_max_tbl,
                                    format_args!("{e:?}"),
                                ));
                            }
                            let start_consumed =
                                read_store_global_u64(&store, global_addrs.quota_consumed);
                            remaining_compute_quota =
                                read_store_global_u64(&store, global_addrs.quota_rem);
                            total_instructions_executed = start_consumed;
                        }

                        let entry_func_name = if instance.export_addr("step").is_some() {
                            "step".to_owned()
                        } else if instance.export_addr("main").is_some() {
                            "main".to_owned()
                        } else {
                            bail!(
                                "WebAssembly module must export a 'step' or 'main' entry function"
                            );
                        };

                        // Reason for fallback: modules without `__heap_base`/`__data_end` contribute 0.
                        let exported_heap_bound = ["__heap_base", "__data_end"]
                            .into_iter()
                            .filter_map(|name| {
                                if let Some(ExternVal::Global(addr)) =
                                    instance.export_addr(name)
                                {
                                    usize::try_from(read_store_global_i32(&store, addr))
                                        .ok()
                                } else {
                                    None
                                }
                            })
                            .max()
                            .unwrap_or(0);
                        let base_io_offset = {
                            let mut mem = instance
                                .exported_memory_mut(&mut store, "memory")
                                .map_err(|e| {
                                    anyhow!(
                                        "WebAssembly module is missing exported 'memory': {e:?}"
                                    )
                                })?;
                            let total_len = mem.page_count().saturating_mul(65_536);
                            let slice = mem.load(0, total_len).map_err(|e| {
                                anyhow!(
                                    "Failed to inspect initial WASM linear memory: {e:?}"
                                )
                            })?;
                            let last_nonzero_end = last_nonzero_memory_end_on_slice(slice);
                            let reserved_end = static_data_end
                                .max(exported_heap_bound)
                                .max(last_nonzero_end)
                                .max(DC_WASM_MIN_IO_BUFFER_OFFSET);
                            let base_io_offset = align_up_8(reserved_end)?;
                            base_io_offset_cell.set(base_io_offset);
                            base_io_offset
                        };

                        Ok((
                            LiveEngine::TinyWasm {
                                store,
                                instance,
                                addrs: global_addrs,
                                allow_suspend,
                                shutdown_requested,
                                cmd_rx: cmd_rx_rc,
                                evt_tx: evt_tx_rc,
                            },
                            WorkerInitSuccess {
                                entry_func_name,
                                base_io_offset,
                                remaining_compute_quota,
                                total_instructions_executed,
                            },
                        ))
                    }
                    WorkerInitBackend::NativeSubstitute(desc) => {
                        let mut inst = (desc.instantiate)();
                        let meta = inst.meta();
                        let mem_export_idx = inst.exported_memory_index();
                        {
                            let vm = inst.vm_mut();
                            configure_vm_limits(vm, &resource_limits);
                            vm.quota_remaining =
                                resource_limits.max_instructions_per_step;
                            vm.quota_consumed = 0;
                            vm.exhausted = 0;
                            vm.interrupted_op = 0;
                            vm.required_cost = 0;
                            vm.op_ordinal = 0;
                            vm.resume_target_op = 0;
                        }

                        let mut remaining_compute_quota =
                            resource_limits.max_instructions_per_step;
                        let mut total_instructions_executed = 0u64;

                        if meta.has_start_func {
                            let mut start_shutdown = false;
                            let mut start_host = WorkerSubstituteHost {
                                mem_export_idx,
                                base_io_offset: DC_WASM_MIN_IO_BUFFER_OFFSET,
                                allow_suspend: false,
                                shutdown_requested: &mut start_shutdown,
                                cmd_rx: &cmd_rx,
                                evt_tx: &evt_tx,
                            };
                            if let Err(err) = inst.call_start(&mut start_host) {
                                let exhausted = inst.vm().exhausted;
                                let interrupted_op = inst.vm().interrupted_op;
                                return Err(map_start_section_error(
                                    exhausted,
                                    interrupted_op,
                                    resource_limits.max_instructions_per_step,
                                    effective_max_mem,
                                    effective_max_tbl,
                                    format_args!("{err}"),
                                ));
                            }
                            remaining_compute_quota = inst.vm().quota_remaining;
                            total_instructions_executed = inst.vm().quota_consumed;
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
                        let base_io_offset = {
                            let mem_idx = mem_export_idx.context(
                                "WebAssembly module is missing exported 'memory'",
                            )?;
                            let mem = inst
                                .vm()
                                .memory(mem_idx)
                                .context("WASM exported memory index out of bounds")?;
                            let last_nonzero_end =
                                last_nonzero_memory_end_on_slice(mem.as_slice());
                            let reserved_end = meta
                                .static_data_end
                                .max(exported_heap_bound)
                                .max(last_nonzero_end)
                                .max(DC_WASM_MIN_IO_BUFFER_OFFSET);
                            align_up_8(reserved_end)?
                        };

                        Ok((
                            LiveEngine::NativeSubstitute {
                                inst,
                                mem_export_idx,
                                base_io_offset,
                                cmd_rx,
                                evt_tx,
                            },
                            WorkerInitSuccess {
                                entry_func_name: meta.entry_func_name.to_owned(),
                                base_io_offset,
                                remaining_compute_quota,
                                total_instructions_executed,
                            },
                        ))
                    }
                }
            })();

            let mut engine = match init_outcome {
                Ok((eng, info)) => {
                    if init_tx.send(Ok(info)).is_err() {
                        return;
                    }
                    eng
                }
                Err(err) => {
                    let _ = init_tx.send(Err(err));
                    return;
                }
            };

            match &mut engine {
                LiveEngine::TinyWasm {
                    store,
                    instance,
                    addrs,
                    allow_suspend,
                    shutdown_requested,
                    cmd_rx: rx,
                    evt_tx: tx,
                } => {
                    while let Ok(cmd) = rx.recv() {
                        let Some(ctrl) = tinywasm_handle_query(store, instance, addrs, cmd) else {
                            continue;
                        };
                        match ctrl {
                            WorkerCommand::StartStep {
                                entry_func_name,
                                in_ptr_i32,
                                in_len_i32,
                                default_output_ptr,
                                quota_rem,
                                limits,
                            } => {
                                configure_store_limits(store, addrs, &limits);
                                if let Ok(mut mem) =
                                    instance.exported_memory_mut(store, "memory")
                                {
                                    reset_output_mailbox_on_mem(
                                        &mut mem,
                                        default_output_ptr,
                                    );
                                }
                                write_store_global_u64(store, addrs.quota_rem, quota_rem);
                                write_store_global_u64(store, addrs.quota_consumed, 0);
                                write_store_global_i32(store, addrs.exhausted, 0);
                                write_store_global_u64(store, addrs.interrupted_op, 0);
                                write_store_global_u64(store, addrs.required_cost, 0);
                                write_store_global_u64(store, addrs.resume_target_op, 0);

                                allow_suspend.set(true);
                                let call_res = match DcWasmSession::call_entry_once(
                                    store,
                                    instance,
                                    &entry_func_name,
                                    in_ptr_i32,
                                    in_len_i32,
                                ) {
                                    Ok(Ok(code)) => Ok(code),
                                    Ok(Err(trap_err)) => Err(format!("{trap_err:?}")),
                                    Err(sig_err) => Err(format!("{sig_err}")),
                                };
                                allow_suspend.set(false);
                                if shutdown_requested.get() {
                                    break;
                                }

                                let consumed =
                                    read_store_global_u64(store, addrs.quota_consumed);
                                let remaining =
                                    read_store_global_u64(store, addrs.quota_rem);
                                let exhausted =
                                    read_store_global_i32(store, addrs.exhausted);
                                let interrupted_op =
                                    read_store_global_u64(store, addrs.interrupted_op);
                                let required_cost =
                                    read_store_global_u64(store, addrs.required_cost);
                                if tx
                                    .send(WorkerEvent::StepFinished {
                                        call_res,
                                        consumed,
                                        remaining,
                                        exhausted,
                                        interrupted_op,
                                        required_cost,
                                    })
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            WorkerCommand::ResumeStep { .. }
                            | WorkerCommand::ResumeCapability { .. }
                            | WorkerCommand::Shutdown => {
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                LiveEngine::NativeSubstitute {
                    inst,
                    mem_export_idx,
                    base_io_offset,
                    cmd_rx: rx,
                    evt_tx: tx,
                } => {
                    while let Ok(cmd) = rx.recv() {
                        let ctrl_opt = match &cmd {
                            WorkerCommand::ExportedGlobalI32 { name, .. } => {
                                if let Some(v) = inst.exported_global_i32(name) {
                                    if let WorkerCommand::ExportedGlobalI32 {
                                        reply,
                                        ..
                                    } = cmd
                                    {
                                        let _ = reply.send(Some(v));
                                    }
                                    None
                                } else {
                                    native_vm_handle_query(
                                        inst.vm_mut(),
                                        *mem_export_idx,
                                        cmd,
                                    )
                                }
                            }
                            WorkerCommand::ExportedGlobalI64 { name, .. } => {
                                if let Some(v) = inst.exported_global_i64(name) {
                                    if let WorkerCommand::ExportedGlobalI64 {
                                        reply,
                                        ..
                                    } = cmd
                                    {
                                        let _ = reply.send(Some(v));
                                    }
                                    None
                                } else {
                                    native_vm_handle_query(
                                        inst.vm_mut(),
                                        *mem_export_idx,
                                        cmd,
                                    )
                                }
                            }
                            _ => native_vm_handle_query(
                                inst.vm_mut(),
                                *mem_export_idx,
                                cmd,
                            ),
                        };
                        let Some(ctrl) = ctrl_opt else {
                            continue;
                        };
                        match ctrl {
                            WorkerCommand::StartStep {
                                entry_func_name: _,
                                in_ptr_i32,
                                in_len_i32,
                                default_output_ptr,
                                quota_rem,
                                limits,
                            } => {
                                {
                                    let vm = inst.vm_mut();
                                    configure_vm_limits(vm, &limits);
                                    if let Some(mem_idx) = *mem_export_idx
                                        && let Some(mem) = vm.memory_mut(mem_idx)
                                    {
                                        reset_output_mailbox_on_mem(
                                            mem,
                                            default_output_ptr,
                                        );
                                    }
                                    vm.quota_remaining = quota_rem;
                                    vm.quota_consumed = 0;
                                    vm.exhausted = 0;
                                    vm.interrupted_op = 0;
                                    vm.required_cost = 0;
                                    vm.resume_target_op = 0;
                                }

                                let mut shutdown_req = false;
                                let call_res = {
                                    let mut host = WorkerSubstituteHost {
                                        mem_export_idx: *mem_export_idx,
                                        base_io_offset: *base_io_offset,
                                        allow_suspend: true,
                                        shutdown_requested: &mut shutdown_req,
                                        cmd_rx: rx,
                                        evt_tx: tx,
                                    };
                                    inst.call_entry(in_ptr_i32, in_len_i32, &mut host)
                                        .map_err(|trap| format!("{trap:?}"))
                                };
                                if shutdown_req {
                                    break;
                                }

                                let vm = inst.vm();
                                if tx
                                    .send(WorkerEvent::StepFinished {
                                        call_res,
                                        consumed: vm.quota_consumed,
                                        remaining: vm.quota_remaining,
                                        exhausted: vm.exhausted,
                                        interrupted_op: vm.interrupted_op,
                                        required_cost: vm.required_cost,
                                    })
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            WorkerCommand::ResumeStep { .. }
                            | WorkerCommand::ResumeCapability { .. }
                            | WorkerCommand::Shutdown => {
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }))?;

    let init_info = init_rx.recv().map_err(|_| {
        anyhow!("WASM continuation worker exited during initialization")
    })??;
    Ok((SessionWorkerHandle { cmd_tx, evt_rx }, init_info))
}
