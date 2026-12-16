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

//! Minimal, output-free semantic Document Character (Dc) replay protocol
//! (`Dc 1943`..`Dc 1944`) for deterministic re-execution of WebAssembly
//! document sessions.
//!
//! A [`WasmReplayLog`] records **strictly** what is required to re-execute a
//! session from scratch: the replay schema version (`Dc 1945`), the active
//! outermost execution kernel pin (`Dc 1946`), the canonical 76-byte
//! [`DcWasmResourceLimits`] snapshot (`Dc 1947`), the initial `.dcmm` input
//! (`Dc 1948`), and the chronologically ordered host responses to execution
//! interruptions (`Dc 1949` wrapping `Dc 1950`..`Dc 1953`). Yielded frames,
//! final outputs, guest capability request payloads, and VM trap observations
//! are intentionally excluded so replay always genuinely re-executes the
//! document rather than returning captured outputs.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ctb_formats_dcstring::converters::wasm::{
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    WASM_RESOURCE_ACCOUNTING_VERSION, WASM_V2_BYTECODE_ACCOUNTING_VERSION,
    WasmResourceInterruption, WasmStepOutcome,
};
use ctb_formats_dcstring::converters::wasm_capabilities::eval_pure_graph_capability_request_with_backend;
use ctb_formats_dcstring::global_graph_layout::{
    SYSTEM_REGION_END, SYSTEM_REGION_START,
};
use ctb_formats_dcstring::{
    BinaryPayload, DcChar, DcDocumentNavigator, DcMixed, DcMixedEncode, DcMstr,
    DcMstring, DcProjectionPolicy, SharedValueContext, SyntaxRuleResolver,
};

use super::{
    ExecutionContext, PermissionDecision, Privilege, WasmExecutionResult,
    WasmExecutionTrace, WasmTraceEvent,
};

/// Current canonical Document Character schema version for [`WasmReplayLog`].
pub const WASM_REPLAY_LOG_SCHEMA_VERSION: u32 = 1;

/// Ordered host response supplied when document execution interrupted back to
/// the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmReplayHostResponse {
    /// `.dcmm` response payload written to the guest mailbox to resume an
    /// effectful (or policy-overridden) capability request (`Dc 1950`).
    CapabilityResponse(DcMstring),
    /// Additional logical compute-quota units granted by the host to resume
    /// execution after a compute-quota exhaustion interruption (`Dc 1951`).
    ComputeQuotaGrant(u64),
    /// Host decision terminating execution at a guest capability or VM resource
    /// interruption (`Dc 1952`: `PermissionDecision::Deny` or
    /// `PermissionDecision::BreakOutResumeNext`).
    InterruptionTermination(PermissionDecision),
    /// External/asynchronous host step-budget interruption delivered after
    /// `after_logical_steps` completed steps (`Dc 1953`).
    ExternalStepInterruption {
        /// Completed logical step count before the interruption occurred.
        after_logical_steps: u64,
        /// Host permission decision (`Allow`, `Deny`, or `BreakOutResumeNext`).
        decision: PermissionDecision,
    },
}

/// Minimal, output-free replay description (`Dc 1943`..`Dc 1944`) recording
/// strictly the initial inputs, outermost execution kernel pin, effective
/// resource limits configuration, and ordered host interruption responses
/// needed to deterministically re-execute a session from scratch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmReplayLog {
    /// Replay schema version ([`WASM_REPLAY_LOG_SCHEMA_VERSION`]).
    pub schema_version: u32,
    /// System-block most-recent node ID pin active for the outermost `Dc 1936`
    /// execution kernel layer (`Some(id)` -> `Dc 641 l<id>`, `None` -> `Dc 316`).
    pub kernel_pin_most_recent_node_id: Option<u128>,
    /// Canonical 76-byte [`DcWasmResourceLimits`] snapshot active at session
    /// start.
    pub effective_config_bytes: Vec<u8>,
    /// Initial `.dcmm` input document supplied to the session at entry.
    pub initial_input: DcMstring,
    /// Chronologically ordered host responses to execution interruptions.
    pub host_responses: Vec<WasmReplayHostResponse>,
}

/// Outcome of replaying a finite prefix of a [`WasmReplayLog`] via
/// [`ExecutionContext::replay_wasm_session_prefix_from_log`] for interactive
/// diverging ("time machine") session continuation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmPrefixReplayOutcome {
    /// Execution trace accumulated across the replayed prefix.
    pub trace: WasmExecutionTrace,
    /// Number of recorded `Dc 1949` host responses consumed from the replay log.
    pub consumed_host_responses: usize,
    /// Number of logical steps (`YieldFrame` / `CapabilityInteraction`) completed.
    pub completed_logical_steps: usize,
    /// `true` when replay paused cleanly at `max_host_responses` or `max_logical_steps`
    /// with `session` live and ready to diverge via
    /// [`ExecutionContext::continue_diverged_session_with_trace`].
    pub paused_for_live_divergence: bool,
    /// When `paused_for_live_divergence` stopped at an unconsumed guest capability
    /// request or compute-quota exhaustion boundary, records any pending capability
    /// request awaiting `session.provide_capability_response(...)`.
    pub pending_capability_request: Option<DcMstring>,
}

impl WasmReplayLog {
    /// Returns a copy of this replay log truncated to at most `max_host_responses`
    /// recorded host interruption responses.
    #[must_use]
    pub fn slice_prefix(&self, max_host_responses: usize) -> Self {
        let end = max_host_responses.min(self.host_responses.len());
        Self {
            schema_version: self.schema_version,
            kernel_pin_most_recent_node_id: self.kernel_pin_most_recent_node_id,
            effective_config_bytes: self.effective_config_bytes.clone(),
            initial_input: self.initial_input.clone(),
            host_responses: self
                .host_responses
                .get(..end)
                .map(<[WasmReplayHostResponse]>::to_vec)
                .unwrap_or_default(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(begin = 1943, end = 1944)]
struct WasmReplayLogDcV1 {
    #[dc(1945)]
    schema_version: u32,
    #[dc(1946)]
    kernel_pin: KernelPinDcV1,
    #[dc(1947)]
    effective_config_bytes: BinaryPayload,
    #[dc(1948)]
    initial_input_dcmm: BinaryPayload,
    #[dc(1949)]
    host_responses: Vec<HostInterruptionResponseDcV1>,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
enum KernelPinDcV1 {
    #[dc(641)]
    SystemMostRecent(DcChar),
    #[dc(316)]
    Absent,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
enum HostInterruptionResponseDcV1 {
    #[dc(1950)]
    CapabilityResponse(BinaryPayload),
    #[dc(1951)]
    ComputeQuotaGrant(u64),
    #[dc(1952)]
    InterruptionTermination(TerminationDecisionDcV1),
    #[dc(1953)]
    ExternalStepInterruption((u64, ReplayDecisionDcV1)),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, DcMixed)]
enum TerminationDecisionDcV1 {
    #[dc(1955)]
    Deny,
    #[dc(1956)]
    BreakOutResumeNext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, DcMixed)]
enum ReplayDecisionDcV1 {
    #[dc(1954)]
    Allow,
    #[dc(1955)]
    Deny,
    #[dc(1956)]
    BreakOutResumeNext,
}

impl TerminationDecisionDcV1 {
    fn try_from_decision(decision: PermissionDecision) -> Result<Self> {
        match decision {
            PermissionDecision::Deny => Ok(Self::Deny),
            PermissionDecision::BreakOutResumeNext => {
                Ok(Self::BreakOutResumeNext)
            }
            other => bail!(
                "HostInterruptionTermination (Dc 1952) requires Deny or BreakOutResumeNext, got {other:?}"
            ),
        }
    }

    const fn into_decision(self) -> PermissionDecision {
        match self {
            Self::Deny => PermissionDecision::Deny,
            Self::BreakOutResumeNext => PermissionDecision::BreakOutResumeNext,
        }
    }
}

impl ReplayDecisionDcV1 {
    fn try_from_decision(decision: PermissionDecision) -> Result<Self> {
        match decision {
            PermissionDecision::Allow => Ok(Self::Allow),
            PermissionDecision::Deny => Ok(Self::Deny),
            PermissionDecision::BreakOutResumeNext => {
                Ok(Self::BreakOutResumeNext)
            }
            other => bail!(
                "ExternalHostStepInterruption (Dc 1953) requires Allow, Deny, or BreakOutResumeNext, got {other:?}"
            ),
        }
    }

    const fn into_decision(self) -> PermissionDecision {
        match self {
            Self::Allow => PermissionDecision::Allow,
            Self::Deny => PermissionDecision::Deny,
            Self::BreakOutResumeNext => PermissionDecision::BreakOutResumeNext,
        }
    }
}

impl KernelPinDcV1 {
    fn try_from_opt_pin(opt_pin: Option<u128>) -> Result<Self> {
        match opt_pin {
            None => Ok(Self::Absent),
            Some(pin_id) => {
                ensure!(
                    (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id),
                    "ExecutionKernelPin (Dc 1946) System-block node ID {pin_id} is outside [{SYSTEM_REGION_START}, {SYSTEM_REGION_END}]"
                );
                Ok(Self::SystemMostRecent(DcChar::from_u128(pin_id)))
            }
        }
    }

    fn into_opt_pin(self) -> Result<Option<u128>> {
        match self {
            Self::Absent => Ok(None),
            Self::SystemMostRecent(dc) => {
                let pin_id = dc.to_u128();
                ensure!(
                    (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id),
                    "Decoded ExecutionKernelPin (Dc 1946) System-block node ID {pin_id} is outside [{SYSTEM_REGION_START}, {SYSTEM_REGION_END}]"
                );
                Ok(Some(pin_id))
            }
        }
    }
}

impl HostInterruptionResponseDcV1 {
    fn try_from_response(resp: &WasmReplayHostResponse) -> Result<Self> {
        match resp {
            WasmReplayHostResponse::CapabilityResponse(payload) => Ok(
                Self::CapabilityResponse(BinaryPayload(
                    payload.as_bytes().to_vec(),
                )),
            ),
            WasmReplayHostResponse::ComputeQuotaGrant(units) => {
                Ok(Self::ComputeQuotaGrant(*units))
            }
            WasmReplayHostResponse::InterruptionTermination(decision) => {
                Ok(Self::InterruptionTermination(
                    TerminationDecisionDcV1::try_from_decision(*decision)?,
                ))
            }
            WasmReplayHostResponse::ExternalStepInterruption {
                after_logical_steps,
                decision,
            } => Ok(Self::ExternalStepInterruption((
                *after_logical_steps,
                ReplayDecisionDcV1::try_from_decision(*decision)?,
            ))),
        }
    }

    fn into_response(self) -> Result<WasmReplayHostResponse> {
        match self {
            Self::CapabilityResponse(payload) => Ok(
                WasmReplayHostResponse::CapabilityResponse(
                    DcMstring::from_bytes(payload.0).context(
                        "Invalid .dcmm bytes in HostCapabilityResponse (Dc 1950)",
                    )?,
                ),
            ),
            Self::ComputeQuotaGrant(units) => {
                Ok(WasmReplayHostResponse::ComputeQuotaGrant(units))
            }
            Self::InterruptionTermination(term) => {
                Ok(WasmReplayHostResponse::InterruptionTermination(
                    term.into_decision(),
                ))
            }
            Self::ExternalStepInterruption((after_logical_steps, decision)) => {
                Ok(WasmReplayHostResponse::ExternalStepInterruption {
                    after_logical_steps,
                    decision: decision.into_decision(),
                })
            }
        }
    }
}

impl WasmReplayLog {
    /// Extracts the minimal, output-free [`WasmReplayLog`] from a completed or
    /// interrupted [`WasmExecutionTrace`].
    ///
    /// Pure `Dc 1939 "Minimal query of system graph"` and
    /// `Dc 1940 "Execute pure WASM program"` capability calls authorized with
    /// [`PermissionDecision::Allow`] are omitted from `host_responses` because
    /// replay evaluates them deterministically against the pinned System graph.
    ///
    /// # Errors
    /// Returns an error if `kernel_pin_most_recent_node_id` is outside the
    /// System block, `trace.effective_config_bytes` is not a valid canonical
    /// [`DcWasmResourceLimits`] snapshot, or a logical step index overflows
    /// `u64`.
    pub fn from_execution(
        initial_input: &DcMstr,
        kernel_pin_most_recent_node_id: Option<u128>,
        compute_quota_grant: u64,
        trace: &WasmExecutionTrace,
    ) -> Result<Self> {
        Self::from_execution_inner(
            initial_input,
            kernel_pin_most_recent_node_id,
            compute_quota_grant,
            trace,
            true,
        )
    }

    /// Extracts a [`WasmReplayLog`] while recording all capability responses
    /// (including `Dc 1939` / `Dc 1940`), for synthetic environments without a
    /// live `SeedGraphIndex`.
    ///
    /// # Errors
    /// Returns an error under the same conditions as [`Self::from_execution`].
    pub fn from_execution_recording_all_capabilities(
        initial_input: &DcMstr,
        kernel_pin_most_recent_node_id: Option<u128>,
        compute_quota_grant: u64,
        trace: &WasmExecutionTrace,
    ) -> Result<Self> {
        Self::from_execution_inner(
            initial_input,
            kernel_pin_most_recent_node_id,
            compute_quota_grant,
            trace,
            false,
        )
    }

    fn from_execution_inner(
        initial_input: &DcMstr,
        kernel_pin_most_recent_node_id: Option<u128>,
        compute_quota_grant: u64,
        trace: &WasmExecutionTrace,
        omit_pure_graph_allows: bool,
    ) -> Result<Self> {
        let _ = KernelPinDcV1::try_from_opt_pin(kernel_pin_most_recent_node_id)?;
        let _ = DcWasmResourceLimits::decode_canonical_config_bytes(
            &trace.effective_config_bytes,
        )
        .context(
            "WasmExecutionTrace.effective_config_bytes is not a valid canonical DcWasmResourceLimits snapshot",
        )?;

        let mut host_responses = Vec::new();
        for event in &trace.events {
            match event {
                WasmTraceEvent::YieldFrame { .. }
                | WasmTraceEvent::Complete { .. }
                | WasmTraceEvent::NonResourceTrap { .. } => {}
                WasmTraceEvent::CapabilityInteraction {
                    privilege,
                    decision,
                    response,
                    ..
                } => {
                    if *decision == PermissionDecision::BreakOutResumeNext {
                        host_responses.push(
                            WasmReplayHostResponse::InterruptionTermination(
                                PermissionDecision::BreakOutResumeNext,
                            ),
                        );
                    } else if omit_pure_graph_allows
                        && *decision == PermissionDecision::Allow
                        && matches!(
                            privilege,
                            Privilege::SystemGraphQuery
                                | Privilege::DirectRawSystemGraphQuery
                                | Privilege::ExecutePureWasm
                        )
                    {
                        // Evaluated deterministically against the pinned System
                        // graph snapshot during replay.
                    } else {
                        host_responses.push(
                            WasmReplayHostResponse::CapabilityResponse(
                                response.clone(),
                            ),
                        );
                    }
                }
                WasmTraceEvent::ResourceInterruption {
                    after_logical_steps,
                    interruption,
                    decision,
                } => {
                    if interruption.is_none() {
                        let step_u64 = u64::try_from(*after_logical_steps)
                            .context("Logical step count exceeds u64")?;
                        host_responses.push(
                            WasmReplayHostResponse::ExternalStepInterruption {
                                after_logical_steps: step_u64,
                                decision: *decision,
                            },
                        );
                    } else if matches!(
                        interruption,
                        Some(WasmResourceInterruption::ComputeQuotaExhausted { .. })
                    ) && *decision == PermissionDecision::Allow
                    {
                        host_responses.push(
                            WasmReplayHostResponse::ComputeQuotaGrant(
                                compute_quota_grant.max(1),
                            ),
                        );
                    } else {
                        let term = if *decision == PermissionDecision::Deny {
                            PermissionDecision::Deny
                        } else {
                            PermissionDecision::BreakOutResumeNext
                        };
                        host_responses.push(
                            WasmReplayHostResponse::InterruptionTermination(
                                term,
                            ),
                        );
                    }
                }
            }
        }

        Ok(Self {
            schema_version: WASM_REPLAY_LOG_SCHEMA_VERSION,
            kernel_pin_most_recent_node_id,
            effective_config_bytes: trace.effective_config_bytes.clone(),
            initial_input: initial_input.to_owned(),
            host_responses,
        })
    }

    /// Serializes this [`WasmReplayLog`] into a canonical `Dc 1943`..`Dc 1944`
    /// Document Character replay description.
    ///
    /// # Errors
    /// Returns an error if the schema version, pin ID, resource configuration,
    /// or any host response fails validation or encoding.
    pub fn to_dc_document(&self) -> Result<DcMstring> {
        ensure!(
            self.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION,
            "Unsupported WasmReplayLog schema_version {} (supported: {})",
            self.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION
        );
        let _ = DcWasmResourceLimits::decode_canonical_config_bytes(
            &self.effective_config_bytes,
        )
        .context(
            "EffectiveResourceLimitsConfig (Dc 1947) is not a valid 76-byte DcWasmResourceLimits snapshot",
        )?;
        let wire = WasmReplayLogDcV1 {
            schema_version: self.schema_version,
            kernel_pin: KernelPinDcV1::try_from_opt_pin(
                self.kernel_pin_most_recent_node_id,
            )?,
            effective_config_bytes: BinaryPayload(
                self.effective_config_bytes.clone(),
            ),
            initial_input_dcmm: BinaryPayload(
                self.initial_input.as_bytes().to_vec(),
            ),
            host_responses: self
                .host_responses
                .iter()
                .map(HostInterruptionResponseDcV1::try_from_response)
                .collect::<Result<Vec<_>>>()?,
        };
        let mut out = DcMstring::new();
        wire.encode_dc_mixed_to_with_context(
            &mut out.writer(),
            &SharedValueContext::default(),
        )?;
        Ok(out)
    }

    /// Deserializes a [`WasmReplayLog`] from a `Dc 1943`..`Dc 1944` Document
    /// Character replay description under strict projection policy.
    ///
    /// # Errors
    /// Returns an error if `doc` contains syntax/projection diagnostics, has an
    /// unsupported `ExecutionReplaySchemaVersion` (`Dc 1945`), or carries
    /// malformed resource configuration or `.dcmm` payloads.
    pub fn from_dc_document(doc: &DcMstr) -> Result<Self> {
        let mut nav = DcDocumentNavigator::from_mstr(doc);
        nav.validate_document_strict().context(
            "Strict syntax validation of WasmReplayLog document failed",
        )?;
        let v1 = doc.decode::<WasmReplayLogDcV1>(&DcProjectionPolicy::strict())?;
        ensure!(
            v1.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION,
            "Unsupported ExecutionReplaySchemaVersion (Dc 1945): got {}, runtime supports {}",
            v1.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION
        );
        let _ = DcWasmResourceLimits::decode_canonical_config_bytes(
            &v1.effective_config_bytes.0,
        )
        .context(
            "Decoded EffectiveResourceLimitsConfig (Dc 1947) is not a valid canonical DcWasmResourceLimits snapshot",
        )?;
        let kernel_pin_most_recent_node_id = v1.kernel_pin.into_opt_pin()?;
        let initial_input =
            DcMstring::from_bytes(v1.initial_input_dcmm.0).context(
                "Invalid .dcmm bytes in ExecutionSessionInitialInput (Dc 1948)",
            )?;
        let host_responses = v1
            .host_responses
            .into_iter()
            .map(HostInterruptionResponseDcV1::into_response)
            .collect::<Result<Vec<_>>>()?;

        Ok(Self {
            schema_version: v1.schema_version,
            kernel_pin_most_recent_node_id,
            effective_config_bytes: v1.effective_config_bytes.0,
            initial_input,
            host_responses,
        })
    }
}

fn infer_replayed_capability_decision(response: &DcMstr) -> PermissionDecision {
    if response
        == ExecutionContext::default_capability_response(
            PermissionDecision::Deny,
        )
        .as_mstr()
    {
        PermissionDecision::Deny
    } else if response
        == ExecutionContext::default_capability_response(
            PermissionDecision::AutoMock,
        )
        .as_mstr()
    {
        PermissionDecision::AutoMock
    } else {
        PermissionDecision::Allow
    }
}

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
        ensure!(
            log.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION,
            "Unsupported WasmReplayLog schema_version {} (supported: {})",
            log.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION
        );
        let recorded_limits =
            DcWasmResourceLimits::decode_canonical_config_bytes(
                &log.effective_config_bytes,
            )
            .context(
                "Invalid canonical DcWasmResourceLimits in WasmReplayLog",
            )?;
        let recorded_accounting_version = log
            .effective_config_bytes
            .get(..4)
            .and_then(|s| <[u8; 4]>::try_from(s).ok())
            .map(u32::from_le_bytes)
            .context("EffectiveResourceLimitsConfig shorter than 4 bytes")?;
        ensure!(
            recorded_accounting_version == WASM_RESOURCE_ACCOUNTING_VERSION
                || recorded_accounting_version
                    == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Replay accounting_version mismatch: recorded {}, runtime {} (or legacy V2 {})",
            recorded_accounting_version,
            WASM_RESOURCE_ACCOUNTING_VERSION,
            WASM_V2_BYTECODE_ACCOUNTING_VERSION
        );

        if session.total_instructions_executed() == 0 {
            if recorded_accounting_version
                == WASM_V2_BYTECODE_ACCOUNTING_VERSION
                && session.used_native_substitute()
                && !session.raw_wasm_bytes().is_empty()
            {
                let raw_wasm = session.raw_wasm_bytes().to_vec();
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

        let owned_resolver = if resolver.is_none() {
            if let Some(pin_id) = log.kernel_pin_most_recent_node_id {
                Some(ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(
                    pin_id,
                )?)
            } else {
                Some(
                    ctb_formats_dcstring::syntax::default_syntax_resolver()
                        .clone(),
                )
            }
        } else {
            None
        };
        let active_resolver: &dyn SyntaxRuleResolver =
            if let Some(res) = resolver {
                res
            } else if let Some(ref owned) = owned_resolver {
                owned.as_ref()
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
        let shared_quota = session.shared_task_quota();
        let mut frames = Vec::new();
        let mut events = Vec::new();
        let mut cumulative_trace_bytes = 0usize;
        let mut last_interrupted_op: Option<(u64, u64)> = None;
        let mut resp_idx = 0usize;

        let finish_full =
            |trace: WasmExecutionTrace,
             consumed: usize,
             steps: usize|
             -> WasmPrefixReplayOutcome {
                WasmPrefixReplayOutcome {
                    trace,
                    consumed_host_responses: consumed,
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
                    )) = log.host_responses.get(*cur_resp_idx)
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
                        *cur_resp_idx == log.host_responses.len(),
                        "Replay terminated at logical step {step_idx} with {} unconsumed host interruption response(s)",
                        log.host_responses.len().saturating_sub(*cur_resp_idx)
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

        if let Err(err) = session.provide_input(&log.initial_input) {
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
        loop {
            if max_logical_steps.is_some_and(|max_s| logical_step >= max_s) {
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
                    consumed_host_responses: resp_idx,
                    completed_logical_steps: logical_step,
                    paused_for_live_divergence: true,
                    pending_capability_request: None,
                });
            }
            let step_u64 = u64::try_from(logical_step)
                .context("Logical step count exceeds u64")?;
            if let Some(WasmReplayHostResponse::ExternalStepInterruption {
                after_logical_steps,
                decision,
            }) = log.host_responses.get(resp_idx)
                && *after_logical_steps == step_u64
            {
                if max_host_responses.is_some_and(|max_r| resp_idx >= max_r) {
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
                        consumed_host_responses: resp_idx,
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
                    },
                    Some(*decision),
                );
                if *decision == PermissionDecision::Allow {
                    continue;
                }
                if !is_bounded_prefix {
                    ensure!(
                        resp_idx == log.host_responses.len(),
                        "Replay terminated on ExternalStepInterruption at step {logical_step} with {} unconsumed host response(s)",
                        log.host_responses.len().saturating_sub(resp_idx)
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

            let step_outcome = match session.step() {
                Ok(outcome) => outcome,
                Err(err) => {
                    while let Some(cur_outer_limit) = outer_limit
                        && session.total_instructions_executed()
                            > cur_outer_limit
                    {
                        let decision = self.request_quota_permission(
                            QuotaLayer::OuterSupervisor,
                        );
                        if decision == PermissionDecision::Allow {
                            outer_limit = Some(
                                cur_outer_limit.saturating_add(
                                    self.compute_quota_grant.max(1),
                                ),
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
                            .is_some_and(|max_r| resp_idx >= max_r)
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
                                consumed_host_responses: resp_idx,
                                completed_logical_steps: logical_step,
                                paused_for_live_divergence: true,
                                pending_capability_request: None,
                            });
                        }
                        match log.host_responses.get(resp_idx) {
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
                                            resp_idx == log.host_responses.len(),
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
                                        },
                                        Some(*decision),
                                    );
                                if !is_bounded_prefix {
                                    ensure!(
                                        resp_idx == log.host_responses.len(),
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
                    outer_limit = Some(
                        cur_outer_limit
                            .saturating_add(self.compute_quota_grant.max(1)),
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
                                resp_idx == log.host_responses.len(),
                                "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                log.host_responses.len().saturating_sub(resp_idx)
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
                            resp_idx == log.host_responses.len(),
                            "Replay completed at logical step {logical_step} with {} unconsumed host interruption response(s)",
                            log.host_responses.len().saturating_sub(resp_idx)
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
                                resp_idx == log.host_responses.len(),
                                "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                log.host_responses.len().saturating_sub(resp_idx)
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
                    let is_pure_graph_cap = matches!(
                        privilege,
                        Privilege::SystemGraphQuery
                            | Privilege::DirectRawSystemGraphQuery
                            | Privilege::ExecutePureWasm
                    ) && active_resolver
                        .seed_graph()
                        .is_some();

                    let (decision, response) = if is_pure_graph_cap {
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
                                    if let Some(
                                        WasmResourceInterruption::ComputeQuotaExhausted {
                                            limit,
                                        },
                                    ) = err
                                        .downcast_ref::<WasmResourceInterruption>()
                                        .cloned()
                                        && let Some(
                                            WasmReplayHostResponse::ComputeQuotaGrant(
                                                grant,
                                            ),
                                        ) = log.host_responses.get(resp_idx)
                                    {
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
                                                        == log.host_responses.len(),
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
                            .is_some_and(|max_r| resp_idx >= max_r)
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
                                consumed_host_responses: resp_idx,
                                completed_logical_steps: logical_step,
                                paused_for_live_divergence: true,
                                pending_capability_request: Some(req_dc),
                            });
                        }
                        match log.host_responses.get(resp_idx) {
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
                                        resp_idx == log.host_responses.len(),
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
                                resp_idx == log.host_responses.len(),
                                "Replay terminated on TraceBufferBudgetExceeded with {} unconsumed host response(s)",
                                log.host_responses.len().saturating_sub(resp_idx)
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
                    if let Err(err) =
                        session.provide_capability_response(&response)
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
    use ctb_formats_dcstring::converters::wasm_capabilities::encode_capability_error_record;
    use ctb_formats_dcstring::dc;

    /// Builds a 4-phase Dc-WASM routine that:
    /// - Step 0 (`mem[64] == 0`): sets `mem[64] = 1`, yields current mailbox as frame #0 (`1`)
    /// - Step 1 (`mem[64] == 1`): sets `mem[64] = 2`, requests capability #1 with current mailbox (`2`)
    /// - Step 2 (`mem[64] == 2`): sets `mem[64] = 3`, yields capability #1 response as frame #1 (`1`)
    /// - Step 3 (`mem[64] == 3`): sets `mem[64] = 4`, requests capability #2 with capability #1 response (`2`)
    /// - Step 4 (`mem[64] == 4`): completes (`0`) with capability #2 response
    fn build_two_capability_streaming_routine() -> Result<DcMstring> {
        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(260));
        doc.push_char(DcChar::from_short(262));
        doc.push_char(DcChar::from_short(280));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(263));

        // Echo input mailbox (0..8) -> output mailbox (8..16):
        for (dst, src) in [(8_i32, 0_i32), (12_i32, 4_i32)] {
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&dst, &mut doc)?;
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&src, &mut doc)?;
            doc.push_char(DcChar::from_short(687));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
            doc.push_char(DcChar::from_short(701));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
        }

        let emit_phase =
            |d: &mut DcMstring, phase: i32, status: i32| -> Result<()> {
                d.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&64, d)?;
                d.push_char(DcChar::from_short(687));
                u32::encode_dc_mixed(&0, d)?;
                u32::encode_dc_mixed(&2, d)?;
                u32::encode_dc_mixed(&0, d)?;
                d.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&phase, d)?;
                d.push_char(DcChar::from_short(717)); // i32.eq
                d.push_char(DcChar::from_short(651)); // if (result i32)
                d.push_char(i32_dc);
                d.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&64, d)?;
                d.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&(phase + 1), d)?;
                d.push_char(DcChar::from_short(701));
                u32::encode_dc_mixed(&0, d)?;
                u32::encode_dc_mixed(&2, d)?;
                u32::encode_dc_mixed(&0, d)?;
                d.push_char(DcChar::from_short(712));
                i32::encode_dc_mixed(&status, d)?;
                d.push_char(DcChar::from_short(652)); // else
                Ok(())
            };

        emit_phase(&mut doc, 0, 1)?;
        emit_phase(&mut doc, 1, 2)?;
        emit_phase(&mut doc, 2, 1)?;
        emit_phase(&mut doc, 3, 2)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut doc)?;
        for _ in 0..4 {
            doc.push_char(DcChar::from_short(658));
        }
        doc.push_char(DcChar::from_short(261));
        Ok(doc)
    }

    fn assert_strict_valid_replay_doc(doc: &DcMstr) -> Result<()> {
        let mut nav = DcDocumentNavigator::from_mstr(doc);
        nav.validate_document_strict()?;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_privilege_classification_uses_semantic_capability_verbs_and_rejects_ascii_strings()
    -> Result<()> {
        let resolver = ctb_formats_dcstring::syntax::default_syntax_resolver();

        for (verb, expected) in [
            (
                dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY,
                Privilege::SystemGraphQuery,
            ),
            (
                dc::DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH,
                Privilege::DirectRawSystemGraphQuery,
            ),
            (dc::DC_EXECUTE_PURE_WASM_PROGRAM, Privilege::ExecutePureWasm),
            (dc::DC_HOST_FILESYSTEM_OPERATION, Privilege::FileIo),
            (dc::DC_HOST_NETWORK_OPERATION, Privilege::Network),
            (
                dc::DC_HOST_CLOCK_TIMER_OPERATION,
                Privilege::HighResolutionTimers,
            ),
            (
                dc::DC_REQUEST_ADDITIONAL_COMPUTE_QUOTA,
                Privilege::ExcessiveCompute,
            ),
        ] {
            let mut req = DcMstring::new();
            req.push_char(verb);
            req.push_char(dc::DC_OPTIONAL_ABSENT);
            assert_eq!(
                Privilege::from_request_dc_with_resolver(&req, resolver.as_ref()),
                expected
            );
        }

        // Legacy ASCII capability strings must NOT scrape into privileges; they fail closed to
        // `Privilege::Unrecognized` and default to `PermissionDecision::Deny` with a structured
        // `Dc 552`..`Dc 553` error record.
        for legacy_ascii in [
            "FileIo",
            "file_io",
            "Network",
            "HighResolutionTimers",
            "ExcessiveCompute",
        ] {
            let mut req = DcMstring::new();
            req.push_str(legacy_ascii);
            let first_ch = legacy_ascii.chars().next().map(DcChar::from_char);
            let classified = Privilege::from_request_dc_with_resolver(
                &req,
                resolver.as_ref(),
            );
            assert_eq!(classified, Privilege::Unrecognized(first_ch));
            let ctx = ExecutionContext::new(false);
            assert_eq!(
                ctx.request_permission(&classified),
                PermissionDecision::Deny
            );
        }

        assert_eq!(
            Privilege::from_request_dc(&DcMstring::new()),
            Privilege::Unrecognized(None)
        );

        let deny_resp = ExecutionContext::default_capability_response(
            PermissionDecision::Deny,
        );
        let expected_err =
            encode_capability_error_record("Host capability denied by execution policy");
        assert_eq!(deny_resp, expected_err);
        assert_strict_valid_replay_doc(&deny_resp)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_pure_session_and_dc_1939_query_emit_zero_host_responses_and_replay_identically()
    -> Result<()> {
        let shared = ctb_formats_dcstring::SeedGraphIndex::shared()?;
        let head_pin = shared
            .system_block_most_recent_node_id()
            .expect("System graph must have a most-recent node ID");
        let pinned_resolver =
            ctb_formats_dcstring::syntax::syntax_resolver_at_most_recent(
                head_pin,
            )?;

        // Build a 1-capability routine that yields a frame, queries `Dc 1939` (`641 600`
        // watermark), and completes with the watermark response.
        let i32_dc = DcChar::from_u128(crate::FormatId::I32.dc_id().unwrap());
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(260));
        doc.push_char(DcChar::from_short(262));
        doc.push_char(DcChar::from_short(280));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(263));
        for (dst, src) in [(8_i32, 0_i32), (12_i32, 4_i32)] {
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&dst, &mut doc)?;
            doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&src, &mut doc)?;
            doc.push_char(DcChar::from_short(687));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
            doc.push_char(DcChar::from_short(701));
            u32::encode_dc_mixed(&0, &mut doc)?;
            u32::encode_dc_mixed(&2, &mut doc)?;
            u32::encode_dc_mixed(&0, &mut doc)?;
        }
        // Phase 0 -> status 1 (YieldFrame), Phase 1 -> status 2 (RequestCapability), Phase 2 -> status 0 (Complete)
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut doc)?;
        doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut doc)?;
        u32::encode_dc_mixed(&2, &mut doc)?;
        u32::encode_dc_mixed(&0, &mut doc)?;
        doc.push_char(DcChar::from_short(716)); // eqz
        doc.push_char(DcChar::from_short(651));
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
        i32::encode_dc_mixed(&1, &mut doc)?;
        doc.push_char(DcChar::from_short(652));
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut doc)?;
        doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut doc)?;
        u32::encode_dc_mixed(&2, &mut doc)?;
        u32::encode_dc_mixed(&0, &mut doc)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut doc)?;
        doc.push_char(DcChar::from_short(717)); // eq 1
        doc.push_char(DcChar::from_short(651));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut doc)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut doc)?;
        doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut doc)?;
        u32::encode_dc_mixed(&2, &mut doc)?;
        u32::encode_dc_mixed(&0, &mut doc)?;
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut doc)?;
        doc.push_char(DcChar::from_short(652));
        doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut doc)?;
        doc.push_char(DcChar::from_short(658));
        doc.push_char(DcChar::from_short(658));
        doc.push_char(DcChar::from_short(261));

        // Initial input is `Dc 1939 Dc 641 Dc 600` (query active snapshot watermark):
        let mut query_input = DcMstring::new();
        query_input.push_char(dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY);
        query_input
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        query_input.push_char(dc::DC_WILDCARD_PATTERN);

        let mut live_session = DcWasmSession::from_dc_wasm_with_resolver(
            &doc,
            &query_input,
            Some(head_pin),
            pinned_resolver.as_ref(),
        )?;
        let mut live_ctx = ExecutionContext::new(false);
        let live_trace = live_ctx
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut live_session,
                &query_input,
                pinned_resolver.as_ref(),
            )?;
        assert!(!live_trace.result.broke_out_early);
        assert_eq!(live_trace.result.frames.len(), 1);
        assert!(!live_trace.result.output.is_empty());
        assert_ne!(live_trace.result.output, query_input);

        let replay_log = WasmReplayLog::from_execution(
            &query_input,
            Some(head_pin),
            live_ctx.compute_quota_grant,
            &live_trace,
        )?;
        // Pure Dc 1939 query + yielded frame + completion output record ZERO host responses!
        assert!(replay_log.host_responses.is_empty());

        let encoded_doc = replay_log.to_dc_document()?;
        assert_strict_valid_replay_doc(&encoded_doc)?;

        let decoded_log = WasmReplayLog::from_dc_document(&encoded_doc)?;
        assert_eq!(decoded_log, replay_log);

        let mut replay_session = DcWasmSession::from_dc_wasm_with_resolver(
            &doc,
            &DcMstring::new(),
            Some(head_pin),
            pinned_resolver.as_ref(),
        )?;
        let mut replay_ctx = ExecutionContext::new(false);
        let replayed_trace = replay_ctx.replay_wasm_session_from_log(
            &mut replay_session,
            &decoded_log,
            None,
        )?;
        assert_eq!(replayed_trace, live_trace);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_effectful_multi_step_quota_denial_and_breakout_replay_from_output_free_dc_log()
    -> Result<()> {
        let routine = build_two_capability_streaming_routine()?;

        let mut fs_input = DcMstring::new();
        fs_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
        fs_input.push_char(DcChar::from_char('r'));
        fs_input.push_char(dc::DC_BOOLEAN_TRUE);

        let mut net_req = DcMstring::new();
        net_req.push_char(dc::DC_HOST_NETWORK_OPERATION);
        net_req.push_char(DcChar::from_char('g'));
        net_req.push_char(dc::DC_BOOLEAN_TRUE);

        let denied_resp =
            encode_capability_error_record("Host capability denied by execution policy");

        // Tight compute quota (1 instruction/step) forces multiple `ComputeQuotaExhausted`
        // interruptions that must be resumed via recorded `Dc 1951` `HostComputeQuotaGrant`
        // entries during replay!
        let tight_limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(1);
        let mut live_session =
            DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?
                .with_resource_limits(tight_limits);
        let mut live_ctx = ExecutionContext::new(false)
            .with_compute_quota_grant(20)
            .with_privilege_decision(Privilege::FileIo, PermissionDecision::Allow)
            .with_privilege_decision(
                Privilege::Network,
                PermissionDecision::Deny,
            )
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            );
        let mut call_idx = 0usize;
        let net_req_clone = net_req.clone();
        let denied_clone = denied_resp.clone();
        let live_trace = live_ctx.execute_wasm_session_with_trace(
            &mut live_session,
            &fs_input,
            move |priv_kind, decision, _raw| {
                call_idx += 1;
                if call_idx == 1 {
                    assert_eq!(priv_kind, &Privilege::FileIo);
                    assert_eq!(decision, PermissionDecision::Allow);
                    Ok(net_req_clone.clone())
                } else {
                    assert_eq!(priv_kind, &Privilege::Network);
                    assert_eq!(decision, PermissionDecision::Deny);
                    Ok(denied_clone.clone())
                }
            },
        )?;
        assert!(!live_trace.result.broke_out_early);
        assert_eq!(live_trace.result.frames, vec![fs_input.clone(), net_req]);
        assert_eq!(live_trace.result.output, denied_resp);
        assert!(
            live_trace.events.iter().any(|e| matches!(
                e,
                WasmTraceEvent::ResourceInterruption {
                    interruption: Some(
                        WasmResourceInterruption::ComputeQuotaExhausted { .. }
                    ),
                    decision: PermissionDecision::Allow,
                    ..
                }
            )),
            "Expected at least one ComputeQuotaExhausted grant in live_trace"
        );

        let log = WasmReplayLog::from_execution(
            &fs_input,
            None,
            live_ctx.compute_quota_grant,
            &live_trace,
        )?;
        let encoded = log.to_dc_document()?;
        assert_strict_valid_replay_doc(&encoded)?;
        let decoded = WasmReplayLog::from_dc_document(&encoded)?;
        assert_eq!(decoded, log);

        // Replay under a fresh ExecutionContext whose live policies DENY FileIo and
        // ExcessiveCompute: replay must still reproduce `live_trace` strictly from `decoded`!
        let mut replay_session =
            DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
        let mut opposing_ctx = ExecutionContext::new(false)
            .with_privilege_decision(Privilege::FileIo, PermissionDecision::Deny)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let replayed = opposing_ctx.replay_wasm_session_from_log(
            &mut replay_session,
            &decoded,
            None,
        )?;
        assert_eq!(replayed, live_trace);

        // Also verify `BreakOutResumeNext` on capability interruption (`Dc 1952 Dc 1956`)
        // and external step-budget interruption (`Dc 1953`):
        let mut breakout_session =
            DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?;
        let mut breakout_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::FileIo,
                PermissionDecision::BreakOutResumeNext,
            );
        let breakout_trace = breakout_ctx
            .execute_wasm_session_default_with_trace(
                &mut breakout_session,
                &fs_input,
            )?;
        assert!(breakout_trace.result.broke_out_early);
        assert_eq!(breakout_trace.result.frames, vec![fs_input.clone()]);

        let breakout_log = WasmReplayLog::from_execution(
            &fs_input,
            None,
            breakout_ctx.compute_quota_grant,
            &breakout_trace,
        )?;
        let breakout_doc = breakout_log.to_dc_document()?;
        assert_strict_valid_replay_doc(&breakout_doc)?;
        let breakout_decoded = WasmReplayLog::from_dc_document(&breakout_doc)?;
        let mut breakout_replay_session =
            DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
        let breakout_replayed = opposing_ctx.replay_wasm_session_from_log(
            &mut breakout_replay_session,
            &breakout_decoded,
            None,
        )?;
        assert_eq!(breakout_replayed, breakout_trace);

        // External host step interruption after 1 completed step (`Dc 1953`):
        let mut ext_session =
            DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?;
        let mut ext_ctx = ExecutionContext::new(false).with_privilege_decision(
            Privilege::ExcessiveCompute,
            PermissionDecision::Deny,
        );
        ext_ctx.max_compute_steps = 1;
        let ext_trace = ext_ctx
            .execute_wasm_session_default_with_trace(&mut ext_session, &fs_input)?;
        assert!(ext_trace.result.broke_out_early);
        let ext_log = WasmReplayLog::from_execution(
            &fs_input,
            None,
            ext_ctx.compute_quota_grant,
            &ext_trace,
        )?;
        assert_eq!(
            ext_log.host_responses,
            vec![WasmReplayHostResponse::ExternalStepInterruption {
                after_logical_steps: 1,
                decision: PermissionDecision::Deny,
            }]
        );
        let ext_doc = ext_log.to_dc_document()?;
        assert_strict_valid_replay_doc(&ext_doc)?;
        let ext_decoded = WasmReplayLog::from_dc_document(&ext_doc)?;
        let mut ext_replay_session =
            DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
        let ext_replayed = opposing_ctx.replay_wasm_session_from_log(
            &mut ext_replay_session,
            &ext_decoded,
            None,
        )?;
        assert_eq!(ext_replayed, ext_trace);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_replay_log_rejects_unknown_schema_version_invalid_pin_and_trailing_responses()
    -> Result<()> {
        let routine = build_two_capability_streaming_routine()?;
        let mut fs_input = DcMstring::new();
        fs_input.push_char(dc::DC_HOST_FILESYSTEM_OPERATION);
        fs_input.push_char(DcChar::from_char('r'));
        fs_input.push_char(dc::DC_BOOLEAN_TRUE);

        let mut session =
            DcWasmSession::from_dc_wasm(&routine, &fs_input, None)?;
        let mut ctx = ExecutionContext::new(false).with_privilege_decision(
            Privilege::FileIo,
            PermissionDecision::Allow,
        );
        let trace =
            ctx.execute_wasm_session_default_with_trace(&mut session, &fs_input)?;
        let log = WasmReplayLog::from_execution(
            &fs_input,
            None,
            ctx.compute_quota_grant,
            &trace,
        )?;

        // 1. Unsupported schema_version rejected on encode, decode, and replay:
        let mut bad_ver = log.clone();
        bad_ver.schema_version = 99;
        assert!(bad_ver.to_dc_document().is_err());

        let mut forged_wire = WasmReplayLogDcV1 {
            schema_version: 99,
            kernel_pin: KernelPinDcV1::Absent,
            effective_config_bytes: BinaryPayload(
                log.effective_config_bytes.clone(),
            ),
            initial_input_dcmm: BinaryPayload(fs_input.as_bytes().to_vec()),
            host_responses: Vec::new(),
        };
        let mut forged_doc = DcMstring::new();
        forged_wire.encode_dc_mixed_to_with_context(
            &mut forged_doc.writer(),
            &SharedValueContext::default(),
        )?;
        let ver_err = WasmReplayLog::from_dc_document(&forged_doc)
            .expect_err("Schema version 99 must be rejected");
        assert!(
            ver_err
                .to_string()
                .contains("Unsupported ExecutionReplaySchemaVersion"),
            "Unexpected error: {ver_err}"
        );

        // 2. Non-System-block `Dc 641` pin rejected:
        forged_wire.schema_version = WASM_REPLAY_LOG_SCHEMA_VERSION;
        forged_wire.kernel_pin =
            KernelPinDcV1::SystemMostRecent(DcChar::from_u128(4_000_000));
        let mut bad_pin_doc = DcMstring::new();
        forged_wire.encode_dc_mixed_to_with_context(
            &mut bad_pin_doc.writer(),
            &SharedValueContext::default(),
        )?;
        assert!(WasmReplayLog::from_dc_document(&bad_pin_doc).is_err());

        // 3. Trailing unconsumed `host_responses` rejected during replay:
        let mut trailing_log = log;
        trailing_log
            .host_responses
            .push(WasmReplayHostResponse::ComputeQuotaGrant(100));
        let mut replay_session =
            DcWasmSession::from_dc_wasm(&routine, &DcMstring::new(), None)?;
        let mut replay_ctx = ExecutionContext::new(false);
        let trailing_err = replay_ctx
            .replay_wasm_session_from_log(
                &mut replay_session,
                &trailing_log,
                None,
            )
            .expect_err("Unconsumed trailing host responses must fail replay");
        assert!(
            trailing_err
                .to_string()
                .contains("unconsumed host interruption response"),
            "Unexpected error: {trailing_err}"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_replay_shared_quota_dc_1940_compute_quota_grant_roundtrip()
    -> Result<()> {
        // Build a 1-capability routine: Step 0 forwards input mailbox as a
        // capability request (`2`), Step 1 completes (`0`) with the response.
        let parent = ctb_formats_dcstring::converters::wat::wat_to_dcmstring(
            r#"(module
              (memory (export "memory") 1)
              (func (export "step") (result i32)
                (i32.store (i32.const 8) (i32.load (i32.const 0)))
                (i32.store (i32.const 12) (i32.load (i32.const 4)))
                (if (result i32) (i32.eqz (i32.load (i32.const 64)))
                  (then (i32.store (i32.const 64) (i32.const 1)) (i32.const 2))
                  (else (i32.const 0)))))"#,
        )?;
        let child = ctb_formats_dcstring::converters::wat::wat_to_dcmstring(
            r#"(module
              (memory (export "memory") 1)
              (func (export "step") (result i32) (local $i i32)
                (loop $l
                  (local.set $i (i32.add (local.get $i) (i32.const 1)))
                  (br_if $l (i32.lt_u (local.get $i) (i32.const 80))))
                (i32.store (i32.const 8) (i32.load (i32.const 0)))
                (i32.store (i32.const 12) (i32.load (i32.const 4)))
                (i32.const 0)))"#,
        )?;
        let mut req_input = DcMstring::new();
        req_input.push_char(dc::DC_EXECUTE_PURE_WASM_PROGRAM);
        for ch in child.to_dc_string()?.chars() {
            req_input.push_char(ch);
        }
        "!".encode_dc_mixed(&mut req_input)?;

        let limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(50);
        let shared_quota =
            ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
                limits,
            );
        let mut session =
            DcWasmSession::from_dc_wasm(&parent, &req_input, None)?
                .with_shared_task_quota(shared_quota)?;
        let mut ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            )
            .with_compute_quota_grant(500);
        let trace =
            ctx.execute_wasm_session_default_with_trace(&mut session, &req_input)?;
        assert!(!trace.result.broke_out_early);
        assert!(trace.events.iter().any(|e| matches!(
            e,
            WasmTraceEvent::ResourceInterruption {
                interruption: Some(WasmResourceInterruption::ComputeQuotaExhausted { .. }),
                decision: PermissionDecision::Allow,
                ..
            }
        )));

        let log = WasmReplayLog::from_execution(
            &req_input,
            None,
            ctx.compute_quota_grant,
            &trace,
        )?;
        let log_doc = log.to_dc_document()?;
        assert_strict_valid_replay_doc(&log_doc)?;
        let decoded = WasmReplayLog::from_dc_document(&log_doc)?;

        let mut replay_session =
            DcWasmSession::from_dc_wasm(&parent, &DcMstring::new(), None)?;
        let mut opposing_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let replayed = opposing_ctx.replay_wasm_session_from_log(
            &mut replay_session,
            &decoded,
            None,
        )?;
        assert_eq!(replayed, trace);
        Ok(())
    }
}
