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

//! Resumable [`DcWasmSession`] API and memoized pure-conversion execution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

mod stepping;
pub use stepping::*;

impl DcWasmSession {
    fn query_worker<R, F>(&self, build: F) -> Result<R>
    where
        F: FnOnce(Reply<R>) -> WorkerCommand,
    {
        let guard = self
            .worker
            .lock()
            .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
        let (res_tx, res_rx) = std::sync::mpsc::channel::<R>();
        guard.cmd_tx.send(build(res_tx)).map_err(|_| {
            anyhow!("WASM session continuation worker exited unexpectedly")
        })?;
        res_rx.recv().map_err(|_| {
            anyhow!("WASM session continuation worker failed to respond")
        })
    }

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

    /// Attaches a lazy `.wasm` materializer to a substitute-backed session so
    /// V2 `ForceTinyWasm` replay downgrade or [`Self::instrumented_wasm_bytes`]
    /// can compile canonical `.wasm` bytes on demand without paying compilation
    /// cost on normal `Auto` runs.
    #[must_use]
    pub fn with_lazy_raw_wasm_loader(
        mut self,
        loader: std::sync::Arc<dyn Fn() -> Result<Vec<u8>> + Send + Sync>,
    ) -> Self {
        self.lazy_raw_wasm_loader = Some(LazyRawWasmLoader(loader));
        self
    }

    /// Returns the raw `.wasm` bytes for this session, invoking the lazy
    /// materializer if the session was instantiated from a native substitute.
    ///
    /// # Errors
    /// Returns an error if lazy compilation of the backing `.wasm` fails.
    pub fn materialize_raw_wasm_bytes(&self) -> Result<Option<Vec<u8>>> {
        if !self.raw_wasm_bytes.is_empty() {
            return Ok(Some(self.raw_wasm_bytes.clone()));
        }
        if let Some(loader) = &self.lazy_raw_wasm_loader {
            let bytes = (loader.0)()?;
            if !bytes.is_empty() {
                return Ok(Some(bytes));
            }
        }
        Ok(None)
    }

    /// Returns `true` if this session is backed by a registered native substitute.
    #[must_use]
    pub const fn used_native_substitute(&self) -> bool {
        self.used_native_substitute
    }

    /// Returns the uninstrumented `.wasm` bytes used to instantiate this session
    /// (empty when instantiated directly from a pre-resolved substitute descriptor).
    #[must_use]
    pub fn raw_wasm_bytes(&self) -> &[u8] {
        &self.raw_wasm_bytes
    }

    /// Returns the `Dc 641` System-block pin bound to this session's mailbox, if any.
    #[must_use]
    pub const fn most_recent_node_id(&self) -> Option<u128> {
        self.most_recent_node_id
    }

    /// Updates the `Dc 641` System-block pin bound to this session before
    /// providing input on a fresh `0`-instruction session.
    pub fn set_most_recent_node_id(
        &mut self,
        most_recent_node_id: Option<u128>,
    ) {
        self.most_recent_node_id = most_recent_node_id;
    }

    /// Returns `true` if the session is currently suspended at a capability
    /// request awaiting [`Self::provide_capability_response`].
    #[must_use]
    pub const fn is_paused_on_capability(&self) -> bool {
        self.paused_on_capability
    }

    /// Returns the pending capability request document when the session is
    /// frozen or paused at a capability yield before a response has been
    /// supplied.
    #[must_use]
    pub fn pending_capability_request(&self) -> Option<&DcMstr> {
        self.pending_capability_request.as_deref()
    }

    /// Returns the portable instrumented `.wasm` bytes executed by this session.
    ///
    /// Because compute-quota accounting is embedded in standard WebAssembly bytecode,
    /// running these bytes on any compliant WASM runtime (`tinywasm`, V8/Node `WebAssembly`,
    /// Wasmtime, etc.) produces identical interruption points and state transitions.
    #[must_use]
    pub fn instrumented_wasm_bytes(&self) -> &[u8] {
        self.instrumented_bytes.get_or_init(|| {
            let materialized = match self.materialize_raw_wasm_bytes() {
                Ok(Some(bytes)) => bytes,
                Ok(None) => return Vec::new(),
                Err(err) => {
                    warn_fmt!(
                        "Lazy raw WASM materialization failed after native substitute instantiation: {err:#}"
                    );
                    return Vec::new();
                }
            };
            let pin_res = self
                .most_recent_node_id
                .and_then(|pin_id| {
                    ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                        pin_id,
                    )
                    .ok()
                });
            let opt_pin_res: Option<&dyn SyntaxRuleResolver> =
                match pin_res.as_deref() {
                    Some(r) => Some(r),
                    None => None,
                };
            match instrument_wasm_module_bytes_with_resolver(
                &materialized,
                opt_pin_res,
            ) {
                Ok(m) => m.wasm_bytes,
                Err(err) => {
                    warn_fmt!(
                        "Lazy WASM quota instrumentation failed after native substitute instantiation: {err:#}"
                    );
                    Vec::new()
                }
            }
        })
    }

    /// Returns the active [`DcWasmResourceLimits`] for this session.
    #[must_use]
    pub const fn resource_limits(&self) -> DcWasmResourceLimits {
        self.resource_limits
    }

    /// Updates the [`DcWasmResourceLimits`] enforced by this session.
    pub fn set_resource_limits(&mut self, limits: DcWasmResourceLimits) {
        let new_rem = limits
            .max_instructions_per_step
            .saturating_sub(self.total_instructions_executed);
        if self.paused_on_compute_quota
            && new_rem > self.remaining_compute_quota
        {
            self.pending_quota_increase_since_pause =
                self.pending_quota_increase_since_pause.saturating_add(
                    new_rem.saturating_sub(self.remaining_compute_quota),
                );
        }
        self.resource_limits = limits;
        self.current_compute_quota_limit = limits.max_instructions_per_step;
        self.remaining_compute_quota = new_rem;
        let _ = self.query_worker(|reply| WorkerCommand::ConfigureLimits {
            limits,
            reply,
        });
    }

    /// Builder-style method returning `self` with updated [`DcWasmResourceLimits`].
    #[must_use]
    pub fn with_resource_limits(
        mut self,
        limits: DcWasmResourceLimits,
    ) -> Self {
        self.set_resource_limits(limits);
        self
    }

    /// Attaches a [`SharedWasmTaskQuota`] so that this session shares its compute and
    /// cumulative output quota with other sessions in the same evaluation task.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned or if `start` already
    /// exceeded the shared task's remaining compute quota.
    pub fn set_shared_task_quota(
        &mut self,
        shared: SharedWasmTaskQuota,
    ) -> Result<()> {
        let start_used = self.total_instructions_executed;
        let interruption_opt = shared.with_lock(|state| {
            if start_used > state.remaining_compute_quota {
                let err = WasmResourceInterruption::ComputeQuotaExhausted {
                    limit: state.current_compute_quota_limit,
                };
                state.last_resource_interruption = Some(err.clone());
                return Some(err);
            }
            state.remaining_compute_quota =
                state.remaining_compute_quota.saturating_sub(start_used);
            state.total_instructions_executed =
                state.total_instructions_executed.saturating_add(start_used);
            self.resource_limits = state.active_limits;
            self.remaining_compute_quota = state.remaining_compute_quota;
            self.current_compute_quota_limit =
                state.current_compute_quota_limit;
            self.resource_limits.max_instructions_per_step =
                state.current_compute_quota_limit;
            self.cumulative_output_bytes = state.cumulative_output_bytes;
            self.resource_limits.max_session_output_bytes =
                state.max_session_output_bytes;
            if self.outer_compute_quota_limit.is_some()
                && state.outer_compute_quota_limit.is_none()
            {
                state.outer_compute_quota_limit =
                    self.outer_compute_quota_limit;
            } else if state.outer_compute_quota_limit.is_some() {
                self.outer_compute_quota_limit = state.outer_compute_quota_limit;
            }
            None
        })?;
        if let Some(interruption) = interruption_opt {
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }
        let synced_limits = self.resource_limits;
        let _ = self.query_worker(|reply| WorkerCommand::ConfigureLimits {
            limits: synced_limits,
            reply,
        });
        self.shared_task_quota = Some(shared);
        Ok(())
    }

    /// Returns `true` if this session is attached to a [`SharedWasmTaskQuota`].
    #[must_use]
    pub const fn has_shared_task_quota(&self) -> bool {
        self.shared_task_quota.is_some()
    }

    /// Returns a clone of the attached [`SharedWasmTaskQuota`], if any.
    #[must_use]
    pub fn shared_task_quota(&self) -> Option<SharedWasmTaskQuota> {
        self.shared_task_quota.clone()
    }

    /// Builder-style method attaching a [`SharedWasmTaskQuota`].
    ///
    /// # Errors
    /// Returns an error if [`Self::set_shared_task_quota`] fails.
    pub fn with_shared_task_quota(
        mut self,
        shared: SharedWasmTaskQuota,
    ) -> Result<Self> {
        self.set_shared_task_quota(shared)?;
        Ok(self)
    }

    /// Increases the session's compute quota allowance by `additional_units`.
    ///
    /// When called after a [`WasmResourceInterruption::ComputeQuotaExhausted`] pause,
    /// the next [`Self::step`] call resumes the paused computation with the increased
    /// quota without repeating earlier step side effects.
    pub fn increase_compute_quota(&mut self, additional_units: u64) {
        self.remaining_compute_quota = self
            .remaining_compute_quota
            .saturating_add(additional_units);
        self.current_compute_quota_limit = self
            .current_compute_quota_limit
            .saturating_add(additional_units);
        self.resource_limits.max_instructions_per_step =
            self.current_compute_quota_limit;
        if self.paused_on_compute_quota {
            self.pending_quota_increase_since_pause = self
                .pending_quota_increase_since_pause
                .saturating_add(additional_units);
        }
        if let Some(shared) = &self.shared_task_quota {
            let _ = shared.increase_compute_quota(additional_units);
        }
    }

    /// Returns the optional outer (`HEAD`) supervisor cumulative compute-quota
    /// ceiling enforced mid-step on this session.
    #[must_use]
    pub const fn outer_compute_quota_limit(&self) -> Option<u64> {
        self.outer_compute_quota_limit
    }

    /// Configures or clears the optional outer (`HEAD`) supervisor cumulative
    /// compute-quota ceiling enforced mid-step on this session (and any
    /// attached [`SharedWasmTaskQuota`]).
    pub fn set_outer_compute_quota_limit(&mut self, limit: Option<u64>) {
        if self.paused_on_outer_compute_quota {
            match limit {
                None => {
                    self.pending_outer_quota_increase_since_pause = self
                        .pending_outer_quota_increase_since_pause
                        .saturating_add(1);
                }
                Some(new_lim) => {
                    // Reason for fallback: when no previous outer limit was set, cumulative executed units is the active floor.
                    let prev_floor = self
                        .outer_compute_quota_limit
                        .unwrap_or(self.total_instructions_executed);
                    if new_lim > prev_floor {
                        self.pending_outer_quota_increase_since_pause = self
                            .pending_outer_quota_increase_since_pause
                            .saturating_add(new_lim.saturating_sub(prev_floor));
                    }
                }
            }
        }
        self.outer_compute_quota_limit = limit;
        if let Some(shared) = &self.shared_task_quota {
            let _ = shared.set_outer_compute_quota_limit(limit);
        }
    }

    /// Increases the active outer (`HEAD`) supervisor compute-quota ceiling by
    /// `additional_units` so a step paused on [`WasmOuterComputeQuotaExhausted`]
    /// can resume in place.
    pub fn increase_outer_compute_quota(&mut self, additional_units: u64) {
        if let Some(cur) = self.outer_compute_quota_limit {
            self.outer_compute_quota_limit =
                Some(cur.saturating_add(additional_units));
        }
        if self.paused_on_outer_compute_quota {
            self.pending_outer_quota_increase_since_pause = self
                .pending_outer_quota_increase_since_pause
                .saturating_add(additional_units);
        }
        if let Some(shared) = &self.shared_task_quota {
            let _ = shared.increase_outer_compute_quota(additional_units);
        }
    }

    /// Returns the remaining compute quota units currently available to this session.
    #[must_use]
    pub const fn remaining_compute_quota(&self) -> u64 {
        self.remaining_compute_quota
    }

    /// Returns the active compute quota limit (initial allowance plus any granted increases).
    #[must_use]
    pub const fn current_compute_quota_limit(&self) -> u64 {
        self.current_compute_quota_limit
    }

    /// Returns the 1-based ordinal of the operation that triggered the most recent
    /// [`WasmResourceInterruption::ComputeQuotaExhausted`], if any.
    #[must_use]
    pub const fn last_interrupted_op_ordinal(&self) -> Option<u64> {
        self.last_interrupted_op_ordinal
    }

    /// Returns the compute unit cost required by the operation that triggered the most recent
    /// [`WasmResourceInterruption::ComputeQuotaExhausted`], if any.
    #[must_use]
    pub const fn last_interrupted_op_required_cost(&self) -> Option<u64> {
        self.last_interrupted_op_required_cost
    }

    /// Returns the value of an exported `i32` global by name, if present.
    #[must_use]
    pub fn exported_global_i32(&self, name: &str) -> Option<i32> {
        let name_owned = name.to_owned();
        self.query_worker(|reply| WorkerCommand::ExportedGlobalI32 {
            name: name_owned,
            reply,
        })
        .ok()
        .flatten()
    }

    /// Returns the value of an exported `i64` global by name, if present.
    #[must_use]
    pub fn exported_global_i64(&self, name: &str) -> Option<i64> {
        let name_owned = name.to_owned();
        self.query_worker(|reply| WorkerCommand::ExportedGlobalI64 {
            name: name_owned,
            reply,
        })
        .ok()
        .flatten()
    }

    /// Reads `len` bytes starting at `offset` from exported `"memory"`.
    ///
    /// # Errors
    /// Returns an error if exported `"memory"` is missing or `offset..offset + len` is out of bounds.
    pub fn read_memory(
        &mut self,
        offset: usize,
        len: usize,
    ) -> Result<Vec<u8>> {
        self.query_worker(|reply| WorkerCommand::ReadMemory {
            offset,
            len,
            reply,
        })?
    }

    /// Returns the number of portable compute units consumed during the most recent `step()` call.
    #[must_use]
    pub const fn last_step_instructions(&self) -> u64 {
        self.last_step_instructions
    }

    /// Returns the cumulative number of portable compute units consumed across this session.
    #[must_use]
    pub const fn total_instructions_executed(&self) -> u64 {
        self.total_instructions_executed
    }

    /// Returns the cumulative number of output bytes decoded across all `step()` calls in this session.
    #[must_use]
    pub const fn cumulative_output_bytes(&self) -> usize {
        self.cumulative_output_bytes
    }

    /// Returns the most recent [`WasmResourceInterruption`] raised by this session, if any.
    #[must_use]
    pub const fn last_resource_interruption(
        &self,
    ) -> Option<&WasmResourceInterruption> {
        self.last_resource_interruption.as_ref()
    }

    /// Returns the most recent input document provided to [`Self::provide_input`].
    #[must_use]
    pub fn current_input(&self) -> &DcMstr {
        &self.current_input_doc
    }

    /// Returns the current number of 64 KiB pages allocated across the session store's linear memories.
    ///
    /// # Errors
    /// Returns an error if the exported `"memory"` cannot be accessed.
    pub fn current_memory_pages(&mut self) -> Result<usize> {
        self.query_worker(|reply| WorkerCommand::ReadCurrentMemoryPages {
            reply,
        })?
    }

    /// Returns the total number of table elements currently allocated across the session store.
    #[must_use]
    pub fn current_table_elements(&self) -> usize {
        // Reason for fallback: if the worker channel closed, 0 table elements remain accessible.
        self.query_worker(|reply| WorkerCommand::ReadCurrentTableElements {
            reply,
        })
        .unwrap_or(0)
    }

    /// Returns the execution backend selection configured for this session.
    #[must_use]
    pub const fn execution_backend(&self) -> DcWasmExecutionBackend {
        self.execution_backend
    }

    /// Returns the byte offset (`input_ptr`) where the host places the input payload in linear memory.
    #[must_use]
    pub const fn base_io_offset(&self) -> usize {
        self.base_io_offset
    }

    const fn effective_max_memory_pages(&self) -> usize {
        if self.resource_limits.max_memory_pages
            < self.resource_limits.physical_max_memory_pages
        {
            self.resource_limits.max_memory_pages
        } else {
            self.resource_limits.physical_max_memory_pages
        }
    }

    const fn effective_max_table_elements(&self) -> usize {
        if self.resource_limits.max_table_elements
            < self.resource_limits.physical_max_table_elements
        {
            self.resource_limits.max_table_elements
        } else {
            self.resource_limits.physical_max_table_elements
        }
    }

    /// Writes a new input [`DcMstr`] payload into WASM linear memory and updates the
    /// 32-byte mailbox header at `0..32`.
    ///
    /// Used both for initial document loading and for supplying the response/mock Dc document
    /// before resuming after [`WasmStepOutcome::RequestCapability`].
    ///
    /// # Errors
    /// Returns an error if linear memory cannot grow to accommodate the input and output buffers
    /// within [`DcWasmResourceLimits::max_memory_pages`].
    pub fn provide_input(&mut self, input: &DcMstr) -> Result<()> {
        let raw_bytes = input.as_bytes();
        // Strip the 21-byte `DcMM\0` + UUID file header so `input_ptr` points directly
        // to the DcTF character/encapsulation stream.
        // Reason for fallback: slices shorter than DCMM_HEADER_LEN are already raw payload slices.
        let payload_bytes =
            raw_bytes.get(DCMM_HEADER_LEN..).unwrap_or(raw_bytes);
        self.provide_input_bytes(payload_bytes)?;
        self.current_input_doc = input.to_owned();
        Ok(())
    }

    /// Writes a headerless byte slice `payload_bytes` directly into the linear-memory
    /// input mailbox (`0..32` header + `self.base_io_offset..`) without constructing
    /// or stripping a 21-byte `DcMM` file header.
    ///
    /// # Errors
    /// Returns an error if the session is paused mid-step or if growing/writing linear
    /// memory exceeds active resource limits.
    pub fn provide_input_bytes(
        &mut self,
        payload_bytes: &[u8],
    ) -> Result<()> {
        ensure!(
            !self.paused_on_capability
                && !self.paused_on_compute_quota
                && !self.paused_on_outer_compute_quota,
            "Cannot reset input via provide_input_bytes while WASM session is suspended mid-step; use provide_capability_response_bytes"
        );
        self.pending_capability_request = None;
        let input_ptr = self.base_io_offset;
        let input_len = payload_bytes.len();
        let after_input = input_ptr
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
        let total_store_pages = self.current_memory_pages()?;
        let exported_pages = self.query_worker(|reply| {
            WorkerCommand::ReadExportedMemoryPages { reply }
        })??;
        let other_mem_pages = total_store_pages.saturating_sub(exported_pages);
        let required_total_pages =
            other_mem_pages.saturating_add(required_pages.max(exported_pages));
        let effective_max_pages = self.effective_max_memory_pages();
        if required_total_pages > effective_max_pages {
            let interruption = WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: required_total_pages,
                max_pages: effective_max_pages,
            };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }

        let input_ptr_u32 = u32::try_from(input_ptr)
            .context("WASM input_ptr exceeds u32 address space")?;
        let input_len_u32 = u32::try_from(input_len)
            .context("WASM input_len exceeds u32 address space")?;
        let output_ptr_u32 = u32::try_from(default_output_ptr)
            .context("WASM default_output_ptr exceeds u32 address space")?;
        let payload_vec = payload_bytes.to_vec();
        // Reason for fallback: when no Dc 641 watermark is bound, the mailbox slot is 0.
        let watermark = self.most_recent_node_id.unwrap_or(0);

        let mut header = [0u8; 32];
        header[0..4].copy_from_slice(&input_ptr_u32.to_le_bytes());
        header[4..8].copy_from_slice(&input_len_u32.to_le_bytes());
        header[8..12].copy_from_slice(&output_ptr_u32.to_le_bytes());
        header[12..16].copy_from_slice(&0u32.to_le_bytes());
        header[16..32].copy_from_slice(&watermark.to_le_bytes());

        let write_res =
            self.query_worker(|reply| WorkerCommand::WriteInput {
                input_ptr,
                payload: payload_vec,
                header,
                required_mem_bytes,
                total_store_pages,
                other_mem_pages,
                effective_max_pages,
                reply,
            })?;
        if let Err(err) = write_res {
            if let Some(interruption) =
                err.downcast_ref::<WasmResourceInterruption>()
            {
                self.last_resource_interruption = Some(interruption.clone());
            }
            return Err(err);
        }

        self.current_input_ptr = input_ptr_u32;
        self.current_input_len = input_len_u32;
        self.default_output_ptr = output_ptr_u32;
        self.current_input_doc = DcMstring::new();
        Ok(())
    }

    /// Validates and writes a capability response [`DcMstr`] into WASM linear memory,
    /// enforcing [`DcWasmResourceLimits::max_capability_payload_bytes`] **before**
    /// writing the response into the guest mailbox.
    ///
    /// # Errors
    /// Returns [`WasmResourceInterruption::CapabilityPayloadTooLarge`] if the capability
    /// response payload exceeds `max_capability_payload_bytes`, or an error if writing
    /// the payload into linear memory fails.
    pub fn provide_capability_response(
        &mut self,
        response: &DcMstr,
    ) -> Result<()> {
        let raw_bytes = response.as_bytes();
        // Reason for fallback: slices shorter than DCMM_HEADER_LEN are already raw payload slices.
        let payload_bytes =
            raw_bytes.get(DCMM_HEADER_LEN..).unwrap_or(raw_bytes);
        let was_paused = self.paused_on_capability;
        self.provide_capability_response_bytes(payload_bytes)?;
        if !was_paused {
            self.current_input_doc = response.to_owned();
        }
        Ok(())
    }

    /// Validates and writes a headerless capability response byte slice `payload_bytes`
    /// into WASM linear memory without constructing a 21-byte `DcMM` file header.
    ///
    /// # Errors
    /// Returns [`WasmResourceInterruption::CapabilityPayloadTooLarge`] if `payload_bytes`
    /// exceeds `max_capability_payload_bytes`, or an error if writing linear memory fails.
    pub fn provide_capability_response_bytes(
        &mut self,
        payload_bytes: &[u8],
    ) -> Result<()> {
        if payload_bytes.len()
            > self.resource_limits.max_capability_payload_bytes
        {
            let interruption =
                WasmResourceInterruption::CapabilityPayloadTooLarge {
                    payload_bytes: payload_bytes.len(),
                    max_capability_payload_bytes: self
                        .resource_limits
                        .max_capability_payload_bytes,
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
        if self.paused_on_capability {
            self.pending_capability_request = None;
            self.pending_capability_response = Some(payload_bytes.to_vec());
            return Ok(());
        }
        self.provide_input_bytes(payload_bytes)
    }

    fn record_step_compute_usage(
        &mut self,
        consumed_before_call: u64,
        consumed: u64,
    ) -> Result<()> {
        let delta_consumed = consumed.saturating_sub(consumed_before_call);
        self.last_step_instructions = consumed;
        self.remaining_compute_quota =
            self.remaining_compute_quota.saturating_sub(delta_consumed);
        self.total_instructions_executed = self
            .total_instructions_executed
            .saturating_add(delta_consumed);
        if let Some(shared) = &self.shared_task_quota {
            shared.with_lock(|state| {
                state.remaining_compute_quota = state
                    .remaining_compute_quota
                    .saturating_sub(delta_consumed);
                state.total_instructions_executed = state
                    .total_instructions_executed
                    .saturating_add(delta_consumed);
            })?;
        }
        Ok(())
    }

    fn read_and_decode_capability_request(
        &mut self,
        out_ptr: usize,
        out_len: usize,
    ) -> Result<DcMstring> {
        if out_len > self.resource_limits.max_capability_payload_bytes {
            let interruption =
                WasmResourceInterruption::CapabilityPayloadTooLarge {
                    payload_bytes: out_len,
                    max_capability_payload_bytes: self
                        .resource_limits
                        .max_capability_payload_bytes,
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
                "WASM capability request slice ({out_ptr}..{}) is out of linear memory bounds: {e}",
                out_ptr.saturating_add(out_len)
            )
        })?;
        decode_output_bytes_to_dcmstring(&out_bytes)
    }

    pub(crate) fn call_entry_once(
        store: &mut Store,
        instance: &ModuleInstance,
        entry_func_name: &str,
        in_ptr_i32: i32,
        in_len_i32: i32,
    ) -> Result<std::result::Result<i32, ctb_formats_dcdata::tinywasm::Error>>
    {
        if let Ok(func) =
            instance.exported_func::<(), i32>(store, entry_func_name)
        {
            Ok(func.call(store, ()))
        } else if let Ok(func) =
            instance.exported_func::<(i32, i32), i32>(store, entry_func_name)
        {
            Ok(func.call(store, (in_ptr_i32, in_len_i32)))
        } else if let Ok(func) =
            instance.exported_func::<(), ()>(store, entry_func_name)
        {
            Ok(func.call(store, ()).map(|()| WASM_STEP_STATUS_COMPLETE))
        } else if let Ok(func) =
            instance.exported_func::<(i32, i32), ()>(store, entry_func_name)
        {
            Ok(func
                .call(store, (in_ptr_i32, in_len_i32))
                .map(|()| WASM_STEP_STATUS_COMPLETE))
        } else {
            bail!(
                "Exported WASM entry function '{entry_func_name}' must have signature () -> i32, (i32, i32) -> i32, () -> (), or (i32, i32) -> ()"
            )
        }
    }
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
    fn test_dc_wasm_session_pure_conversion_and_stage1_evaluator() -> Result<()>
    {
        use crate::{
            DcExpressionEvaluator, DefaultDcExpressionEvaluator,
            SyntaxRuntimeResolver, ValueRequirement,
        };
        use ctb_storage_minimal::shorthand::DcShorthand;

        let i32_dc = i32_type_dc();

        // Build a standalone `wasm_routine` `() -> i32` that performs a zero-copy slice:
        // skips the first 4-byte short Dc token at `input_ptr` (`0..4`):
        //   output_ptr (addr 8) = i32.load(0) + 4
        //   output_len (addr 12) = i32.load(4) - 4
        //   return 0 (WasmStepStatus::Complete)
        let mut routine_doc = DcMstring::new();
        routine_doc.push_char(DcChar::from_short(260)); // Begin literal value
        routine_doc.push_char(DcChar::from_short(262)); // Begin type definition
        routine_doc.push_char(DcChar::from_short(280)); // Routine
        routine_doc.push_char(i32_dc); // returnType = i32
        routine_doc.push_char(DcChar::from_short(263)); // End type definition

        // addr 8 = i32.load(0) + 4
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 8
        i32::encode_dc_mixed(&8, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687)); // i32.load (memidx=0, align=2, offset=0)
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 4
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(753)); // i32.add
        routine_doc.push_char(DcChar::from_short(701)); // i32.store (memidx=0, align=2, offset=0)
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        // addr 12 = i32.load(4) - 4
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 12
        i32::encode_dc_mixed(&12, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 4
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687)); // i32.load
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 4
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(754)); // i32.sub
        routine_doc.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        // return 0 (Complete)
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(261)); // End literal value

        // Input: [Dc 256,Dc 517] -> stripping the first 2-byte short Dc (256) yields [Dc 517]
        let mut input = DcMstring::new();
        input.push_char(DcChar::from_short(256));
        input.push_char(DcChar::from_short(517));

        let output = run_dc_wasm_pure_conversion(&routine_doc, &input)?;
        let out_str = output.to_dc_string()?;
        let out_chars: Vec<DcChar> = out_str.chars().collect();
        assert_eq!(out_chars, vec![DcChar::from_short(517)]);

        // Register this `.WASM` routine on a custom token in `SyntaxRuntimeResolver` and verify
        // Stage 1 evaluation in `DefaultDcExpressionEvaluator`.
        let mut resolver =
            SyntaxRuntimeResolver::new(default_syntax_resolver().clone());
        let routine_shorthands: Vec<DcShorthand> = routine_doc
            .to_dc_string()?
            .chars()
            .map(|ch| DcShorthand::from_global_id(ch.to_u128()))
            .collect();
        let custom_op = DcChar::from_short(3916);
        resolver.register_wasm_definition(
            custom_op.to_u128(),
            routine_shorthands.clone(),
        );

        let evaluator = DefaultDcExpressionEvaluator;
        let call_tokens = vec![custom_op, DcChar::from_short(517)];
        let spliced = evaluator
            .eval_stream_splice(&call_tokens, &resolver)?
            .expect("Expected WASM splice evaluation");
        assert_eq!(spliced, vec![DcChar::from_short(517)]);
        assert!(resolver.is_splice_trigger_token(custom_op.to_u128()));

        let say = DcChar::from_short(256);
        let say_alias = DcChar::from_short(3917);
        resolver.register_equivalence(say_alias.to_u128(), say.to_u128());
        resolver.register_wasm_definition(say.to_u128(), routine_shorthands);
        for token in [say, say_alias] {
            assert!(resolver.is_splice_trigger_token(token.to_u128()));
            let call = [token, DcChar::from_short(517)];
            assert_eq!(
                evaluator
                    .eval_stream_splice(&call, &resolver)?
                    .context("Missing graph-defined output")?,
                vec![DcChar::from_short(517)]
            );
            let result = evaluator
                .eval_expression_for_requirement(
                    &call,
                    &ValueRequirement::NamedConstruct {
                        name: "boolean",
                        subtype: None,
                    },
                    &resolver,
                )?
                .context("Missing graph-defined result")?;
            let crate::DcEvaluatedValue::Document(document) = result else {
                bail!("Expected an evaluated document result");
            };
            assert_eq!(
                document.to_dc_string()?.chars().collect::<Vec<_>>(),
                vec![DcChar::from_short(517)]
            );
        }

        let eval_val = evaluator
            .eval_expression_for_requirement(
                &call_tokens,
                &ValueRequirement::NamedConstruct {
                    name: "boolean",
                    subtype: None,
                },
                &resolver,
            )?
            .expect("Expected WASM requirement evaluation");
        let crate::DcEvaluatedValue::Document(doc) = eval_val else {
            bail!("Expected DcEvaluatedValue::Document");
        };
        assert_eq!(
            doc.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_short(517)]
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_wasm_session_yield_frame_and_capability_rejection() -> Result<()>
    {
        let i32_dc = i32_type_dc();

        // Build a routine that checks a counter at address 64:
        // - If mem[64] == 0: sets mem[64] = 1, points output at input_ptr..input_ptr+input_len, returns 1 (YieldFrame)
        // - Else: points output at input_ptr..input_ptr+input_len, returns 0 (Complete)
        let mut routine_doc = DcMstring::new();
        routine_doc.push_char(DcChar::from_short(260));
        routine_doc.push_char(DcChar::from_short(262));
        routine_doc.push_char(DcChar::from_short(280));
        routine_doc.push_char(i32_dc);
        routine_doc.push_char(DcChar::from_short(263));

        // Copy input_ptr (0) -> output_ptr (8) and input_len (4) -> output_len (12)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        // Check mem[64] == 0 (`i32.eqz` = Dc 716 = 647 + 0x45)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(716)); // i32.eqz
        routine_doc.push_char(DcChar::from_short(651)); // WASM if (result i32)
        routine_doc.push_char(i32_dc);
        // then: mem[64] = 1; return 1 (YieldFrame)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(652)); // WASM else
        // else: return 0 (Complete)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(658)); // WASM end
        routine_doc.push_char(DcChar::from_short(261));

        let mut input = DcMstring::new();
        input.push_char(DcChar::from_short(517));

        // Pure conversion concatenates the yielded frame and final Complete output: [517, 517]
        let combined = run_dc_wasm_pure_conversion(&routine_doc, &input)?;
        let chars: Vec<DcChar> = combined.to_dc_string()?.chars().collect();
        assert_eq!(
            chars,
            vec![DcChar::from_short(517), DcChar::from_short(517)]
        );

        // Capability request (status = 2) must be rejected by pure conversion
        let mut cap_routine = DcMstring::new();
        cap_routine.push_char(DcChar::from_short(260));
        cap_routine.push_char(DcChar::from_short(262));
        cap_routine.push_char(DcChar::from_short(280));
        cap_routine.push_char(i32_dc);
        cap_routine.push_char(DcChar::from_short(263));
        cap_routine.push_char(DcChar::from_short(712)); // i32.const 2 (RequestCapability)
        i32::encode_dc_mixed(&2, &mut cap_routine)?;
        cap_routine.push_char(DcChar::from_short(261));

        assert!(run_dc_wasm_pure_conversion(&cap_routine, &input).is_err());
        Ok(())
    }


    #[crate::ctb_test]
    fn test_gate2_portable_compute_quota_boundaries_and_resumption()
    -> Result<()> {
        // Hand-crafted standard WASM module exercising:
        // - helper function calls (`call 0`)
        // - loops and conditional branches (`loop`, `br_if`)
        // - linear-memory side effects (`i32.load`, `i32.store` at mem[32])
        // - bulk memory (`memory.fill` of 16 bytes at mem[48..64])
        // - `memory.grow(1)`
        // Func 0 (`helper(x: i32) -> i32`): returns `x + 1`
        // Func 1 (`main() -> i32`):
        //   loops 5 times incrementing `mem[32]` via `helper(mem[32])`,
        //   then runs `memory.fill(48, 0x5A, 16)`,
        //   then runs `memory.grow(1)` and stores old pages at `mem[36]`,
        //   then returns `0` (`Complete`).
        let wasm: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: 2 types: (i32) -> i32, () -> i32
            0x01, 0x0a, 0x02, 0x60, 0x01, 0x7f, 0x01, 0x7f, 0x60, 0x00, 0x01,
            0x7f,
            // Function section: func 0 -> type 0, func 1 -> type 1
            0x03, 0x03, 0x02, 0x00, 0x01,
            // Memory section: 1 memory, min 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" (mem 0), "main" (func 1)
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x01,
            // Code section: 1 + 8 + 53 = 62 bytes (0x3e)
            0x0a, 0x3e, 0x02,
            // Body 0 (helper): local.get 0, i32.const 1, i32.add, end (7 bytes)
            0x07, 0x00, 0x20, 0x00, 0x41, 0x01, 0x6a, 0x0b,
            // Body 1 (main): 1 local i32 (counter) (52 bytes = 0x34)
            0x34, 0x01, 0x01, 0x7f, 0x03, 0x40, // loop
            0x41, 0x20, // i32.const 32
            0x41, 0x20, // i32.const 32
            0x28, 0x02, 0x00, // i32.load align=2 offset=0
            0x10, 0x00, // call 0 (helper)
            0x36, 0x02, 0x00, // i32.store align=2 offset=0
            0x20, 0x00, // local.get 0
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x22, 0x00, // local.tee 0
            0x41, 0x05, // i32.const 5
            0x49, // i32.lt_u
            0x0d, 0x00, // br_if 0
            0x0b, // end loop
            // memory.fill(48, 0x5A, 16) (cost = 1 + 16 = 17)
            0x41, 0x30, // i32.const 48
            0x41, 0xda, 0x00, // i32.const 0x5A
            0x41, 0x10, // i32.const 16
            0xfc, 0x0b, 0x00, // memory.fill 0
            // mem[36] = memory.grow(1) (cost = 1 + 64 = 65)
            0x41, 0x24, // i32.const 36
            0x41, 0x01, // i32.const 1
            0x40, 0x00, // memory.grow 0
            0x36, 0x02, 0x00, // i32.store
            0x41, 0x00, // i32.const 0
            0x0b, // end
        ];

        let mut compatibility_cases = Vec::new();
        for (quota, interrupted_op, required_cost, consumed, remaining) in [
            (0_u64, Some(1_u64), Some(1_u64), 0_u64, 0_u64),
            (1, Some(2), Some(1), 1, 0),
            (5, Some(6), Some(1), 5, 0),
            (11, Some(12), Some(17), 11, 0),
            (20, Some(12), Some(17), 11, 9),
            (35, Some(13), Some(65), 28, 7),
            (100, None, None, 93, 7),
        ] {
            let limits = DcWasmResourceLimits::default()
                .with_max_instructions_per_step(quota)
                .with_max_memory_pages(4);
            let mut session = DcWasmSession::from_wasm_bytes_with_limits(
                &wasm,
                &DcMstring::new(),
                None,
                limits,
            )?;
            let instrumented_bytes = session.instrumented_wasm_bytes().to_vec();
            let result = session.step();
            let exhausted = interrupted_op.is_some();
            if exhausted {
                let err = result.expect_err("Quota must interrupt this step");
                assert_eq!(
                    err.downcast_ref::<WasmResourceInterruption>(),
                    Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: quota,
                    })
                );
            } else {
                assert!(matches!(result?, WasmStepOutcome::Complete(_)));
                assert_eq!(session.read_memory(32, 4)?, 5_i32.to_le_bytes());
                assert_eq!(session.read_memory(36, 4)?, 1_i32.to_le_bytes());
                assert_eq!(session.read_memory(48, 16)?, vec![0x5a; 16]);
            }
            assert_eq!(
                (
                    session.last_interrupted_op_ordinal(),
                    session.last_interrupted_op_required_cost(),
                    session.last_step_instructions(),
                    session.remaining_compute_quota(),
                ),
                (interrupted_op, required_cost, consumed, remaining),
                "Compute quota {quota} must stop before the expected operation"
            );
            compatibility_cases.push(serde_json::json!({
                "kind": "quota_boundary",
                "quota": quota,
                "wasm": instrumented_bytes,
                "max_mem_pages": 4,
                "max_table_elems": 1024,
                "state": {
                    "trapped": false,
                    "exhausted": exhausted,
                    "interrupted_op": interrupted_op.map(|value| value.to_string()),
                    "required_cost": required_cost.map(|value| value.to_string()),
                    "consumed": consumed.to_string(),
                    "remaining": remaining.to_string(),
                    "result": if exhausted { None } else { Some(0_i32) },
                    "memory": session.read_memory(32, 32)?,
                    "pages": session.current_memory_pages()?,
                },
            }));
        }

        // 2. Trap fixtures (`i32.div_s` divide-by-zero `10 / 0` and overflow `i32::MIN / -1` after storing `7` at `mem[32]`):
        for (label, lhs, rhs) in [
            ("trap_div_zero", 10_i32, 0_i32),
            ("trap_div_overflow", i32::MIN, -1_i32),
        ] {
            let mut trap_doc = DcMstring::new();
            trap_doc.push_char(DcChar::from_short(260));
            trap_doc.push_char(DcChar::from_short(262));
            trap_doc.push_char(DcChar::from_short(280));
            trap_doc.push_char(i32_type_dc());
            trap_doc.push_char(DcChar::from_short(263));
            trap_doc.push_char(DcChar::from_short(712)); // i32.const 32
            i32::encode_dc_mixed(&32, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712)); // i32.const 7
            i32::encode_dc_mixed(&7, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(701)); // i32.store
            u32::encode_dc_mixed(&0, &mut trap_doc)?;
            u32::encode_dc_mixed(&2, &mut trap_doc)?;
            u32::encode_dc_mixed(&0, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&lhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&rhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(756)); // i32.div_s
            trap_doc.push_char(DcChar::from_short(261));

            let limits = DcWasmResourceLimits::default()
                .with_max_instructions_per_step(20)
                .with_max_memory_pages(4);
            let mut trap_session = DcWasmSession::from_dc_wasm(
                &trap_doc,
                &DcMstring::new(),
                None,
            )?
            .with_resource_limits(limits);
            let instrumented_bytes =
                trap_session.instrumented_wasm_bytes().to_vec();
            let err = trap_session
                .step()
                .expect_err("Division trap fixture must trap");
            assert!(
                err.downcast_ref::<WasmResourceInterruption>().is_none(),
                "Non-resource division trap must not report WasmResourceInterruption"
            );
            assert_eq!(trap_session.read_memory(32, 4)?, 7_i32.to_le_bytes());
            compatibility_cases.push(serde_json::json!({
                "kind": label,
                "quota": 20_u64,
                "wasm": instrumented_bytes,
                "max_mem_pages": 4,
                "max_table_elems": 1024,
                "state": {
                    "trapped": true,
                    "exhausted": false,
                    "interrupted_op": None::<String>,
                    "required_cost": None::<String>,
                    "consumed": trap_session.last_step_instructions().to_string(),
                    "remaining": trap_session.remaining_compute_quota().to_string(),
                    "result": None::<i32>,
                    "memory": trap_session.read_memory(32, 32)?,
                    "pages": trap_session.current_memory_pages()?,
                },
            }));
        }

        // 3. Table growth & `call_indirect` fixture:
        //    Func 0 (`(i32) -> i32`): returns `local.get 0 + 42`
        //    Func 1 (`main () -> i32`):
        //      grows table 0 by 2 with `ref.func 0` (`cost = 1 + 2 * 8 = 17`),
        //      stores old table size at `mem[36]`,
        //      calls `call_indirect (type 0)` on table slot 1 with arg `10` -> `52`,
        //      stores `52` at `mem[32]`, returns `0`.
        let table_indirect_wasm: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: type 0 = (i32) -> i32, type 1 = () -> i32
            0x01, 0x0a, 0x02, 0x60, 0x01, 0x7f, 0x01, 0x7f, 0x60, 0x00, 0x01,
            0x7f,
            // Function section: func 0 -> type 0, func 1 -> type 1
            0x03, 0x03, 0x02, 0x00, 0x01,
            // Table section: 1 funcref table, min 1
            0x04, 0x04, 0x01, 0x70, 0x00, 0x01,
            // Memory section: 1 memory, min 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" (mem 0), "main" (func 1)
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x01,
            // Element section: active segment on table 0 at offset 0 with [func 0]
            0x09, 0x07, 0x01, 0x00, 0x41, 0x00, 0x0b, 0x01, 0x00,
            // Code section:
            0x0a, 0x26, 0x02,
            // Body 0 (7 bytes): local.get 0, i32.const 42, i32.add, end
            0x07, 0x00, 0x20, 0x00, 0x41, 0x2a, 0x6a, 0x0b,
            // Body 1 (28 bytes = 0x1c):
            0x1c, 0x00, 0x41, 0x24, // i32.const 36
            0xd2, 0x00, // ref.func 0
            0x41, 0x02, // i32.const 2
            0xfc, 0x0f, 0x00, // table.grow 0
            0x36, 0x02, 0x00, // i32.store (mem[36] = old table size = 1)
            0x41, 0x20, // i32.const 32
            0x41, 0x0a, // i32.const 10 (arg)
            0x41,
            0x01, // i32.const 1 (table index 1, populated by table.grow)
            0x11, 0x00, 0x00, // call_indirect type 0, table 0
            0x36, 0x02, 0x00, // i32.store (mem[32] = 52)
            0x41, 0x00, // i32.const 0
            0x0b,
        ];
        for quota in [5_u64, 100_u64] {
            let limits = DcWasmResourceLimits::default()
                .with_max_instructions_per_step(quota)
                .with_max_memory_pages(4)
                .with_max_table_elements(16);
            let mut tbl_s = DcWasmSession::from_wasm_bytes_with_limits(
                &table_indirect_wasm,
                &DcMstring::new(),
                None,
                limits,
            )?;
            let instrumented_bytes = tbl_s.instrumented_wasm_bytes().to_vec();
            let res = tbl_s.step();
            let exhausted = res.is_err();
            if !exhausted {
                assert_eq!(tbl_s.read_memory(32, 4)?, 52_i32.to_le_bytes());
                assert_eq!(tbl_s.read_memory(36, 4)?, 1_i32.to_le_bytes());
            }
            compatibility_cases.push(serde_json::json!({
                "kind": "table_indirect",
                "quota": quota,
                "wasm": instrumented_bytes,
                "max_mem_pages": 4,
                "max_table_elems": 16,
                "init_table_elems": 1,
                "state": {
                    "trapped": false,
                    "exhausted": exhausted,
                    "interrupted_op": tbl_s.last_interrupted_op_ordinal().map(|v| v.to_string()),
                    "required_cost": tbl_s.last_interrupted_op_required_cost().map(|v| v.to_string()),
                    "consumed": tbl_s.last_step_instructions().to_string(),
                    "remaining": tbl_s.remaining_compute_quota().to_string(),
                    "result": if exhausted { None } else { Some(0_i32) },
                    "memory": tbl_s.read_memory(32, 32)?,
                    "pages": tbl_s.current_memory_pages()?,
                },
            }));
        }

        // 4. Deterministic integer numeric edge cases (`i64.rotl`, `i64.rotr`, `i32.clz`, `i32.popcnt`):
        //    Stores:
        //      mem[32] = i32.wrap_i64(i64.rotl(0x8000_0000_0000_0001, 1)) == 3
        //      mem[36] = i32.wrap_i64(i64.rotr(0x8000_0000_0000_0002, 1)) == 1
        //      mem[40] = i32.clz(0) == 32
        //      mem[44] = i32.popcnt(-1) == 32
        let mut num_doc = DcMstring::new();
        num_doc.push_char(DcChar::from_short(260));
        num_doc.push_char(DcChar::from_short(262));
        num_doc.push_char(DcChar::from_short(280));
        num_doc.push_char(i32_type_dc());
        num_doc.push_char(DcChar::from_short(263));
        // mem[32] = i32.wrap_i64(i64.rotl(0x8000_0000_0000_0001_u64, 1)) == 3
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&32, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const
        i64::encode_dc_mixed(
            &i64::from_le_bytes(0x8000_0000_0000_0001_u64.to_le_bytes()),
            &mut num_doc,
        )?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const 1
        i64::encode_dc_mixed(&1, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(784)); // i64.rotl (647 + 0x89 = 784)
        num_doc.push_char(DcChar::from_short(814)); // i32.wrap_i64 (647 + 0xA7 = 814)
        num_doc.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        // mem[36] = i32.wrap_i64(i64.rotr(0x8000_0000_0000_0002_u64, 1)) == 1
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&36, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const
        i64::encode_dc_mixed(
            &i64::from_le_bytes(0x8000_0000_0000_0002_u64.to_le_bytes()),
            &mut num_doc,
        )?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const 1
        i64::encode_dc_mixed(&1, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(785)); // i64.rotr (647 + 0x8A = 785)
        num_doc.push_char(DcChar::from_short(814)); // i32.wrap_i64
        num_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        // mem[40] = i32.clz(0) -> 32 (Dc 750 = 647 + 0x67)
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&40, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(750)); // i32.clz
        num_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        // mem[44] = i32.popcnt(-1) -> 32 (Dc 752 = 647 + 0x69)
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&44, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&-1, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(752)); // i32.popcnt
        num_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(261));

        let mut num_session =
            DcWasmSession::from_dc_wasm(&num_doc, &DcMstring::new(), None)?
                .with_resource_limits(
                    DcWasmResourceLimits::default()
                        .with_max_instructions_per_step(50)
                        .with_max_memory_pages(4),
                );
        let num_instrumented = num_session.instrumented_wasm_bytes().to_vec();
        assert!(matches!(num_session.step()?, WasmStepOutcome::Complete(_)));
        assert_eq!(num_session.read_memory(32, 4)?, 3_i32.to_le_bytes());
        assert_eq!(num_session.read_memory(36, 4)?, 1_i32.to_le_bytes());
        assert_eq!(num_session.read_memory(40, 4)?, 32_i32.to_le_bytes());
        assert_eq!(num_session.read_memory(44, 4)?, 32_i32.to_le_bytes());
        compatibility_cases.push(serde_json::json!({
            "kind": "numeric_edge",
            "quota": 50_u64,
            "wasm": num_instrumented,
            "max_mem_pages": 4,
            "max_table_elems": 1024,
            "state": {
                "trapped": false,
                "exhausted": false,
                "interrupted_op": None::<String>,
                "required_cost": None::<String>,
                "consumed": num_session.last_step_instructions().to_string(),
                "remaining": num_session.remaining_compute_quota().to_string(),
                "result": Some(0_i32),
                "memory": num_session.read_memory(32, 32)?,
                "pages": num_session.current_memory_pages()?,
            },
        }));

        // 5. Multi-quantum continuation resumption (`5 -> +15 (20) -> +80 (100)`) on a single
        //    live `DcWasmSession`, verifying every intermediate and final checkpoint matches V8!
        let limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(5)
            .with_max_memory_pages(4);
        let mut session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm,
            &DcMstring::new(),
            None,
            limits,
        )?;
        let resume_wasm_bytes = session.instrumented_wasm_bytes().to_vec();
        // Quantum 1 (limit 5): pauses at checkpoint 6 (cost 1)
        let err1 = session
            .step()
            .expect_err("Quota 5 must pause mid-execution");
        assert_eq!(
            err1.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 5 })
        );
        assert_eq!(session.last_interrupted_op_ordinal(), Some(6));
        assert_eq!(session.last_interrupted_op_required_cost(), Some(1));
        assert_eq!(session.total_instructions_executed(), 5);
        assert_eq!(session.remaining_compute_quota(), 0);

        // Quantum 2 (+15 => limit 20): resumes in place and pauses right before `memory.fill` at checkpoint 12 (cost 17)
        session.increase_compute_quota(15);
        let err2 = session
            .step()
            .expect_err("Quota 20 must pause before memory.fill (cost 17)");
        assert_eq!(
            err2.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                limit: 20
            })
        );
        assert_eq!(session.last_interrupted_op_ordinal(), Some(12));
        assert_eq!(session.last_interrupted_op_required_cost(), Some(17));
        assert_eq!(session.total_instructions_executed(), 11);
        assert_eq!(session.remaining_compute_quota(), 9);
        assert_eq!(session.read_memory(32, 4)?, 5_i32.to_le_bytes());

        // Quantum 3 (+80 => limit 100): resumes in place at `memory.fill`, runs `memory.grow(1)`, and completes!
        session.increase_compute_quota(80);
        let outcome = session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(session.total_instructions_executed(), 93);
        assert_eq!(session.remaining_compute_quota(), 7);
        assert_eq!(session.current_memory_pages()?, 2);
        assert_eq!(session.read_memory(32, 4)?, 5_i32.to_le_bytes());
        assert_eq!(session.read_memory(36, 4)?, 1_i32.to_le_bytes());
        assert_eq!(session.read_memory(48, 16)?, vec![0x5a; 16]);
        compatibility_cases.push(serde_json::json!({
            "kind": "resumed_completion",
            "quota": 100_u64,
            "wasm": resume_wasm_bytes,
            "max_mem_pages": 4,
            "max_table_elems": 1024,
            "state": {
                "trapped": false,
                "exhausted": false,
                "interrupted_op": None::<String>,
                "required_cost": None::<String>,
                "consumed": session.total_instructions_executed().to_string(),
                "remaining": session.remaining_compute_quota().to_string(),
                "result": Some(0_i32),
                "memory": session.read_memory(32, 32)?,
                "pages": session.current_memory_pages()?,
            },
        }));

        // 14. Mutual tail-call (`return_call`, opcode 0x12) parity with V8 across 2,000 frames
        //     (> `tinywasm`'s 1,024-frame non-tail call stack limit) with dead stack values unwound.
        let tail_wat = r#"
            (module
              (func $ping (param $n i32) (param $acc i32) (result i32)
                (if (result i32) (i32.le_s (local.get $n) (i32.const 0))
                  (then (local.get $acc))
                  (else
                    (block (result i32)
                      (i32.const 777)
                      (return_call $pong
                        (i32.sub (local.get $n) (i32.const 1))
                        (i32.add (local.get $acc) (i32.const 3)))))))
              (func $pong (param $n i32) (param $acc i32) (result i32)
                (if (result i32) (i32.le_s (local.get $n) (i32.const 0))
                  (then (local.get $acc))
                  (else
                    (return_call $ping
                      (i32.sub (local.get $n) (i32.const 1))
                      (i32.add (local.get $acc) (i32.const 1))))))
              (func (export "main") (result i32)
                (i32.store (i32.const 32) (call $ping (i32.const 2000) (i32.const 0)))
                (i32.store (i32.const 8) (i32.load (i32.const 0)))
                (i32.store (i32.const 12) (i32.load (i32.const 4)))
                (i32.const 0)))
        "#;
        let tail_wasm = crate::converters::wat::wat_to_wasm(tail_wat)?;
        let tail_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(50_000)
            .with_max_memory_pages(4);
        let mut tail_session = DcWasmSession::from_wasm_bytes_with_limits(
            &tail_wasm,
            &DcMstring::new(),
            None,
            tail_limits,
        )?;
        let tail_instrumented = tail_session.instrumented_wasm_bytes().to_vec();
        let tail_outcome = tail_session.step()?;
        assert!(matches!(tail_outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(tail_session.read_memory(32, 4)?, 4_000_i32.to_le_bytes());
        compatibility_cases.push(serde_json::json!({
            "kind": "mutual_return_call_completion",
            "quota": 50_000_u64,
            "wasm": tail_instrumented,
            "max_mem_pages": 4,
            "max_table_elems": 1024,
            "state": {
                "trapped": false,
                "exhausted": false,
                "interrupted_op": None::<String>,
                "required_cost": None::<String>,
                "consumed": tail_session.total_instructions_executed().to_string(),
                "remaining": tail_session.remaining_compute_quota().to_string(),
                "result": Some(0_i32),
                "memory": tail_session.read_memory(32, 32)?,
                "pages": tail_session.current_memory_pages()?,
            },
        }));

        println!(
            "CTB_WASM_COMPAT {}",
            serde_json::to_string(&compatibility_cases)?
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_physical_allocation_failure_below_logical_quota_and_shared_task_quota()
    -> Result<()> {
        let i32_dc = i32_type_dc();
        // Routine that calls `memory.grow(2)` and returns 0.
        let mut grow_doc = DcMstring::new();
        grow_doc.push_char(DcChar::from_short(260));
        grow_doc.push_char(DcChar::from_short(262));
        grow_doc.push_char(DcChar::from_short(280));
        grow_doc.push_char(i32_dc);
        grow_doc.push_char(DcChar::from_short(263));
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(711)); // memory.grow 0
        u8::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(673)); // drop (647 + 0x1A)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(261));

        // Logical cap is 8 pages (so 1 + 2 = 3 pages is logically permitted),
        // but physical cap is 2 pages (simulating physical allocator exhaustion below logical quota).
        let limits = DcWasmResourceLimits::default()
            .with_max_memory_pages(8)
            .with_physical_max_memory_pages(2);
        let mut session =
            DcWasmSession::from_dc_wasm(&grow_doc, &DcMstring::new(), None)?
                .with_resource_limits(limits);
        let err = session
            .step()
            .expect_err("Physical allocation failure below logical quota must interrupt externally");
        assert_eq!(
            err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: 3,
                max_pages: 2,
            })
        );

        // Verify shared task quota across multiple sessions (`SharedWasmTaskQuota`):
        // Under V2 structural checkpoints, `grow_doc` costs 130 compute units (1 entry + 129 for `memory.grow(2)`).
        // Two sessions sharing a 200-unit task quota allow the first session (130 units, 70 remaining)
        // and exhaust the quota on the second session.
        let shared = crate::converters::wasm::SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default().with_max_instructions_per_step(200),
        );
        let mut s1 =
            DcWasmSession::from_dc_wasm(&grow_doc, &DcMstring::new(), None)?
                .with_shared_task_quota(shared.clone())?;
        assert!(matches!(s1.step()?, WasmStepOutcome::Complete(_)));
        let remaining_after_s1 = s1.remaining_compute_quota();
        assert_eq!(remaining_after_s1, 70);

        let mut s2 =
            DcWasmSession::from_dc_wasm(&grow_doc, &DcMstring::new(), None)?
                .with_shared_task_quota(shared)?;
        let err2 = s2
            .step()
            .expect_err("Second session sharing the same task quota must exhaust remaining allowance");
        assert!(matches!(
            err2.downcast_ref::<WasmResourceInterruption>(),
            Some(WasmResourceInterruption::ComputeQuotaExhausted { .. })
        ));

        // Verify modules exporting reserved `__ctb_*` names are rejected during instrumentation.
        let reserved_export_wasm = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01,
            0x00, 0x01, 0x07, 0x16, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r',
            b'y', 0x02, 0x00, 0x0b, b'_', b'_', b'c', b't', b'b', b'_', b's',
            b'p', b'o', b'o', b'f', 0x00, 0x00, 0x0a, 0x06, 0x01, 0x04, 0x00,
            0x41, 0x00, 0x0b,
        ];
        assert!(
            DcWasmSession::from_wasm_bytes(
                &reserved_export_wasm,
                &DcMstring::new(),
                None,
            )
            .is_err(),
            "Module exporting reserved __ctb_* symbol must be rejected"
        );
        Ok(())
    }
}
