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
                && !privilege.is_deterministic_graph_or_pure_wasm()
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

        if privilege.is_deterministic_graph_or_pure_wasm() {
            PermissionDecision::Allow
        } else if self.has_errors {
            // Strongly steer away from Allow when document has errors
            PermissionDecision::AutoMock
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
        initial_inner_limits: DcWasmResourceLimits,
        result: WasmExecutionResult,
        events: Vec<WasmTraceEvent>,
        cumulative_trace_bytes: usize,
        interrupted_op_info: Option<(u64, u64)>,
    ) -> WasmExecutionTrace {
        let (supervisor_revision_node_id, dependency_snapshot_node_ids) =
            if let Some(adm) = &self.supervisor_admission {
                (
                    Some(adm.supervisor_revision_node_id),
                    adm.dependency_snapshot_node_ids.clone(),
                )
            } else {
                (None, Vec::new())
            };
        let accounting_version = initial_inner_limits.accounting_version;
        let effective_config_bytes =
            initial_inner_limits.encode_canonical_config_bytes();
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
            kernel_pin_most_recent_node_id: session
                .and_then(DcWasmSession::most_recent_node_id),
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
                quota_layer: None,
                granted_units: None,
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
                    quota_layer: None,
                    granted_units: None,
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
        session.set_outer_compute_quota_limit(outer_limit);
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

        let mut resume_pending_req = if initial_input.is_none() {
            session.pending_capability_request().map(ToOwned::to_owned)
        } else {
            None
        };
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
                            quota_layer: None,
                            granted_units: None,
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
                        quota_layer: None,
                        granted_units: None,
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

            let step_outcome = if let Some(pending_req) =
                resume_pending_req.take()
            {
                WasmStepOutcome::RequestCapability(pending_req)
            } else {
                match session.step() {
                    Ok(outcome) => outcome,
                    Err(err) => {
                        if let Some(WasmOuterComputeQuotaExhausted { limit }) =
                            err.downcast_ref::<WasmOuterComputeQuotaExhausted>()
                                .copied()
                        {
                            let o_decision = self.request_quota_permission(
                                QuotaLayer::OuterSupervisor,
                            );
                            let grant = self.compute_quota_grant.max(1);
                            let push_res = self.push_trace_event_bounded(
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
                                    decision: o_decision,
                                    quota_layer: Some(
                                        QuotaLayer::OuterSupervisor,
                                    ),
                                    granted_units: (o_decision
                                        == PermissionDecision::Allow)
                                        .then_some(grant),
                                },
                            );
                            if push_res.is_ok()
                                && o_decision == PermissionDecision::Allow
                            {
                                session.increase_outer_compute_quota(grant);
                                outer_limit = Some(limit.saturating_add(grant));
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
                        if let Some(
                            WasmResourceInterruption::ComputeQuotaExhausted {
                                limit,
                            },
                        ) = err
                            .downcast_ref::<WasmResourceInterruption>()
                            .cloned()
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
                                        quota_layer: Some(
                                            QuotaLayer::PinnedDocument,
                                        ),
                                        granted_units: (decision
                                            == PermissionDecision::Allow)
                                            .then_some(
                                                self.compute_quota_grant.max(1),
                                            ),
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
                }
            };

            while let Some(cur_outer_limit) = outer_limit
                && session.total_instructions_executed() > cur_outer_limit
            {
                let decision = self
                    .request_quota_permission(QuotaLayer::OuterSupervisor);
                let grant = self.compute_quota_grant.max(1);
                let push_res = self.push_trace_event_bounded(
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
                        quota_layer: Some(QuotaLayer::OuterSupervisor),
                        granted_units: (decision == PermissionDecision::Allow)
                            .then_some(grant),
                    },
                );
                if push_res.is_ok() && decision == PermissionDecision::Allow {
                    session.increase_outer_compute_quota(grant);
                    outer_limit = Some(cur_outer_limit.saturating_add(grant));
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
                    if privilege.is_deterministic_graph_or_pure_wasm()
                        && decision != PermissionDecision::Allow
                    {
                        let _ = self.push_trace_event_bounded(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::GraphResolutionBlocked {
                                logical_step,
                                privilege: privilege.clone(),
                                request: req_dc,
                                reason:
                                    WasmGraphResolutionBlocked::PolicyBlocked {
                                        detail: format!(
                                            "Host policy set {privilege:?} to {decision:?}"
                                        ),
                                    },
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
                                if let Some(blocked) = err
                                    .downcast_ref::<WasmGraphResolutionBlocked>()
                                    .cloned()
                                {
                                    let _ = self.push_trace_event_bounded(
                                        &mut events,
                                        &mut cumulative_trace_bytes,
                                        max_trace_bytes,
                                        logical_step,
                                        WasmTraceEvent::GraphResolutionBlocked {
                                            logical_step,
                                            privilege,
                                            request: req_dc,
                                            reason: blocked,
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
                                if let Some(
                                    WasmOuterComputeQuotaExhausted { limit },
                                ) = err
                                    .downcast_ref::<
                                        WasmOuterComputeQuotaExhausted,
                                    >()
                                    .copied()
                                {
                                    let o_decision = self
                                        .request_quota_permission(
                                            QuotaLayer::OuterSupervisor,
                                        );
                                    let grant = self.compute_quota_grant.max(1);
                                    let push_res = self.push_trace_event_bounded(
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
                                            decision: o_decision,
                                            quota_layer: Some(
                                                QuotaLayer::OuterSupervisor,
                                            ),
                                            granted_units: (o_decision
                                                == PermissionDecision::Allow)
                                                .then_some(grant),
                                        },
                                    );
                                    if push_res.is_ok()
                                        && o_decision
                                            == PermissionDecision::Allow
                                    {
                                        session
                                            .increase_outer_compute_quota(grant);
                                        outer_limit =
                                            Some(limit.saturating_add(grant));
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
                                if let Some(
                                    WasmResourceInterruption::ComputeQuotaExhausted {
                                        limit,
                                    },
                                ) = err
                                    .downcast_ref::<WasmResourceInterruption>()
                                    .cloned()
                                {
                                    let q_decision = self
                                        .request_quota_permission(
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
                                                decision: q_decision,
                                                quota_layer: Some(
                                                    QuotaLayer::PinnedDocument,
                                                ),
                                                granted_units: (q_decision
                                                    == PermissionDecision::Allow)
                                                    .then_some(
                                                        self.compute_quota_grant
                                                            .max(1),
                                                    ),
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
        if let Some(adm) = &self.supervisor_admission
            && !session.has_shared_task_quota()
            && session.resource_limits().accounting_version
                == adm.compiled_limits.accounting_version
        {
            session.set_resource_limits(adm.compiled_limits);
        }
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
        let orig_outer_limits = self.outer_supervisor_limits;
        // Reason for fallback: when the caller did not configure explicit outer_supervisor_limits,
        // outer supervision defaults to the admitted kernel's compiled_limits.
        let mut outer_compile_limits =
            orig_outer_limits.unwrap_or(adm.compiled_limits);
        let doc_limits = adm.compiled_limits;
        let inline_pin_id =
            SystemSupervisorAdmission::scan_first_pin_description(
                ordinary_doc,
                resolver,
            )?
            .map(|(_, id)| id);
        let head_wm = resolver
            .seed_graph()
            .and_then(SeedGraphIndex::system_block_most_recent_node_id);
        let admission_pin_id = inline_pin_id.or(head_wm);
        let mut compile_events = Vec::new();
        let mut compile_trace_bytes = 0usize;

        let (wasm_doc, opt_pin_id, compile_consumed) = loop {
            // Compilation is metered strictly under QuotaLayer::OuterSupervisor so
            // HEAD compiler cost changes never shift inner PinnedDocument quota
            // ordinals or Dc 1951 prompt counts.
            let compile_quota =
                SharedWasmTaskQuota::new(outer_compile_limits);
            match adm.compile_dc_document_at_pin_with_shared_quota(
                ordinary_doc,
                admission_pin_id,
                resolver,
                compile_quota.clone(),
            ) {
                Ok((wasm_doc, opt_pin_id)) => {
                    let consumed =
                        compile_quota.snapshot()?.total_instructions_executed;
                    break (wasm_doc, opt_pin_id, consumed);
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
                                doc_limits.max_trace_bytes,
                                0,
                                WasmTraceEvent::ResourceInterruption {
                                    after_logical_steps: 0,
                                    interruption: Some(
                                        WasmResourceInterruption::ComputeQuotaExhausted {
                                            limit,
                                        },
                                    ),
                                    decision,
                                    quota_layer: Some(
                                        QuotaLayer::OuterSupervisor,
                                    ),
                                    granted_units: (decision
                                        == PermissionDecision::Allow)
                                        .then_some(
                                            self.compute_quota_grant.max(1),
                                        ),
                                },
                            )
                            .is_err()
                        {
                            let mut trace = self.build_trace(
                                None,
                                doc_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames: Vec::new(),
                                    broke_out_early: true,
                                },
                                compile_events,
                                compile_trace_bytes,
                                None,
                            );
                            trace.kernel_pin_most_recent_node_id =
                                admission_pin_id;
                            return Ok(trace);
                        }
                        if decision == PermissionDecision::Allow {
                            outer_compile_limits.max_instructions_per_step =
                                outer_compile_limits
                                    .max_instructions_per_step
                                    .saturating_add(
                                        self.compute_quota_grant.max(1),
                                    );
                            continue;
                        }
                        let mut trace = self.build_trace(
                            None,
                            doc_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames: Vec::new(),
                                broke_out_early: true,
                            },
                            compile_events,
                            compile_trace_bytes,
                            None,
                        );
                        trace.kernel_pin_most_recent_node_id = admission_pin_id;
                        return Ok(trace);
                    }
                    if err.downcast_ref::<WasmResourceInterruption>().is_some()
                    {
                        let mut trace = self.handle_session_error_into_trace(
                            None,
                            doc_limits,
                            err,
                            0,
                            Vec::new(),
                            compile_events,
                            compile_trace_bytes,
                            None,
                        );
                        trace.kernel_pin_most_recent_node_id = admission_pin_id;
                        return Ok(trace);
                    }
                    return Err(err);
                }
            }
        };

        let most_recent_id = opt_pin_id.or(admission_pin_id);
        let exec_pinned = if let Some(pin_id) = most_recent_id
            && Some(pin_id) != head_wm
        {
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
            Some(ctb_formats_dcstring::converters::wasm::pre_dc_2608_bootstrap_syntax_resolver()?)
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

        const FIRST_V3_ACCOUNTING_PIN: u128 = 8_590_054_126;
        let first_v3_pin =
            ctb_formats_dcstring::converters::wasm::kernel_pin_constant_u128(
                "firstV3AccountingPin",
            )
            // Reason for fallback: matches frozen V3 accounting cutover pin in synthetic test graphs.
            .unwrap_or(FIRST_V3_ACCOUNTING_PIN);
        let mut exec_limits = doc_limits;
        if most_recent_id.is_some_and(|id| id < first_v3_pin) {
            exec_limits.accounting_version =
                ctb_formats_dcstring::converters::wasm::WASM_V2_BYTECODE_ACCOUNTING_VERSION;
        }
        let remaining_outer = outer_compile_limits
            .with_max_instructions_per_step(
                outer_compile_limits
                    .max_instructions_per_step
                    .saturating_sub(compile_consumed),
            );
        let enforce_outer = orig_outer_limits.is_some()
            || most_recent_id
                .zip(head_wm)
                .is_some_and(|(pin, head)| pin < head)
            || most_recent_id.is_some_and(|id| id < first_v3_pin);

        // Inner PinnedDocument session starts cleanly with 0 pre-consumed units.
        let exec_shared_quota = SharedWasmTaskQuota::new(exec_limits);
        let mut session = match DcWasmSession::from_dc_wasm_with_limits(
            &wasm_doc,
            input,
            most_recent_id,
            wasm_asm_res,
            exec_limits,
        )
        .and_then(|s| s.with_shared_task_quota(exec_shared_quota))
        {
            Ok(s) => s,
            Err(err) => {
                if err.downcast_ref::<WasmResourceInterruption>().is_some() {
                    let mut trace = self.handle_session_error_into_trace(
                        None,
                        exec_limits,
                        err,
                        0,
                        Vec::new(),
                        compile_events,
                        compile_trace_bytes,
                        None,
                    );
                    trace.kernel_pin_most_recent_node_id = most_recent_id;
                    return Ok(trace);
                }
                return Err(err);
            }
        };

        if enforce_outer {
            self.outer_supervisor_limits = Some(remaining_outer);
        }
        let run_res = self.execute_wasm_session_default_with_resolver_and_trace(
            &mut session,
            input,
            exec_res,
        );
        self.outer_supervisor_limits = orig_outer_limits;
        let mut trace = run_res?;
        if !compile_events.is_empty() {
            compile_events.extend(trace.events);
            trace.events = compile_events;
            trace.cumulative_trace_bytes = trace
                .cumulative_trace_bytes
                .saturating_add(compile_trace_bytes);
        }
        trace.kernel_pin_most_recent_node_id = most_recent_id;
        Ok(trace)
    }

    /// Compiles an ordinary Dc document at its pinned snapshot (or
    /// `log.kernel_pin_most_recent_node_id`) and replays a recorded
    /// [`crate::trace_dc_schema::WasmReplayLog`] deterministically.
    ///
    /// # Errors
    /// Returns an error if `ordinary_doc` fails admission/compilation, or if
    /// replay diverges from `log`.
    pub fn replay_dc_document_from_log(
        &mut self,
        ordinary_doc: &DcMstr,
        log: &crate::trace_dc_schema::WasmReplayLog,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
    ) -> Result<WasmExecutionTrace> {
        let adm = if let Some(existing) = &self.supervisor_admission {
            existing.clone()
        } else {
            let default_adm =
                SystemSupervisorAdmission::admit_execution_kernel_default()?;
            self.supervisor_admission = Some(default_adm.clone());
            default_adm
        };
        let recorded_limits =
            DcWasmResourceLimits::decode_canonical_config_bytes(
                &log.effective_config_bytes,
            )?;
        let inline_pin_id =
            SystemSupervisorAdmission::scan_first_pin_description(
                ordinary_doc,
                resolver,
            )?
            .map(|(_, id)| id);
        let head_wm = resolver
            .seed_graph()
            .and_then(SeedGraphIndex::system_block_most_recent_node_id);
        let compile_pin_id =
            match (inline_pin_id, log.kernel_pin_most_recent_node_id) {
                (Some(inline_id), Some(log_id)) => {
                    ensure!(
                        inline_id <= log_id,
                        "Contradictory replay pins: document inline Dc 641 pin l{inline_id} exceeds recorded WasmReplayLog Dc 1946 pin l{log_id}"
                    );
                    Some(log_id)
                }
                (Some(inline_id), None) => {
                    bail!(
                        "Contradictory replay pins: document carries inline Dc 641 pin l{inline_id}, but WasmReplayLog Dc 1946 recorded unpinned (Dc 316)"
                    );
                }
                (None, Some(log_id)) => Some(log_id),
                (None, None) => head_wm,
            };
        if let Some(req_pin) = log.kernel_pin_most_recent_node_id
            && let Some(sg) = resolver.seed_graph()
            && !sg.is_from_asset_bundle()
            && let Some(wm) = sg.system_block_most_recent_node_id()
        {
            ensure!(
                wm >= req_pin,
                "Replay graph snapshot watermark (l{wm}) is older than recorded WasmReplayLog Dc 1946 pin l{req_pin}"
            );
        }
        let compile_pinned = if let Some(pin_id) = compile_pin_id
            && Some(pin_id) != head_wm
        {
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
        let compile_res: &dyn ctb_formats_dcstring::SyntaxRuleResolver =
            if let Some(ref pinned) = compile_pinned {
                pinned.as_ref()
            } else {
                resolver
            };

        let orig_outer_limits = self.outer_supervisor_limits;
        // Reason for fallback: when the caller did not configure explicit outer_supervisor_limits,
        // outer supervision defaults to the admitted kernel's compiled_limits.
        let mut outer_compile_limits =
            orig_outer_limits.unwrap_or(adm.compiled_limits);
        let mut compile_events = Vec::new();
        let mut compile_trace_bytes = 0usize;

        let (wasm_doc, opt_pin_id, compile_consumed) = loop {
            let compile_quota = ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
                outer_compile_limits,
            );
            match adm.compile_dc_document_at_pin_with_shared_quota(
                ordinary_doc,
                compile_pin_id,
                compile_res,
                compile_quota.clone(),
            ) {
                Ok((wasm_doc, opt_pin_id)) => {
                    let consumed =
                        compile_quota.snapshot()?.total_instructions_executed;
                    break (wasm_doc, opt_pin_id, consumed);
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
                        if decision == PermissionDecision::Allow {
                            outer_compile_limits.max_instructions_per_step =
                                outer_compile_limits
                                    .max_instructions_per_step
                                    .saturating_add(
                                        self.compute_quota_grant.max(1),
                                    );
                            continue;
                        }
                        let _ = self.push_trace_event_bounded(
                            &mut compile_events,
                            &mut compile_trace_bytes,
                            recorded_limits.max_trace_bytes,
                            0,
                            WasmTraceEvent::ResourceInterruption {
                                after_logical_steps: 0,
                                interruption: Some(
                                    WasmResourceInterruption::ComputeQuotaExhausted {
                                        limit,
                                    },
                                ),
                                decision,
                                quota_layer: Some(QuotaLayer::OuterSupervisor),
                                granted_units: None,
                            },
                        );
                        let mut trace = self.build_trace(
                            None,
                            recorded_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames: Vec::new(),
                                broke_out_early: true,
                            },
                            compile_events,
                            compile_trace_bytes,
                            None,
                        );
                        trace.kernel_pin_most_recent_node_id = compile_pin_id;
                        return Ok(trace);
                    }
                    if err.downcast_ref::<WasmResourceInterruption>().is_some()
                    {
                        let mut trace = self.handle_session_error_into_trace(
                            None,
                            recorded_limits,
                            err,
                            0,
                            Vec::new(),
                            compile_events,
                            compile_trace_bytes,
                            None,
                        );
                        trace.kernel_pin_most_recent_node_id = compile_pin_id;
                        return Ok(trace);
                    }
                    return Err(err);
                }
            }
        };

        let most_recent_id = opt_pin_id.or(compile_pin_id);
        let exec_res: &dyn ctb_formats_dcstring::SyntaxRuleResolver =
            if let Some(ref pinned) = compile_pinned {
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
            Some(ctb_formats_dcstring::converters::wasm::pre_dc_2608_bootstrap_syntax_resolver()?)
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
        let mut session = DcWasmSession::from_dc_wasm_with_limits(
            &wasm_doc,
            &log.initial_input,
            most_recent_id,
            wasm_asm_res,
            recorded_limits,
        )?;
        let remaining_outer = outer_compile_limits
            .with_max_instructions_per_step(
                outer_compile_limits
                    .max_instructions_per_step
                    .saturating_sub(compile_consumed),
            );
        let enforce_outer = orig_outer_limits.is_some()
            || most_recent_id
                .zip(head_wm)
                .is_some_and(|(pin, head)| pin < head)
            || recorded_limits.accounting_version
                != adm.compiled_limits.accounting_version
            || recorded_limits.max_instructions_per_step
                > remaining_outer.max_instructions_per_step;
        if enforce_outer {
            self.outer_supervisor_limits = Some(remaining_outer);
        }
        let replay_res = self.replay_wasm_session_from_log(
            &mut session,
            log,
            Some(exec_res),
        );
        self.outer_supervisor_limits = orig_outer_limits;
        let mut trace = replay_res?;
        if !compile_events.is_empty() {
            compile_events.extend(trace.events);
            trace.events = compile_events;
            trace.cumulative_trace_bytes = trace
                .cumulative_trace_bytes
                .saturating_add(compile_trace_bytes);
        }
        trace.kernel_pin_most_recent_node_id = most_recent_id;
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
mod context_tests;
