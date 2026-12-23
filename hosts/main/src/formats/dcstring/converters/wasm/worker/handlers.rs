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

//! `tinywasm` and native substitute query handlers and global store helpers for WASM continuation workers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(super) fn read_store_global_u64(store: &Store, addr: u32) -> u64 {
    match store.get_global_val(addr) {
        TinyWasmValue::Value64(v) => v,
        TinyWasmValue::Value32(v) => u64::from(v),
        _ => 0,
    }
}

pub(super) fn read_store_global_i32(store: &Store, addr: u32) -> i32 {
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

pub(super) fn write_store_global_u64(store: &mut Store, addr: u32, val: u64) {
    store.set_global_val(addr, TinyWasmValue::Value64(val));
}

pub(super) fn write_store_global_i32(store: &mut Store, addr: u32, val: i32) {
    store.set_global_val(
        addr,
        TinyWasmValue::Value32(u32::from_le_bytes(val.to_le_bytes())),
    );
}

pub(super) fn configure_store_limits(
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

pub(crate) fn configure_vm_limits(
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

pub(super) fn update_tinywasm_push_globals(
    store: &mut Store,
    instance: &ModuleInstance,
    push_ptr_u32: u32,
    push_len_u32: u32,
    aligned_end: usize,
) {
    if let Some(ExternVal::Global(addr)) = instance.export_addr("__heap_ptr")
        && let Ok(end_i32) = i32::try_from(aligned_end)
    {
        write_store_global_i32(store, addr, end_i32);
    }
    if let Some(ExternVal::Global(addr)) =
        instance.export_addr("__ctb_push_ptr")
    {
        write_store_global_i32(
            store,
            addr,
            i32::from_le_bytes(push_ptr_u32.to_le_bytes()),
        );
    }
    if let Some(ExternVal::Global(addr)) =
        instance.export_addr("__ctb_push_len")
    {
        write_store_global_i32(
            store,
            addr,
            i32::from_le_bytes(push_len_u32.to_le_bytes()),
        );
    }
}

pub(super) fn tinywasm_handle_query(
    store: &mut Store,
    instance: &ModuleInstance,
    addrs: &CtbGlobalAddrs,
    base_io_offset: usize,
    async_preempt_flag: &std::cell::RefCell<
        Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
    >,
    cmd: WorkerCommand,
) -> Option<WorkerCommand> {
    match cmd {
        WorkerCommand::ConfigureLimits { limits, reply } => {
            configure_store_limits(store, addrs, &limits);
            let _ = reply.send(());
            None
        }
        WorkerCommand::ConfigurePreempt {
            target_op,
            async_flag,
            reply,
        } => {
            *async_preempt_flag.borrow_mut() = async_flag;
            write_store_global_u64(store, addrs.preempt_target_op, target_op);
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
        WorkerCommand::WritePushInput {
            payload,
            effective_max_pages,
            reply,
        } => {
            let res = (|| -> Result<(u32, u32, u32)> {
                let heap_ptr = if let Some(ExternVal::Global(addr)) =
                    instance.export_addr("__heap_ptr")
                {
                    usize::try_from(read_store_global_i32(store, addr))?
                } else {
                    0
                };
                let total_store_pages = usize::try_from(read_store_global_u64(
                    store,
                    addrs.total_mem_pages,
                ))?;
                let push_res = {
                    let mut mem = instance
                        .exported_memory_mut(store, "memory")
                        .map_err(|e| {
                            anyhow!(
                                "Failed to access WASM exported 'memory': {e:?}"
                            )
                        })?;
                    apply_push_event_on_memory(
                        &mut mem,
                        base_io_offset,
                        &payload,
                        heap_ptr,
                        total_store_pages,
                        effective_max_pages,
                    )
                };
                let (new_total_opt, push_ptr_u32, push_len_u32, aligned_end) =
                    match push_res {
                        Ok(ok) => ok,
                        Err(Some(req_pages)) => {
                            // Reason for fallback: on 32-bit hosts, u64 page counts above usize::MAX saturate to usize::MAX.
                            let requested_pages =
                                usize::try_from(req_pages).unwrap_or(usize::MAX);
                            return Err(anyhow::Error::new(
                                WasmResourceInterruption::MemoryLimitExceeded {
                                    requested_pages,
                                    max_pages: effective_max_pages,
                                },
                            ));
                        }
                        Err(None) => {
                            bail!("Failed to write push event payload into WASM linear memory");
                        }
                    };
                if let Some(new_total) = new_total_opt {
                    write_store_global_u64(
                        store,
                        addrs.total_mem_pages,
                        u64::try_from(new_total)?,
                    );
                }
                update_tinywasm_push_globals(
                    store,
                    instance,
                    push_ptr_u32,
                    push_len_u32,
                    aligned_end,
                );
                let aligned_end_u32 = u32::try_from(aligned_end)?;
                Ok((push_ptr_u32, push_len_u32, aligned_end_u32))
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
        n if n == CTB_PREEMPT_TARGET_OP_EXPORT => Some(vm.preempt_target_op),
        _ => None,
    }
}

pub(super) fn native_vm_handle_query(
    vm: &mut SubstituteVm,
    mem_export_idx: Option<usize>,
    base_io_offset: usize,
    cmd: WorkerCommand,
) -> Option<WorkerCommand> {
    match cmd {
        WorkerCommand::ConfigureLimits { limits, reply } => {
            configure_vm_limits(vm, &limits);
            let _ = reply.send(());
            None
        }
        WorkerCommand::ConfigurePreempt {
            target_op,
            async_flag,
            reply,
        } => {
            vm.sync_fast_budget();
            vm.preempt_target_op = target_op;
            vm.async_preempt_flag = async_flag;
            vm.rearm_fast_budget();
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
        WorkerCommand::WritePushInput {
            payload,
            effective_max_pages,
            reply,
        } => {
            let res = (|| -> Result<(u32, u32, u32)> {
                let heap_ptr = if vm.has_heap_ptr {
                    usize::try_from(vm.heap_ptr)?
                } else {
                    0
                };
                let total_store_pages = usize::try_from(vm.total_mem_pages)?;
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory_mut(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                let (new_total_opt, push_ptr_u32, push_len_u32, aligned_end) =
                    match apply_push_event_on_memory(
                        mem,
                        base_io_offset,
                        &payload,
                        heap_ptr,
                        total_store_pages,
                        effective_max_pages,
                    ) {
                        Ok(ok) => ok,
                        Err(Some(req_pages)) => {
                            // Reason for fallback: on 32-bit hosts, u64 page counts above usize::MAX saturate to usize::MAX.
                            let requested_pages =
                                usize::try_from(req_pages).unwrap_or(usize::MAX);
                            return Err(anyhow::Error::new(
                                WasmResourceInterruption::MemoryLimitExceeded {
                                    requested_pages,
                                    max_pages: effective_max_pages,
                                },
                            ));
                        }
                        Err(None) => {
                            bail!("Failed to write push event payload into WASM substitute memory");
                        }
                    };
                if let Some(new_total) = new_total_opt {
                    vm.total_mem_pages = u64::try_from(new_total)?;
                }
                if vm.has_heap_ptr {
                    vm.heap_ptr = i32::try_from(aligned_end)?;
                }
                let aligned_end_u32 = u32::try_from(aligned_end)?;
                Ok((push_ptr_u32, push_len_u32, aligned_end_u32))
            })();
            let _ = reply.send(res);
            None
        }
        other => Some(other),
    }
}
