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

//! Convenience session and raw `.wasm` byte execution/replay entrypoints on [`ExecutionContext`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl ExecutionContext {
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
