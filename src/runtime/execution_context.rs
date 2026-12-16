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

//! [`ExecutionContext`] permission gating and traced WebAssembly/Dc-document session execution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Compute-quota enforcement layer in the nested `HEAD` outer -> `Pinned` inner
/// `Dc 1936` (`Dc document execution kernel`) architecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum QuotaLayer {
    /// Outermost unpinned (`HEAD`) supervisor layer enforcing current V3 resource
    /// limits across compilation, nested inner pinned kernel invocation, watched
    /// replay, and live interactive diverging continuation.
    OuterSupervisor,
    /// Inner pinned (`Dc 641` revision `P`) document layer enforcing historic `P`
    /// resource limits and accounting version (`V2` or `V3`) so user-facing quota
    /// permission prompt ordinals match 1:1 during watched replay.
    PinnedDocument,
}

/// Execution context for document evaluation and capability permission gating.
///
/// Capability authorization lives strictly in the host (`ExecutionContext`). Historical
/// System-block graph pinning (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`)
/// applies only to language and document semantics and never grants, restores, or modifies
/// host security permissions or capability policies.
#[derive(Debug, Clone, Default)]
pub struct ExecutionContext {
    /// Active variable bindings.
    pub bindings: HashMap<String, RuntimeValue>,
    /// Whether the parsed document contains syntax or framing errors.
    pub has_errors: bool,
    /// Count of compute steps consumed.
    pub compute_steps: usize,
    /// Maximum allowed compute steps before raising a budget interruption.
    pub max_compute_steps: usize,
    /// Portable compute quota units granted each time `Privilege::ExcessiveCompute`
    /// is approved with [`PermissionDecision::Allow`].
    pub compute_quota_grant: u64,
    /// Host-configured per-privilege authorization overrides.
    privilege_overrides: HashMap<Privilege, PermissionDecision>,
    /// Optional per-layer (`OuterSupervisor` vs. `PinnedDocument`) quota authorization overrides.
    quota_layer_overrides: HashMap<QuotaLayer, PermissionDecision>,
    /// Optional explicit outer (`HEAD`) supervisor resource limits enforced on top of any
    /// inner pinned document or replay limits so historical pinning can never bypass current quotas.
    pub outer_supervisor_limits: Option<DcWasmResourceLimits>,
    /// Optional authenticated System supervisor admission metadata recorded in execution traces.
    pub supervisor_admission: Option<SystemSupervisorAdmission>,
}

impl ExecutionContext {
    /// Creates a new execution context with default limits.
    #[must_use]
    pub fn new(has_errors: bool) -> Self {
        ctb_wasm_substitutes::ensure_registered();
        Self {
            bindings: HashMap::new(),
            has_errors,
            compute_steps: 0,
            max_compute_steps: 1_000_000,
            compute_quota_grant:
                ctb_formats_dcstring::DEFAULT_MAX_WASM_INSTRUCTIONS_PER_STEP,
            privilege_overrides: HashMap::new(),
            quota_layer_overrides: HashMap::new(),
            outer_supervisor_limits: None,
            supervisor_admission: None,
        }
    }

    /// Creates a new execution context authenticated against the bundled standalone execution
    /// kernel (`Dc 1936` `"Dc document execution kernel"`).
    ///
    /// # Errors
    /// Returns an error if loading or authenticating the bundled System execution kernel fails.
    pub fn new_execution_kernel(has_errors: bool) -> Result<Self> {
        let admission =
            SystemSupervisorAdmission::admit_execution_kernel_default()?;
        Ok(Self::new(has_errors).with_system_supervisor_admission(admission))
    }

    /// Creates a new execution context authenticated against the bundled workspace supervisor
    /// (`Dc 1937` `"Collective Toolbox Workspace"`).
    ///
    /// # Errors
    /// Returns an error if loading or authenticating the bundled workspace supervisor fails.
    pub fn new_workspace_supervisor(has_errors: bool) -> Result<Self> {
        let admission =
            SystemSupervisorAdmission::admit_workspace_supervisor_default()?;
        Ok(Self::new(has_errors).with_system_supervisor_admission(admission))
    }

    /// Builder-style method attaching an authenticated [`SystemSupervisorAdmission`] to this
    /// execution context so all execution traces record the supervisor revision, dependency
    /// snapshot, accounting version, and canonical configuration snapshot.
    #[must_use]
    pub fn with_system_supervisor_admission(
        mut self,
        admission: SystemSupervisorAdmission,
    ) -> Self {
        self.supervisor_admission = Some(admission);
        self
    }

    /// Authenticates and admits the unpinned 1-Short-Dc System supervisor bootstrap document
    /// from `seed_graph` and attaches it to this execution context.
    ///
    /// # Errors
    /// Returns an error if `bootstrap_tokens` is pinned, multi-token, non-Short-Dc, lacks
    /// authenticated bundled System provenance, or specifies invalid resource limits.
    pub fn admit_system_supervisor(
        &mut self,
        seed_graph: &SeedGraphIndex,
        bootstrap_tokens: &[DcShorthand],
        user_limits: DcWasmResourceLimits,
        watchdog: DcWasmWatchdogLimits,
    ) -> Result<&SystemSupervisorAdmission> {
        let admission = SystemSupervisorAdmission::admit_from_bootstrap_tokens(
            seed_graph,
            bootstrap_tokens,
            user_limits,
            watchdog,
        )?;
        self.supervisor_admission = Some(admission);
        self.supervisor_admission
            .as_ref()
            .context("supervisor_admission was just populated")
    }

    /// Builder-style method configuring the portable compute quota grant added when
    /// `Privilege::ExcessiveCompute` is approved with [`PermissionDecision::Allow`].
    #[must_use]
    pub const fn with_compute_quota_grant(mut self, grant: u64) -> Self {
        self.compute_quota_grant = grant;
        self
    }

    /// Configures a host capability policy override for `privilege`.
    pub fn set_privilege_decision(
        &mut self,
        privilege: Privilege,
        decision: PermissionDecision,
    ) {
        self.privilege_overrides.insert(privilege, decision);
    }

    /// Builder-style method configuring a host capability policy override for `privilege`.
    #[must_use]
    pub fn with_privilege_decision(
        mut self,
        privilege: Privilege,
        decision: PermissionDecision,
    ) -> Self {
        self.set_privilege_decision(privilege, decision);
        self
    }

    /// Configures a compute-quota authorization override specifically for `layer`
    /// ([`QuotaLayer::OuterSupervisor`] vs. [`QuotaLayer::PinnedDocument`]).
    pub fn set_quota_layer_decision(
        &mut self,
        layer: QuotaLayer,
        decision: PermissionDecision,
    ) {
        self.quota_layer_overrides.insert(layer, decision);
    }

    /// Builder-style method configuring a compute-quota authorization override for `layer`.
    #[must_use]
    pub fn with_quota_layer_decision(
        mut self,
        layer: QuotaLayer,
        decision: PermissionDecision,
    ) -> Self {
        self.set_quota_layer_decision(layer, decision);
        self
    }

    /// Builder-style method configuring explicit outer (`HEAD`) supervisor resource limits
    /// enforced concurrently across pinned execution, watched replay, and diverging replay.
    #[must_use]
    pub const fn with_outer_supervisor_limits(
        mut self,
        limits: DcWasmResourceLimits,
    ) -> Self {
        self.outer_supervisor_limits = Some(limits);
        self
    }

    /// Evaluates a compute-quota exhaustion request for `layer`, checking any layer-specific
    /// policy override before falling back to `self.request_permission(&Privilege::ExcessiveCompute)`.
    #[must_use]
    pub fn request_quota_permission(
        &self,
        layer: QuotaLayer,
    ) -> PermissionDecision {
        if let Some(&decision) = self.quota_layer_overrides.get(&layer) {
            return decision;
        }
        self.request_permission(&Privilege::ExcessiveCompute)
    }

    /// Evaluates a permission request against the current host policy, strongly steering
    /// toward mocking or denying if `has_errors` is true.
    ///
    /// Historical `Dc 641` graph pins on documents or WASM sessions are intentionally
    /// excluded from capability evaluation so historical pinning can never grant or restore
    /// obsolete security permissions.
    #[must_use]
    pub fn request_permission(
        &self,
        privilege: &Privilege,
    ) -> PermissionDecision {
        if let Some(&override_decision) =
            self.privilege_overrides.get(privilege)
        {
            if self.has_errors
                && override_decision == PermissionDecision::Allow
                && !matches!(privilege, Privilege::ExcessiveCompute)
            {
                return PermissionDecision::AutoMock;
            }
            return override_decision;
        }

        if matches!(privilege, Privilege::ExcessiveCompute) {
            // For compute exhaustion, default to offering breakout to resume
            // execution/printing on the next Dc.
            return PermissionDecision::BreakOutResumeNext;
        }

        if self.has_errors {
            // Strongly steer away from Allow when document has errors
            PermissionDecision::AutoMock
        } else if matches!(
            privilege,
            Privilege::SystemGraphQuery
                | Privilege::DirectRawSystemGraphQuery
                | Privilege::ExecutePureWasm
        ) {
            PermissionDecision::Allow
        } else {
            PermissionDecision::Deny
        }
    }

    /// Increments compute step count, checking if the compute budget is
    /// exhausted. If exhausted, raises a permission request for
    /// `Privilege::ExcessiveCompute`.
    pub fn step(&mut self) -> Result<PermissionDecision, anyhow::Error> {
        self.compute_steps = self.compute_steps.saturating_add(1);
        if self.compute_steps > self.max_compute_steps {
            let decision =
                self.request_permission(&Privilege::ExcessiveCompute);
            if decision == PermissionDecision::Allow {
                self.max_compute_steps = self.compute_steps;
                return Ok(PermissionDecision::Allow);
            }
            if decision == PermissionDecision::BreakOutResumeNext {
                // Reset or allow caller to break out and resume at the next Dc
                return Ok(PermissionDecision::BreakOutResumeNext);
            }
            anyhow::bail!(
                "Compute budget exhausted ({} steps); permission denied to continue",
                self.max_compute_steps
            );
        }
        Ok(PermissionDecision::Allow)
    }

    pub(crate) fn default_capability_response(
        decision: PermissionDecision,
    ) -> DcMstring {
        match decision {
            PermissionDecision::Allow => {
                let mut resp = DcMstring::new();
                resp.push_char(dc::DC_BOOLEAN_TRUE);
                resp
            }
            PermissionDecision::AutoMock | PermissionDecision::ManualMock => {
                let mut resp = DcMstring::new();
                resp.push_char(dc::DC_OPTIONAL_ABSENT);
                resp
            }
            PermissionDecision::Deny
            | PermissionDecision::BreakOutResumeNext => {
                ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record(
                    "Host capability denied by execution policy",
                )
            }
        }
    }

    pub(crate) fn build_trace(
        &self,
        session: Option<&DcWasmSession>,
        fallback_limits: DcWasmResourceLimits,
        result: WasmExecutionResult,
        events: Vec<WasmTraceEvent>,
        cumulative_trace_bytes: usize,
        interrupted_op_info: Option<(u64, u64)>,
    ) -> WasmExecutionTrace {
        // Reason for fallback: when supervisor admission was not configured or failed before admission, trace metadata reports the caller's fallback_limits.
        let effective_limits = self
            .supervisor_admission
            .as_ref()
            .map_or(fallback_limits, |adm| adm.compiled_limits);
        let (
            supervisor_revision_node_id,
            dependency_snapshot_node_ids,
            accounting_version,
            effective_config_bytes,
        ) = if let Some(adm) = &self.supervisor_admission {
            (
                Some(adm.supervisor_revision_node_id),
                adm.dependency_snapshot_node_ids.clone(),
                adm.accounting_version,
                adm.effective_config_bytes.clone(),
            )
        } else {
            (
                None,
                Vec::new(),
                effective_limits.accounting_version,
                effective_limits.encode_canonical_config_bytes(),
            )
        };
        let (last_interrupted_op_ordinal, last_interrupted_op_required_cost) =
            if let Some((ord, cost)) = interrupted_op_info {
                (Some(ord), Some(cost))
            } else if let Some(s) = session
                && s.last_interrupted_op_ordinal().is_some()
            {
                (
                    s.last_interrupted_op_ordinal(),
                    s.last_interrupted_op_required_cost(),
                )
            } else {
                (None, None)
            };
        WasmExecutionTrace {
            result,
            events,
            supervisor_revision_node_id,
            dependency_snapshot_node_ids,
            accounting_version,
            effective_config_bytes,
            last_interrupted_op_ordinal,
            last_interrupted_op_required_cost,
            cumulative_trace_bytes,
        }
    }

    /// Appends `event` to `events` if within `max_trace_bytes`; otherwise records a
    /// `WasmResourceInterruption::TraceBufferBudgetExceeded` event and returns `Err(())`.
    pub(super) fn push_trace_event_bounded(
        &self,
        events: &mut Vec<WasmTraceEvent>,
        cumulative_trace_bytes: &mut usize,
        max_trace_bytes: usize,
        after_logical_steps: usize,
        event: WasmTraceEvent,
    ) -> std::result::Result<(), ()> {
        self.push_trace_event_bounded_with_decision(
            events,
            cumulative_trace_bytes,
            max_trace_bytes,
            after_logical_steps,
            event,
            None,
        )
    }

    pub(crate) fn push_trace_event_bounded_with_decision(
        &self,
        events: &mut Vec<WasmTraceEvent>,
        cumulative_trace_bytes: &mut usize,
        max_trace_bytes: usize,
        after_logical_steps: usize,
        event: WasmTraceEvent,
        exceeded_decision_override: Option<PermissionDecision>,
    ) -> std::result::Result<(), ()> {
        let event_bytes = event.estimated_trace_bytes();
        let next_bytes = cumulative_trace_bytes.saturating_add(event_bytes);
        if next_bytes > max_trace_bytes {
            // Reason for fallback: live execution consults request_permission when no recorded replay decision override was provided.
            let decision = exceeded_decision_override.unwrap_or_else(|| {
                self.request_permission(&Privilege::ExcessiveCompute)
            });
            let intr_event = WasmTraceEvent::ResourceInterruption {
                after_logical_steps,
                interruption: Some(
                    WasmResourceInterruption::TraceBufferBudgetExceeded {
                        cumulative_trace_bytes: next_bytes,
                        max_trace_bytes,
                    },
                ),
                decision,
            };
            *cumulative_trace_bytes = cumulative_trace_bytes
                .saturating_add(intr_event.estimated_trace_bytes());
            events.push(intr_event);
            return Err(());
        }
        *cumulative_trace_bytes = next_bytes;
        events.push(event);
        Ok(())
    }

    pub(super) fn handle_session_error_into_trace(
        &self,
        session: Option<&DcWasmSession>,
        fallback_limits: DcWasmResourceLimits,
        err: anyhow::Error,
        after_logical_steps: usize,
        frames: Vec<DcMstring>,
        mut events: Vec<WasmTraceEvent>,
        mut cumulative_trace_bytes: usize,
        interrupted_op_info: Option<(u64, u64)>,
    ) -> WasmExecutionTrace {
        // Reason for fallback: when session initialization failed before a DcWasmSession was constructed, trace budget enforcement uses fallback_limits.max_trace_bytes.
        let max_trace_bytes = session
            .map_or(fallback_limits.max_trace_bytes, |s| {
                s.resource_limits().max_trace_bytes
            });
        if let Some(interruption) =
            err.downcast_ref::<WasmResourceInterruption>().cloned()
        {
            let decision =
                self.request_permission(&Privilege::ExcessiveCompute);
            let _ = self.push_trace_event_bounded(
                &mut events,
                &mut cumulative_trace_bytes,
                max_trace_bytes,
                after_logical_steps,
                WasmTraceEvent::ResourceInterruption {
                    after_logical_steps,
                    interruption: Some(interruption),
                    decision,
                },
            );
        } else {
            let _ = self.push_trace_event_bounded(
                &mut events,
                &mut cumulative_trace_bytes,
                max_trace_bytes,
                after_logical_steps,
                WasmTraceEvent::NonResourceTrap {
                    after_logical_steps,
                    trap_message: format!("{err:#}"),
                },
            );
        }
        self.build_trace(
            session,
            fallback_limits,
            WasmExecutionResult {
                output: DcMstring::new(),
                frames,
                broke_out_early: true,
            },
            events,
            cumulative_trace_bytes,
            interrupted_op_info,
        )
    }

    /// Drives a [`DcWasmSession`] over `input` and records the full [`WasmExecutionTrace`]
    /// (distinguishing logical document progress from physical VM resource interruptions and
    /// non-resource guest traps).
    ///
    /// Both physical VM resource interruptions and non-resource guest traps preserve all
    /// accumulated `frames` and `events` in the returned [`WasmExecutionTrace`] so the finite
    /// prefix can be inspected and deterministically replayed. Call
    /// [`WasmExecutionTrace::ensure_not_denied`] to convert denied resource interruptions or
    /// non-resource traps into `Err`.
    ///
    /// # Errors
    /// Returns an error if `capability_handler` fails.
    pub fn execute_wasm_session_with_trace<F>(
        &mut self,
        session: &mut DcWasmSession,
        input: &DcMstr,
        capability_handler: F,
    ) -> Result<WasmExecutionTrace>
    where
        F: FnMut(&Privilege, PermissionDecision, &DcMstr) -> Result<DcMstring>,
    {
        self.execute_wasm_session_with_trace_inner(
            session,
            Some(input),
            None,
            capability_handler,
        )
    }

    /// Resumes live interactive execution of an already-initialized [`DcWasmSession`] after a
    /// finite prefix replay (`replay_wasm_session_prefix_from_log`) without resetting linear
    /// memory or re-providing initial input, enforcing outer (`HEAD`) supervisor quotas.
    ///
    /// # Errors
    /// Returns an error if `capability_handler` fails.
    pub fn continue_diverged_session_with_trace<F>(
        &mut self,
        session: &mut DcWasmSession,
        resolver: Option<&dyn SyntaxRuleResolver>,
        capability_handler: F,
    ) -> Result<WasmExecutionTrace>
    where
        F: FnMut(&Privilege, PermissionDecision, &DcMstr) -> Result<DcMstring>,
    {
        self.execute_wasm_session_with_trace_inner(
            session,
            None,
            resolver,
            capability_handler,
        )
    }

    /// Resumes live interactive execution of a prefix-replayed [`DcWasmSession`] with the
    /// default System-graph capability handler under outer (`HEAD`) supervisor quotas.
    ///
    /// # Errors
    /// Returns an error if capability handling fails.
    pub fn continue_diverged_session_default_with_trace(
        &mut self,
        session: &mut DcWasmSession,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<WasmExecutionTrace> {
        let shared_quota = session.shared_task_quota();
        self.continue_diverged_session_with_trace(
            session,
            Some(resolver),
            move |privilege, decision, req| {
                if decision == PermissionDecision::Allow
                    && matches!(
                        privilege,
                        Privilege::SystemGraphQuery
                            | Privilege::DirectRawSystemGraphQuery
                            | Privilege::ExecutePureWasm
                    )
                {
                    return eval_pure_graph_capability_request(
                        req,
                        resolver,
                        shared_quota.clone(),
                        0,
                    );
                }
                Ok(Self::default_capability_response(decision))
            },
        )
    }

    fn execute_wasm_session_with_trace_inner<F>(
        &mut self,
        session: &mut DcWasmSession,
        initial_input: Option<&DcMstr>,
        resolver: Option<&dyn SyntaxRuleResolver>,
        mut capability_handler: F,
    ) -> Result<WasmExecutionTrace>
    where
        F: FnMut(&Privilege, PermissionDecision, &DcMstr) -> Result<DcMstring>,
    {
        ctb_wasm_substitutes::ensure_registered();
        if initial_input.is_some()
            && let Some(adm) = &self.supervisor_admission
            && !session.has_shared_task_quota()
        {
            session.set_resource_limits(adm.compiled_limits);
        }
        let fallback_limits = session.resource_limits();
        let max_trace_bytes = fallback_limits.max_trace_bytes;
        let mut outer_limit =
            self.outer_supervisor_limits.map(|l| l.max_instructions_per_step);
        let mut frames = Vec::new();
        let mut events = Vec::new();
        let mut cumulative_trace_bytes = 0usize;
        let mut last_interrupted_op: Option<(u64, u64)> = None;

        if let Some(input) = initial_input
            && let Err(err) = session.provide_input(input)
        {
            return Ok(self.handle_session_error_into_trace(
                Some(session),
                fallback_limits,
                err,
                0,
                frames,
                events,
                cumulative_trace_bytes,
                last_interrupted_op,
            ));
        }

        let mut logical_step = 0usize;
        loop {
            let budget_decision = match self.step() {
                Ok(d) => d,
                Err(_err) => {
                    let decision =
                        self.request_permission(&Privilege::ExcessiveCompute);
                    let _ = self.push_trace_event_bounded(
                        &mut events,
                        &mut cumulative_trace_bytes,
                        max_trace_bytes,
                        logical_step,
                        WasmTraceEvent::ResourceInterruption {
                            after_logical_steps: logical_step,
                            interruption: None,
                            decision,
                        },
                    );
                    return Ok(self.build_trace(
                        Some(session),
                        fallback_limits,
                        WasmExecutionResult {
                            output: DcMstring::new(),
                            frames,
                            broke_out_early: true,
                        },
                        events,
                        cumulative_trace_bytes,
                        last_interrupted_op,
                    ));
                }
            };
            if budget_decision == PermissionDecision::BreakOutResumeNext
                || budget_decision == PermissionDecision::Deny
            {
                let _ = self.push_trace_event_bounded(
                    &mut events,
                    &mut cumulative_trace_bytes,
                    max_trace_bytes,
                    logical_step,
                    WasmTraceEvent::ResourceInterruption {
                        after_logical_steps: logical_step,
                        interruption: None,
                        decision: budget_decision,
                    },
                );
                return Ok(self.build_trace(
                    Some(session),
                    fallback_limits,
                    WasmExecutionResult {
                        output: DcMstring::new(),
                        frames,
                        broke_out_early: true,
                    },
                    events,
                    cumulative_trace_bytes,
                    last_interrupted_op,
                ));
            }

            let step_outcome = match session.step() {
                Ok(outcome) => outcome,
                Err(err) => {
                    if let Some(
                        WasmResourceInterruption::ComputeQuotaExhausted {
                            limit,
                        },
                    ) =
                        err.downcast_ref::<WasmResourceInterruption>().cloned()
                    {
                        if let (Some(ord), Some(cost)) = (
                            session.last_interrupted_op_ordinal(),
                            session.last_interrupted_op_required_cost(),
                        ) {
                            last_interrupted_op = Some((ord, cost));
                        }
                        let decision = self.request_quota_permission(
                            QuotaLayer::PinnedDocument,
                        );
                        if self
                            .push_trace_event_bounded(
                                &mut events,
                                &mut cumulative_trace_bytes,
                                max_trace_bytes,
                                logical_step,
                                WasmTraceEvent::ResourceInterruption {
                                    after_logical_steps: logical_step,
                                    interruption: Some(
                                        WasmResourceInterruption::ComputeQuotaExhausted {
                                            limit,
                                        },
                                    ),
                                    decision,
                                },
                            )
                            .is_err()
                        {
                            return Ok(self.build_trace(
                                Some(session),
                                fallback_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ));
                        }
                        if decision == PermissionDecision::Allow {
                            session.increase_compute_quota(
                                self.compute_quota_grant.max(1),
                            );
                            continue;
                        }
                        return Ok(self.build_trace(
                            Some(session),
                            fallback_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames,
                                broke_out_early: true,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ));
                    }
                    return Ok(self.handle_session_error_into_trace(
                        Some(session),
                        fallback_limits,
                        err,
                        logical_step,
                        frames,
                        events,
                        cumulative_trace_bytes,
                        last_interrupted_op,
                    ));
                }
            };

            while let Some(cur_outer_limit) = outer_limit
                && session.total_instructions_executed() > cur_outer_limit
            {
                let decision = self
                    .request_quota_permission(QuotaLayer::OuterSupervisor);
                let _ = self.push_trace_event_bounded(
                    &mut events,
                    &mut cumulative_trace_bytes,
                    max_trace_bytes,
                    logical_step,
                    WasmTraceEvent::ResourceInterruption {
                        after_logical_steps: logical_step,
                        interruption: Some(
                            WasmResourceInterruption::ComputeQuotaExhausted {
                                limit: cur_outer_limit,
                            },
                        ),
                        decision,
                    },
                );
                if decision == PermissionDecision::Allow {
                    outer_limit = Some(
                        cur_outer_limit
                            .saturating_add(self.compute_quota_grant.max(1)),
                    );
                } else {
                    return Ok(self.build_trace(
                        Some(session),
                        fallback_limits,
                        WasmExecutionResult {
                            output: DcMstring::new(),
                            frames,
                            broke_out_early: true,
                        },
                        events,
                        cumulative_trace_bytes,
                        last_interrupted_op,
                    ));
                }
            }

            match step_outcome {
                WasmStepOutcome::Complete(output) => {
                    if self
                        .push_trace_event_bounded(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::Complete {
                                logical_step,
                                output: output.clone(),
                            },
                        )
                        .is_err()
                    {
                        return Ok(self.build_trace(
                            Some(session),
                            fallback_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames,
                                broke_out_early: true,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ));
                    }
                    return Ok(self.build_trace(
                        Some(session),
                        fallback_limits,
                        WasmExecutionResult {
                            output,
                            frames,
                            broke_out_early: false,
                        },
                        events,
                        cumulative_trace_bytes,
                        last_interrupted_op,
                    ));
                }
                WasmStepOutcome::YieldFrame(frame) => {
                    if self
                        .push_trace_event_bounded(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::YieldFrame {
                                logical_step,
                                frame: frame.clone(),
                            },
                        )
                        .is_err()
                    {
                        return Ok(self.build_trace(
                            Some(session),
                            fallback_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames,
                                broke_out_early: true,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ));
                    }
                    frames.push(frame);
                    logical_step = logical_step.saturating_add(1);
                }
                WasmStepOutcome::RequestCapability(req_dc) => {
                    let privilege = if let Some(res) = resolver {
                        Privilege::from_request_dc_with_resolver(&req_dc, res)
                    } else {
                        Privilege::from_request_dc(&req_dc)
                    };
                    let decision = self.request_permission(&privilege);
                    if decision == PermissionDecision::BreakOutResumeNext {
                        let _ = self.push_trace_event_bounded(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::CapabilityInteraction {
                                logical_step,
                                privilege,
                                request: req_dc,
                                decision,
                                response: DcMstring::new(),
                            },
                        );
                        return Ok(self.build_trace(
                            Some(session),
                            fallback_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames,
                                broke_out_early: true,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ));
                    }
                    let response = loop {
                        match capability_handler(&privilege, decision, &req_dc)
                        {
                            Ok(r) => break r,
                            Err(err) => {
                                if let Some(
                                    WasmResourceInterruption::ComputeQuotaExhausted {
                                        limit,
                                    },
                                ) = err
                                    .downcast_ref::<WasmResourceInterruption>()
                                    .cloned()
                                {
                                    let q_decision = self.request_permission(
                                        &Privilege::ExcessiveCompute,
                                    );
                                    if self
                                        .push_trace_event_bounded(
                                            &mut events,
                                            &mut cumulative_trace_bytes,
                                            max_trace_bytes,
                                            logical_step,
                                            WasmTraceEvent::ResourceInterruption {
                                                after_logical_steps: logical_step,
                                                interruption: Some(
                                                    WasmResourceInterruption::ComputeQuotaExhausted {
                                                        limit,
                                                    },
                                                ),
                                                decision: q_decision,
                                            },
                                        )
                                        .is_err()
                                    {
                                        return Ok(self.build_trace(
                                            Some(session),
                                            fallback_limits,
                                            WasmExecutionResult {
                                                output: DcMstring::new(),
                                                frames,
                                                broke_out_early: true,
                                            },
                                            events,
                                            cumulative_trace_bytes,
                                            last_interrupted_op,
                                        ));
                                    }
                                    if q_decision == PermissionDecision::Allow {
                                        session.increase_compute_quota(
                                            self.compute_quota_grant.max(1),
                                        );
                                        continue;
                                    }
                                    return Ok(self.build_trace(
                                        Some(session),
                                        fallback_limits,
                                        WasmExecutionResult {
                                            output: DcMstring::new(),
                                            frames,
                                            broke_out_early: true,
                                        },
                                        events,
                                        cumulative_trace_bytes,
                                        last_interrupted_op,
                                    ));
                                }
                                if err
                                    .downcast_ref::<WasmResourceInterruption>()
                                    .is_some()
                                {
                                    return Ok(self
                                        .handle_session_error_into_trace(
                                            Some(session),
                                            fallback_limits,
                                            err,
                                            logical_step,
                                            frames,
                                            events,
                                            cumulative_trace_bytes,
                                            last_interrupted_op,
                                        ));
                                }
                                return Err(err);
                            }
                        }
                    };
                    if self
                        .push_trace_event_bounded(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::CapabilityInteraction {
                                logical_step,
                                privilege,
                                request: req_dc,
                                decision,
                                response: response.clone(),
                            },
                        )
                        .is_err()
                    {
                        return Ok(self.build_trace(
                            Some(session),
                            fallback_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames,
                                broke_out_early: true,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ));
                    }
                    logical_step = logical_step.saturating_add(1);
                    if let Err(err) =
                        session.provide_capability_response(&response)
                    {
                        return Ok(self.handle_session_error_into_trace(
                            Some(session),
                            fallback_limits,
                            err,
                            logical_step,
                            frames,
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ));
                    }
                }
            }
        }
    }

    /// Drives a [`DcWasmSession`] with the default capability response encoder
    /// and pure `Dc 1939`/`Dc 1940` capability dispatch against `resolver`.
    ///
    /// # Errors
    /// Returns an error if a non-resource capability handler fails.
    pub fn execute_wasm_session_default_with_resolver_and_trace(
        &mut self,
        session: &mut DcWasmSession,
        input: &DcMstr,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<WasmExecutionTrace> {
        let shared_quota = match session.shared_task_quota() {
            Some(q) => Some(q),
            None => {
                let q = ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
                    session.resource_limits(),
                );
                session.set_shared_task_quota(q.clone())?;
                Some(q)
            }
        };
        self.execute_wasm_session_with_trace_inner(
            session,
            Some(input),
            Some(resolver),
            move |privilege, decision, req| {
                if decision == PermissionDecision::Allow
                    && matches!(
                        privilege,
                        Privilege::SystemGraphQuery
                            | Privilege::DirectRawSystemGraphQuery
                            | Privilege::ExecutePureWasm
                    )
                {
                    return eval_pure_graph_capability_request(
                        req,
                        resolver,
                        shared_quota.clone(),
                        0,
                    );
                }
                Ok(Self::default_capability_response(decision))
            },
        )
    }

    /// Drives a [`DcWasmSession`] with the default capability response encoder and returns
    /// the full [`WasmExecutionTrace`].
    ///
    /// # Errors
    /// Returns an error if the capability handler fails.
    pub fn execute_wasm_session_default_with_trace(
        &mut self,
        session: &mut DcWasmSession,
        input: &DcMstr,
    ) -> Result<WasmExecutionTrace> {
        let default_res =
            ctb_formats_dcstring::syntax::default_syntax_resolver();
        self.execute_wasm_session_default_with_resolver_and_trace(
            session,
            input,
            default_res.as_ref(),
        )
    }

    /// Compiles and executes an arbitrary ordinary Dc document `ordinary_doc` through the
    /// `Dc 1936` execution kernel pipeline (`[Dc 1938 <pin> [Dc 2608 <quoted_doc>]]`), sharing
    /// one [`ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota`] across both
    /// compilation (`Dc 2608` + any graph converter routine) and target `.WASM` execution.
    ///
    /// # Errors
    /// Returns an error if `ordinary_doc` attempts privilege elevation, fails compilation/assembly,
    /// or fails capability handling.
    pub fn execute_dc_document_default_with_trace(
        &mut self,
        ordinary_doc: &DcMstr,
        input: &DcMstr,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
    ) -> Result<WasmExecutionTrace> {
        use ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota;

        let adm = if let Some(existing) = &self.supervisor_admission {
            existing.clone()
        } else {
            let default_adm =
                SystemSupervisorAdmission::admit_execution_kernel_default()?;
            self.supervisor_admission = Some(default_adm.clone());
            default_adm
        };
        let mut active_limits = adm.compiled_limits;
        let mut compile_events = Vec::new();
        let mut compile_trace_bytes = 0usize;

        let (wasm_doc, opt_pin_id, shared_quota) = loop {
            let shared_quota = SharedWasmTaskQuota::new(active_limits);
            match adm.compile_dc_document_to_wasm_with_shared_quota(
                ordinary_doc,
                resolver,
                shared_quota.clone(),
            ) {
                Ok((wasm_doc, opt_pin_id)) => {
                    break (wasm_doc, opt_pin_id, shared_quota);
                }
                Err(err) => {
                    if let Some(
                        WasmResourceInterruption::ComputeQuotaExhausted {
                            limit,
                        },
                    ) =
                        err.downcast_ref::<WasmResourceInterruption>().cloned()
                    {
                        let decision = self.request_quota_permission(
                            QuotaLayer::OuterSupervisor,
                        );
                        if self
                            .push_trace_event_bounded(
                                &mut compile_events,
                                &mut compile_trace_bytes,
                                active_limits.max_trace_bytes,
                                0,
                                WasmTraceEvent::ResourceInterruption {
                                    after_logical_steps: 0,
                                    interruption: Some(
                                        WasmResourceInterruption::ComputeQuotaExhausted {
                                            limit,
                                        },
                                    ),
                                    decision,
                                },
                            )
                            .is_err()
                        {
                            return Ok(self.build_trace(
                                None,
                                active_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames: Vec::new(),
                                    broke_out_early: true,
                                },
                                compile_events,
                                compile_trace_bytes,
                                None,
                            ));
                        }
                        if decision == PermissionDecision::Allow {
                            active_limits.max_instructions_per_step =
                                active_limits
                                    .max_instructions_per_step
                                    .saturating_add(
                                        self.compute_quota_grant.max(1),
                                    );
                            continue;
                        }
                        return Ok(self.build_trace(
                            None,
                            active_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames: Vec::new(),
                                broke_out_early: true,
                            },
                            compile_events,
                            compile_trace_bytes,
                            None,
                        ));
                    }
                    if err.downcast_ref::<WasmResourceInterruption>().is_some()
                    {
                        return Ok(self.handle_session_error_into_trace(
                            None,
                            active_limits,
                            err,
                            0,
                            Vec::new(),
                            compile_events,
                            compile_trace_bytes,
                            None,
                        ));
                    }
                    return Err(err);
                }
            }
        };

        let most_recent_id = opt_pin_id.or_else(|| {
            resolver
                .seed_graph()
                .and_then(SeedGraphIndex::system_block_most_recent_node_id)
        });
        let exec_pinned = if let Some(pin_id) = opt_pin_id {
            if let Some(sg) = resolver.seed_graph()
                && !sg.is_from_asset_bundle()
            {
                let pinned_sg = std::sync::Arc::new(
                    SeedGraphIndex::from_nodes_at_most_recent(
                        sg.nodes().to_vec(),
                        pin_id,
                    ),
                );
                Some(std::sync::Arc::new(
                    ctb_formats_dcstring::syntax::DatasetRuleResolver::from_seed_graph_arc(
                        pinned_sg,
                    )?,
                ))
            } else {
                Some(
                    ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(
                        pin_id,
                    )?,
                )
            }
        } else {
            None
        };
        let exec_res: &dyn ctb_formats_dcstring::SyntaxRuleResolver =
            if let Some(ref pinned) = exec_pinned {
                pinned.as_ref()
            } else {
                resolver
            };

        let boot_asm_holder = if exec_res
            .resolve_named_type("wasm_routine")
            .is_none()
            && exec_res
                .seed_graph()
                .is_some_and(SeedGraphIndex::is_from_asset_bundle)
        {
            Some(ctb_formats_dcstring::syntax::default_syntax_resolver())
        } else {
            None
        };
        let wasm_asm_res: &dyn ctb_formats_dcstring::SyntaxRuleResolver =
            if exec_res.resolve_named_type("wasm_routine").is_some() {
                exec_res
            } else if let Some(ref boot_res) = boot_asm_holder {
                boot_res.as_ref()
            } else {
                resolver
            };

        let mut session = match DcWasmSession::from_dc_wasm_with_limits(
            &wasm_doc,
            input,
            most_recent_id,
            wasm_asm_res,
            active_limits,
        )
        .and_then(|s| s.with_shared_task_quota(shared_quota))
        {
            Ok(s) => s,
            Err(err) => {
                if err.downcast_ref::<WasmResourceInterruption>().is_some() {
                    return Ok(self.handle_session_error_into_trace(
                        None,
                        active_limits,
                        err,
                        0,
                        Vec::new(),
                        compile_events,
                        compile_trace_bytes,
                        None,
                    ));
                }
                return Err(err);
            }
        };

        let mut trace = self
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut session,
                input,
                exec_res,
            )?;
        if !compile_events.is_empty() {
            compile_events.extend(trace.events);
            trace.events = compile_events;
        }
        Ok(trace)
    }

    /// Verifies that an ordinary Dc-WASM document does not attempt to elevate to System
    /// supervisor privilege, then instantiates and executes it without granting supervisor
    /// authority (even if the document carries a leading `Dc 641` pin or references
    /// `supervisor_entry_dc`).
    ///
    /// # Errors
    /// Returns an error if `ordinary_doc` attempts to claim supervisor privilege or fails
    /// to assemble/instantiate.
    pub fn execute_ordinary_dc_wasm_default_with_trace(
        &mut self,
        ordinary_doc: &DcMstr,
        input: &DcMstr,
        most_recent_node_id: Option<u128>,
        supervisor_entry_dc: DcChar,
    ) -> Result<WasmExecutionTrace> {
        SystemSupervisorAdmission::verify_ordinary_dc_document_cannot_elevate(
            ordinary_doc,
            supervisor_entry_dc,
        )?;
        let mut session = DcWasmSession::from_dc_wasm(
            ordinary_doc,
            input,
            most_recent_node_id,
        )?;
        self.execute_wasm_session_default_with_trace(&mut session, input)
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


    #[crate::ctb_test]
    fn test_execute_wasm_session_yield_capability_and_breakout() -> Result<()> {
        use ctb_formats_dcstring::{DcChar, DcMixedEncode};

        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());

        // Build a stateful Dc-WASM routine using mem[64] as phase counter:
        // Phase 0: copies input to output and returns 1 (YieldFrame), sets mem[64] = 1
        // Phase 1: copies input ("FileIo") to output and returns 2 (RequestCapability), sets mem[64] = 2
        // Phase 2: copies capability response (from input mailbox) to output and returns 0 (Complete)
        let mut routine_doc = DcMstring::new();
        routine_doc.push_char(DcChar::from_short(260));
        routine_doc.push_char(DcChar::from_short(262));
        routine_doc.push_char(DcChar::from_short(280));
        routine_doc.push_char(i32_dc);
        routine_doc.push_char(DcChar::from_short(263));

        // Always echo current input mailbox (0..8) to output mailbox (8..16)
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

        // Check mem[64] == 0 (`i32.eqz` = Dc 716)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(716)); // i32.eqz
        routine_doc.push_char(DcChar::from_short(651)); // if (result i32)
        routine_doc.push_char(i32_dc);
        // mem[64] = 1; return 1 (YieldFrame)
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
        routine_doc.push_char(DcChar::from_short(652)); // else
        // Check mem[64] == 1 (`i32.eq` = Dc 717)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(717)); // i32.eq
        routine_doc.push_char(DcChar::from_short(651)); // if (result i32)
        routine_doc.push_char(i32_dc);
        // mem[64] = 2; return 2 (RequestCapability)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(652)); // else
        // return 0 (Complete)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(658)); // end inner if
        routine_doc.push_char(DcChar::from_short(658)); // end outer if
        routine_doc.push_char(DcChar::from_short(261));

        let mut input = DcMstring::new();
        input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
        input.push_char(DcChar::from_char('r'));
        input.push_char(dc::DC_BOOLEAN_TRUE);

        // 1. Explicit FileIo grant: response is `Dc 517 "Boolean true"`
        let mut session_ok =
            DcWasmSession::from_dc_wasm(&routine_doc, &input, None)?;
        let mut valid_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::FileIo,
                PermissionDecision::Allow,
            );
        let res_ok =
            valid_ctx.execute_wasm_session_default(&mut session_ok, &input)?;
        assert!(!res_ok.broke_out_early);
        assert_eq!(res_ok.frames.len(), 1);
        assert_eq!(res_ok.frames[0], input);
        let mut expected_allow = DcMstring::new();
        expected_allow.push_char(dc::DC_BOOLEAN_TRUE);
        assert_eq!(res_ok.output, expected_allow);

        // 2. Document with parse errors (`has_errors = true`): capability steers to `AutoMock` -> `Dc 316 "Optional value absent"`
        let mut session_err =
            DcWasmSession::from_dc_wasm(&routine_doc, &input, None)?;
        let mut error_ctx = ExecutionContext::new(true);
        let res_err =
            error_ctx.execute_wasm_session_default(&mut session_err, &input)?;
        assert!(!res_err.broke_out_early);
        assert_eq!(res_err.frames.len(), 1);
        let mut expected_mock = DcMstring::new();
        expected_mock.push_char(dc::DC_OPTIONAL_ABSENT);
        assert_eq!(res_err.output, expected_mock);

        // 3. Budget exhaustion (`max_compute_steps = 1`): yields 1 frame, then breaks out early on step 2
        let mut session_budget =
            DcWasmSession::from_dc_wasm(&routine_doc, &input, None)?;
        let mut budget_ctx = ExecutionContext::new(false);
        budget_ctx.max_compute_steps = 1;
        let res_budget = budget_ctx
            .execute_wasm_session_default(&mut session_budget, &input)?;
        assert!(res_budget.broke_out_early);
        assert_eq!(res_budget.frames.len(), 1);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_tight_wasm_loop_triggers_excessive_compute_and_records_resource_event()
    -> Result<()> {
        use ctb_formats_dcstring::{
            DcChar, DcMixedEncode, DcWasmResourceLimits,
        };

        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
        let mut loop_doc = DcMstring::new();
        loop_doc.push_char(DcChar::from_short(260));
        loop_doc.push_char(DcChar::from_short(262));
        loop_doc.push_char(DcChar::from_short(280));
        loop_doc.push_char(i32_dc);
        loop_doc.push_char(DcChar::from_short(263));
        loop_doc.push_char(DcChar::from_short(650)); // WASM loop
        loop_doc.push_char(DcChar::from_short(316)); // empty blocktype (Dc 316 -> 0x40)
        loop_doc.push_char(DcChar::from_short(659)); // WASM br 0
        u32::encode_dc_mixed(&0, &mut loop_doc)?;
        loop_doc.push_char(DcChar::from_short(658)); // WASM end
        loop_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut loop_doc)?;
        loop_doc.push_char(DcChar::from_short(261));

        let input = DcMstring::new();
        let limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(250);

        // 1. Default policy (`BreakOutResumeNext` on `ExcessiveCompute`) breaks out cleanly
        //    and records `WasmTraceEvent::ResourceInterruption` with `ComputeQuotaExhausted`.
        let mut session = DcWasmSession::from_dc_wasm(&loop_doc, &input, None)?
            .with_resource_limits(limits);
        let mut ctx = ExecutionContext::new(false);
        let trace =
            ctx.execute_wasm_session_default_with_trace(&mut session, &input)?;
        assert!(trace.result.broke_out_early);
        assert_eq!(
            trace.events,
            vec![WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 0,
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: 250
                    }
                ),
                decision: PermissionDecision::BreakOutResumeNext,
            }]
        );

        // 2. Host policy overriding `ExcessiveCompute` to `Deny` preserves the denied
        //    `ResourceInterruption` in `execute_wasm_session_default_with_trace` while
        //    returning an error from `execute_wasm_session_default` / `ensure_not_denied`.
        let mut deny_session =
            DcWasmSession::from_dc_wasm(&loop_doc, &input, None)?
                .with_resource_limits(limits);
        let mut deny_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let denied_trace = deny_ctx.execute_wasm_session_default_with_trace(
            &mut deny_session,
            &input,
        )?;
        assert!(denied_trace.ensure_not_denied().is_err());
        assert!(
            deny_ctx
                .execute_wasm_session_default(&mut deny_session, &input)
                .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_historical_graph_pin_never_grants_or_restores_capabilities()
    -> Result<()> {
        use ctb_formats_dcstring::{DcChar, DcMixedEncode};

        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
        // Routine that requests capability on step 0 (mem[64] == 0 -> sets mem[64] = 1, returns 2)
        // and echoes the host's capability response on step 1 (returns 0).
        let mut cap_doc = DcMstring::new();
        cap_doc.push_char(DcChar::from_short(260));
        cap_doc.push_char(DcChar::from_short(262));
        cap_doc.push_char(DcChar::from_short(280));
        cap_doc.push_char(i32_dc);
        cap_doc.push_char(DcChar::from_short(263));
        // Echo input mailbox (0..8) -> output mailbox (8..16)
        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_doc)?;

        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_doc)?;

        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(716)); // i32.eqz
        cap_doc.push_char(DcChar::from_short(651)); // if (result i32)
        cap_doc.push_char(i32_dc);
        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_doc)?;
        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut cap_doc)?; // RequestCapability
        cap_doc.push_char(DcChar::from_short(652)); // else
        cap_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut cap_doc)?; // Complete
        cap_doc.push_char(DcChar::from_short(658));
        cap_doc.push_char(DcChar::from_short(261));

        let mut input = DcMstring::new();
        input.push_char(dc::DC_HOST_NETWORK_OPERATION);
        input.push_char(DcChar::from_char('g'));
        input.push_char(dc::DC_BOOLEAN_TRUE);

        let expected_deny =
            ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record(
                "Host capability denied by execution policy",
            );

        // Even when a session is pinned to an early historical Dc 641 watermark, a host policy
        // denying `Privilege::Network` strictly denies the request.
        for pin in [None, Some(8_589_934_592_u128), Some(8_589_940_000_u128)] {
            let mut session =
                DcWasmSession::from_dc_wasm(&cap_doc, &input, pin)?;
            let mut host_ctx = ExecutionContext::new(false)
                .with_privilege_decision(
                    Privilege::Network,
                    PermissionDecision::Deny,
                );
            let res =
                host_ctx.execute_wasm_session_default(&mut session, &input)?;
            assert_eq!(res.output, expected_deny);
        }
        Ok(())
    }


    #[crate::ctb_test]
    fn test_gate2_supervisor_admission_trace_metadata_non_resource_trap_and_budgets()
    -> Result<()> {
        use ctb_formats_dcstring::{DcMixedEncode, LedgerNode};

        let sup_dc = DcChar::from_short(999);
        let sh_sup = DcShorthand::from_global_id(sup_dc.to_u128());
        let base_id: u128 = 8_589_934_592;
        let sup_def_id = base_id;
        let sup_has_a_id = base_id + 1;
        let sup_has_val_id = base_id + 2;
        let prov_has_a_id = base_id + 3;
        let prov_has_val_id = base_id + 4;
        let user_cfg_node_id = base_id + 5;
        let user_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(5_000)
            .with_max_capability_payload_bytes(8)
            .with_max_trace_bytes(512);
        let bundled_nodes = vec![
            LedgerNode {
                id: sup_def_id,
                tokens: vec![
                    DcShorthand::Short(1927),
                    DcShorthand::Short(1928),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_has_a_id,
                tokens: vec![
                    DcShorthand::Short(584),
                    sh_sup,
                    DcShorthand::Short(611),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: sup_has_val_id,
                tokens: vec![
                    DcShorthand::Short(610),
                    DcShorthand::Long(sup_has_a_id),
                    DcShorthand::Long(sup_def_id),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: prov_has_a_id,
                tokens: vec![
                    DcShorthand::Short(638),
                    DcShorthand::Short(584),
                    DcShorthand::Short(639),
                    DcShorthand::Short(635),
                    DcShorthand::Short(310),
                    DcShorthand::Short(640),
                    DcShorthand::Long(sup_def_id),
                    DcShorthand::Short(312),
                    DcShorthand::Long(sup_has_a_id),
                    DcShorthand::Short(312),
                    DcShorthand::Long(sup_has_val_id),
                    DcShorthand::Short(311),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: prov_has_val_id,
                tokens: vec![
                    DcShorthand::Short(610),
                    DcShorthand::Long(prov_has_a_id),
                    DcShorthand::Short(636),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: user_cfg_node_id,
                tokens:
                    SystemSupervisorAdmission::encode_graph_quota_config_tokens(
                        &user_limits,
                    ),
                comment: String::new(),
                created_ns: None,
            },
        ];
        let seed_graph = SeedGraphIndex::from_bundled_nodes(bundled_nodes);

        // 1. Valid pinned ordinary documents and ordinary documents referencing `sup_dc`
        //    are allowed as ordinary documents (neither grants supervisor authority), while
        //    actual attempts to claim supervisor privilege (`Dc 527` = `Dc 517`, `Dc 635` = `Dc 636`,
        //    or passing pinned/multi-token documents to `admit_from_bootstrap_tokens`) are denied.
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &[
                DcShorthand::from_global_id(
                    dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
                        .to_u128(),
                ),
                DcShorthand::Long(prov_has_val_id),
                sh_sup,
            ],
            sup_dc,
        )?;
        SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
            &[sh_sup, DcShorthand::Short(517)],
            sup_dc,
        )?;
        assert!(
            SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
                &[DcShorthand::Short(527), DcShorthand::Short(517)],
                sup_dc,
            )
            .is_err()
        );
        assert!(
            SystemSupervisorAdmission::verify_ordinary_document_cannot_elevate(
                &[DcShorthand::Short(635), DcShorthand::Short(636)],
                sup_dc,
            )
            .is_err()
        );
        assert!(
            SystemSupervisorAdmission::admit_from_bootstrap_tokens(
                &seed_graph,
                &[
                    DcShorthand::from_global_id(
                        dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
                            .to_u128()
                    ),
                    DcShorthand::Long(prov_has_val_id),
                    sh_sup,
                ],
                user_limits,
                DcWasmWatchdogLimits::default(),
            )
            .is_err()
        );

        // 2. Trusted System supervisor admission resolves graph-backed user quota configuration,
        //    compiles local limits clamped by watchdog bounds, and records supervisor revision +
        //    dependency snapshot + canonical config in traces.
        let watchdog = DcWasmWatchdogLimits {
            hard_max_instructions_per_step: 1_000,
            ..DcWasmWatchdogLimits::default()
        };
        let adm_from_node =
            SystemSupervisorAdmission::admit_from_graph_config_node(
                &seed_graph,
                &[sh_sup],
                user_cfg_node_id,
                watchdog,
            )?;
        let mut ctx = ExecutionContext::new(false);
        let adm = ctx
            .admit_system_supervisor(
                &seed_graph,
                &[sh_sup],
                user_limits,
                watchdog,
            )?
            .clone();
        assert_eq!(adm, adm_from_node);
        assert_eq!(adm.supervisor_revision_node_id, sup_def_id);
        assert_eq!(adm.dependency_snapshot_node_ids, vec![sup_def_id]);
        assert_eq!(adm.compiled_limits.max_instructions_per_step, 1_000);

        // Build a module that yields a frame on step 0, then traps with `unreachable` (Dc 648) on step 1.
        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
        let mut trap_after_frame_doc = DcMstring::new();
        trap_after_frame_doc.push_char(DcChar::from_short(260));
        trap_after_frame_doc.push_char(DcChar::from_short(262));
        trap_after_frame_doc.push_char(DcChar::from_short(280));
        trap_after_frame_doc.push_char(i32_dc);
        trap_after_frame_doc.push_char(DcChar::from_short(263));
        // Copy input (0..8) to output (8..16)
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        // Check mem[64]: if 0 -> set mem[64]=1 and return 1 (YieldFrame); else -> unreachable (Dc 648)
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(716)); // i32.eqz
        trap_after_frame_doc.push_char(DcChar::from_short(651)); // if (result i32)
        trap_after_frame_doc.push_char(i32_dc);
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&2, &mut trap_after_frame_doc)?;
        u32::encode_dc_mixed(&0, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut trap_after_frame_doc)?;
        trap_after_frame_doc.push_char(DcChar::from_short(652)); // else
        trap_after_frame_doc.push_char(DcChar::from_short(647)); // unreachable (Dc 647 = 0x00)
        trap_after_frame_doc.push_char(DcChar::from_short(658)); // end if
        trap_after_frame_doc.push_char(DcChar::from_short(261));

        let mut input = DcMstring::new();
        input.push_char(dc::DC_BOOLEAN_TRUE);

        // 3. NonResourceTrap preserves the yielded frame at step 0 in `WasmExecutionTrace`,
        //    fails `ensure_not_denied()`, and replays deterministically.
        let mut trap_session =
            DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?;
        let trap_trace = ctx.execute_wasm_session_default_with_trace(
            &mut trap_session,
            &input,
        )?;
        assert_eq!(trap_trace.supervisor_revision_node_id, Some(sup_def_id));
        assert_eq!(trap_trace.dependency_snapshot_node_ids, vec![sup_def_id]);
        assert_eq!(
            trap_trace.accounting_version,
            WASM_RESOURCE_ACCOUNTING_VERSION
        );
        assert_eq!(
            trap_trace.effective_config_bytes,
            adm.effective_config_bytes
        );
        assert_eq!(trap_trace.result.frames, vec![input.clone()]);
        assert!(trap_trace.non_resource_trap().is_some());
        assert!(trap_trace.ensure_not_denied().is_err());

        let mut replay_trap_session =
            DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?;
        let mut replay_ctx =
            ExecutionContext::new(false).with_system_supervisor_admission(adm);
        let replayed_trap = replay_ctx.replay_wasm_session_trace(
            &mut replay_trap_session,
            &input,
            &trap_trace,
        )?;
        assert_eq!(replayed_trap, trap_trace);

        // 4. TraceBufferBudgetExceeded triggers when `max_trace_bytes` is smaller than the first YieldFrame event.
        let tiny_trace_limits =
            DcWasmResourceLimits::default().with_max_trace_bytes(8);
        let mut tiny_trace_session =
            DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?
                .with_resource_limits(tiny_trace_limits);
        let mut tiny_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let tiny_trace = tiny_ctx.execute_wasm_session_default_with_trace(
            &mut tiny_trace_session,
            &input,
        )?;
        assert!(matches!(
            tiny_trace.events.last(),
            Some(WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 0,
                interruption: Some(
                    WasmResourceInterruption::TraceBufferBudgetExceeded {
                        max_trace_bytes: 8,
                        ..
                    }
                ),
                decision: PermissionDecision::Deny,
            })
        ));

        // 5. Ordinary pinned documents execute via `execute_ordinary_dc_wasm_default_with_trace`
        //    without supervisor privilege, while documents attempting inline elevation are denied.
        let head_pin = ctb_formats_dcstring::SeedGraphIndex::shared()?
            .system_block_most_recent_node_id()
            .unwrap();
        let mut pinned_ordinary_doc = DcMstring::new();
        pinned_ordinary_doc
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        pinned_ordinary_doc.push_char(DcChar::from_u128(head_pin));
        for ch in trap_after_frame_doc.to_dc_string()?.chars() {
            pinned_ordinary_doc.push_char(ch);
        }
        let mut unprivileged_ctx = ExecutionContext::new(false);
        let ordinary_trace = unprivileged_ctx
            .execute_ordinary_dc_wasm_default_with_trace(
                &pinned_ordinary_doc,
                &input,
                Some(head_pin),
                sup_dc,
            )?;
        assert_eq!(ordinary_trace.supervisor_revision_node_id, None);
        assert_eq!(ordinary_trace.result.frames, vec![input.clone()]);

        let mut elevating_ordinary_doc = DcMstring::new();
        elevating_ordinary_doc.push_char(DcChar::from_short(527));
        elevating_ordinary_doc.push_char(dc::DC_BOOLEAN_TRUE);
        assert!(
            unprivileged_ctx
                .execute_ordinary_dc_wasm_default_with_trace(
                    &elevating_ordinary_doc,
                    &input,
                    None,
                    sup_dc,
                )
                .is_err()
        );

        // 6. Production bundled System supervisor entries `Dc 1936 "Dc document execution kernel"`
        //    and `Dc 1937 "Collective Toolbox Workspace"` resolve directly from `SeedGraphIndex::shared()`,
        //    execute their bundled `.WASM` supervisor definitions, and record `Dc 1937`'s dependency
        //    on `Dc 1936` in `dependency_snapshot_node_ids`.
        let prod_kernel_adm =
            SystemSupervisorAdmission::admit_execution_kernel_default()?;
        assert_eq!(
            prod_kernel_adm.entry_dc,
            dc::DC_DC_DOCUMENT_EXECUTION_KERNEL
        );
        let prod_workspace_adm =
            SystemSupervisorAdmission::admit_workspace_supervisor_default()?;
        assert_eq!(
            prod_workspace_adm.entry_dc,
            dc::DC_COLLECTIVE_TOOLBOX_WORKSPACE
        );
        assert_eq!(
            prod_kernel_adm.supervisor_revision_node_id,
            prod_workspace_adm.supervisor_revision_node_id
        );
        let mut kernel_ctx = ExecutionContext::new_execution_kernel(false)?;
        let mut prod_session =
            DcWasmSession::from_dc_wasm(&trap_after_frame_doc, &input, None)?;
        let prod_trace = kernel_ctx.execute_wasm_session_default_with_trace(
            &mut prod_session,
            &input,
        )?;
        assert_eq!(
            prod_trace.supervisor_revision_node_id,
            Some(prod_kernel_adm.supervisor_revision_node_id)
        );
        Ok(())
    }
}
