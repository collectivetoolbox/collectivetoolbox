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

//! Extensible semantic Document Character (Dc) replay protocol
//! (`Dc 1943`..`Dc 1944`) for deterministic re-execution of WebAssembly
//! document sessions.
//!
//! Schema v4 (`Dc 1945 = 4`) uses native `DcMM` (`DcMixed3`) end-to-end with
//! zero binary sections for protocol/structural metadata:
//! - Open pin descriptions (`Dc 1946` wrapping `Dc 1965`..`Dc 1966` or `Dc 316`),
//! - Unified semantic resource-limits records (`Dc 1968`..`Dc 1969`),
//! - Single-quoted `:~ [string]` initial input (`Dc 1987`), capability response
//!   (`Dc 1988`), and asynchronous push event (`Dc 1984`) documents preserving
//!   embedded `DcMM` binary sections at `1.0x` size,
//! - Open timeline event containers (`Dc 1980`..`Dc 1981`) with step-boundary
//!   (`Dc 1982`) and intra-step checkpoint (`Dc 1983`) push preemption, and
//! - Ancillary observation containers (`Dc 1985`..`Dc 1986`) that round-trip
//!   losslessly while being safely skipped by minimal replay engines.
//!
//! Existing schema v1–v3 `.dcmm` replay logs (`!`-deprecated `Dc 1947`..`Dc 1950`
//! and `Dc 1953`) continue to parse and replay directly without migration.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ctb_formats_dcstring::converters::wasm::{
    DcResourceLimitsRecord, DcWasmExecutionBackend, DcWasmResourceLimits,
    DcWasmSession, WASM_RESOURCE_ACCOUNTING_VERSION,
    WASM_V2_BYTECODE_ACCOUNTING_VERSION, WasmOuterComputeQuotaExhausted,
    WasmPreemptCheckpointReached, WasmResourceInterruption, WasmStepOutcome,
};
use ctb_formats_dcstring::converters::wasm_capabilities::{
    WasmGraphResolutionBlocked, eval_pure_graph_capability_request_with_backend,
};
use ctb_formats_dcstring::global_graph_layout::{
    SYSTEM_REGION_END, SYSTEM_REGION_START,
};
use ctb_formats_dcstring::{
    BinaryPayload, DcChar, DcDocumentNavigator, DcMixed, DcMixedEncode, DcMstr,
    DcMstring, DcOpaqueNode, DcOptionalNatural0, DcOptionalPinDescription,
    DcPinDescription, DcProjectionPolicy, SharedValueContext,
    SyntaxRuleResolver,
};

use super::{
    ExecutionContext, PermissionDecision, Privilege, QuotaLayer,
    WasmExecutionResult, WasmExecutionTrace, WasmTraceEvent,
};

mod replay_engine;
mod wire;
use wire::*;

/// Current canonical Document Character schema version for [`WasmReplayLog`].
pub const WASM_REPLAY_LOG_SCHEMA_VERSION: u32 = 4;

/// Legacy [`WasmReplayLog`] schema version (`3`) storing headerless `DcMixed3`
/// mailbox payload bytes inside `!`-deprecated `Dc 1948` and `Dc 1950`.
pub(crate) const LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION: u32 = 3;

/// Legacy [`WasmReplayLog`] schema version (`2`) storing headerless `DcMixed2`
/// mailbox payload bytes inside `!`-deprecated `Dc 1948` and `Dc 1950`.
pub(crate) const LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION: u32 = 2;

/// Legacy [`WasmReplayLog`] schema version (`1`) whose `Dc 1948` and `Dc 1950`
/// payloads included the 21-byte `DcMM\0 + UUID` file header.
pub(crate) const LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION: u32 = 1;

/// Ancillary non-input observation block (`Dc 1985`..`Dc 1986`) attached to a
/// [`WasmReplayLog`] or individual [`WasmReplayHostResponse::AnnotatedEvent`].
///
/// Reserved strictly for non-input guest->host output captures (including copied
/// zero-copy GUI frame buffers when full response recording is enabled) and
/// debug/call traces. Preserved losslessly across projection and safely skipped
/// during minimal replay.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WasmReplayObservation {
    /// Self-delimiting semantic clauses inside `Dc 1985`..`Dc 1986`.
    pub items: Vec<DcOpaqueNode>,
}

/// Ordered host response or asynchronous push event recorded in a [`WasmReplayLog`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmReplayHostResponse {
    /// Guest capability response document (`Dc 1988` `:~ [string]` in v4+,
    /// legacy `Dc 1950` `:~ [data]` in v1–v3).
    CapabilityResponse(DcMstring),
    /// Additional logical compute-quota units granted by the host to resume
    /// execution after a compute-quota exhaustion interruption (`Dc 1951`).
    ComputeQuotaGrant(u64),
    /// Host decision terminating execution at a guest capability or VM resource
    /// interruption (`Dc 1952`: `PermissionDecision::Deny` or
    /// `PermissionDecision::BreakOutResumeNext`).
    InterruptionTermination(PermissionDecision),
    /// External/asynchronous host step-budget interruption delivered after
    /// `after_logical_steps` completed steps (`Dc 1980` + `Dc 1982` +
    /// `Dc 1954`..`Dc 1956` + `Dc 1981` in v4+, legacy `Dc 1953` in v1–v3).
    ExternalStepInterruption {
        /// Completed logical step count before the interruption occurred.
        after_logical_steps: u64,
        /// Host permission decision (`Allow`, `Deny`, or `BreakOutResumeNext`).
        decision: PermissionDecision,
    },
    /// Asynchronous host push event delivered to the guest either at a step
    /// boundary (`op_ordinal: None`, after `after_logical_steps` completed steps)
    /// or at an intra-step metered checkpoint (`op_ordinal: Some(ord)` during
    /// logical step `after_logical_steps`) (`Dc 1980` + `Dc 1982` + optional
    /// `Dc 1983` + `Dc 1984` `:~ [string]` + `Dc 1981` in v4+).
    PushEvent {
        /// Completed logical step count before the push event occurred.
        after_logical_steps: u64,
        /// Optional 1-based metered operation checkpoint ordinal (`None` for
        /// step-boundary delivery).
        op_ordinal: Option<u64>,
        /// Push event Dc document delivered to the guest mailbox.
        payload: DcMstring,
    },
    /// Open `Dc 1980`..`Dc 1981` event carrying per-event ancillary
    /// `Dc 1985`..`Dc 1986` observations and/or unrecognized critical event
    /// clauses (`extra_critical_items`; replay fails closed when non-empty).
    AnnotatedEvent {
        /// Optional `Dc 1982` completed logical step count.
        completed_logical_steps: Option<u64>,
        /// Optional `Dc 1983` checkpoint ordinal (`Some(None)` when `Dc 316` was explicit).
        op_ordinal: Option<Option<u64>>,
        /// Optional primary host response or push event inside `Dc 1980`..`Dc 1981`.
        action: Option<Box<WasmReplayHostResponse>>,
        /// Per-event ancillary `Dc 1985`..`Dc 1986` observations (safely skipped on replay).
        observations: Vec<WasmReplayObservation>,
        /// Unrecognized critical event clauses (replay fails closed when non-empty).
        extra_critical_items: Vec<DcOpaqueNode>,
    },
}

/// Extensible session replay description (`Dc 1943`..`Dc 1944`) recording the
/// initial input document, outermost execution kernel pin description, semantic
/// effective resource limits, ordered timeline events, and optional ancillary
/// observations.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmReplayLog {
    /// Replay schema version ([`WASM_REPLAY_LOG_SCHEMA_VERSION`] = `4`; legacy
    /// `1..=3` supported for reading and replaying existing `.dcmm` files).
    pub schema_version: u32,
    /// System-block most-recent node ID pin active for the outermost `Dc 1936`
    /// execution kernel layer (`Some(id)` -> `Dc 641 l<id>`, `None` -> `Dc 316`).
    pub kernel_pin_most_recent_node_id: Option<u128>,
    /// Full open `Dc 1965`..`Dc 1966` pin description active for the outermost
    /// execution kernel layer (`None` when unpinned `Dc 316`).
    pub kernel_pin_description: Option<DcPinDescription>,
    /// Canonical 76-byte [`DcWasmResourceLimits`] snapshot active at session
    /// start (retained for legacy `v1`–`v3` encoding and [`WasmExecutionTrace`] parity).
    pub effective_config_bytes: Vec<u8>,
    /// Semantic `Dc 1968`..`Dc 1969` resource-limits record active at session start.
    pub effective_limits: DcResourceLimitsRecord,
    /// Initial Dc document supplied to the session at entry (`Dc 1987` `:~ [string]`
    /// in v4+, legacy `Dc 1948` `:~ [data]` in v1–v3).
    pub initial_input: DcMstring,
    /// Chronologically ordered host responses and push events (`Dc 1980`..`Dc 1981`
    /// in v4+, legacy `Dc 1949` in v1–v3).
    pub host_responses: Vec<WasmReplayHostResponse>,
    /// Ancillary top-level `Dc 1985`..`Dc 1986` session observations (preserved
    /// losslessly across projection and safely skipped during minimal replay).
    pub observations: Vec<WasmReplayObservation>,
    /// Unrecognized critical top-level clauses inside `Dc 1943`..`Dc 1944`
    /// (preserved across projection; replay fails closed when non-empty).
    pub extra_critical_items: Vec<DcOpaqueNode>,
}

/// Outcome of replaying a finite prefix of a [`WasmReplayLog`] via
/// [`ExecutionContext::replay_wasm_session_prefix_from_log`] for interactive
/// diverging ("time machine") session continuation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmPrefixReplayOutcome {
    /// Execution trace accumulated across the replayed prefix.
    pub trace: WasmExecutionTrace,
    /// Number of recorded host responses/push events consumed from the replay log.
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
    /// Constructs a [`WasmReplayLog`] with synchronized pin description and
    /// semantic resource-limits fields.
    #[must_use]
    pub fn new(
        schema_version: u32,
        kernel_pin_most_recent_node_id: Option<u128>,
        limits: DcWasmResourceLimits,
        initial_input: DcMstring,
        host_responses: Vec<WasmReplayHostResponse>,
    ) -> Self {
        Self {
            schema_version,
            kernel_pin_most_recent_node_id,
            kernel_pin_description: kernel_pin_most_recent_node_id
                .map(DcPinDescription::from_system_node_id),
            effective_config_bytes: limits.encode_canonical_config_bytes(),
            effective_limits: DcResourceLimitsRecord::from(limits),
            initial_input,
            host_responses,
            observations: Vec::new(),
            extra_critical_items: Vec::new(),
        }
    }

    /// Returns a copy of this replay log truncated to at most `max_host_responses`
    /// recorded host responses / push events.
    #[must_use]
    pub fn slice_prefix(&self, max_host_responses: usize) -> Self {
        Self {
            schema_version: self.schema_version,
            kernel_pin_most_recent_node_id: self.kernel_pin_most_recent_node_id,
            kernel_pin_description: self.kernel_pin_description.clone(),
            effective_config_bytes: self.effective_config_bytes.clone(),
            effective_limits: self.effective_limits.clone(),
            initial_input: self.initial_input.clone(),
            host_responses: self
                .host_responses
                .iter()
                .take(max_host_responses)
                .cloned()
                .collect(),
            observations: self.observations.clone(),
            extra_critical_items: self.extra_critical_items.clone(),
        }
    }

    /// Resolves the effective [`DcPinDescription`], keeping direct field mutations
    /// to `kernel_pin_most_recent_node_id` synchronized when no extra pin clauses exist.
    #[must_use]
    pub fn effective_pin_description(&self) -> Option<DcPinDescription> {
        if let Some(ref desc) = self.kernel_pin_description {
            if desc.global_graph_most_recent_node_id.is_none()
                && desc.extra_clauses.is_empty()
                && desc
                    .system_block_most_recent_node_id
                    .map(DcChar::to_u128)
                    != self.kernel_pin_most_recent_node_id
            {
                return self
                    .kernel_pin_most_recent_node_id
                    .map(DcPinDescription::from_system_node_id);
            }
            return Some(desc.clone());
        }
        self.kernel_pin_most_recent_node_id
            .map(DcPinDescription::from_system_node_id)
    }

    /// Resolves the effective [`DcResourceLimitsRecord`], honoring direct mutations
    /// to `effective_config_bytes` when `effective_limits` carries no `extra_limits`.
    ///
    /// # Errors
    /// Returns an error if `effective_config_bytes` was mutated to a malformed byte slice.
    pub fn effective_limits_record(&self) -> Result<DcResourceLimitsRecord> {
        if self.effective_limits.extra_limits.is_empty()
            && !self.effective_config_bytes.is_empty()
        {
            let from_bytes =
                DcWasmResourceLimits::decode_canonical_config_bytes(
                    &self.effective_config_bytes,
                )
                .context(
                    "Invalid canonical DcWasmResourceLimits in WasmReplayLog.effective_config_bytes",
                )?;
            if let Ok(from_rec) =
                self.effective_limits.try_into_enforced_limits()
                && from_rec != from_bytes
            {
                return Ok(DcResourceLimitsRecord::from(from_bytes));
            }
        }
        Ok(self.effective_limits.clone())
    }

    /// Validates all critical session, pin, resource-limit, and event clauses for
    /// deterministic replay (failing closed on any unrecognized critical clause
    /// while safely skipping `Dc 1985`..`Dc 1986` ancillary observations).
    ///
    /// # Errors
    /// Returns an error if the schema version, pin description, resource limits,
    /// or any critical session/event clause cannot be enforced by this runtime.
    pub(crate) fn validate_enforceable_for_replay(
        &self,
        resolver: Option<&dyn SyntaxRuleResolver>,
    ) -> Result<(
        Option<u128>,
        DcWasmResourceLimits,
        Vec<(usize, WasmReplayHostResponse)>,
    )> {
        ensure!(
            Self::is_supported_schema_version(self.schema_version),
            "Unsupported WasmReplayLog schema_version {} (supported: {}, legacy {}, {}, or {})",
            self.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION
        );
        ensure!(
            self.extra_critical_items.is_empty(),
            "WasmReplayLog contains {} unrecognized critical top-level clause(s) inside Dc 1943..1944; failing closed",
            self.extra_critical_items.len()
        );

        let opt_sys_pin =
            if let Some(pin_desc) = self.effective_pin_description() {
                pin_desc.validate_enforceable(
                    resolver.and_then(SyntaxRuleResolver::seed_graph),
                )?;
                pin_desc
                    .system_block_most_recent_node_id
                    .map(DcChar::to_u128)
            } else {
                None
            };

        let recorded_limits = if self.schema_version
            == WASM_REPLAY_LOG_SCHEMA_VERSION
            || !self.effective_limits.extra_limits.is_empty()
        {
            self.effective_limits_record()?.try_into_enforced_limits()?
        } else {
            DcWasmResourceLimits::decode_canonical_config_bytes(
                &self.effective_config_bytes,
            )
            .context("Invalid canonical DcWasmResourceLimits in WasmReplayLog")?
        };
        ensure!(
            recorded_limits.accounting_version
                == WASM_RESOURCE_ACCOUNTING_VERSION
                || recorded_limits.accounting_version
                    == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Replay accounting_version mismatch: recorded {}, runtime {} (or legacy V2 {})",
            recorded_limits.accounting_version,
            WASM_RESOURCE_ACCOUNTING_VERSION,
            WASM_V2_BYTECODE_ACCOUNTING_VERSION
        );

        let mut runnable_events = Vec::with_capacity(self.host_responses.len());
        for (raw_idx, item) in self.host_responses.iter().enumerate() {
            if let Some(unwrapped) = Self::unwrap_enforceable_event(item)? {
                runnable_events.push((raw_idx, unwrapped));
            }
        }
        Ok((opt_sys_pin, recorded_limits, runnable_events))
    }

    fn unwrap_enforceable_event(
        resp: &WasmReplayHostResponse,
    ) -> Result<Option<WasmReplayHostResponse>> {
        match resp {
            WasmReplayHostResponse::AnnotatedEvent {
                action,
                extra_critical_items,
                observations: _,
                ..
            } => {
                ensure!(
                    extra_critical_items.is_empty(),
                    "RecordedSessionEvent (Dc 1980..1981) contains {} unrecognized critical clause(s); failing closed",
                    extra_critical_items.len()
                );
                match action {
                    Some(inner) => Self::unwrap_enforceable_event(inner),
                    None => Ok(None),
                }
            }
            other => Ok(Some(other.clone())),
        }
    }

    pub(crate) const fn is_supported_schema_version(ver: u32) -> bool {
        ver == WASM_REPLAY_LOG_SCHEMA_VERSION
            || ver == LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
            || ver == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
            || ver == LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION
    }

    /// Extracts the minimal, output-free [`WasmReplayLog`] (schema v4) from a
    /// completed or interrupted [`WasmExecutionTrace`].
    ///
    /// Pure `Dc 1939 "Minimal query of system graph"`,
    /// `Dc 1961 "Direct raw query of System block of global graph"`, and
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
        let decoded_limits =
            DcWasmResourceLimits::decode_canonical_config_bytes(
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
                WasmTraceEvent::PushEvent {
                    after_logical_steps,
                    op_ordinal,
                    payload,
                } => {
                    let step_u64 = u64::try_from(*after_logical_steps)
                        .context("Logical step count exceeds u64")?;
                    host_responses.push(WasmReplayHostResponse::PushEvent {
                        after_logical_steps: step_u64,
                        op_ordinal: *op_ordinal,
                        payload: payload.clone(),
                    });
                }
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
            kernel_pin_description: resolved_pin
                .map(DcPinDescription::from_system_node_id),
            effective_config_bytes: trace.effective_config_bytes.clone(),
            effective_limits: DcResourceLimitsRecord::from(decoded_limits),
            initial_input: initial_input.to_owned(),
            host_responses,
            observations: Vec::new(),
            extra_critical_items: Vec::new(),
        })
    }

    /// Serializes this [`WasmReplayLog`] into a canonical `Dc 1943`..`Dc 1944`
    /// Document Character replay description (`DcMM` `DcMixed3`).
    ///
    /// # Errors
    /// Returns an error if the schema version, pin ID, resource configuration,
    /// or any host response fails validation or encoding.
    pub fn to_dc_document(&self) -> Result<DcMstring> {
        ensure!(
            Self::is_supported_schema_version(self.schema_version),
            "Unsupported WasmReplayLog schema_version {} (supported: {}, legacy {}, {}, or {})",
            self.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION
        );

        if self.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION {
            let opt_pin_desc = self.effective_pin_description();
            if let Some(ref desc) = opt_pin_desc
                && let Some(pin_dc) = desc.system_block_most_recent_node_id
            {
                let pin_id = pin_dc.to_u128();
                ensure!(
                    (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                        .contains(&pin_id),
                    "ExecutionKernelPin (Dc 1946) System-block node ID {pin_id} is outside [{SYSTEM_REGION_START}, {SYSTEM_REGION_END}]"
                );
            }
            let limits_rec = self.effective_limits_record()?;
            ensure!(
                limits_rec.accounting_version
                    == WASM_RESOURCE_ACCOUNTING_VERSION
                    || limits_rec.accounting_version
                        == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
                "Unsupported WASM resource accounting version {} in Dc 1968..1969",
                limits_rec.accounting_version
            );
            let wire = WasmReplayLogDcV4 {
                schema_version: self.schema_version,
                kernel_pin: DcOptionalPinDescription(opt_pin_desc),
                effective_limits: limits_rec,
                initial_input: self.initial_input.clone(),
                events: self
                    .host_responses
                    .iter()
                    .map(RecordedSessionEventDcV4::try_from_response)
                    .collect::<Result<Vec<_>>>()?,
                observations: self
                    .observations
                    .iter()
                    .cloned()
                    .map(RecordedSessionObservationDcV4::from)
                    .collect(),
                extra_critical_items: self.extra_critical_items.clone(),
            };
            let mut out = DcMstring::new();
            wire.encode_dc_mixed_to_with_context(
                &mut out.writer(),
                &SharedValueContext::default(),
            )?;
            return Ok(out);
        }

        ensure!(
            self.observations.is_empty() && self.extra_critical_items.is_empty(),
            "Session observations (Dc 1985..1986) and open top-level clauses require WasmReplayLog schema_version >= 4"
        );
        if let Some(ref desc) = self.effective_pin_description() {
            ensure!(
                desc.global_graph_most_recent_node_id.is_none()
                    && desc.extra_clauses.is_empty(),
                "Non-System-block DcPinDescription clauses require WasmReplayLog schema_version >= 4"
            );
        }
        let _ = DcWasmResourceLimits::decode_canonical_config_bytes(
            &self.effective_config_bytes,
        )
        .context(
            "EffectiveResourceLimitsConfig (Dc 1947) is not a valid 76-byte DcWasmResourceLimits snapshot",
        )?;
        let initial_bytes = if self.schema_version
            == LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
        {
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
                self.effective_pin_description().and_then(|d| {
                    d.system_block_most_recent_node_id.map(DcChar::to_u128)
                }),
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
    /// Character replay description under strict projection policy, supporting
    /// both current schema v4 and untouched legacy schema v1–v3 `.dcmm` files.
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
        let probe = doc
            .decode::<WasmReplaySchemaVersionProbe>(
                &DcProjectionPolicy::strict(),
            )
            .context(
                "Failed reading ExecutionReplaySchemaVersion (Dc 1945) in WasmReplayLog",
            )?;
        ensure!(
            Self::is_supported_schema_version(probe.schema_version),
            "Unsupported ExecutionReplaySchemaVersion (Dc 1945): got {}, runtime supports {} (and legacy {}, {}, {})",
            probe.schema_version,
            WASM_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION,
            LEGACY_DCMM_REPLAY_LOG_SCHEMA_VERSION
        );

        if probe.schema_version == WASM_REPLAY_LOG_SCHEMA_VERSION {
            let v4 =
                doc.decode::<WasmReplayLogDcV4>(&DcProjectionPolicy::strict())?;
            let kernel_pin_description = v4.kernel_pin.0;
            if let Some(ref desc) = kernel_pin_description
                && let Some(pin_dc) = desc.system_block_most_recent_node_id
            {
                let pin_id = pin_dc.to_u128();
                ensure!(
                    (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                        .contains(&pin_id),
                    "Decoded ExecutionKernelPin (Dc 1946) System-block node ID {pin_id} is outside [{SYSTEM_REGION_START}, {SYSTEM_REGION_END}]"
                );
            }
            let kernel_pin_most_recent_node_id = kernel_pin_description
                .as_ref()
                .and_then(|d| {
                    d.system_block_most_recent_node_id.map(DcChar::to_u128)
                });
            ensure!(
                v4.effective_limits.accounting_version
                    == WASM_RESOURCE_ACCOUNTING_VERSION
                    || v4.effective_limits.accounting_version
                        == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
                "Unsupported WASM resource accounting version {} in decoded Dc 1968..1969",
                v4.effective_limits.accounting_version
            );
            let effective_config_bytes = match v4
                .effective_limits
                .try_into_enforced_limits()
            {
                Ok(enforced) => enforced.encode_canonical_config_bytes(),
                Err(_) if !v4.effective_limits.extra_limits.is_empty() => {
                    let mut without_extra = v4.effective_limits.clone();
                    without_extra.extra_limits.clear();
                    without_extra
                        .try_into_enforced_limits()?
                        .encode_canonical_config_bytes()
                }
                Err(err) => return Err(err),
            };
            let host_responses = v4
                .events
                .into_iter()
                .map(RecordedSessionEventDcV4::into_response)
                .collect::<Result<Vec<_>>>()?;
            let observations = v4
                .observations
                .into_iter()
                .map(WasmReplayObservation::from)
                .collect();
            return Ok(Self {
                schema_version: v4.schema_version,
                kernel_pin_most_recent_node_id,
                kernel_pin_description,
                effective_config_bytes,
                effective_limits: v4.effective_limits,
                initial_input: v4.initial_input,
                host_responses,
                observations,
                extra_critical_items: v4.extra_critical_items,
            });
        }

        let v1 =
            doc.decode::<WasmReplayLogDcV1>(&DcProjectionPolicy::strict())?;
        let decoded_limits =
            DcWasmResourceLimits::decode_canonical_config_bytes(
                &v1.effective_config_bytes.0,
            )
            .context(
                "Decoded EffectiveResourceLimitsConfig (Dc 1947) is not a valid canonical DcWasmResourceLimits snapshot",
            )?;
        let (kernel_pin_most_recent_node_id, kernel_pin_description) =
            v1.kernel_pin.into_opt_pin_and_desc()?;
        let schema_ver = v1.schema_version;
        let initial_input =
            if schema_ver == LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION {
                DcMstring::from_payload_bytes(&v1.initial_input_dcmm.0).context(
                    "Invalid headerless DcMixed3 mailbox bytes in ExecutionSessionInitialInput (Dc 1948)",
                )?
            } else if schema_ver == LEGACY_V2_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
            {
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
            kernel_pin_description,
            effective_config_bytes: v1.effective_config_bytes.0,
            effective_limits: DcResourceLimitsRecord::from(decoded_limits),
            initial_input,
            host_responses,
            observations: Vec::new(),
            extra_critical_items: Vec::new(),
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
mod v4_tests;
