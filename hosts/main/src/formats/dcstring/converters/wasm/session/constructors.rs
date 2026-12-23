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

//! Constructors for [`DcWasmSession`] from `.wasm` bytes, Dc-WASM documents, and native substitutes.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl DcWasmSession {
    /// Instantiates a pure-compute [`DcWasmSession`] from compiled `.wasm` module bytes,
    /// loading `initial_input` and `most_recent_node_id` (`Dc 641`) into linear memory
    /// using [`DcWasmResourceLimits::default()`].
    ///
    /// # Errors
    /// Returns an error if parsing, instrumenting, or instantiating the module fails,
    /// if the module exports neither `"step"` nor `"main"`, or if writing the initial
    /// input into linear memory fails.
    pub fn from_wasm_bytes(
        wasm_bytes: &[u8],
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
    ) -> Result<Self> {
        Self::from_wasm_bytes_with_limits(
            wasm_bytes,
            initial_input,
            most_recent_node_id,
            DcWasmResourceLimits::default(),
        )
    }

    /// Instantiates a pure-compute [`DcWasmSession`] from compiled `.wasm` module bytes
    /// with explicit [`DcWasmResourceLimits`] using [`DcWasmExecutionBackend::Auto`].
    ///
    /// # Errors
    /// Returns an error if parsing, instrumenting, or instantiating the module fails,
    /// if initial memory exceeds `resource_limits.max_memory_pages`, if the module exports
    /// neither `"step"` nor `"main"`, or if writing the initial input into linear memory fails.
    pub fn from_wasm_bytes_with_limits(
        wasm_bytes: &[u8],
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resource_limits: DcWasmResourceLimits,
    ) -> Result<Self> {
        Self::from_wasm_bytes_with_limits_and_backend(
            wasm_bytes,
            initial_input,
            most_recent_node_id,
            resource_limits,
            DcWasmExecutionBackend::Auto,
        )
    }

    /// Instantiates a pure-compute [`DcWasmSession`] from compiled `.wasm` module bytes
    /// with explicit [`DcWasmResourceLimits`] and [`DcWasmExecutionBackend`].
    ///
    /// # Errors
    /// Returns an error if parsing, instrumenting, or instantiating the module fails,
    /// if initial memory/tables exceed `resource_limits`, if the module exports neither
    /// `"step"` nor `"main"`, or if writing the initial input into linear memory fails.
    pub fn from_wasm_bytes_with_limits_and_backend(
        wasm_bytes: &[u8],
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resource_limits: DcWasmResourceLimits,
        backend: DcWasmExecutionBackend,
    ) -> Result<Self> {
        Self::from_wasm_bytes_with_resolver_and_limits_and_backend(
            wasm_bytes,
            initial_input,
            most_recent_node_id,
            None,
            resource_limits,
            backend,
        )
    }

    /// Instantiates a pure-compute [`DcWasmSession`] from compiled `.wasm` module bytes
    /// with an explicit pinned `resolver` for instrumentation/validation,
    /// [`DcWasmResourceLimits`], and [`DcWasmExecutionBackend`].
    ///
    /// # Errors
    /// Returns an error if parsing, instrumenting, or instantiating the module fails,
    /// if initial memory/tables exceed `resource_limits`, if the module exports neither
    /// `"step"` nor `"main"`, or if writing the initial input into linear memory fails.
    pub fn from_wasm_bytes_with_resolver_and_limits_and_backend(
        wasm_bytes: &[u8],
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resolver: Option<&dyn SyntaxRuleResolver>,
        resource_limits: DcWasmResourceLimits,
        backend: DcWasmExecutionBackend,
    ) -> Result<Self> {
        let effective_max_mem = resource_limits
            .max_memory_pages
            .min(resource_limits.physical_max_memory_pages);
        let effective_max_tbl = resource_limits
            .max_table_elements
            .min(resource_limits.physical_max_table_elements);

        let raw_wasm_bytes = wasm_bytes.to_vec();
        let instrumented_bytes = std::sync::OnceLock::new();
        let backend = effective_wasm_execution_backend(backend);

        let matched_desc = if resource_limits.accounting_version
            == WASM_V2_BYTECODE_ACCOUNTING_VERSION
        {
            None
        } else {
            match backend {
                DcWasmExecutionBackend::Auto => {
                    #[cfg(any(test, feature = "wasm-substitutes"))]
                    ctb_wasm_substitutes::ensure_registered();
                    let wasm_sha256: [u8; 32] =
                        Sha256::digest(wasm_bytes).into();
                    lookup_substitute(
                        WASM_RESOURCE_ACCOUNTING_VERSION,
                        &wasm_sha256,
                    )
                }
                DcWasmExecutionBackend::ForceTinyWasm => None,
            }
        };

        let (used_native_substitute, backend_init) = if let Some(desc) =
            matched_desc
        {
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
            (true, WorkerInitBackend::NativeSubstitute(desc))
        } else {
            let held_pin_res = match (resolver, most_recent_node_id) {
                (Some(_), _) | (None, None) => None,
                (None, Some(pin_id)) => {
                    let within_bundled = ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()
                        .ok()
                        .and_then(|sg| sg.system_block_most_recent_node_id())
                        .is_some_and(|wm| pin_id <= wm);
                    if within_bundled {
                        Some(
                            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                                pin_id,
                            )?,
                        )
                    } else {
                        None
                    }
                }
            };
            let inst_res: Option<&dyn SyntaxRuleResolver> =
                match (resolver, held_pin_res.as_deref()) {
                    (Some(r), _) => Some(r),
                    (None, Some(r)) => Some(r),
                    (None, None) => None,
                };
            let instrumented = instrument_wasm_module_bytes_with_resolver(
                wasm_bytes,
                inst_res,
            )?;
            if instrumented.initial_memory_pages > effective_max_mem {
                return Err(anyhow::Error::new(
                    WasmResourceInterruption::MemoryLimitExceeded {
                        requested_pages: instrumented.initial_memory_pages,
                        max_pages: effective_max_mem,
                    },
                ));
            }
            if instrumented.initial_table_elements > effective_max_tbl {
                return Err(anyhow::Error::new(
                    WasmResourceInterruption::TableLimitExceeded {
                        requested_elements: instrumented.initial_table_elements,
                        max_elements: effective_max_tbl,
                    },
                ));
            }
            let _ = instrumented_bytes.set(instrumented.wasm_bytes);
            (
                false,
                WorkerInitBackend::TinyWasm {
                    parsed_suspendable: instrumented.parsed_suspendable,
                    has_start_func: instrumented.has_start_func,
                    static_data_end: instrumented.static_data_end,
                },
            )
        };

        let (worker, init_info) = spawn_session_worker(
            backend_init,
            resource_limits,
            effective_max_mem,
            effective_max_tbl,
        )?;

        let mut session = Self {
            raw_wasm_bytes,
            instrumented_bytes,
            used_native_substitute,
            execution_backend: backend,
            worker: std::sync::Mutex::new(worker),
            entry_func_name: init_info.entry_func_name,
            base_io_offset: init_info.base_io_offset,
            current_input_ptr: 0,
            current_input_len: 0,
            default_output_ptr: 0,
            most_recent_node_id,
            resource_limits,
            remaining_compute_quota: init_info.remaining_compute_quota,
            current_compute_quota_limit: resource_limits
                .max_instructions_per_step,
            cumulative_output_bytes: 0,
            last_step_instructions: 0,
            total_instructions_executed: init_info.total_instructions_executed,
            last_interrupted_op_ordinal: None,
            last_interrupted_op_required_cost: None,
            last_resource_interruption: None,
            current_input_doc: initial_input.to_owned(),
            paused_on_compute_quota: false,
            paused_on_outer_compute_quota: false,
            paused_on_capability: false,
            paused_on_preempt: false,
            last_preempted_op_ordinal: None,
            last_preempted_op_required_cost: None,
            armed_preempt_target_op: 0,
            pending_preempt_push_bytes: None,
            pending_capability_request: None,
            pending_capability_response: None,
            pending_quota_increase_since_pause: 0,
            outer_compute_quota_limit: None,
            pending_outer_quota_increase_since_pause: 0,
            shared_task_quota: None,
            lazy_raw_wasm_loader: None,
        };
        session.provide_input(initial_input)?;
        Ok(session)
    }

    /// Instantiates a [`DcWasmSession`] directly from a pre-resolved native
    /// [`WasmSubstituteDescriptor`], skipping WebAssembly binary compilation and
    /// hashing when the graph revision closure already matches a linked substitute.
    ///
    /// # Errors
    /// Returns an error if initial memory or table counts exceed `resource_limits`,
    /// if the start section traps, or if writing `initial_input` into memory fails.
    pub fn from_substitute_descriptor_with_limits(
        desc: WasmSubstituteDescriptor,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resource_limits: DcWasmResourceLimits,
    ) -> Result<Self> {
        let effective_max_mem = resource_limits
            .max_memory_pages
            .min(resource_limits.physical_max_memory_pages);
        let effective_max_tbl = resource_limits
            .max_table_elements
            .min(resource_limits.physical_max_table_elements);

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

        let (worker, init_info) = spawn_session_worker(
            WorkerInitBackend::NativeSubstitute(desc),
            resource_limits,
            effective_max_mem,
            effective_max_tbl,
        )?;

        let mut session = Self {
            raw_wasm_bytes: Vec::new(),
            instrumented_bytes: std::sync::OnceLock::new(),
            used_native_substitute: true,
            execution_backend: DcWasmExecutionBackend::Auto,
            worker: std::sync::Mutex::new(worker),
            entry_func_name: init_info.entry_func_name,
            base_io_offset: init_info.base_io_offset,
            current_input_ptr: 0,
            current_input_len: 0,
            default_output_ptr: 0,
            most_recent_node_id,
            resource_limits,
            remaining_compute_quota: init_info.remaining_compute_quota,
            current_compute_quota_limit: resource_limits
                .max_instructions_per_step,
            cumulative_output_bytes: 0,
            last_step_instructions: 0,
            total_instructions_executed: init_info.total_instructions_executed,
            last_interrupted_op_ordinal: None,
            last_interrupted_op_required_cost: None,
            last_resource_interruption: None,
            current_input_doc: initial_input.to_owned(),
            paused_on_compute_quota: false,
            paused_on_outer_compute_quota: false,
            paused_on_capability: false,
            paused_on_preempt: false,
            last_preempted_op_ordinal: None,
            last_preempted_op_required_cost: None,
            armed_preempt_target_op: 0,
            pending_preempt_push_bytes: None,
            pending_capability_request: None,
            pending_capability_response: None,
            pending_quota_increase_since_pause: 0,
            outer_compute_quota_limit: None,
            pending_outer_quota_increase_since_pause: 0,
            shared_task_quota: None,
            lazy_raw_wasm_loader: None,
        };
        session.provide_input(initial_input)?;
        Ok(session)
    }

    /// Assembles a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
    /// or `wasm_routine`) using the default syntax resolver and instantiates a [`DcWasmSession`].
    ///
    /// # Errors
    /// Returns an error if assembling or instantiating the Dc-WASM program fails.
    pub fn from_dc_wasm(
        wasm_doc: &DcMstr,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
    ) -> Result<Self> {
        let resolver = default_syntax_resolver();
        Self::from_dc_wasm_with_resolver(
            wasm_doc,
            initial_input,
            most_recent_node_id,
            resolver.as_ref(),
        )
    }

    /// Assembles a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
    /// or `wasm_routine`) using `resolver` and instantiates a [`DcWasmSession`].
    ///
    /// # Errors
    /// Returns an error if assembling or instantiating the Dc-WASM program fails.
    pub fn from_dc_wasm_with_resolver(
        wasm_doc: &DcMstr,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Self> {
        Self::from_dc_wasm_with_limits(
            wasm_doc,
            initial_input,
            most_recent_node_id,
            resolver,
            DcWasmResourceLimits::default(),
        )
    }

    /// Assembles a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
    /// or `wasm_routine`) using `resolver` and instantiates a [`DcWasmSession`] with explicit
    /// [`DcWasmResourceLimits`].
    ///
    /// # Errors
    /// Returns an error if assembling or instantiating the Dc-WASM program fails.
    pub fn from_dc_wasm_with_limits(
        wasm_doc: &DcMstr,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resolver: &dyn SyntaxRuleResolver,
        resource_limits: DcWasmResourceLimits,
    ) -> Result<Self> {
        let wasm_bytes = dcmstring_to_wasm_with_resolver(wasm_doc, resolver)?;
        Self::from_wasm_bytes_with_resolver_and_limits_and_backend(
            &wasm_bytes,
            initial_input,
            most_recent_node_id,
            Some(resolver),
            resource_limits,
            DcWasmExecutionBackend::Auto,
        )
    }
}
