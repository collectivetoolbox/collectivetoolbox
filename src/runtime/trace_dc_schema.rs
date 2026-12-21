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

mod replay_engine;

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
