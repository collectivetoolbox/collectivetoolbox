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

//! Deterministic [`WasmExecutionTrace`] session and raw-bytes replay verification on [`ExecutionContext`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl ExecutionContext {
    /// Replays a [`DcWasmSession`] against a previously recorded [`WasmExecutionTrace`]:
    /// - Verifies that the active accounting version and canonical resource configuration match.
    /// - Compares every capability request (`Privilege` and `DcMstring` request payload) emitted by
    ///   the document at each logical step, then supplies the recorded allow/deny/mock response.
    /// - Actually executes `session.step()` at every recorded resource interruption boundary and
    ///   verifies that the module triggers the recorded `WasmResourceInterruption` at the exact
    ///   recorded `last_interrupted_op_ordinal` and `last_interrupted_op_required_cost`.
    ///
    /// # Errors
    /// Returns an error if the document's capability requests, yielded frames, completion
    /// output, or trap/interruption behavior diverge from `recorded_trace`.
    pub fn replay_wasm_session_trace(
        &mut self,
        session: &mut DcWasmSession,
        input: &DcMstr,
        recorded_trace: &WasmExecutionTrace,
    ) -> Result<WasmExecutionTrace> {
        self.replay_wasm_session_trace_with_prefix(
            session,
            input,
            recorded_trace,
            Vec::new(),
            0,
            0,
            None,
        )
    }

    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "Replay state machine threads construction prefix events and config snapshot"
    )]
    fn replay_wasm_session_trace_with_prefix(
        &mut self,
        session: &mut DcWasmSession,
        input: &DcMstr,
        recorded_trace: &WasmExecutionTrace,
        mut events: Vec<WasmTraceEvent>,
        mut cumulative_trace_bytes: usize,
        mut event_idx: usize,
        initial_limits_override: Option<DcWasmResourceLimits>,
    ) -> Result<WasmExecutionTrace> {
        ctb_wasm_substitutes::ensure_registered();
        ensure!(
            recorded_trace.accounting_version
                == WASM_RESOURCE_ACCOUNTING_VERSION
                || recorded_trace.accounting_version
                    == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Replay accounting_version mismatch: recorded {}, runtime {}",
            recorded_trace.accounting_version,
            WASM_RESOURCE_ACCOUNTING_VERSION
        );
        let decoded_limits =
            DcWasmResourceLimits::decode_canonical_config_bytes(
                &recorded_trace.effective_config_bytes,
            )
            .ok();
        if initial_limits_override.is_none()
            && session.total_instructions_executed() == 0
        {
            if let Some(rec_limits) = decoded_limits {
                if recorded_trace.accounting_version
                    == WASM_V2_BYTECODE_ACCOUNTING_VERSION
                    && session.used_native_substitute()
                {
                    let raw_wasm = session
                        .materialize_raw_wasm_bytes()?
                        .context(
                            "Cannot replay V2 accounting_version trace on a native-substitute session without raw or lazy-compiled WASM bytes",
                        )?;
                    let pin_id = session.most_recent_node_id();
                    *session =
                        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                            &raw_wasm,
                            input,
                            pin_id,
                            rec_limits,
                            ctb_formats_dcstring::converters::wasm::DcWasmExecutionBackend::ForceTinyWasm,
                        )?;
                } else {
                    session.set_resource_limits(rec_limits);
                }
            } else if let Some(adm) = &self.supervisor_admission {
                session.set_resource_limits(adm.compiled_limits);
            }
        }
        // Reason for fallback: fallback to session's active limits only if a legacy/synthetic trace omitted canonical config bytes.
        let fallback_limits = initial_limits_override.unwrap_or_else(|| {
            decoded_limits.unwrap_or_else(|| session.resource_limits())
        });
        let max_trace_bytes = fallback_limits.max_trace_bytes;
        let mut frames = Vec::new();
        let mut last_interrupted_op: Option<(u64, u64)> = None;
        let finalize_checked_trace =
            |mut trace: WasmExecutionTrace| -> Result<WasmExecutionTrace> {
                if trace.supervisor_revision_node_id.is_none()
                    && recorded_trace.supervisor_revision_node_id.is_some()
                {
                    trace.supervisor_revision_node_id =
                        recorded_trace.supervisor_revision_node_id;
                    trace.dependency_snapshot_node_ids =
                        recorded_trace.dependency_snapshot_node_ids.clone();
                }
                if recorded_trace.kernel_pin_most_recent_node_id.is_none()
                    && trace.kernel_pin_most_recent_node_id.is_some()
                {
                    trace.kernel_pin_most_recent_node_id = None;
                }
                ensure!(
                    &trace == recorded_trace,
                    "Replay terminated without matching the complete recorded trace and result"
                );
                Ok(trace)
            };

        let record_replay_error = |this: &Self,
                                   session_opt: Option<&DcWasmSession>,
                                   err: anyhow::Error,
                                   step_idx: usize,
                                   cur_event_idx: usize,
                                   frames_vec: Vec<DcMstring>,
                                   mut events_vec: Vec<WasmTraceEvent>,
                                   mut trace_bytes: usize,
                                   interrupted_op: Option<(u64, u64)>|
         -> Result<WasmExecutionTrace> {
            let expected = recorded_trace
                    .events
                    .get(cur_event_idx)
                    .with_context(|| {
                        format!(
                            "Replay encountered error ({err:#}) at logical step {step_idx} beyond recorded trace length ({})",
                            recorded_trace.events.len()
                        )
                    })?;
            if let Some(actual_intr) =
                err.downcast_ref::<WasmResourceInterruption>().cloned()
            {
                let WasmTraceEvent::ResourceInterruption {
                    after_logical_steps,
                    interruption: Some(rec_intr),
                    decision,
                    quota_layer,
                    granted_units,
                } = expected
                else {
                    bail!(
                        "Replay resource interruption mismatch at logical step {step_idx}: expected {expected:?}, got {actual_intr:?}"
                    );
                };
                ensure!(
                    *after_logical_steps == step_idx
                        && rec_intr == &actual_intr,
                    "Replay resource interruption mismatch at logical step {step_idx}: expected ({after_logical_steps}, {rec_intr:?}), got ({step_idx}, {actual_intr:?})"
                );
                let ev = WasmTraceEvent::ResourceInterruption {
                    after_logical_steps: step_idx,
                    interruption: Some(actual_intr),
                    decision: *decision,
                    quota_layer: *quota_layer,
                    granted_units: *granted_units,
                };
                trace_bytes =
                    trace_bytes.saturating_add(ev.estimated_trace_bytes());
                events_vec.push(ev);
                return finalize_checked_trace(this.build_trace(
                    session_opt,
                    fallback_limits,
                    WasmExecutionResult {
                        output: DcMstring::new(),
                        frames: frames_vec,
                        broke_out_early: true,
                    },
                    events_vec,
                    trace_bytes,
                    interrupted_op,
                ));
            }
            let WasmTraceEvent::NonResourceTrap {
                after_logical_steps,
                ..
            } = expected
            else {
                bail!(
                    "Replay non-resource trap mismatch at logical step {step_idx}: expected {expected:?}, got {err:#}"
                );
            };
            ensure!(
                *after_logical_steps == step_idx,
                "Replay non-resource trap logical step mismatch: expected {after_logical_steps}, got {step_idx}"
            );
            let ev = WasmTraceEvent::NonResourceTrap {
                after_logical_steps: step_idx,
                trap_message: format!("{err:#}"),
            };
            trace_bytes =
                trace_bytes.saturating_add(ev.estimated_trace_bytes());
            events_vec.push(ev);
            finalize_checked_trace(this.build_trace(
                session_opt,
                fallback_limits,
                WasmExecutionResult {
                    output: DcMstring::new(),
                    frames: frames_vec,
                    broke_out_early: true,
                },
                events_vec,
                trace_bytes,
                interrupted_op,
            ))
        };

        if let Err(err) = session.provide_input(input) {
            return record_replay_error(
                self,
                Some(session),
                err,
                0,
                event_idx,
                frames,
                events,
                cumulative_trace_bytes,
                last_interrupted_op,
            );
        }
        let mut logical_step = 0usize;

        loop {
            if let Some(WasmTraceEvent::ResourceInterruption {
                after_logical_steps,
                interruption: None,
                decision,
                ..
            }) = recorded_trace.events.get(event_idx)
                && *after_logical_steps == logical_step
            {
                let ev = WasmTraceEvent::ResourceInterruption {
                    after_logical_steps: *after_logical_steps,
                    interruption: None,
                    decision: *decision,
                    quota_layer: None,
                    granted_units: None,
                };
                cumulative_trace_bytes = cumulative_trace_bytes
                    .saturating_add(ev.estimated_trace_bytes());
                events.push(ev);
                if *decision == PermissionDecision::Allow {
                    event_idx = event_idx.saturating_add(1);
                    continue;
                }
                return finalize_checked_trace(self.build_trace(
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

            let expected_event =
                recorded_trace.events.get(event_idx).with_context(|| {
                    format!(
                        "Replay exceeded recorded trace length ({}) at logical step {logical_step}",
                        recorded_trace.events.len()
                    )
                })?;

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
                        let ord = session
                            .last_interrupted_op_ordinal()
                            .context("ComputeQuotaExhausted during replay missing last_interrupted_op_ordinal")?;
                        let cost = session
                            .last_interrupted_op_required_cost()
                            .context("ComputeQuotaExhausted during replay missing last_interrupted_op_required_cost")?;
                        last_interrupted_op = Some((ord, cost));

                        let WasmTraceEvent::ResourceInterruption {
                            after_logical_steps,
                            interruption:
                                Some(
                                    WasmResourceInterruption::ComputeQuotaExhausted {
                                        limit: rec_limit,
                                    },
                                ),
                            decision,
                            ..
                        } = expected_event
                        else {
                            bail!(
                                "Replay hit ComputeQuotaExhausted {{ limit: {limit} }} at logical step {logical_step} (op {ord}, cost {cost}), but recorded event was {expected_event:?}"
                            );
                        };
                        ensure!(
                            *after_logical_steps == logical_step
                                && *rec_limit == limit,
                            "Replay ComputeQuotaExhausted mismatch at logical step {logical_step}: expected (step {after_logical_steps}, limit {rec_limit}), got (step {logical_step}, limit {limit})"
                        );
                        // Reason for fallback: an out-of-range tail slice means no further events exist.
                        let has_later_compute_interruption = recorded_trace
                            .events
                            .get(event_idx.saturating_add(1)..)
                            .unwrap_or(&[])
                            .iter()
                            .any(|e| {
                                matches!(
                                    e,
                                    WasmTraceEvent::ResourceInterruption {
                                        interruption: Some(
                                            WasmResourceInterruption::ComputeQuotaExhausted { .. }
                                        ),
                                        ..
                                    }
                                )
                            });
                        if !has_later_compute_interruption {
                            ensure!(
                                recorded_trace.last_interrupted_op_ordinal
                                    == Some(ord)
                                    && recorded_trace
                                        .last_interrupted_op_required_cost
                                        == Some(cost),
                                "Replay interrupted op mismatch at logical step {logical_step}: expected ordinal {:?} (cost {:?}), got ordinal {ord} (cost {cost})",
                                recorded_trace.last_interrupted_op_ordinal,
                                recorded_trace
                                    .last_interrupted_op_required_cost
                            );
                        }
                        let ev = WasmTraceEvent::ResourceInterruption {
                            after_logical_steps: logical_step,
                            interruption: Some(
                                WasmResourceInterruption::ComputeQuotaExhausted {
                                    limit,
                                },
                            ),
                            decision: *decision,
                            quota_layer: Some(QuotaLayer::PinnedDocument),
                            granted_units: (*decision
                                == PermissionDecision::Allow)
                                .then_some(self.compute_quota_grant.max(1)),
                        };
                        cumulative_trace_bytes = cumulative_trace_bytes
                            .saturating_add(ev.estimated_trace_bytes());
                        events.push(ev);
                        if *decision == PermissionDecision::Allow {
                            session.increase_compute_quota(
                                self.compute_quota_grant.max(1),
                            );
                            event_idx = event_idx.saturating_add(1);
                            continue;
                        }
                        return finalize_checked_trace(self.build_trace(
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
                    return record_replay_error(
                        self,
                        Some(session),
                        err,
                        logical_step,
                        event_idx,
                        frames,
                        events,
                        cumulative_trace_bytes,
                        last_interrupted_op,
                    );
                }
            };

            if let WasmTraceEvent::ResourceInterruption {
                after_logical_steps: exp_step,
                interruption:
                    Some(WasmResourceInterruption::TraceBufferBudgetExceeded {
                        cumulative_trace_bytes: exp_cum_bytes,
                        max_trace_bytes: exp_max_bytes,
                    }),
                decision: rec_decision,
                ..
            } = expected_event
            {
                let candidate_bytes = match &step_outcome {
                    WasmStepOutcome::YieldFrame(frame) => {
                        WasmTraceEvent::YieldFrame {
                            logical_step,
                            frame: frame.clone(),
                        }
                        .estimated_trace_bytes()
                    }
                    WasmStepOutcome::Complete(output) => {
                        WasmTraceEvent::Complete {
                            logical_step,
                            output: output.clone(),
                        }
                        .estimated_trace_bytes()
                    }
                    WasmStepOutcome::RequestCapability(req_dc) => {
                        let privilege = Privilege::from_request_dc(req_dc);
                        let resp =
                            Self::default_capability_response(*rec_decision);
                        WasmTraceEvent::CapabilityInteraction {
                            logical_step,
                            privilege,
                            request: req_dc.clone(),
                            decision: *rec_decision,
                            response: resp,
                        }
                        .estimated_trace_bytes()
                    }
                };
                let next_bytes =
                    cumulative_trace_bytes.saturating_add(candidate_bytes);
                ensure!(
                    *exp_step == logical_step
                        && next_bytes > max_trace_bytes
                        && *exp_cum_bytes == next_bytes
                        && *exp_max_bytes == max_trace_bytes,
                    "Replay TraceBufferBudgetExceeded mismatch at logical step {logical_step}"
                );
                let ev = WasmTraceEvent::ResourceInterruption {
                    after_logical_steps: logical_step,
                    interruption: Some(
                        WasmResourceInterruption::TraceBufferBudgetExceeded {
                            cumulative_trace_bytes: next_bytes,
                            max_trace_bytes,
                        },
                    ),
                    decision: *rec_decision,
                    quota_layer: None,
                    granted_units: None,
                };
                cumulative_trace_bytes = cumulative_trace_bytes
                    .saturating_add(ev.estimated_trace_bytes());
                events.push(ev);
                return finalize_checked_trace(self.build_trace(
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

            match (step_outcome, expected_event) {
                (
                    WasmStepOutcome::YieldFrame(frame),
                    WasmTraceEvent::YieldFrame {
                        logical_step: exp_step,
                        frame: exp_frame,
                    },
                ) => {
                    ensure!(
                        logical_step == *exp_step && &frame == exp_frame,
                        "Replay YieldFrame mismatch at logical step {logical_step}: expected frame {exp_frame:?}, got {frame:?}"
                    );
                    let _ = self.push_trace_event_bounded(
                        &mut events,
                        &mut cumulative_trace_bytes,
                        max_trace_bytes,
                        logical_step,
                        WasmTraceEvent::YieldFrame {
                            logical_step,
                            frame: frame.clone(),
                        },
                    );
                    frames.push(frame);
                    logical_step = logical_step.saturating_add(1);
                    event_idx = event_idx.saturating_add(1);
                }
                (
                    WasmStepOutcome::RequestCapability(req_dc),
                    WasmTraceEvent::CapabilityInteraction {
                        logical_step: exp_step,
                        privilege: exp_priv,
                        request: exp_req,
                        decision: rec_decision,
                        response: rec_response,
                    },
                ) => {
                    let privilege = Privilege::from_request_dc(&req_dc);
                    ensure!(
                        logical_step == *exp_step
                            && &privilege == exp_priv
                            && &req_dc == exp_req,
                        "Replay capability request mismatch at logical step {logical_step}: expected ({exp_priv:?}, {exp_req:?}), got ({privilege:?}, {req_dc:?})"
                    );
                    let _ = self.push_trace_event_bounded(
                        &mut events,
                        &mut cumulative_trace_bytes,
                        max_trace_bytes,
                        logical_step,
                        WasmTraceEvent::CapabilityInteraction {
                            logical_step,
                            privilege,
                            request: req_dc,
                            decision: *rec_decision,
                            response: rec_response.clone(),
                        },
                    );
                    if *rec_decision == PermissionDecision::BreakOutResumeNext {
                        return finalize_checked_trace(self.build_trace(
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
                    event_idx = event_idx.saturating_add(1);
                    if let Err(err) =
                        session.provide_capability_response(rec_response)
                    {
                        return record_replay_error(
                            self,
                            Some(session),
                            err,
                            logical_step,
                            event_idx,
                            frames,
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        );
                    }
                }
                (
                    WasmStepOutcome::Complete(output),
                    WasmTraceEvent::Complete {
                        logical_step: exp_step,
                        output: exp_output,
                    },
                ) => {
                    ensure!(
                        logical_step == *exp_step && &output == exp_output,
                        "Replay Complete output mismatch at logical step {logical_step}: expected {exp_output:?}, got {output:?}"
                    );
                    let _ = self.push_trace_event_bounded(
                        &mut events,
                        &mut cumulative_trace_bytes,
                        max_trace_bytes,
                        logical_step,
                        WasmTraceEvent::Complete {
                            logical_step,
                            output: output.clone(),
                        },
                    );
                    return finalize_checked_trace(self.build_trace(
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
                (
                    WasmStepOutcome::RequestCapability(req_dc),
                    WasmTraceEvent::GraphResolutionBlocked {
                        logical_step: exp_step,
                        privilege: exp_priv,
                        request: exp_req,
                        reason: exp_reason,
                    },
                ) => {
                    let privilege = Privilege::from_request_dc(&req_dc);
                    ensure!(
                        logical_step == *exp_step
                            && &privilege == exp_priv
                            && &req_dc == exp_req,
                        "Replay blocked graph request mismatch at logical step {logical_step}: expected ({exp_priv:?}, {exp_req:?}), got ({privilege:?}, {req_dc:?})"
                    );
                    let _ = self.push_trace_event_bounded(
                        &mut events,
                        &mut cumulative_trace_bytes,
                        max_trace_bytes,
                        logical_step,
                        WasmTraceEvent::GraphResolutionBlocked {
                            logical_step,
                            privilege,
                            request: req_dc,
                            reason: exp_reason.clone(),
                        },
                    );
                    return finalize_checked_trace(self.build_trace(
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
                (actual, expected) => {
                    bail!(
                        "Replay trace divergence at logical step {logical_step}: expected {expected:?}, got {actual:?}"
                    );
                }
            }
        }
    }

    /// Drives a [`DcWasmSession`] over `input` using the standard 32-byte linear-memory
    /// mailbox ABI and `step() -> StatusCode` protocol:
    /// - `0 = Complete`: returns `WasmExecutionResult` with the final `DcMstring` output.
    /// - `1 = YieldFrame`: appends the yielded `DcMstring` frame to `frames` and resumes.
    /// - `2 = RequestCapability`: classifies the requested [`Privilege`], evaluates
    ///   `self.request_permission`, invokes `capability_handler` to produce the response
    ///   `DcMstring`, writes that response into the session's input mailbox, and resumes.
    /// - If `self.step()` or `self.request_permission` returns
    ///   [`PermissionDecision::BreakOutResumeNext`], stops immediately with
    ///   `broke_out_early: true`.
    pub fn execute_wasm_session<F>(
        &mut self,
        session: &mut DcWasmSession,
        input: &DcMstr,
        capability_handler: F,
    ) -> Result<WasmExecutionResult>
    where
        F: FnMut(&Privilege, PermissionDecision, &DcMstr) -> Result<DcMstring>,
    {
        let trace = self.execute_wasm_session_with_trace(
            session,
            input,
            capability_handler,
        )?;
        trace.ensure_not_denied()?;
        Ok(trace.result)
    }

    /// Drives a [`DcWasmSession`] with a default capability response encoder:
    /// - `PermissionDecision::Allow` -> `Dc 517 "Boolean true"`
    /// - `PermissionDecision::AutoMock` / `PermissionDecision::ManualMock` -> `Dc 316 "Optional value absent"`
    /// - `PermissionDecision::Deny` -> `Dc 552 "Begin error record"`..`Dc 553 "End error record"`
    pub fn execute_wasm_session_default(
        &mut self,
        session: &mut DcWasmSession,
        input: &DcMstr,
    ) -> Result<WasmExecutionResult> {
        let trace =
            self.execute_wasm_session_default_with_trace(session, input)?;
        trace.ensure_not_denied()?;
        Ok(trace.result)
    }

    /// Instantiates and executes compiled `.wasm` module bytes over `input` with explicit
    /// [`ctb_formats_dcstring::DcWasmResourceLimits`], capturing construction-time resource
    /// interruptions (initial memory/table limits or `start` compute_quota exhaustion) and
    /// `start`-section non-resource traps in the returned [`WasmExecutionTrace`].
    ///
    /// # Errors
    /// Returns an error if the module fails to parse or if `capability_handler` fails.
    pub fn execute_wasm_bytes_with_trace<F>(
        &mut self,
        wasm_bytes: &[u8],
        input: &DcMstr,
        most_recent_node_id: Option<u128>,
        mut resource_limits: ctb_formats_dcstring::DcWasmResourceLimits,
        capability_handler: F,
    ) -> Result<WasmExecutionTrace>
    where
        F: FnMut(&Privilege, PermissionDecision, &DcMstr) -> Result<DcMstring>,
    {
        let initial_limits = resource_limits;
        let mut pre_events = Vec::new();
        let mut pre_bytes = 0usize;
        let mut session = loop {
            match DcWasmSession::from_wasm_bytes_with_limits(
                wasm_bytes,
                input,
                most_recent_node_id,
                resource_limits,
            ) {
                Ok(s) => break s,
                Err(err) => {
                    if let Some(
                        WasmResourceInterruption::ComputeQuotaExhausted {
                            limit,
                        },
                    ) =
                        err.downcast_ref::<WasmResourceInterruption>().cloned()
                    {
                        let decision = self
                            .request_permission(&Privilege::ExcessiveCompute);
                        let ev = WasmTraceEvent::ResourceInterruption {
                            after_logical_steps: 0,
                            interruption: Some(
                                WasmResourceInterruption::ComputeQuotaExhausted {
                                    limit,
                                },
                            ),
                            decision,
                            quota_layer: Some(QuotaLayer::OuterSupervisor),
                            granted_units: (decision
                                == PermissionDecision::Allow)
                                .then_some(self.compute_quota_grant.max(1)),
                        };
                        pre_bytes = pre_bytes
                            .saturating_add(ev.estimated_trace_bytes());
                        pre_events.push(ev);
                        if decision == PermissionDecision::Allow {
                            resource_limits.max_instructions_per_step =
                                resource_limits
                                    .max_instructions_per_step
                                    .saturating_add(
                                        self.compute_quota_grant.max(1),
                                    );
                            continue;
                        }
                        return Ok(self.build_trace(
                            None,
                            initial_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames: Vec::new(),
                                broke_out_early: true,
                            },
                            pre_events,
                            pre_bytes,
                            None,
                        ));
                    }
                    if err.downcast_ref::<WasmResourceInterruption>().is_some()
                        || err
                            .downcast_ref::<ctb_formats_dcstring::WasmStartSectionTrap>()
                            .is_some()
                    {
                        return Ok(self.handle_session_error_into_trace(
                            None,
                            initial_limits,
                            err,
                            0,
                            Vec::new(),
                            pre_events,
                            pre_bytes,
                            None,
                        ));
                    }
                    return Err(err);
                }
            }
        };
        let mut trace = self.execute_wasm_session_with_trace(
            &mut session,
            input,
            capability_handler,
        )?;
        if !pre_events.is_empty() {
            trace.cumulative_trace_bytes =
                pre_bytes.saturating_add(trace.cumulative_trace_bytes);
            pre_events.extend(trace.events);
            trace.events = pre_events;
            trace.effective_config_bytes =
                initial_limits.encode_canonical_config_bytes();
        }
        Ok(trace)
    }

    /// Replays compiled `.wasm` module bytes against a recorded [`WasmExecutionTrace`],
    /// actually instantiating and running the module to verify construction-time resource
    /// interruptions, `start`-section non-resource traps, and `provide_input` / `step` events.
    ///
    /// # Errors
    /// Returns an error if replay diverges from `recorded_trace`.
    pub fn replay_wasm_bytes_trace(
        &mut self,
        wasm_bytes: &[u8],
        input: &DcMstr,
        most_recent_node_id: Option<u128>,
        mut resource_limits: ctb_formats_dcstring::DcWasmResourceLimits,
        recorded_trace: &WasmExecutionTrace,
    ) -> Result<WasmExecutionTrace> {
        ensure!(
            recorded_trace.accounting_version
                == WASM_RESOURCE_ACCOUNTING_VERSION
                || recorded_trace.accounting_version
                    == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Replay accounting_version mismatch: recorded {}, runtime {}",
            recorded_trace.accounting_version,
            WASM_RESOURCE_ACCOUNTING_VERSION
        );
        if let Ok(decoded) = DcWasmResourceLimits::decode_canonical_config_bytes(
            &recorded_trace.effective_config_bytes,
        ) {
            resource_limits = decoded;
        }
        let initial_limits = resource_limits;
        let mut pre_events = Vec::new();
        let mut pre_bytes = 0usize;
        let mut event_cursor = 0usize;

        let mut session = loop {
            match DcWasmSession::from_wasm_bytes_with_limits(
                wasm_bytes,
                input,
                most_recent_node_id,
                resource_limits,
            ) {
                Ok(s) => break s,
                Err(err) => {
                    let expected = recorded_trace
                        .events
                        .get(event_cursor)
                        .with_context(|| {
                            format!(
                                "Replay encountered construction error ({err:#}) beyond recorded trace length ({})",
                                recorded_trace.events.len()
                            )
                        })?;
                    if let Some(actual_intr) =
                        err.downcast_ref::<WasmResourceInterruption>().cloned()
                    {
                        let WasmTraceEvent::ResourceInterruption {
                            after_logical_steps,
                            interruption: Some(rec_intr),
                            decision,
                            quota_layer,
                            granted_units,
                        } = expected
                        else {
                            bail!(
                                "Replay construction resource interruption mismatch: expected {expected:?}, got {actual_intr:?}"
                            );
                        };
                        ensure!(
                            *after_logical_steps == 0
                                && rec_intr == &actual_intr,
                            "Replay construction resource interruption mismatch: expected ({after_logical_steps}, {rec_intr:?}), got (0, {actual_intr:?})"
                        );
                        let ev = WasmTraceEvent::ResourceInterruption {
                            after_logical_steps: 0,
                            interruption: Some(actual_intr.clone()),
                            decision: *decision,
                            quota_layer: *quota_layer,
                            granted_units: *granted_units,
                        };
                        pre_bytes = pre_bytes
                            .saturating_add(ev.estimated_trace_bytes());
                        pre_events.push(ev);
                        event_cursor = event_cursor.saturating_add(1);
                        if matches!(
                            actual_intr,
                            WasmResourceInterruption::ComputeQuotaExhausted { .. }
                        ) && *decision == PermissionDecision::Allow
                        {
                            resource_limits.max_instructions_per_step =
                                resource_limits
                                    .max_instructions_per_step
                                    .saturating_add(
                                        self.compute_quota_grant.max(1),
                                    );
                            continue;
                        }
                        let mut trace = self.build_trace(
                            None,
                            initial_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames: Vec::new(),
                                broke_out_early: true,
                            },
                            pre_events,
                            pre_bytes,
                            None,
                        );
                        if trace.supervisor_revision_node_id.is_none()
                            && recorded_trace
                                .supervisor_revision_node_id
                                .is_some()
                        {
                            trace.supervisor_revision_node_id =
                                recorded_trace.supervisor_revision_node_id;
                            trace.dependency_snapshot_node_ids = recorded_trace
                                .dependency_snapshot_node_ids
                                .clone();
                        }
                        ensure!(
                            &trace == recorded_trace,
                            "Replay terminated without matching the complete recorded trace and result"
                        );
                        return Ok(trace);
                    }
                    if err
                        .downcast_ref::<ctb_formats_dcstring::WasmStartSectionTrap>()
                        .is_some()
                    {
                        let WasmTraceEvent::NonResourceTrap {
                            after_logical_steps,
                            ..
                        } = expected
                        else {
                            bail!(
                                "Replay construction start trap mismatch: expected {expected:?}, got {err:#}"
                            );
                        };
                        ensure!(
                            *after_logical_steps == 0,
                            "Replay construction start trap logical step mismatch: expected {after_logical_steps}, got 0"
                        );
                        let ev = WasmTraceEvent::NonResourceTrap {
                            after_logical_steps: 0,
                            trap_message: format!("{err:#}"),
                        };
                        pre_bytes = pre_bytes
                            .saturating_add(ev.estimated_trace_bytes());
                        pre_events.push(ev);
                        let mut trace = self.build_trace(
                            None,
                            initial_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames: Vec::new(),
                                broke_out_early: true,
                            },
                            pre_events,
                            pre_bytes,
                            None,
                        );
                        if trace.supervisor_revision_node_id.is_none()
                            && recorded_trace
                                .supervisor_revision_node_id
                                .is_some()
                        {
                            trace.supervisor_revision_node_id =
                                recorded_trace.supervisor_revision_node_id;
                            trace.dependency_snapshot_node_ids = recorded_trace
                                .dependency_snapshot_node_ids
                                .clone();
                        }
                        ensure!(
                            &trace == recorded_trace,
                            "Replay terminated without matching the complete recorded trace and result"
                        );
                        return Ok(trace);
                    }
                    return Err(err);
                }
            }
        };
        self.replay_wasm_session_trace_with_prefix(
            &mut session,
            input,
            recorded_trace,
            pre_events,
            pre_bytes,
            event_cursor,
            Some(initial_limits),
        )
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
    fn test_gate2_capability_trace_replay_compares_requests_and_ignores_compiler_instruction_counts()
    -> Result<()> {
        use ctb_formats_dcstring::{
            DcChar, DcMixedEncode, DcWasmResourceLimits,
        };

        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
        let build_cap_routine = |nop_padding: usize| -> Result<DcMstring> {
            let mut doc = DcMstring::new();
            doc.push_char(DcChar::from_short(260));
            doc.push_char(DcChar::from_short(262));
            doc.push_char(DcChar::from_short(280));
            doc.push_char(i32_dc);
            doc.push_char(DcChar::from_short(263));
            for _ in 0..nop_padding {
                doc.push_char(DcChar::from_short(648)); // WASM nop (0x01)
            }
            // Echo input mailbox (0..8) -> output mailbox (8..16)
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&8, &mut doc)?;
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&0, &mut doc)?;
            doc.push_char(DcChar::from_short(687));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
            doc.push_char(DcChar::from_short(701));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;

            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&12, &mut doc)?;
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&4, &mut doc)?;
            doc.push_char(DcChar::from_short(687));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
            doc.push_char(DcChar::from_short(701));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;

            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&64, &mut doc)?;
            doc.push_char(DcChar::from_short(687));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
            doc.push_char(DcChar::from_short(716)); // i32.eqz
            doc.push_char(DcChar::from_short(651)); // if (result i32)
            doc.push_char(i32_dc);
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&64, &mut doc)?;
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&1, &mut doc)?;
            doc.push_char(DcChar::from_short(701));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&2, &mut doc)?; // RequestCapability
            doc.push_char(DcChar::from_short(652)); // else
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&0, &mut doc)?; // Complete
            doc.push_char(DcChar::from_short(658));
            doc.push_char(DcChar::from_short(261));
            Ok(doc)
        };

        let routine_v1 = build_cap_routine(0)?;
        let routine_v2_extra_instrs = build_cap_routine(300)?;

        let mut file_io_input = DcMstring::new();
        file_io_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
        file_io_input.push_char(DcChar::from_char('r'));
        file_io_input.push_char(dc::DC_BOOLEAN_TRUE);

        // Record trace under `Allow` policy
        let mut rec_session =
            DcWasmSession::from_dc_wasm(&routine_v1, &file_io_input, None)?;
        let mut rec_ctx = ExecutionContext::new(false).with_privilege_decision(
            Privilege::FileIo,
            PermissionDecision::Allow,
        );
        let recorded_trace = rec_ctx.execute_wasm_session_default_with_trace(
            &mut rec_session,
            &file_io_input,
        )?;
        assert!(!recorded_trace.result.broke_out_early);
        assert_eq!(recorded_trace.events.len(), 2);

        // 1. Replay against a recompiled module with different physical instruction counts
        //    succeeds and reproduces the exact logical trace and recorded response, even if
        //    the current `ExecutionContext` has `Deny` configured for live runs.
        let mut replay_session = DcWasmSession::from_dc_wasm(
            &routine_v2_extra_instrs,
            &file_io_input,
            None,
        )?;
        let mut replay_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::FileIo,
                PermissionDecision::Deny,
            );
        let replayed = replay_ctx.replay_wasm_session_trace(
            &mut replay_session,
            &file_io_input,
            &recorded_trace,
        )?;
        assert_eq!(replayed, recorded_trace);
        let mut trailing_trace = recorded_trace.clone();
        trailing_trace
            .events
            .push(recorded_trace.events.last().unwrap().clone());
        let mut trailing_session =
            DcWasmSession::from_dc_wasm(&routine_v1, &file_io_input, None)?;
        assert!(
            replay_ctx
                .replay_wasm_session_trace(
                    &mut trailing_session,
                    &file_io_input,
                    &trailing_trace,
                )
                .is_err()
        );
        let mut wrong_result_trace = recorded_trace.clone();
        wrong_result_trace.result.broke_out_early = true;
        let mut wrong_result_session =
            DcWasmSession::from_dc_wasm(&routine_v1, &file_io_input, None)?;
        assert!(
            replay_ctx
                .replay_wasm_session_trace(
                    &mut wrong_result_session,
                    &file_io_input,
                    &wrong_result_trace,
                )
                .is_err()
        );
        assert_ne!(
            rec_session.total_instructions_executed(),
            replay_session.total_instructions_executed()
        );

        // 2. Replay detects a changed capability request (`Network` instead of `FileIo`) and errors.
        let mut net_input = DcMstring::new();
        net_input.push_char(dc::DC_HOST_NETWORK_OPERATION);
        net_input.push_char(DcChar::from_char('g'));
        net_input.push_char(dc::DC_BOOLEAN_TRUE);
        let mut bad_replay_session =
            DcWasmSession::from_dc_wasm(&routine_v1, &net_input, None)?;
        let mismatch_err = replay_ctx
            .replay_wasm_session_trace(
                &mut bad_replay_session,
                &net_input,
                &recorded_trace,
            )
            .expect_err("Divergent capability request during replay must fail");
        assert!(
            mismatch_err
                .to_string()
                .contains("Replay capability request mismatch"),
            "Unexpected error: {mismatch_err}"
        );

        // 3. Record a trace interrupted by compute_quota exhaustion and verify replay actually
        //    executes `session.step()` under the recorded configuration and triggers the exact
        //    recorded `WasmResourceInterruption` at `last_interrupted_op_ordinal`.
        let low_compute_quota =
            DcWasmResourceLimits::default().with_max_instructions_per_step(1);
        let mut interrupted_session = DcWasmSession::from_dc_wasm(
            &routine_v2_extra_instrs,
            &file_io_input,
            None,
        )?
        .with_resource_limits(low_compute_quota);
        let mut int_ctx = ExecutionContext::new(false);
        let interrupted_trace = int_ctx
            .execute_wasm_session_default_with_trace(
                &mut interrupted_session,
                &file_io_input,
            )?;
        assert!(interrupted_trace.result.broke_out_early);
        assert_eq!(interrupted_trace.last_interrupted_op_ordinal, Some(2));
        assert_eq!(
            interrupted_trace.last_interrupted_op_required_cost,
            Some(1)
        );

        let mut fast_replay_session = DcWasmSession::from_dc_wasm(
            &routine_v2_extra_instrs,
            &file_io_input,
            None,
        )?;
        let replayed_int = replay_ctx.replay_wasm_session_trace(
            &mut fast_replay_session,
            &file_io_input,
            &interrupted_trace,
        )?;
        assert_eq!(replayed_int, interrupted_trace);
        assert_eq!(fast_replay_session.total_instructions_executed(), 1);
        assert_eq!(fast_replay_session.last_interrupted_op_ordinal(), Some(2));
        assert_eq!(
            fast_replay_session.last_interrupted_op_required_cost(),
            Some(1)
        );

        // Tampering with `last_interrupted_op_ordinal` in the recorded trace must fail replay verification.
        let mut forged_ordinal_trace = interrupted_trace.clone();
        forged_ordinal_trace.last_interrupted_op_ordinal = Some(99);
        let mut forged_replay_session = DcWasmSession::from_dc_wasm(
            &routine_v2_extra_instrs,
            &file_io_input,
            None,
        )?;
        assert!(
            replay_ctx
                .replay_wasm_session_trace(
                    &mut forged_replay_session,
                    &file_io_input,
                    &forged_ordinal_trace,
                )
                .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_denied_and_construction_resource_interruptions_preserve_and_replay_traces()
    -> Result<()> {
        use ctb_formats_dcstring::{
            DcChar, DcMixedEncode, DcWasmResourceLimits,
            WasmResourceInterruption,
        };

        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());

        // Routine that:
        // - Step 0 (mem[64] == 0): sets mem[64] = 1, echoes input to output, returns 1 (YieldFrame)
        // - Step 1 (mem[64] == 1): sets mem[64] = 2, echoes input to output, returns 2 (RequestCapability)
        // - Step 2 (mem[64] == 2): enters a tight loop that exhausts instruction compute_quota
        let mut multi_doc = DcMstring::new();
        multi_doc.push_char(DcChar::from_short(260));
        multi_doc.push_char(DcChar::from_short(262));
        multi_doc.push_char(DcChar::from_short(280));
        multi_doc.push_char(i32_dc);
        multi_doc.push_char(DcChar::from_short(263));
        // Echo input mailbox (0..8) -> output mailbox (8..16)
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;

        // Read phase = mem[64]
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(716)); // i32.eqz (phase == 0)
        multi_doc.push_char(DcChar::from_short(651)); // if (result i32)
        multi_doc.push_char(i32_dc);
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut multi_doc)?; // return 1 (YieldFrame)
        multi_doc.push_char(DcChar::from_short(652)); // else
        // Check if mem[64] == 1
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(717)); // i32.eq
        multi_doc.push_char(DcChar::from_short(651)); // if (result i32)
        multi_doc.push_char(i32_dc);
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        u32::encode_dc_mixed(&2, &mut multi_doc)?;
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut multi_doc)?; // return 2 (RequestCapability)
        multi_doc.push_char(DcChar::from_short(652)); // else (phase == 2: tight loop)
        multi_doc.push_char(DcChar::from_short(650)); // loop
        multi_doc.push_char(DcChar::from_short(316)); // empty blocktype
        multi_doc.push_char(DcChar::from_short(659)); // br 0
        u32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(658)); // end loop
        multi_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut multi_doc)?;
        multi_doc.push_char(DcChar::from_short(658)); // end inner if
        multi_doc.push_char(DcChar::from_short(658)); // end outer if
        multi_doc.push_char(DcChar::from_short(261));

        let mut input = DcMstring::new();
        input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
        input.push_char(DcChar::from_char('r'));
        input.push_char(dc::DC_BOOLEAN_TRUE);

        let limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(200);
        let mut session =
            DcWasmSession::from_dc_wasm(&multi_doc, &input, None)?
                .with_resource_limits(limits);
        let mut deny_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::FileIo,
                PermissionDecision::Allow,
            )
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );

        // 1. `execute_wasm_session_default_with_trace` preserves the yielded frame (step 0),
        //    the capability interaction (step 1), and the denied ResourceInterruption (step 2).
        let denied_trace = deny_ctx
            .execute_wasm_session_default_with_trace(&mut session, &input)?;
        assert!(denied_trace.result.broke_out_early);
        assert_eq!(denied_trace.result.frames, vec![input.clone()]);
        assert_eq!(denied_trace.events.len(), 3);
        assert_eq!(
            denied_trace.denied_resource_interruption(),
            Some((
                2,
                Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                    limit: 200
                }),
                PermissionDecision::Deny,
            ))
        );
        assert!(denied_trace.ensure_not_denied().is_err());

        // 2. Replaying `denied_trace` reproduces the exact finite prefix and denied interruption.
        let mut replay_session =
            DcWasmSession::from_dc_wasm(&multi_doc, &input, None)?;
        let mut replay_ctx = ExecutionContext::new(false);
        let replayed = replay_ctx.replay_wasm_session_trace(
            &mut replay_session,
            &input,
            &denied_trace,
        )?;
        assert_eq!(replayed, denied_trace);

        // 3. Construction-time resource interruption (looping `start` section) is captured in
        //    `execute_wasm_bytes_with_trace` and replayed via `replay_wasm_bytes_trace`.
        let looping_start = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01,
            0x60, 0x00, 0x00, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00,
            0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y',
            0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x08, 0x01,
            0x00, 0x0a, 0x09, 0x01, 0x07, 0x00, 0x03, 0x40, 0x0c, 0x00, 0x0b,
            0x0b,
        ];
        let start_trace = deny_ctx.execute_wasm_bytes_with_trace(
            &looping_start,
            &input,
            None,
            limits,
            |_p, d, _r| Ok(ExecutionContext::default_capability_response(d)),
        )?;
        assert_eq!(
            start_trace.denied_resource_interruption(),
            Some((
                0,
                Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                    limit: 200
                }),
                PermissionDecision::Deny,
            ))
        );
        let replayed_start = replay_ctx.replay_wasm_bytes_trace(
            &looping_start,
            &input,
            None,
            limits,
            &start_trace,
        )?;
        assert_eq!(replayed_start, start_trace);

        // 4. Granting additional compute quota (`PermissionDecision::Allow` on `Privilege::ExcessiveCompute`
        //    with `with_compute_quota_grant`) resumes a paused multi-step module without repeating
        //    earlier yielded frames, and replays identically.
        let mut bounded_doc = DcMstring::new();
        bounded_doc.push_char(DcChar::from_short(260));
        bounded_doc.push_char(DcChar::from_short(262));
        bounded_doc.push_char(DcChar::from_short(280));
        bounded_doc.push_char(i32_dc);
        bounded_doc.push_char(DcChar::from_short(263));
        // Echo input mailbox (0..8) to output mailbox (8..16)
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        u32::encode_dc_mixed(&2, &mut bounded_doc)?;
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        u32::encode_dc_mixed(&2, &mut bounded_doc)?;
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        u32::encode_dc_mixed(&2, &mut bounded_doc)?;
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        u32::encode_dc_mixed(&2, &mut bounded_doc)?;
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        // Check phase at mem[64]: if 0 -> set mem[64]=1 and return 1 (YieldFrame); else -> return 0 (Complete)
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        u32::encode_dc_mixed(&2, &mut bounded_doc)?;
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(716)); // i32.eqz
        bounded_doc.push_char(DcChar::from_short(651)); // if (result i32)
        bounded_doc.push_char(i32_dc);
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        u32::encode_dc_mixed(&2, &mut bounded_doc)?;
        u32::encode_dc_mixed(&0, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(652)); // else
        bounded_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut bounded_doc)?;
        bounded_doc.push_char(DcChar::from_short(658)); // end if
        bounded_doc.push_char(DcChar::from_short(261));

        // Step 0 consumes 1 V2 checkpoint unit; step 1 consumes 1 unit (2 total).
        // Start with quota 1 so step 0 succeeds (`YieldFrame`), step 1 triggers `ComputeQuotaExhausted`,
        // and granting +50 via `PermissionDecision::Allow` resumes step 1 to completion.
        let tight_limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(1);
        let mut resumable_session =
            DcWasmSession::from_dc_wasm(&bounded_doc, &input, None)?
                .with_resource_limits(tight_limits);
        let mut allow_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            )
            .with_compute_quota_grant(50);
        let resumed_trace = allow_ctx.execute_wasm_session_default_with_trace(
            &mut resumable_session,
            &input,
        )?;
        assert!(!resumed_trace.result.broke_out_early);
        assert_eq!(resumed_trace.result.frames, vec![input.clone()]);
        assert_eq!(resumed_trace.result.output, input);
        assert!(resumed_trace.events.iter().any(|e| matches!(
            e,
            WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 1,
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: 1
                    }
                ),
                decision: PermissionDecision::Allow,
                ..
            }
        )));

        let mut replay_resumed_session =
            DcWasmSession::from_dc_wasm(&bounded_doc, &input, None)?
                .with_resource_limits(tight_limits);
        let mut replay_allow_ctx =
            ExecutionContext::new(false).with_compute_quota_grant(50);
        let replayed_resumed = replay_allow_ctx.replay_wasm_session_trace(
            &mut replay_resumed_session,
            &input,
            &resumed_trace,
        )?;
        assert_eq!(replayed_resumed, resumed_trace);

        // 5. Non-resource trap inside module `start` (`unreachable` = 0x00) is captured as
        //    `WasmTraceEvent::NonResourceTrap` at `after_logical_steps: 0` in `execute_wasm_bytes_with_trace`
        //    and verified during `replay_wasm_bytes_trace`.
        let trapping_start = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01,
            0x60, 0x00, 0x00, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00,
            0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y',
            0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x08, 0x01,
            0x00, 0x0a, 0x05, 0x01, 0x03, 0x00, 0x00, 0x0b,
        ];
        let start_trap_trace = deny_ctx.execute_wasm_bytes_with_trace(
            &trapping_start,
            &input,
            None,
            limits,
            |_p, d, _r| Ok(ExecutionContext::default_capability_response(d)),
        )?;
        assert!(start_trap_trace.result.broke_out_early);
        assert!(matches!(
            start_trap_trace.non_resource_trap(),
            Some((0, msg)) if msg.contains("start section")
        ));
        assert!(start_trap_trace.ensure_not_denied().is_err());
        let replayed_start_trap = replay_ctx.replay_wasm_bytes_trace(
            &trapping_start,
            &input,
            None,
            limits,
            &start_trap_trace,
        )?;
        assert_eq!(replayed_start_trap, start_trap_trace);
        Ok(())
    }


    #[crate::ctb_test]
    fn test_gate3_async_event_ordering_prefix_invariance_and_vertical_migration()
    -> Result<()> {
        use ctb_formats_dcstring::{
            DcChar, DcMixedEncode, DcWasmResourceLimits, LedgerNode,
        };

        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());

        // Build a 5-step Dc-WASM routine using mem[64] as phase counter (0..=4):
        // - Step 0 (phase 0): sets mem[64]=1, echoes input mailbox to output, returns 1 (YieldFrame #0)
        // - Step 1 (phase 1): sets mem[64]=2, echoes input mailbox to output, returns 2 (RequestCapability #1)
        // - Step 2 (phase 2): sets mem[64]=3, echoes capability #1 response to output, returns 1 (YieldFrame #1)
        // - Step 3 (phase 3): sets mem[64]=4, writes saved request at mem[128..136] to output, returns 2 (RequestCapability #2)
        // - Step 4 (phase 4): echoes capability #2 response to output, returns 0 (Complete)
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(260));
        doc.push_char(DcChar::from_short(262));
        doc.push_char(DcChar::from_short(280));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(263));

        // Default output mailbox (8..16) = current input mailbox (0..8)
        for (dst, src) in [(8i32, 0i32), (12, 4)] {
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&dst, &mut doc)?;
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&src, &mut doc)?;
            doc.push_char(DcChar::from_short(687));
            for imm in [0u32, 2, 0] {
                u32::encode_dc_mixed(&imm, &mut doc)?;
            }
            doc.push_char(DcChar::from_short(701));
            for imm in [0u32, 2, 0] {
                u32::encode_dc_mixed(&imm, &mut doc)?;
            }
        }

        // Helper closure to emit: if (mem[64] == phase) { mem[64] = phase + 1; ...; return status; } else { ... }
        let emit_phase_check =
            |out: &mut DcMstring, phase: i32| -> Result<()> {
                out.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&64, out)?;
                out.push_char(DcChar::from_short(687));
                for imm in [0u32, 2, 0] {
                    u32::encode_dc_mixed(&imm, out)?;
                }
                out.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&phase, out)?;
                out.push_char(DcChar::from_short(717)); // i32.eq
                out.push_char(DcChar::from_short(651)); // if (result i32)
                out.push_char(i32_dc);
                out.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&64, out)?;
                out.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&(phase + 1), out)?;
                out.push_char(DcChar::from_short(701));
                for imm in [0u32, 2, 0] {
                    u32::encode_dc_mixed(&imm, out)?;
                }
                Ok(())
            };

        // Phase 0: return 1 (YieldFrame #0 with initial input)
        emit_phase_check(&mut doc, 0)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut doc)?;
        doc.push_char(DcChar::from_short(652)); // else

        // Phase 1: return 2 (RequestCapability #1)
        emit_phase_check(&mut doc, 1)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut doc)?;
        doc.push_char(DcChar::from_short(652)); // else

        // Phase 2: return 1 (YieldFrame #1 with capability #1's response)
        emit_phase_check(&mut doc, 2)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut doc)?;
        doc.push_char(DcChar::from_short(652)); // else

        // Phase 3: return 2 (RequestCapability #2 with capability #1's response in mailbox)
        emit_phase_check(&mut doc, 3)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut doc)?;
        doc.push_char(DcChar::from_short(652)); // else

        // Phase 4: return 0 (Complete with capability #2's response)
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut doc)?;

        // Close all 4 nested `if` blocks and the literal container:
        for _ in 0..4 {
            doc.push_char(DcChar::from_short(658));
        }
        doc.push_char(DcChar::from_short(261));

        let mut req_input = DcMstring::new();
        req_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
        req_input.push_char(DcChar::from_char('r'));
        req_input.push_char(dc::DC_BOOLEAN_TRUE);

        let mut resp_first = DcMstring::new();
        resp_first.push_str("first_cap_ok");
        let mut resp_second_a = DcMstring::new();
        resp_second_a.push_str("second_cap_branch_A");
        let mut resp_second_b = DcMstring::new();
        resp_second_b.push_str("second_cap_branch_B");
        let resp_second_denied =
            ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record(
                "Host capability denied by execution policy",
            );

        let run_scenario =
            |second_resp: DcMstring| -> Result<WasmExecutionTrace> {
                let mut session =
                    DcWasmSession::from_dc_wasm(&doc, &req_input, None)?;
                let mut ctx = ExecutionContext::new(false)
                    .with_privilege_decision(
                        Privilege::FileIo,
                        PermissionDecision::Allow,
                    );
                let mut call_idx = 0usize;
                let first_clone = resp_first.clone();
                ctx.execute_wasm_session_with_trace(
                    &mut session,
                    &req_input,
                    |_priv, _dec, _raw| {
                        call_idx += 1;
                        if call_idx == 1 {
                            Ok(first_clone.clone())
                        } else {
                            Ok(second_resp.clone())
                        }
                    },
                )
            };

        let trace_a = run_scenario(resp_second_a.clone())?;
        let trace_b = run_scenario(resp_second_b.clone())?;
        let trace_denied = run_scenario(resp_second_denied.clone())?;

        // 1. Subsequent outputs diverge after delivery point #2 (step 3):
        assert_eq!(trace_a.result.output, resp_second_a);
        assert_eq!(trace_b.result.output, resp_second_b);
        assert_eq!(trace_denied.result.output, resp_second_denied);
        assert_ne!(trace_a.result.output, trace_b.result.output);
        assert_ne!(trace_a.result.output, trace_denied.result.output);

        // 2. Prefix invariance: all frames (`frames[0..2]`), all earlier events (`events[0..3]`),
        //    and the capability request emitted at step 3 (`events[3].request`) are bit-for-bit identical!
        assert_eq!(
            trace_a.result.frames,
            vec![req_input.clone(), resp_first.clone()]
        );
        assert_eq!(trace_a.result.frames, trace_b.result.frames);
        assert_eq!(trace_a.result.frames, trace_denied.result.frames);
        assert_eq!(trace_a.events[..3], trace_b.events[..3]);
        assert_eq!(trace_a.events[..3], trace_denied.events[..3]);
        match (
            &trace_a.events[3],
            &trace_b.events[3],
            &trace_denied.events[3],
        ) {
            (
                WasmTraceEvent::CapabilityInteraction {
                    request: req_a,
                    privilege: priv_a,
                    ..
                },
                WasmTraceEvent::CapabilityInteraction {
                    request: req_b,
                    privilege: priv_b,
                    ..
                },
                WasmTraceEvent::CapabilityInteraction {
                    request: req_c,
                    privilege: priv_c,
                    ..
                },
            ) => {
                assert_eq!(req_a, &resp_first);
                assert_eq!(req_a, req_b);
                assert_eq!(req_a, req_c);
                assert_eq!(
                    priv_a,
                    &Privilege::Unrecognized(Some(DcChar::from_char('f')))
                );
                assert_eq!(priv_a, priv_b);
                assert_eq!(priv_a, priv_c);
            }
            other => panic!(
                "Expected CapabilityInteraction at event[3], got {other:?}"
            ),
        }

        // 3. Replaying each trace reproduces the exact branch output and trace:
        for expected_trace in [&trace_a, &trace_b, &trace_denied] {
            let mut replay_session =
                DcWasmSession::from_dc_wasm(&doc, &req_input, None)?;
            let mut replay_ctx = ExecutionContext::new(false);
            let replayed = replay_ctx.replay_wasm_session_trace(
                &mut replay_session,
                &req_input,
                expected_trace,
            )?;
            assert_eq!(&replayed, expected_trace);
        }

        // 4. Vertical migration across generated System graph snapshots R1 < R2 (and R3 > R2 rejection):
        let shared = ctb_formats_dcstring::SeedGraphIndex::shared()?;
        let head_pin = shared.system_block_most_recent_node_id().unwrap();
        let prev_pin = head_pin.checked_sub(1).unwrap();
        for pin in [prev_pin, head_pin] {
            let mut pinned_doc = DcMstring::new();
            pinned_doc.push_char(
                dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            );
            pinned_doc.push_char(DcChar::from_u128(pin));
            for ch in doc.to_dc_string()?.chars() {
                pinned_doc.push_char(ch);
            }
            let pinned_nav =
                ctb_formats_dcstring::DcDocumentNavigator::from_mstr(
                    &pinned_doc,
                );
            assert_eq!(pinned_nav.document_most_recent_node_id(), Some(pin));
            let pinned_resolver = pinned_nav.effective_resolver();
            let mut pinned_session = DcWasmSession::from_dc_wasm_with_resolver(
                &doc,
                &req_input,
                Some(pin),
                pinned_resolver.as_ref(),
            )?;
            let mut replay_ctx = ExecutionContext::new(false);
            let replayed_pinned = replay_ctx.replay_wasm_session_trace(
                &mut pinned_session,
                &req_input,
                &trace_a,
            )?;
            assert_eq!(replayed_pinned, trace_a);
        }
        // Future pin R3 = head_pin + 1 must fail before any capability request is issued:
        let future_pin = head_pin.checked_add(1).unwrap();
        let mut future_doc = DcMstring::new();
        future_doc
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        future_doc.push_char(DcChar::from_u128(future_pin));
        for ch in doc.to_dc_string()?.chars() {
            future_doc.push_char(ch);
        }
        assert!(
            DcWasmSession::from_dc_wasm(&future_doc, &req_input, None).is_err(),
            "Future Dc 641 snapshot pin must be rejected before execution"
        );

        let _ = (
            DcWasmResourceLimits::default(),
            LedgerNode {
                id: 0,
                tokens: Vec::new(),
                comment: String::new(),
                created_ns: None,
            },
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_wasm_substitute_cross_backend_trace_replay_parity() -> Result<()> {
        use ctb_formats_dcstring::converters::wasm::{
            DcWasmExecutionBackend, compile_system_subject_wasm_bytes,
        };
        use ctb_formats_dcstring::stagel3::seed_linker::{
            bundle_dc_module_for_wasm_converter,
            sl3_to_dc_tokens_with_seed_graph,
        };
        use ctb_formats_dcstring::syntax::default_syntax_resolver;
        use ctb_formats_dcstring::{
            DcWasmResourceLimits, WasmResourceInterruption,
        };

        ctb_wasm_substitutes::ensure_registered();
        let resolver = default_syntax_resolver();
        let sg = SeedGraphIndex::shared()?;
        let f1680_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Format(1680),
            resolver.as_ref(),
        )?;

        let tiny_sl3 = "v/l/u8/step l/u8/input :: concat b\"ok:\" /input.\n";
        let entry_tokens = sl3_to_dc_tokens_with_seed_graph(tiny_sl3, sg)?;
        let bundled = bundle_dc_module_for_wasm_converter(
            &entry_tokens,
            sg,
            resolver.as_ref(),
        )?;
        let mut input_doc = DcMstring::new();
        for &tok in &bundled {
            input_doc.push_char(tok);
        }

        let base_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(50_000_000)
            .with_max_memory_pages(512)
            .with_max_step_output_bytes(8 * 1024 * 1024)
            .with_max_session_output_bytes(16 * 1024 * 1024);

        let mut measure_session =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &f1680_wasm,
                &input_doc,
                None,
                base_limits,
                DcWasmExecutionBackend::Auto,
            )?;
        assert!(measure_session.used_native_substitute());
        let mut measure_ctx = ExecutionContext::new(false);
        let full_trace = measure_ctx.execute_wasm_session_default_with_trace(
            &mut measure_session,
            &input_doc,
        )?;
        let full_total = measure_session.total_instructions_executed();
        assert!(full_total > 10 && !full_trace.result.broke_out_early);

        let tight_quota = (full_total / 2).max(1);
        let tight_limits =
            base_limits.with_max_instructions_per_step(tight_quota);
        let grant = full_total.saturating_mul(2);

        // 1. Record trace on NativeSubstitute (`Auto`), then replay on `ForceTinyWasm`.
        let mut s_native =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &f1680_wasm,
                &input_doc,
                None,
                tight_limits,
                DcWasmExecutionBackend::Auto,
            )?;
        assert!(s_native.used_native_substitute());
        let mut ctx_native = ExecutionContext::new(false)
            .with_compute_quota_grant(grant)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            );
        let trace_native = ctx_native.execute_wasm_session_default_with_trace(
            &mut s_native,
            &input_doc,
        )?;
        assert!(!trace_native.result.broke_out_early);
        assert!(trace_native.events.iter().any(|ev| {
            matches!(
                ev,
                WasmTraceEvent::ResourceInterruption {
                    interruption: Some(
                        WasmResourceInterruption::ComputeQuotaExhausted { .. }
                    ),
                    decision: PermissionDecision::Allow,
                    ..
                }
            )
        }));

        let mut s_replay_tw =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &f1680_wasm,
                &input_doc,
                None,
                tight_limits,
                DcWasmExecutionBackend::ForceTinyWasm,
            )?;
        assert!(!s_replay_tw.used_native_substitute());
        let mut replay_tw_ctx =
            ExecutionContext::new(false).with_compute_quota_grant(grant);
        let replayed_on_tw = replay_tw_ctx.replay_wasm_session_trace(
            &mut s_replay_tw,
            &input_doc,
            &trace_native,
        )?;
        assert_eq!(replayed_on_tw, trace_native);

        // 2. Record trace on `ForceTinyWasm`, verify equality, and replay on `Auto`.
        let mut s_tw = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            &f1680_wasm,
            &input_doc,
            None,
            tight_limits,
            DcWasmExecutionBackend::ForceTinyWasm,
        )?;
        assert!(!s_tw.used_native_substitute());
        let mut ctx_tw = ExecutionContext::new(false)
            .with_compute_quota_grant(grant)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            );
        let trace_tw = ctx_tw
            .execute_wasm_session_default_with_trace(&mut s_tw, &input_doc)?;
        assert_eq!(trace_tw, trace_native);

        let mut s_replay_native =
            DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                &f1680_wasm,
                &input_doc,
                None,
                tight_limits,
                DcWasmExecutionBackend::Auto,
            )?;
        assert!(s_replay_native.used_native_substitute());
        let mut replay_native_ctx =
            ExecutionContext::new(false).with_compute_quota_grant(grant);
        let replayed_on_native = replay_native_ctx.replay_wasm_session_trace(
            &mut s_replay_native,
            &input_doc,
            &trace_tw,
        )?;
        assert_eq!(replayed_on_native, trace_tw);

        Ok(())
    }
}
