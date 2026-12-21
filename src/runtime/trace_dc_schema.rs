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
    WasmOuterComputeQuotaExhausted, WasmResourceInterruption, WasmStepOutcome,
};
use ctb_formats_dcstring::converters::wasm_capabilities::{
    WasmGraphResolutionBlocked, eval_pure_graph_capability_request_with_backend,
};
use ctb_formats_dcstring::global_graph_layout::{
    SYSTEM_REGION_END, SYSTEM_REGION_START,
};
use ctb_formats_dcstring::{
    BinaryPayload, DcChar, DcDocumentNavigator, DcMixed, DcMixedEncode, DcMstr,
    DcMstring, DcProjectionPolicy, SharedValueContext, SyntaxRuleResolver,
};

use super::{
    ExecutionContext, PermissionDecision, Privilege, QuotaLayer,
    WasmExecutionResult, WasmExecutionTrace, WasmTraceEvent,
};

/// Current canonical Document Character schema version for [`WasmReplayLog`].
///
/// Schema v3 stores headerless `DcMixed3` linear-memory mailbox payload bytes
/// (`:~ [data]`, omitting the 21-byte on-disk `DcMM\0 + UUID` file header)
/// inside `Dc 1948` (`ExecutionSessionInitialInput`) and `Dc 1950`
/// (`HostCapabilityResponse`).
pub const WASM_REPLAY_LOG_SCHEMA_VERSION: u32 = 3;

/// Legacy [`WasmReplayLog`] schema version (`2`) storing headerless `DcMixed2`
/// mailbox payload bytes inside `Dc 1948` and `Dc 1950`.
const LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION: u32 = 2;

/// Legacy [`WasmReplayLog`] schema version (`1`) whose `Dc 1948` and `Dc 1950`
/// payloads included the 21-byte `DcMM\0 + UUID` file header.
const LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION: u32 = 1;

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
        Self {
            schema_version: self.schema_version,
            kernel_pin_most_recent_node_id: self.kernel_pin_most_recent_node_id,
            effective_config_bytes: self.effective_config_bytes.clone(),
            initial_input: self.initial_input.clone(),
            host_responses: self
                .host_responses
                .iter()
                .take(max_host_responses)
                .cloned()
                .collect(),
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
    fn try_from_response(
        resp: &WasmReplayHostResponse,
        schema_version: u32,
    ) -> Result<Self> {
        match resp {
            WasmReplayHostResponse::CapabilityResponse(payload) => {
                let raw = if schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION {
                    payload.payload_bytes().to_vec()
                } else if schema_version
                    == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
                {
                    ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm2_payload(
                        payload,
                    )?
                } else {
                    payload.as_bytes().to_vec()
                };
                Ok(Self::CapabilityResponse(BinaryPayload(raw)))
            }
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

    fn into_response(
        self,
        schema_version: u32,
    ) -> Result<WasmReplayHostResponse> {
        match self {
            Self::CapabilityResponse(payload) => {
                let decoded = if schema_version
                    == WASM_REPLAY_LOG_SCHEMA_VERSION
                {
                    DcMstring::from_payload_bytes(&payload.0).context(
                        "Invalid headerless DcMixed3 mailbox bytes in HostCapabilityResponse (Dc 1950)",
                    )?
                } else if schema_version
                    == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
                {
                    ctb_formats_dcstring::dc_mixed::dcmm2_payload_to_dcmstring(
                        &payload.0,
                    )
                    .context(
                        "Invalid headerless DcMixed2 mailbox bytes in HostCapabilityResponse (Dc 1950)",
                    )?
                } else {
                    ctb_formats_dcstring::dcmm_to_dcmstring(&payload.0)
                        .context(
                            "Invalid .dcmm bytes in HostCapabilityResponse (Dc 1950)",
                        )?
                        .0
                };
                Ok(WasmReplayHostResponse::CapabilityResponse(decoded))
            }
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
        let resolved_pin = kernel_pin_most_recent_node_id
            .or(trace.kernel_pin_most_recent_node_id);
        let _ = KernelPinDcV1::try_from_opt_pin(resolved_pin)?;
        let _ = DcWasmResourceLimits::decode_canonical_config_bytes(
            &trace.effective_config_bytes,
        )
        .context(
            "WasmExecutionTrace.effective_config_bytes is not a valid canonical DcWasmResourceLimits snapshot",
        )?;

        let mut host_responses = Vec::new();
        let mut saw_omitted_pure_graph_allow = false;
        for event in &trace.events {
            match event {
                WasmTraceEvent::YieldFrame { .. }
                | WasmTraceEvent::Complete { .. }
                | WasmTraceEvent::NonResourceTrap { .. }
                | WasmTraceEvent::GraphResolutionBlocked { .. } => {}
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
                    } else if *decision == PermissionDecision::Allow
                        && privilege.is_deterministic_graph_or_pure_wasm()
                    {
                        // Evaluated deterministically against the pinned System
                        // graph snapshot during replay.
                        saw_omitted_pure_graph_allow = true;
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
                    quota_layer,
                    granted_units,
                } => {
                    if *quota_layer == Some(QuotaLayer::OuterSupervisor) {
                        // Outer-supervisor quota grants and terminations are
                        // governed by the host's live outer policy during
                        // replay, never serialized into inner `Dc 1951` or
                        // `Dc 1952` replay entries.
                        continue;
                    }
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
                        // Reason for fallback: callers constructing synthetic
                        // traces without per-event `granted_units` fall back to
                        // the scalar `compute_quota_grant` parameter.
                        let grant = granted_units
                            .unwrap_or(compute_quota_grant)
                            .max(1);
                        host_responses.push(
                            WasmReplayHostResponse::ComputeQuotaGrant(grant),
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
        if saw_omitted_pure_graph_allow {
            ensure!(
                resolved_pin.is_some(),
                "Cannot omit pure Dc 1939/Dc 1961/Dc 1940 capability responses from an unpinned WasmReplayLog without a Dc 1946 Execution kernel pin"
            );
        }

        Ok(Self {
            schema_version: WASM_REPLAY_LOG_SCHEMA_VERSION,
            kernel_pin_most_recent_node_id: resolved_pin,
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
            self.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION
                || self.schema_version
                    == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
                || self.schema_version == LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION,
            "Unsupported WasmReplayLog schema_version {} (supported: {}, legacy {}, or legacy {})",
            self.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION
        );
        let _ = DcWasmResourceLimits::decode_canonical_config_bytes(
            &self.effective_config_bytes,
        )
        .context(
            "EffectiveResourceLimitsConfig (Dc 1947) is not a valid 76-byte DcWasmResourceLimits snapshot",
        )?;
        let initial_bytes =
            if self.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION {
                self.initial_input.payload_bytes().to_vec()
            } else if self.schema_version
                == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
            {
                ctb_formats_dcstring::dc_mixed::dcmstring_to_dcmm2_payload(
                    &self.initial_input,
                )?
            } else {
                self.initial_input.as_bytes().to_vec()
            };
        let schema_ver = self.schema_version;
        let wire = WasmReplayLogDcV1 {
            schema_version: schema_ver,
            kernel_pin: KernelPinDcV1::try_from_opt_pin(
                self.kernel_pin_most_recent_node_id,
            )?,
            effective_config_bytes: BinaryPayload(
                self.effective_config_bytes.clone(),
            ),
            initial_input_dcmm: BinaryPayload(initial_bytes),
            host_responses: self
                .host_responses
                .iter()
                .map(|r| {
                    HostInterruptionResponseDcV1::try_from_response(
                        r, schema_ver,
                    )
                })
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
            v1.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION
                || v1.schema_version
                    == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
                || v1.schema_version == LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION,
            "Unsupported ExecutionReplaySchemaVersion (Dc 1945): got {}, runtime supports {} (and legacy {}, {})",
            v1.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION
        );
        let _ = DcWasmResourceLimits::decode_canonical_config_bytes(
            &v1.effective_config_bytes.0,
        )
        .context(
            "Decoded EffectiveResourceLimitsConfig (Dc 1947) is not a valid canonical DcWasmResourceLimits snapshot",
        )?;
        let kernel_pin_most_recent_node_id = v1.kernel_pin.into_opt_pin()?;
        let schema_ver = v1.schema_version;
        let initial_input = if schema_ver == WASM_REPLAY_LOG_SCHEMA_VERSION {
            DcMstring::from_payload_bytes(&v1.initial_input_dcmm.0).context(
                "Invalid headerless DcMixed3 mailbox bytes in ExecutionSessionInitialInput (Dc 1948)",
            )?
        } else if schema_ver == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION {
            ctb_formats_dcstring::dc_mixed::dcmm2_payload_to_dcmstring(
                &v1.initial_input_dcmm.0,
            )
            .context(
                "Invalid headerless DcMixed2 mailbox bytes in ExecutionSessionInitialInput (Dc 1948)",
            )?
        } else {
            ctb_formats_dcstring::dcmm_to_dcmstring(&v1.initial_input_dcmm.0)
                .context(
                    "Invalid .dcmm bytes in ExecutionSessionInitialInput (Dc 1948)",
                )?
                .0
        };
        let host_responses = v1
            .host_responses
            .into_iter()
            .map(|r| r.into_response(schema_ver))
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
            log.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION
                || log.schema_version
                    == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
                || log.schema_version == LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION,
            "Unsupported WasmReplayLog schema_version {} (supported: {}, legacy {}, or legacy {})",
            log.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION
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

        match (
            session.most_recent_node_id(),
            log.kernel_pin_most_recent_node_id,
        ) {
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
            (None, Some(log_pin)) => {
                ensure!(
                    session.total_instructions_executed() == 0,
                    "Contradictory replay session pin: in-progress session is unpinned, but WasmReplayLog Dc 1946 requires pin l{log_pin}"
                );
                session.set_most_recent_node_id(Some(log_pin));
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

        let eff_pin_opt = session
            .most_recent_node_id()
            .or(log.kernel_pin_most_recent_node_id);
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
                                consumed_host_responses: resp_idx,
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
                                consumed_host_responses: resp_idx,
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
                                            consumed_host_responses: resp_idx,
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
                                                            == log.host_responses.len(),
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
mod schema_tests;
