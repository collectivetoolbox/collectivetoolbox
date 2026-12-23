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

//! Log-driven deterministic session replay engine on [`ExecutionContext`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl ExecutionContext {
    /// Re-executes `session` from scratch using only the minimal inputs and
    /// ordered host interruption responses recorded in `log`.
    ///
    /// Pure `Dc 1939 "Minimal query of system graph"` and
    /// `Dc 1940 "Execute pure WASM program"` capability calls execute live
    /// against the pinned System graph snapshot (when available on the active
    /// resolver), while effectful capabilities, compute-quota grants, external
    /// host step interruptions, and host terminations consume
    /// `log.host_responses` in exact chronological order.
    ///
    /// # Errors
    /// Returns an error if `log.schema_version` or the encoded resource
    /// accounting version is unsupported, if an interruption occurs without a
    /// matching recorded host response, or if trailing recorded host responses
    /// remain unconsumed when execution finishes.
    pub fn replay_wasm_session_from_log(
        &mut self,
        session: &mut DcWasmSession,
        log: &WasmReplayLog,
        resolver: Option<&dyn SyntaxRuleResolver>,
    ) -> Result<WasmExecutionTrace> {
        let outcome = self.replay_wasm_session_prefix_from_log(
            session, log, None, None, resolver,
        )?;
        Ok(outcome.trace)
    }

    /// Replays a [`WasmReplayLog`] up to an optional `max_host_responses` and/or
    /// `max_logical_steps` boundary while keeping `session` live so interactive
    /// "time machine" callers can inspect intermediate state and diverge into live
    /// execution under outer (`HEAD`) supervisor quotas.
    ///
    /// # Errors
    /// Returns an error if `log` is malformed or diverges before reaching the
    /// requested prefix boundary.
    #[allow(
        clippy::too_many_lines,
        reason = "Unified watched + prefix-diverging replay state machine with dual inner/outer quota enforcement"
    )]
    pub fn replay_wasm_session_prefix_from_log(
        &mut self,
        session: &mut DcWasmSession,
        log: &WasmReplayLog,
        max_host_responses: Option<usize>,
        max_logical_steps: Option<usize>,
        resolver: Option<&dyn SyntaxRuleResolver>,
    ) -> Result<WasmPrefixReplayOutcome> {
        let is_bounded_prefix =
            max_host_responses.is_some() || max_logical_steps.is_some();
        ctb_wasm_substitutes::ensure_registered();
        let (resolved_log_pin, recorded_limits, runnable_pairs) =
            log.validate_enforceable_for_replay(resolver)?;
        let recorded_accounting_version = recorded_limits.accounting_version;
        let (raw_resp_indices, runnable_responses): (
            Vec<usize>,
            Vec<WasmReplayHostResponse>,
        ) = runnable_pairs.into_iter().unzip();
        let raw_total_responses = log.host_responses.as_slice().len();
        let consumed_raw_at = |cur_idx: usize| -> usize {
            // Reason for fallback: once all runnable responses are consumed, all
            // raw `log.host_responses` (including trailing ancillary observation
            // envelopes) have been processed.
            raw_resp_indices
                .get(cur_idx)
                .copied()
                .unwrap_or(raw_total_responses)
        };

        match (session.most_recent_node_id(), resolved_log_pin) {
            (Some(sess_pin), Some(log_pin)) => {
                ensure!(
                    sess_pin <= log_pin,
                    "Contradictory replay session pin: session pin l{sess_pin} exceeds recorded WasmReplayLog Dc 1946 pin l{log_pin}"
                );
            }
            (Some(sess_pin), None) => {
                bail!(
                    "Contradictory replay session pin: session carries pin l{sess_pin}, but WasmReplayLog Dc 1946 recorded unpinned (Dc 316)"
                );
            }
            (None, Some(_log_pin)) => {
                // Keep `session.most_recent_node_id()` as `None` when the WASM session itself
                // was recorded with an unpinned mailbox (`0`), while `eff_pin_opt` below still
                // narrows `active_resolver` to `_log_pin` for host System-graph queries.
            }
            (None, None) => {}
        }

        if session.total_instructions_executed() == 0 {
            if recorded_accounting_version
                == WASM_V2_BYTECODE_ACCOUNTING_VERSION
                && session.used_native_substitute()
            {
                let raw_wasm = session
                    .materialize_raw_wasm_bytes()?
                    .context(
                        "Cannot replay V2 accounting_version log on a native-substitute session without raw or lazy-compiled WASM bytes",
                    )?;
                let pin_id = session.most_recent_node_id();
                *session = DcWasmSession::from_wasm_bytes_with_limits_and_backend(
                    &raw_wasm,
                    &log.initial_input,
                    pin_id,
                    recorded_limits,
                    DcWasmExecutionBackend::ForceTinyWasm,
                )?;
            } else {
                session.set_resource_limits(recorded_limits);
            }
            let replay_shared_quota = match session.shared_task_quota() {
                Some(existing) => {
                    existing.stage_boundary_limits(recorded_limits)?;
                    let _ = existing.apply_staged_boundary_limits()?;
                    existing
                }
                None => ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
                    recorded_limits,
                ),
            };
            session.set_shared_task_quota(replay_shared_quota)?;
        }

        let eff_pin_opt =
            session.most_recent_node_id().or(resolved_log_pin);
        let mut narrowing_blocked: Option<WasmGraphResolutionBlocked> = None;
        let owned_resolver = if let Some(caller_res) = resolver {
            if let Some(pin_id) = eff_pin_opt
                && let Some(sg) = caller_res.seed_graph()
                && let Some(wm) = sg.system_block_most_recent_node_id()
            {
                ensure!(
                    wm >= pin_id,
                    "Replay resolver snapshot watermark (l{wm}) is older than recorded replay pin l{pin_id}"
                );
                if wm > pin_id {
                    if !sg.is_from_asset_bundle() {
                        let pinned_sg = std::sync::Arc::new(
                            ctb_formats_dcstring::SeedGraphIndex::from_nodes_at_most_recent(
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
                        match ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(
                            pin_id,
                        ) {
                            Ok(pinned) => Some(pinned),
                            Err(err) => {
                                narrowing_blocked = Some(
                                    WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                                        detail: format!("{err:#}"),
                                    },
                                );
                                None
                            }
                        }
                    }
                } else {
                    None
                }
            } else {
                None
            }
        } else if let Some(pin_id) = eff_pin_opt {
            match ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(
                pin_id,
            ) {
                Ok(pinned) => Some(pinned),
                Err(err) => {
                    narrowing_blocked = Some(
                        WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                            detail: format!("{err:#}"),
                        },
                    );
                    Some(
                        ctb_formats_dcstring::syntax::default_syntax_resolver()
                            .clone(),
                    )
                }
            }
        } else {
            Some(
                ctb_formats_dcstring::syntax::default_syntax_resolver().clone(),
            )
        };
        let active_resolver: &dyn SyntaxRuleResolver =
            if let Some(ref owned) = owned_resolver {
                owned.as_ref()
            } else if let Some(res) = resolver {
                res
            } else {
                unreachable!(
                    "owned_resolver is always populated when resolver is None"
                )
            };

        let replay_backend = if recorded_accounting_version
            == WASM_V2_BYTECODE_ACCOUNTING_VERSION
        {
            DcWasmExecutionBackend::ForceTinyWasm
        } else {
            DcWasmExecutionBackend::Auto
        };
        let max_trace_bytes = recorded_limits.max_trace_bytes;
        let mut outer_limit =
            self.outer_supervisor_limits.map(|l| l.max_instructions_per_step);
        session.set_outer_compute_quota_limit(outer_limit);
        let shared_quota = session.shared_task_quota();
        let mut frames = Vec::new();
        let mut events = Vec::new();
        let mut cumulative_trace_bytes = 0usize;
        let mut last_interrupted_op: Option<(u64, u64)> = None;
        let mut resp_idx = 0usize;

        let finish_full =
            |trace: WasmExecutionTrace,
             consumed_idx: usize,
             steps: usize|
             -> WasmPrefixReplayOutcome {
                WasmPrefixReplayOutcome {
                    trace,
                    consumed_host_responses: consumed_raw_at(consumed_idx),
                    completed_logical_steps: steps,
                    paused_for_live_divergence: false,
                    pending_capability_request: None,
                }
            };

        let consume_terminal_resource_error =
            |this: &Self,
             session_opt: Option<&DcWasmSession>,
             err: anyhow::Error,
             step_idx: usize,
             cur_resp_idx: &mut usize,
             frames_vec: Vec<DcMstring>,
             mut events_vec: Vec<WasmTraceEvent>,
             mut trace_bytes: usize,
             interrupted_op: Option<(u64, u64)>|
             -> Result<WasmPrefixReplayOutcome> {
                if let Some(interruption) =
                    err.downcast_ref::<WasmResourceInterruption>().cloned()
                {
                    let Some(WasmReplayHostResponse::InterruptionTermination(
                        decision,
                    )) = runnable_responses.get(*cur_resp_idx)
                    else {
                        bail!(
                            "Replay hit terminal VM resource interruption ({interruption}) at logical step {step_idx}, expected InterruptionTermination in replay log"
                        );
                    };
                    *cur_resp_idx = cur_resp_idx.saturating_add(1);
                    let _ = this.push_trace_event_bounded_with_decision(
                        &mut events_vec,
                        &mut trace_bytes,
                        max_trace_bytes,
                        step_idx,
                        WasmTraceEvent::ResourceInterruption {
                            after_logical_steps: step_idx,
                            interruption: Some(interruption),
                            decision: *decision,
                            quota_layer: None,
                            granted_units: None,
                        },
                        Some(*decision),
                    );
                } else {
                    let _ = this.push_trace_event_bounded_with_decision(
                        &mut events_vec,
                        &mut trace_bytes,
                        max_trace_bytes,
                        step_idx,
                        WasmTraceEvent::NonResourceTrap {
                            after_logical_steps: step_idx,
                            trap_message: format!("{err:#}"),
                        },
                        Some(PermissionDecision::BreakOutResumeNext),
                    );
                }
                if !is_bounded_prefix {
                    ensure!(
                        *cur_resp_idx == runnable_responses.len(),
                        "Replay terminated at logical step {step_idx} with {} unconsumed host interruption response(s)",
                        runnable_responses.len().saturating_sub(*cur_resp_idx)
                    );
                }
                Ok(finish_full(
                    this.build_trace(
                        session_opt,
                        recorded_limits,
                        WasmExecutionResult {
                            output: DcMstring::new(),
                            frames: frames_vec,
                            broke_out_early: true,
                        },
                        events_vec,
                        trace_bytes,
                        interrupted_op,
                    ),
                    *cur_resp_idx,
                    step_idx,
                ))
            };

        if let Err(err) =
            session.provide_input_bytes(log.initial_input.payload_bytes())
        {
            return consume_terminal_resource_error(
                self,
                Some(session),
                err,
                0,
                &mut resp_idx,
                frames,
                events,
                cumulative_trace_bytes,
                last_interrupted_op,
            );
        }

        let mut logical_step = 0usize;
        let mut preempt_was_armed = false;
        loop {
            if !session.is_paused_mid_step()
                && max_logical_steps.is_some_and(|max_s| logical_step >= max_s)
            {
                if preempt_was_armed {
                    let _ = session.set_preempt_target_op(None);
                }
                return Ok(WasmPrefixReplayOutcome {
                    trace: self.build_trace(
                        Some(session),
                        recorded_limits,
                        WasmExecutionResult {
                            output: DcMstring::new(),
                            frames,
                            broke_out_early: true,
                        },
                        events,
                        cumulative_trace_bytes,
                        last_interrupted_op,
                    ),
                    consumed_host_responses: consumed_raw_at(resp_idx),
                    completed_logical_steps: logical_step,
                    paused_for_live_divergence: true,
                    pending_capability_request: None,
                });
            }
            let step_u64 = u64::try_from(logical_step)
                .context("Logical step count exceeds u64")?;
            if !session.is_paused_mid_step() {
                if let Some(WasmReplayHostResponse::ExternalStepInterruption {
                    after_logical_steps,
                    decision,
                }) = runnable_responses.get(resp_idx)
                    && *after_logical_steps == step_u64
                {
                    if max_host_responses
                        .is_some_and(|max_r| consumed_raw_at(resp_idx) >= max_r)
                    {
                        return Ok(WasmPrefixReplayOutcome {
                            trace: self.build_trace(
                                Some(session),
                                recorded_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ),
                            consumed_host_responses: consumed_raw_at(resp_idx),
                            completed_logical_steps: logical_step,
                            paused_for_live_divergence: true,
                            pending_capability_request: None,
                        });
                    }
                    resp_idx = resp_idx.saturating_add(1);
                    let _ = self.push_trace_event_bounded_with_decision(
                        &mut events,
                        &mut cumulative_trace_bytes,
                        max_trace_bytes,
                        logical_step,
                        WasmTraceEvent::ResourceInterruption {
                            after_logical_steps: logical_step,
                            interruption: None,
                            decision: *decision,
                            quota_layer: None,
                            granted_units: None,
                        },
                        Some(*decision),
                    );
                    if *decision == PermissionDecision::Allow {
                        continue;
                    }
                    if !is_bounded_prefix {
                        ensure!(
                            resp_idx == runnable_responses.len(),
                            "Replay terminated on ExternalStepInterruption at step {logical_step} with {} unconsumed host response(s)",
                            runnable_responses.len().saturating_sub(resp_idx)
                        );
                    }
                    return Ok(finish_full(
                        self.build_trace(
                            Some(session),
                            recorded_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames,
                                broke_out_early: true,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ),
                        resp_idx,
                        logical_step,
                    ));
                }

                if let Some(WasmReplayHostResponse::PushEvent {
                    after_logical_steps,
                    op_ordinal: None,
                    payload,
                }) = runnable_responses.get(resp_idx)
                    && *after_logical_steps == step_u64
                {
                    if max_host_responses
                        .is_some_and(|max_r| consumed_raw_at(resp_idx) >= max_r)
                    {
                        return Ok(WasmPrefixReplayOutcome {
                            trace: self.build_trace(
                                Some(session),
                                recorded_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ),
                            consumed_host_responses: consumed_raw_at(resp_idx),
                            completed_logical_steps: logical_step,
                            paused_for_live_divergence: true,
                            pending_capability_request: None,
                        });
                    }
                    let push_payload = payload.clone();
                    resp_idx = resp_idx.saturating_add(1);
                    let exceeded_override = match runnable_responses.get(resp_idx)
                    {
                        Some(WasmReplayHostResponse::InterruptionTermination(
                            d,
                        )) => Some(*d),
                        _ => None,
                    };
                    if self
                        .push_trace_event_bounded_with_decision(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::PushEvent {
                                after_logical_steps: logical_step,
                                op_ordinal: None,
                                payload: push_payload.clone(),
                            },
                            exceeded_override,
                        )
                        .is_err()
                    {
                        if exceeded_override.is_some() {
                            resp_idx = resp_idx.saturating_add(1);
                        }
                        if !is_bounded_prefix {
                            ensure!(
                                resp_idx == runnable_responses.len(),
                                "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                runnable_responses.len().saturating_sub(resp_idx)
                            );
                        }
                        return Ok(finish_full(
                            self.build_trace(
                                Some(session),
                                recorded_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ),
                            resp_idx,
                            logical_step,
                        ));
                    }
                    if let Err(err) = session.deliver_push_event(&push_payload) {
                        return consume_terminal_resource_error(
                            self,
                            Some(session),
                            err,
                            logical_step,
                            &mut resp_idx,
                            frames,
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        );
                    }
                    continue;
                }
            }

            if !session.is_paused_on_preempt() {
                if let Some(WasmReplayHostResponse::PushEvent {
                    after_logical_steps,
                    op_ordinal: Some(target_op),
                    ..
                }) = runnable_responses.get(resp_idx)
                    && *after_logical_steps == step_u64
                {
                    session.set_preempt_target_op(Some(*target_op))?;
                    preempt_was_armed = true;
                } else if preempt_was_armed {
                    session.set_preempt_target_op(None)?;
                    preempt_was_armed = false;
                }
            }

            let step_outcome = match session.step() {
                Ok(outcome) => outcome,
                Err(err) => {
                    if let Some(WasmPreemptCheckpointReached {
                        op_ordinal,
                        ..
                    }) = err
                        .downcast_ref::<WasmPreemptCheckpointReached>()
                        .copied()
                    {
                        if max_host_responses.is_some_and(|max_r| {
                            consumed_raw_at(resp_idx) >= max_r
                        }) {
                            return Ok(WasmPrefixReplayOutcome {
                                trace: self.build_trace(
                                    Some(session),
                                    recorded_limits,
                                    WasmExecutionResult {
                                        output: DcMstring::new(),
                                        frames,
                                        broke_out_early: true,
                                    },
                                    events,
                                    cumulative_trace_bytes,
                                    last_interrupted_op,
                                ),
                                consumed_host_responses: consumed_raw_at(
                                    resp_idx,
                                ),
                                completed_logical_steps: logical_step,
                                paused_for_live_divergence: true,
                                pending_capability_request: None,
                            });
                        }
                        let Some(WasmReplayHostResponse::PushEvent {
                            after_logical_steps,
                            op_ordinal: Some(exp_op),
                            payload,
                        }) = runnable_responses.get(resp_idx)
                        else {
                            bail!(
                                "Replay hit intra-step preempt checkpoint op_ordinal {op_ordinal} at logical step {logical_step} without a matching PushEvent in replay log"
                            );
                        };
                        ensure!(
                            *after_logical_steps == step_u64
                                && *exp_op == op_ordinal,
                            "Replay intra-step PushEvent mismatch: paused at (step {logical_step}, op {op_ordinal}), expected (step {after_logical_steps}, op {exp_op})"
                        );
                        let push_payload = payload.clone();
                        resp_idx = resp_idx.saturating_add(1);
                        let exceeded_override =
                            match runnable_responses.get(resp_idx) {
                                Some(
                                    WasmReplayHostResponse::InterruptionTermination(
                                        d,
                                    ),
                                ) => Some(*d),
                                _ => None,
                            };
                        if self
                            .push_trace_event_bounded_with_decision(
                                &mut events,
                                &mut cumulative_trace_bytes,
                                max_trace_bytes,
                                logical_step,
                                WasmTraceEvent::PushEvent {
                                    after_logical_steps: logical_step,
                                    op_ordinal: Some(op_ordinal),
                                    payload: push_payload.clone(),
                                },
                                exceeded_override,
                            )
                            .is_err()
                        {
                            if exceeded_override.is_some() {
                                resp_idx = resp_idx.saturating_add(1);
                            }
                            if !is_bounded_prefix {
                                ensure!(
                                    resp_idx == runnable_responses.len(),
                                    "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                    runnable_responses
                                        .len()
                                        .saturating_sub(resp_idx)
                                );
                            }
                            return Ok(finish_full(
                                self.build_trace(
                                    Some(session),
                                    recorded_limits,
                                    WasmExecutionResult {
                                        output: DcMstring::new(),
                                        frames,
                                        broke_out_early: true,
                                    },
                                    events,
                                    cumulative_trace_bytes,
                                    last_interrupted_op,
                                ),
                                resp_idx,
                                logical_step,
                            ));
                        }
                        if let Err(push_err) =
                            session.deliver_push_event(&push_payload)
                        {
                            return consume_terminal_resource_error(
                                self,
                                Some(session),
                                push_err,
                                logical_step,
                                &mut resp_idx,
                                frames,
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            );
                        }
                        if let Some(WasmReplayHostResponse::PushEvent {
                            after_logical_steps: next_step,
                            op_ordinal: Some(next_op),
                            ..
                        }) = runnable_responses.get(resp_idx)
                            && *next_step == step_u64
                        {
                            session.set_preempt_target_op(Some(*next_op))?;
                            preempt_was_armed = true;
                        } else {
                            session.set_preempt_target_op(None)?;
                            preempt_was_armed = false;
                        }
                        continue;
                    }
                    if let Some(WasmOuterComputeQuotaExhausted { limit }) =
                        err.downcast_ref::<WasmOuterComputeQuotaExhausted>()
                            .copied()
                    {
                        let decision = self.request_quota_permission(
                            QuotaLayer::OuterSupervisor,
                        );
                        if decision == PermissionDecision::Allow {
                            let grant = self.compute_quota_grant.max(1);
                            session.increase_outer_compute_quota(grant);
                            outer_limit = Some(limit.saturating_add(grant));
                            continue;
                        }
                        let _ = self.push_trace_event_bounded(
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
                                quota_layer: Some(QuotaLayer::OuterSupervisor),
                                granted_units: None,
                            },
                        );
                        return Ok(finish_full(
                            self.build_trace(
                                Some(session),
                                recorded_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ),
                            resp_idx,
                            logical_step,
                        ));
                    }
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
                        if max_host_responses
                            .is_some_and(|max_r| consumed_raw_at(resp_idx) >= max_r)
                        {
                            return Ok(WasmPrefixReplayOutcome {
                                trace: self.build_trace(
                                    Some(session),
                                    recorded_limits,
                                    WasmExecutionResult {
                                        output: DcMstring::new(),
                                        frames,
                                        broke_out_early: true,
                                    },
                                    events,
                                    cumulative_trace_bytes,
                                    last_interrupted_op,
                                ),
                                consumed_host_responses: consumed_raw_at(resp_idx),
                                completed_logical_steps: logical_step,
                                paused_for_live_divergence: true,
                                pending_capability_request: None,
                            });
                        }
                        match runnable_responses.get(resp_idx) {
                            Some(
                                WasmReplayHostResponse::ComputeQuotaGrant(
                                    grant,
                                ),
                            ) => {
                                resp_idx = resp_idx.saturating_add(1);
                                let exceeded_override = match log
                                    .host_responses
                                    .get(resp_idx)
                                {
                                    Some(WasmReplayHostResponse::InterruptionTermination(d)) => Some(*d),
                                    _ => None,
                                };
                                if self
                                    .push_trace_event_bounded_with_decision(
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
                                            decision: PermissionDecision::Allow,
                                            quota_layer: Some(
                                                QuotaLayer::PinnedDocument,
                                            ),
                                            granted_units: Some((*grant).max(1)),
                                        },
                                        exceeded_override,
                                    )
                                    .is_err()
                                {
                                    if exceeded_override.is_some() {
                                        resp_idx = resp_idx.saturating_add(1);
                                    }
                                    if !is_bounded_prefix {
                                        ensure!(
                                            resp_idx == runnable_responses.len(),
                                            "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                            log.host_responses
                                                .len()
                                                .saturating_sub(resp_idx)
                                        );
                                    }
                                    return Ok(finish_full(
                                        self.build_trace(
                                            Some(session),
                                            recorded_limits,
                                            WasmExecutionResult {
                                                output: DcMstring::new(),
                                                frames,
                                                broke_out_early: true,
                                            },
                                            events,
                                            cumulative_trace_bytes,
                                            last_interrupted_op,
                                        ),
                                        resp_idx,
                                        logical_step,
                                    ));
                                }
                                session
                                    .increase_compute_quota((*grant).max(1));
                                while let Some(cur_outer_limit) = outer_limit
                                    && session.total_instructions_executed()
                                        > cur_outer_limit
                                {
                                    let decision = self
                                        .request_quota_permission(
                                            QuotaLayer::OuterSupervisor,
                                        );
                                    if decision == PermissionDecision::Allow {
                                        let grant =
                                            self.compute_quota_grant.max(1);
                                        session.increase_outer_compute_quota(
                                            grant,
                                        );
                                        outer_limit = Some(
                                            cur_outer_limit
                                                .saturating_add(grant),
                                        );
                                    } else {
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
                                                quota_layer: Some(
                                                    QuotaLayer::OuterSupervisor,
                                                ),
                                                granted_units: None,
                                            },
                                        );
                                        return Ok(finish_full(
                                            self.build_trace(
                                                Some(session),
                                                recorded_limits,
                                                WasmExecutionResult {
                                                    output: DcMstring::new(),
                                                    frames,
                                                    broke_out_early: true,
                                                },
                                                events,
                                                cumulative_trace_bytes,
                                                last_interrupted_op,
                                            ),
                                            resp_idx,
                                            logical_step,
                                        ));
                                    }
                                }
                                continue;
                            }
                            Some(
                                WasmReplayHostResponse::InterruptionTermination(
                                    decision,
                                ),
                            ) => {
                                resp_idx = resp_idx.saturating_add(1);
                                let _ = self
                                    .push_trace_event_bounded_with_decision(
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
                                            decision: *decision,
                                            quota_layer: Some(
                                                QuotaLayer::PinnedDocument,
                                            ),
                                            granted_units: None,
                                        },
                                        Some(*decision),
                                    );
                                if !is_bounded_prefix {
                                    ensure!(
                                        resp_idx == runnable_responses.len(),
                                        "Replay terminated on ComputeQuotaExhausted with {} unconsumed host response(s)",
                                        log.host_responses
                                            .len()
                                            .saturating_sub(resp_idx)
                                    );
                                }
                                return Ok(finish_full(
                                    self.build_trace(
                                        Some(session),
                                        recorded_limits,
                                        WasmExecutionResult {
                                            output: DcMstring::new(),
                                            frames,
                                            broke_out_early: true,
                                        },
                                        events,
                                        cumulative_trace_bytes,
                                        last_interrupted_op,
                                    ),
                                    resp_idx,
                                    logical_step,
                                ));
                            }
                            other => {
                                bail!(
                                    "Replay hit ComputeQuotaExhausted {{ limit: {limit} }} at logical step {logical_step}, expected ComputeQuotaGrant or InterruptionTermination, found {other:?}"
                                );
                            }
                        }
                    }
                    return consume_terminal_resource_error(
                        self,
                        Some(session),
                        err,
                        logical_step,
                        &mut resp_idx,
                        frames,
                        events,
                        cumulative_trace_bytes,
                        last_interrupted_op,
                    );
                }
            };

            while let Some(cur_outer_limit) = outer_limit
                && session.total_instructions_executed() > cur_outer_limit
            {
                let decision = self
                    .request_quota_permission(QuotaLayer::OuterSupervisor);
                if decision == PermissionDecision::Allow {
                    let grant = self.compute_quota_grant.max(1);
                    session.increase_outer_compute_quota(grant);
                    outer_limit = Some(cur_outer_limit.saturating_add(grant));
                } else {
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
                            quota_layer: Some(QuotaLayer::OuterSupervisor),
                            granted_units: None,
                        },
                    );
                    return Ok(finish_full(
                        self.build_trace(
                            Some(session),
                            recorded_limits,
                            WasmExecutionResult {
                                output: DcMstring::new(),
                                frames,
                                broke_out_early: true,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ),
                        resp_idx,
                        logical_step,
                    ));
                }
            }

            match step_outcome {
                WasmStepOutcome::Complete(output) => {
                    let exceeded_override = match log
                        .host_responses
                        .get(resp_idx)
                    {
                        Some(
                            WasmReplayHostResponse::InterruptionTermination(d),
                        ) => Some(*d),
                        _ => None,
                    };
                    if self
                        .push_trace_event_bounded_with_decision(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::Complete {
                                logical_step,
                                output: output.clone(),
                            },
                            exceeded_override,
                        )
                        .is_err()
                    {
                        if exceeded_override.is_some() {
                            resp_idx = resp_idx.saturating_add(1);
                        }
                        if !is_bounded_prefix {
                            ensure!(
                                resp_idx == runnable_responses.len(),
                                "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                runnable_responses.len().saturating_sub(resp_idx)
                            );
                        }
                        return Ok(finish_full(
                            self.build_trace(
                                Some(session),
                                recorded_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ),
                            resp_idx,
                            logical_step,
                        ));
                    }
                    if !is_bounded_prefix {
                        ensure!(
                            resp_idx == runnable_responses.len(),
                            "Replay completed at logical step {logical_step} with {} unconsumed host interruption response(s)",
                            runnable_responses.len().saturating_sub(resp_idx)
                        );
                    }
                    return Ok(finish_full(
                        self.build_trace(
                            Some(session),
                            recorded_limits,
                            WasmExecutionResult {
                                output,
                                frames,
                                broke_out_early: false,
                            },
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        ),
                        resp_idx,
                        logical_step,
                    ));
                }
                WasmStepOutcome::YieldFrame(frame) => {
                    let exceeded_override = match log
                        .host_responses
                        .get(resp_idx)
                    {
                        Some(
                            WasmReplayHostResponse::InterruptionTermination(d),
                        ) => Some(*d),
                        _ => None,
                    };
                    if self
                        .push_trace_event_bounded_with_decision(
                            &mut events,
                            &mut cumulative_trace_bytes,
                            max_trace_bytes,
                            logical_step,
                            WasmTraceEvent::YieldFrame {
                                logical_step,
                                frame: frame.clone(),
                            },
                            exceeded_override,
                        )
                        .is_err()
                    {
                        if exceeded_override.is_some() {
                            resp_idx = resp_idx.saturating_add(1);
                        }
                        if !is_bounded_prefix {
                            ensure!(
                                resp_idx == runnable_responses.len(),
                                "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                runnable_responses.len().saturating_sub(resp_idx)
                            );
                        }
                        return Ok(finish_full(
                            self.build_trace(
                                Some(session),
                                recorded_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ),
                            resp_idx,
                            logical_step,
                        ));
                    }
                    frames.push(frame);
                    logical_step = logical_step.saturating_add(1);
                }
                WasmStepOutcome::RequestCapability(req_dc) => {
                    let privilege = Privilege::from_request_dc_with_resolver(
                        &req_dc,
                        active_resolver,
                    );
                    if privilege.is_deterministic_graph_or_pure_wasm() {
                        let policy_decision =
                            self.request_permission(&privilege);
                        if policy_decision != PermissionDecision::Allow {
                            let reason =
                                WasmGraphResolutionBlocked::PolicyBlocked {
                                    detail: format!(
                                        "Host policy set {privilege:?} to {policy_decision:?}"
                                    ),
                                };
                            let _ = self.push_trace_event_bounded(
                                &mut events,
                                &mut cumulative_trace_bytes,
                                max_trace_bytes,
                                logical_step,
                                WasmTraceEvent::GraphResolutionBlocked {
                                    logical_step,
                                    privilege,
                                    request: req_dc.clone(),
                                    reason,
                                },
                            );
                            return Ok(WasmPrefixReplayOutcome {
                                trace: self.build_trace(
                                    Some(session),
                                    recorded_limits,
                                    WasmExecutionResult {
                                        output: DcMstring::new(),
                                        frames,
                                        broke_out_early: true,
                                    },
                                    events,
                                    cumulative_trace_bytes,
                                    last_interrupted_op,
                                ),
                                consumed_host_responses: consumed_raw_at(resp_idx),
                                completed_logical_steps: logical_step,
                                paused_for_live_divergence: false,
                                pending_capability_request: Some(req_dc),
                            });
                        }
                        if let Some(ref blocked) = narrowing_blocked {
                            let _ = self.push_trace_event_bounded(
                                &mut events,
                                &mut cumulative_trace_bytes,
                                max_trace_bytes,
                                logical_step,
                                WasmTraceEvent::GraphResolutionBlocked {
                                    logical_step,
                                    privilege,
                                    request: req_dc.clone(),
                                    reason: blocked.clone(),
                                },
                            );
                            return Ok(WasmPrefixReplayOutcome {
                                trace: self.build_trace(
                                    Some(session),
                                    recorded_limits,
                                    WasmExecutionResult {
                                        output: DcMstring::new(),
                                        frames,
                                        broke_out_early: true,
                                    },
                                    events,
                                    cumulative_trace_bytes,
                                    last_interrupted_op,
                                ),
                                consumed_host_responses: consumed_raw_at(resp_idx),
                                completed_logical_steps: logical_step,
                                paused_for_live_divergence: false,
                                pending_capability_request: Some(req_dc),
                            });
                        }
                    }

                    let (decision, response) = if privilege
                        .is_deterministic_graph_or_pure_wasm()
                    {
                        loop {
                            match eval_pure_graph_capability_request_with_backend(
                                &req_dc,
                                active_resolver,
                                shared_quota.clone(),
                                0,
                                replay_backend,
                            ) {
                                Ok(resp) => {
                                    break (PermissionDecision::Allow, resp);
                                }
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
                                                request: req_dc.clone(),
                                                reason: blocked,
                                            },
                                        );
                                        return Ok(WasmPrefixReplayOutcome {
                                            trace: self.build_trace(
                                                Some(session),
                                                recorded_limits,
                                                WasmExecutionResult {
                                                    output: DcMstring::new(),
                                                    frames,
                                                    broke_out_early: true,
                                                },
                                                events,
                                                cumulative_trace_bytes,
                                                last_interrupted_op,
                                            ),
                                            consumed_host_responses: consumed_raw_at(resp_idx),
                                            completed_logical_steps: logical_step,
                                            paused_for_live_divergence: false,
                                            pending_capability_request: Some(
                                                req_dc,
                                            ),
                                        });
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
                                        if o_decision
                                            == PermissionDecision::Allow
                                        {
                                            let grant = self
                                                .compute_quota_grant
                                                .max(1);
                                            session
                                                .increase_outer_compute_quota(
                                                    grant,
                                                );
                                            outer_limit = Some(
                                                limit.saturating_add(grant),
                                            );
                                            continue;
                                        }
                                        let _ = self.push_trace_event_bounded(
                                            &mut events,
                                            &mut cumulative_trace_bytes,
                                            max_trace_bytes,
                                            logical_step,
                                            WasmTraceEvent::ResourceInterruption {
                                                after_logical_steps:
                                                    logical_step,
                                                interruption: Some(
                                                    WasmResourceInterruption::ComputeQuotaExhausted {
                                                        limit,
                                                    },
                                                ),
                                                decision: o_decision,
                                                quota_layer: Some(
                                                    QuotaLayer::OuterSupervisor,
                                                ),
                                                granted_units: None,
                                            },
                                        );
                                        return Ok(finish_full(
                                            self.build_trace(
                                                Some(session),
                                                recorded_limits,
                                                WasmExecutionResult {
                                                    output: DcMstring::new(),
                                                    frames,
                                                    broke_out_early: true,
                                                },
                                                events,
                                                cumulative_trace_bytes,
                                                last_interrupted_op,
                                            ),
                                            resp_idx,
                                            logical_step,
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
                                        if max_host_responses
                                            .is_some_and(|max_r| consumed_raw_at(resp_idx) >= max_r)
                                        {
                                            return Ok(WasmPrefixReplayOutcome {
                                                trace: self.build_trace(
                                                    Some(session),
                                                    recorded_limits,
                                                    WasmExecutionResult {
                                                        output: DcMstring::new(),
                                                        frames,
                                                        broke_out_early: true,
                                                    },
                                                    events,
                                                    cumulative_trace_bytes,
                                                    last_interrupted_op,
                                                ),
                                                consumed_host_responses: consumed_raw_at(resp_idx),
                                                completed_logical_steps: logical_step,
                                                paused_for_live_divergence: true,
                                                pending_capability_request: Some(req_dc),
                                            });
                                        }
                                        match runnable_responses.get(resp_idx) {
                                            Some(
                                                WasmReplayHostResponse::ComputeQuotaGrant(
                                                    grant,
                                                ),
                                            ) => {
                                                resp_idx = resp_idx.saturating_add(1);
                                                let exceeded_override = match log
                                                    .host_responses
                                                    .get(resp_idx)
                                                {
                                                    Some(WasmReplayHostResponse::InterruptionTermination(d)) => Some(*d),
                                                    _ => None,
                                                };
                                                if self
                                                    .push_trace_event_bounded_with_decision(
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
                                                            decision: PermissionDecision::Allow,
                                                            quota_layer: Some(
                                                                QuotaLayer::PinnedDocument,
                                                            ),
                                                            granted_units: Some(
                                                                (*grant).max(1),
                                                            ),
                                                        },
                                                        exceeded_override,
                                                    )
                                                    .is_err()
                                                {
                                                    if exceeded_override.is_some() {
                                                        resp_idx =
                                                            resp_idx.saturating_add(1);
                                                    }
                                                    if !is_bounded_prefix {
                                                        ensure!(
                                                            resp_idx
                                                                == runnable_responses.len(),
                                                            "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                                            log.host_responses
                                                                .len()
                                                                .saturating_sub(resp_idx)
                                                        );
                                                    }
                                                    return Ok(finish_full(
                                                        self.build_trace(
                                                            Some(session),
                                                            recorded_limits,
                                                            WasmExecutionResult {
                                                                output: DcMstring::new(),
                                                                frames,
                                                                broke_out_early: true,
                                                            },
                                                            events,
                                                            cumulative_trace_bytes,
                                                            last_interrupted_op,
                                                        ),
                                                        resp_idx,
                                                        logical_step,
                                                    ));
                                                }
                                                session.increase_compute_quota(
                                                    (*grant).max(1),
                                                );
                                                continue;
                                            }
                                            Some(
                                                WasmReplayHostResponse::InterruptionTermination(
                                                    decision,
                                                ),
                                            ) => {
                                                resp_idx = resp_idx.saturating_add(1);
                                                let _ = self
                                                    .push_trace_event_bounded_with_decision(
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
                                                            decision: *decision,
                                                            quota_layer: Some(
                                                                QuotaLayer::PinnedDocument,
                                                            ),
                                                            granted_units: None,
                                                        },
                                                        Some(*decision),
                                                    );
                                                if !is_bounded_prefix {
                                                    ensure!(
                                                        resp_idx
                                                            == runnable_responses.len(),
                                                        "Replay terminated on pure-capability ComputeQuotaExhausted with {} unconsumed host response(s)",
                                                        log.host_responses
                                                            .len()
                                                            .saturating_sub(resp_idx)
                                                    );
                                                }
                                                return Ok(finish_full(
                                                    self.build_trace(
                                                        Some(session),
                                                        recorded_limits,
                                                        WasmExecutionResult {
                                                            output: DcMstring::new(),
                                                            frames,
                                                            broke_out_early: true,
                                                        },
                                                        events,
                                                        cumulative_trace_bytes,
                                                        last_interrupted_op,
                                                    ),
                                                    resp_idx,
                                                    logical_step,
                                                ));
                                            }
                                            other => {
                                                bail!(
                                                    "Replay pure-graph capability hit ComputeQuotaExhausted {{ limit: {limit} }} at logical step {logical_step}, expected ComputeQuotaGrant or InterruptionTermination, found {other:?}"
                                                );
                                            }
                                        }
                                    }
                                    if err
                                        .downcast_ref::<WasmResourceInterruption>()
                                        .is_some()
                                    {
                                        return consume_terminal_resource_error(
                                            self,
                                            Some(session),
                                            err,
                                            logical_step,
                                            &mut resp_idx,
                                            frames,
                                            events,
                                            cumulative_trace_bytes,
                                            last_interrupted_op,
                                        );
                                    }
                                    return Err(err);
                                }
                            }
                        }
                    } else {
                        if max_host_responses
                            .is_some_and(|max_r| consumed_raw_at(resp_idx) >= max_r)
                        {
                            return Ok(WasmPrefixReplayOutcome {
                                trace: self.build_trace(
                                    Some(session),
                                    recorded_limits,
                                    WasmExecutionResult {
                                        output: DcMstring::new(),
                                        frames,
                                        broke_out_early: true,
                                    },
                                    events,
                                    cumulative_trace_bytes,
                                    last_interrupted_op,
                                ),
                                consumed_host_responses: consumed_raw_at(resp_idx),
                                completed_logical_steps: logical_step,
                                paused_for_live_divergence: true,
                                pending_capability_request: Some(req_dc),
                            });
                        }
                        match runnable_responses.get(resp_idx) {
                            Some(
                                WasmReplayHostResponse::CapabilityResponse(
                                    resp,
                                ),
                            ) => {
                                resp_idx = resp_idx.saturating_add(1);
                                (
                                    infer_replayed_capability_decision(resp),
                                    resp.clone(),
                                )
                            }
                            Some(
                                WasmReplayHostResponse::InterruptionTermination(
                                    PermissionDecision::BreakOutResumeNext,
                                ),
                            ) => {
                                resp_idx = resp_idx.saturating_add(1);
                                let _ = self
                                    .push_trace_event_bounded_with_decision(
                                        &mut events,
                                        &mut cumulative_trace_bytes,
                                        max_trace_bytes,
                                        logical_step,
                                        WasmTraceEvent::CapabilityInteraction {
                                            logical_step,
                                            privilege,
                                            request: req_dc,
                                            decision: PermissionDecision::BreakOutResumeNext,
                                            response: DcMstring::new(),
                                        },
                                        Some(
                                            PermissionDecision::BreakOutResumeNext,
                                        ),
                                    );
                                if !is_bounded_prefix {
                                    ensure!(
                                        resp_idx == runnable_responses.len(),
                                        "Replay broke out on capability request at step {logical_step} with {} unconsumed host response(s)",
                                        log.host_responses
                                            .len()
                                            .saturating_sub(resp_idx)
                                    );
                                }
                                return Ok(finish_full(
                                    self.build_trace(
                                        Some(session),
                                        recorded_limits,
                                        WasmExecutionResult {
                                            output: DcMstring::new(),
                                            frames,
                                            broke_out_early: true,
                                        },
                                        events,
                                        cumulative_trace_bytes,
                                        last_interrupted_op,
                                    ),
                                    resp_idx,
                                    logical_step,
                                ));
                            }
                            other => {
                                bail!(
                                    "Replay guest requested capability ({privilege:?}) at logical step {logical_step}, expected CapabilityResponse or InterruptionTermination(BreakOutResumeNext), found {other:?}"
                                );
                            }
                        }
                    };

                    let exceeded_override = match log
                        .host_responses
                        .get(resp_idx)
                    {
                        Some(
                            WasmReplayHostResponse::InterruptionTermination(d),
                        ) => Some(*d),
                        _ => None,
                    };
                    if self
                        .push_trace_event_bounded_with_decision(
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
                            exceeded_override,
                        )
                        .is_err()
                    {
                        if exceeded_override.is_some() {
                            resp_idx = resp_idx.saturating_add(1);
                        }
                        if !is_bounded_prefix {
                            ensure!(
                                resp_idx == runnable_responses.len(),
                                "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                runnable_responses.len().saturating_sub(resp_idx)
                            );
                        }
                        return Ok(finish_full(
                            self.build_trace(
                                Some(session),
                                recorded_limits,
                                WasmExecutionResult {
                                    output: DcMstring::new(),
                                    frames,
                                    broke_out_early: true,
                                },
                                events,
                                cumulative_trace_bytes,
                                last_interrupted_op,
                            ),
                            resp_idx,
                            logical_step,
                        ));
                    }
                    logical_step = logical_step.saturating_add(1);
                    if let Err(err) = session
                        .provide_capability_response_bytes(
                            response.payload_bytes(),
                        )
                    {
                        return consume_terminal_resource_error(
                            self,
                            Some(session),
                            err,
                            logical_step,
                            &mut resp_idx,
                            frames,
                            events,
                            cumulative_trace_bytes,
                            last_interrupted_op,
                        );
                    }
                }
            }
        }
    }
}
