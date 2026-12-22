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

mod handlers;
mod mailbox;
pub(crate) use handlers::configure_vm_limits;
use handlers::*;
pub(crate) use mailbox::*;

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
        if !self.allow_suspend || (vm.exhausted != 1 && vm.exhausted != 4) {
            return Err(WasmTrap::HostAbort);
        }
        let is_preempt = vm.exhausted == 4;
        let evt = if is_preempt {
            WorkerEvent::StepPausedOnPreempt {
                consumed: vm.quota_consumed,
                remaining: vm.quota_remaining,
                interrupted_op: vm.interrupted_op,
                required_cost: vm.required_cost,
            }
        } else {
            WorkerEvent::StepPausedOnQuota {
                consumed: vm.quota_consumed,
                remaining: vm.quota_remaining,
                interrupted_op: vm.interrupted_op,
                required_cost: vm.required_cost,
            }
        };
        if self.evt_tx.send(evt).is_err() {
            *self.shutdown_requested = true;
            return Err(WasmTrap::HostAbort);
        }
        loop {
            let Ok(cmd) = self.cmd_rx.recv() else {
                *self.shutdown_requested = true;
                return Err(WasmTrap::HostAbort);
            };
            let Some(ctrl) = native_vm_handle_query(
                vm,
                self.mem_export_idx,
                self.base_io_offset,
                cmd,
            ) else {
                continue;
            };
            match ctrl {
                WorkerCommand::ResumeStep { quota_rem, limits } if !is_preempt => {
                    configure_vm_limits(vm, &limits);
                    vm.quota_remaining = quota_rem;
                    vm.exhausted = 0;
                    vm.interrupted_op = 0;
                    vm.required_cost = 0;
                    vm.resume_target_op = 0;
                    return Ok(());
                }
                WorkerCommand::ResumePreempt {
                    push_bytes,
                    quota_rem,
                    limits,
                    next_preempt_target_op,
                } if is_preempt => {
                    let mem_idx =
                        self.mem_export_idx.ok_or(WasmTrap::HostAbort)?;
                    configure_vm_limits(vm, &limits);
                    vm.quota_remaining = quota_rem;
                    vm.exhausted = 0;
                    vm.interrupted_op = 0;
                    vm.required_cost = 0;
                    vm.resume_target_op = 0;
                    vm.preempt_target_op = next_preempt_target_op;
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
                    let (new_total_pages_opt, _, _, push_end_aligned) =
                        match apply_push_event_on_memory(
                            mem,
                            self.base_io_offset,
                            &push_bytes,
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
                        vm.heap_ptr = i32::try_from(push_end_aligned)
                            .map_err(|_| WasmTrap::HostAbort)?;
                    }
                    return Ok(());
                }
                WorkerCommand::Shutdown
                | WorkerCommand::StartStep { .. }
                | WorkerCommand::ResumeStep { .. }
                | WorkerCommand::ResumePreempt { .. }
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
            let Some(ctrl) = native_vm_handle_query(
                vm,
                self.mem_export_idx,
                self.base_io_offset,
                cmd,
            ) else {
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
                | WorkerCommand::ResumePreempt { .. }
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
                    base_io_offset: usize,
                    async_preempt_flag: std::rc::Rc<
                        std::cell::RefCell<
                            Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
                        >,
                    >,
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
                        let async_preempt_flag = std::rc::Rc::new(
                            std::cell::RefCell::new(
                                None::<std::sync::Arc<std::sync::atomic::AtomicBool>>,
                            ),
                        );
                        let cmd_rx_rc = std::rc::Rc::new(cmd_rx);
                        let evt_tx_rc = std::rc::Rc::new(evt_tx);

                        let mut imports = Imports::new();
                        let allow_suspend_cb = std::rc::Rc::clone(&allow_suspend);
                        let shutdown_cb = std::rc::Rc::clone(&shutdown_requested);
                        let addrs_cb = std::rc::Rc::clone(&global_addrs_cell);
                        let base_io_cb = std::rc::Rc::clone(&base_io_offset_cell);
                        let async_flag_cb =
                            std::rc::Rc::clone(&async_preempt_flag);
                        let cmd_rx_cb = std::rc::Rc::clone(&cmd_rx_rc);
                        let evt_tx_cb = std::rc::Rc::clone(&evt_tx_rc);

                        let allow_suspend_cap = std::rc::Rc::clone(&allow_suspend);
                        let shutdown_cap = std::rc::Rc::clone(&shutdown_requested);
                        let addrs_cap = std::rc::Rc::clone(&global_addrs_cell);
                        let base_io_cap = std::rc::Rc::clone(&base_io_offset_cell);
                        let async_flag_cap =
                            std::rc::Rc::clone(&async_preempt_flag);
                        let cmd_rx_cap = std::rc::Rc::clone(&cmd_rx_rc);
                        let evt_tx_cap = std::rc::Rc::clone(&evt_tx_rc);

                        let allow_suspend_pre = std::rc::Rc::clone(&allow_suspend);
                        let shutdown_pre = std::rc::Rc::clone(&shutdown_requested);
                        let addrs_pre = std::rc::Rc::clone(&global_addrs_cell);
                        let base_io_pre = std::rc::Rc::clone(&base_io_offset_cell);
                        let async_flag_pre =
                            std::rc::Rc::clone(&async_preempt_flag);
                        let cmd_rx_pre = std::rc::Rc::clone(&cmd_rx_rc);
                        let evt_tx_pre = std::rc::Rc::clone(&evt_tx_rc);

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
                                            let Some(ctrl) = tinywasm_handle_query(
                                                ctx.store_mut(),
                                                &inst,
                                                &addrs,
                                                base_io_cb.get(),
                                                &async_flag_cb,
                                                cmd,
                                            ) else {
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
                                                | WorkerCommand::ResumePreempt { .. }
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
                                            let Some(ctrl) = tinywasm_handle_query(
                                                ctx.store_mut(),
                                                &inst,
                                                &addrs,
                                                base_io_cap.get(),
                                                &async_flag_cap,
                                                cmd,
                                            ) else {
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
                                                | WorkerCommand::ResumePreempt { .. }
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

                        imports
                            .define(
                                CTB_HOST_IMPORT_MODULE,
                                CTB_HOST_PREEMPT_IMPORT_NAME,
                                Extern::typed_func(
                                    move |mut ctx: FuncContext<'_>, cost_i64: i64| -> std::result::Result<(), ctb_formats_dcdata::tinywasm::Error> {
                                        let trap = || {
                                            ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            )
                                        };
                                        let Some(addrs) = addrs_pre.get() else {
                                            return Err(trap());
                                        };
                                        if !allow_suspend_pre.get() {
                                            return Ok(());
                                        }
                                        let op_ordinal = read_store_global_u64(
                                            ctx.store(),
                                            addrs.op_ordinal,
                                        );
                                        let resume_target = read_store_global_u64(
                                            ctx.store(),
                                            addrs.resume_target_op,
                                        );
                                        if op_ordinal < resume_target {
                                            return Ok(());
                                        }
                                        let cost =
                                            u64::from_le_bytes(cost_i64.to_le_bytes());

                                        loop {
                                            let target_op = read_store_global_u64(
                                                ctx.store(),
                                                addrs.preempt_target_op,
                                            );
                                            let should_fire = if target_op == 0 {
                                                false
                                            } else if target_op == u64::MAX {
                                                async_flag_pre
                                                    .borrow()
                                                    .as_ref()
                                                    .is_some_and(|f| {
                                                        f.swap(
                                                            false,
                                                            std::sync::atomic::Ordering::AcqRel,
                                                        )
                                                    })
                                            } else {
                                                op_ordinal == target_op
                                            };
                                            if !should_fire {
                                                return Ok(());
                                            }
                                            if target_op != u64::MAX {
                                                write_store_global_u64(
                                                    ctx.store_mut(),
                                                    addrs.preempt_target_op,
                                                    0,
                                                );
                                            }
                                            let consumed = read_store_global_u64(
                                                ctx.store(),
                                                addrs.quota_consumed,
                                            );
                                            let remaining = read_store_global_u64(
                                                ctx.store(),
                                                addrs.quota_rem,
                                            );
                                            if evt_tx_pre
                                                .send(WorkerEvent::StepPausedOnPreempt {
                                                    consumed,
                                                    remaining,
                                                    interrupted_op: op_ordinal,
                                                    required_cost: cost,
                                                })
                                                .is_err()
                                            {
                                                shutdown_pre.set(true);
                                                return Err(trap());
                                            }

                                            loop {
                                                let Ok(cmd) = cmd_rx_pre.recv() else {
                                                    shutdown_pre.set(true);
                                                    return Err(trap());
                                                };
                                                let inst = ctx.module();
                                                let Some(ctrl) = tinywasm_handle_query(
                                                    ctx.store_mut(),
                                                    &inst,
                                                    &addrs,
                                                    base_io_pre.get(),
                                                    &async_flag_pre,
                                                    cmd,
                                                ) else {
                                                    continue;
                                                };
                                                match ctrl {
                                                    WorkerCommand::ResumePreempt {
                                                        push_bytes,
                                                        quota_rem,
                                                        limits,
                                                        next_preempt_target_op,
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
                                                        write_store_global_u64(
                                                            ctx.store_mut(),
                                                            addrs.preempt_target_op,
                                                            next_preempt_target_op,
                                                        );
                                                        let inst = ctx.module();
                                                        let heap_ptr = if let Some(
                                                            ExternVal::Global(addr),
                                                        ) = inst
                                                            .export_addr("__heap_ptr")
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
                                                        let total_store_pages =
                                                            usize::try_from(
                                                                read_store_global_u64(
                                                                    ctx.store(),
                                                                    addrs.total_mem_pages,
                                                                ),
                                                            )
                                                            .map_err(|_| trap())?;
                                                        let max_allowed_pages = limits
                                                            .max_memory_pages
                                                            .min(
                                                                limits
                                                                    .physical_max_memory_pages,
                                                            );
                                                        let push_outcome = {
                                                            let mut mem = ctx
                                                                .exported_memory_mut(
                                                                    "memory",
                                                                )
                                                                .map_err(|_| trap())?;
                                                            apply_push_event_on_memory(
                                                                &mut mem,
                                                                base_io_pre.get(),
                                                                &push_bytes,
                                                                heap_ptr,
                                                                total_store_pages,
                                                                max_allowed_pages,
                                                            )
                                                        };
                                                        let (
                                                            new_total_opt,
                                                            push_ptr_u32,
                                                            push_len_u32,
                                                            aligned_end,
                                                        ) = match push_outcome {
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
                                                            Err(None) => {
                                                                return Err(trap());
                                                            }
                                                        };
                                                        if let Some(new_total) =
                                                            new_total_opt
                                                        {
                                                            write_store_global_u64(
                                                                ctx.store_mut(),
                                                                addrs.total_mem_pages,
                                                                u64::try_from(new_total)
                                                                    .map_err(|_| {
                                                                        trap()
                                                                    })?,
                                                            );
                                                        }
                                                        update_tinywasm_push_globals(
                                                            ctx.store_mut(),
                                                            &inst,
                                                            push_ptr_u32,
                                                            push_len_u32,
                                                            aligned_end,
                                                        );
                                                        break;
                                                    }
                                                    WorkerCommand::Shutdown
                                                    | WorkerCommand::StartStep { .. }
                                                    | WorkerCommand::ResumeStep { .. }
                                                    | WorkerCommand::ResumeCapability {
                                                        ..
                                                    } => {
                                                        shutdown_pre.set(true);
                                                        return Err(trap());
                                                    }
                                                    _ => {}
                                                }
                                            }
                                        }
                                    },
                                ),
                            )
                            .map_err(|e| {
                                anyhow!(
                                    "Failed to register __ctb_preempt_check host import: {e:?}"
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
                        write_store_global_u64(&mut store, global_addrs.preempt_target_op, 0);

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
                                base_io_offset,
                                async_preempt_flag,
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
                    base_io_offset,
                    async_preempt_flag,
                    allow_suspend,
                    shutdown_requested,
                    cmd_rx: rx,
                    evt_tx: tx,
                } => {
                    while let Ok(cmd) = rx.recv() {
                        let Some(ctrl) = tinywasm_handle_query(
                            store,
                            instance,
                            addrs,
                            *base_io_offset,
                            async_preempt_flag,
                            cmd,
                        ) else {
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
                            | WorkerCommand::ResumePreempt { .. }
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
                                        *base_io_offset,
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
                                        *base_io_offset,
                                        cmd,
                                    )
                                }
                            }
                            _ => native_vm_handle_query(
                                inst.vm_mut(),
                                *mem_export_idx,
                                *base_io_offset,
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
                            | WorkerCommand::ResumePreempt { .. }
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
