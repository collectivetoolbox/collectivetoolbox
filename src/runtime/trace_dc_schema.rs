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

//! Canonical, versioned Document Character (Dc) schema for [`WasmExecutionTrace`]
//! and [`WasmTraceEvent`], enabling cross-upgrade persistence and deterministic
//! replay of effectful and streaming WebAssembly sessions.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ctb_formats_dcstring::converters::wasm::WasmResourceInterruption;
use ctb_formats_dcstring::{
    BinaryPayload, DcMixed, DcMixedEncode, DcMstr, DcMstring,
    DcProjectionPolicy, LosslessWithContext, SharedValueContext,
};

use super::{
    PermissionDecision, Privilege, WasmExecutionResult, WasmExecutionTrace,
    WasmTraceEvent,
};

/// Current canonical Document Character schema version for [`WasmExecutionTrace`].
pub const WASM_EXECUTION_TRACE_DC_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(names, begin = 547, end = 548)]
enum WasmExecutionTraceDcEnvelope {
    #[dc(name = "wasm_execution_trace_v1")]
    V1(WasmExecutionTraceDcV1),
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct WasmExecutionTraceDcV1 {
    #[dc(key = "schema_version")]
    schema_version: u32,
    #[dc(key = "result")]
    result: WasmExecutionResultDcV1,
    #[dc(key = "events")]
    events: Vec<WasmTraceEventDcV1>,
    #[dc(key = "supervisor_revision_node_id")]
    supervisor_revision_node_id: Option<u128>,
    #[dc(key = "dependency_snapshot_node_ids")]
    dependency_snapshot_node_ids: Vec<u128>,
    #[dc(key = "accounting_version")]
    accounting_version: u32,
    #[dc(key = "effective_config_bytes")]
    effective_config_bytes: BinaryPayload,
    #[dc(key = "last_interrupted_op_ordinal")]
    last_interrupted_op_ordinal: Option<u64>,
    #[dc(key = "last_interrupted_op_required_cost")]
    last_interrupted_op_required_cost: Option<u64>,
    #[dc(key = "cumulative_trace_bytes")]
    cumulative_trace_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct WasmExecutionResultDcV1 {
    #[dc(key = "output_dcmm")]
    output_dcmm: BinaryPayload,
    #[dc(key = "frames_dcmm")]
    frames_dcmm: Vec<BinaryPayload>,
    #[dc(key = "broke_out_early")]
    broke_out_early: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(names, begin = 310, end = 311)]
enum PrivilegeDcV1 {
    #[dc(name = "file_io")]
    FileIo,
    #[dc(name = "network")]
    Network,
    #[dc(name = "high_resolution_timers")]
    HighResolutionTimers,
    #[dc(name = "excessive_compute")]
    ExcessiveCompute,
    #[dc(name = "system_graph_query")]
    SystemGraphQuery,
    #[dc(name = "execute_pure_wasm")]
    ExecutePureWasm,
    #[dc(name = "custom")]
    Custom(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, DcMixed)]
#[dc(names)]
enum PermissionDecisionDcV1 {
    #[dc(name = "deny")]
    Deny,
    #[dc(name = "auto_mock")]
    AutoMock,
    #[dc(name = "manual_mock")]
    ManualMock,
    #[dc(name = "allow")]
    Allow,
    #[dc(name = "break_out_resume_next")]
    BreakOutResumeNext,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct ResourceBoundPairDcV1 {
    #[dc(key = "observed")]
    observed: u64,
    #[dc(key = "limit")]
    limit: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(names, begin = 310, end = 311)]
enum WasmResourceInterruptionDcV1 {
    #[dc(name = "compute_quota_exhausted")]
    ComputeQuotaExhausted(u64),
    #[dc(name = "memory_limit_exceeded")]
    MemoryLimitExceeded(ResourceBoundPairDcV1),
    #[dc(name = "table_limit_exceeded")]
    TableLimitExceeded(ResourceBoundPairDcV1),
    #[dc(name = "step_output_slice_too_large")]
    StepOutputSliceTooLarge(ResourceBoundPairDcV1),
    #[dc(name = "session_output_budget_exceeded")]
    SessionOutputBudgetExceeded(ResourceBoundPairDcV1),
    #[dc(name = "capability_payload_too_large")]
    CapabilityPayloadTooLarge(ResourceBoundPairDcV1),
    #[dc(name = "trace_buffer_budget_exceeded")]
    TraceBufferBudgetExceeded(ResourceBoundPairDcV1),
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct WasmTraceYieldFrameDcV1 {
    #[dc(key = "logical_step")]
    logical_step: u64,
    #[dc(key = "frame_dcmm")]
    frame_dcmm: BinaryPayload,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct WasmTraceCapabilityInteractionDcV1 {
    #[dc(key = "logical_step")]
    logical_step: u64,
    #[dc(key = "privilege")]
    privilege: PrivilegeDcV1,
    #[dc(key = "request_dcmm")]
    request_dcmm: BinaryPayload,
    #[dc(key = "decision")]
    decision: PermissionDecisionDcV1,
    #[dc(key = "response_dcmm")]
    response_dcmm: BinaryPayload,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct WasmTraceResourceInterruptionDcV1 {
    #[dc(key = "after_logical_steps")]
    after_logical_steps: u64,
    #[dc(key = "interruption")]
    interruption: Option<WasmResourceInterruptionDcV1>,
    #[dc(key = "decision")]
    decision: PermissionDecisionDcV1,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct WasmTraceNonResourceTrapDcV1 {
    #[dc(key = "after_logical_steps")]
    after_logical_steps: u64,
    #[dc(key = "trap_message")]
    trap_message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(key_value)]
struct WasmTraceCompleteDcV1 {
    #[dc(key = "logical_step")]
    logical_step: u64,
    #[dc(key = "output_dcmm")]
    output_dcmm: BinaryPayload,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(names, begin = 310, end = 311)]
enum WasmTraceEventDcV1 {
    #[dc(name = "yield_frame")]
    YieldFrame(WasmTraceYieldFrameDcV1),
    #[dc(name = "capability_interaction")]
    CapabilityInteraction(WasmTraceCapabilityInteractionDcV1),
    #[dc(name = "resource_interruption")]
    ResourceInterruption(WasmTraceResourceInterruptionDcV1),
    #[dc(name = "non_resource_trap")]
    NonResourceTrap(WasmTraceNonResourceTrapDcV1),
    #[dc(name = "complete")]
    Complete(WasmTraceCompleteDcV1),
}

impl LosslessWithContext for WasmExecutionTraceDcEnvelope {
    fn is_lossless(&self, _context: &SharedValueContext) -> bool {
        true
    }
}

fn encode_dcmst_payload(doc: &DcMstr) -> BinaryPayload {
    BinaryPayload(doc.as_bytes().to_vec())
}

fn decode_dcmst_payload(
    payload: BinaryPayload,
    field_label: &str,
) -> Result<DcMstring> {
    DcMstring::from_bytes(payload.0).map_err(|err| {
        anyhow::anyhow!(
            "Invalid .dcmm document payload in WasmExecutionTrace field '{field_label}': {err}"
        )
    })
}

fn usize_to_u64(val: usize, label: &str) -> Result<u64> {
    u64::try_from(val)
        .with_context(|| format!("WasmExecutionTrace {label} exceeds u64::MAX"))
}

fn u64_to_usize(val: u64, label: &str) -> Result<usize> {
    usize::try_from(val).with_context(|| {
        format!("WasmExecutionTrace {label} ({val}) exceeds host usize::MAX")
    })
}

impl From<&Privilege> for PrivilegeDcV1 {
    fn from(priv_val: &Privilege) -> Self {
        match priv_val {
            Privilege::FileIo => Self::FileIo,
            Privilege::Network => Self::Network,
            Privilege::HighResolutionTimers => Self::HighResolutionTimers,
            Privilege::ExcessiveCompute => Self::ExcessiveCompute,
            Privilege::SystemGraphQuery => Self::SystemGraphQuery,
            Privilege::ExecutePureWasm => Self::ExecutePureWasm,
            Privilege::Custom(name) => Self::Custom(name.clone()),
        }
    }
}

impl From<PrivilegeDcV1> for Privilege {
    fn from(wire: PrivilegeDcV1) -> Self {
        match wire {
            PrivilegeDcV1::FileIo => Self::FileIo,
            PrivilegeDcV1::Network => Self::Network,
            PrivilegeDcV1::HighResolutionTimers => Self::HighResolutionTimers,
            PrivilegeDcV1::ExcessiveCompute => Self::ExcessiveCompute,
            PrivilegeDcV1::SystemGraphQuery => Self::SystemGraphQuery,
            PrivilegeDcV1::ExecutePureWasm => Self::ExecutePureWasm,
            PrivilegeDcV1::Custom(name) => Self::Custom(name),
        }
    }
}

impl From<PermissionDecision> for PermissionDecisionDcV1 {
    fn from(dec: PermissionDecision) -> Self {
        match dec {
            PermissionDecision::Deny => Self::Deny,
            PermissionDecision::AutoMock => Self::AutoMock,
            PermissionDecision::ManualMock => Self::ManualMock,
            PermissionDecision::Allow => Self::Allow,
            PermissionDecision::BreakOutResumeNext => Self::BreakOutResumeNext,
        }
    }
}

impl From<PermissionDecisionDcV1> for PermissionDecision {
    fn from(wire: PermissionDecisionDcV1) -> Self {
        match wire {
            PermissionDecisionDcV1::Deny => Self::Deny,
            PermissionDecisionDcV1::AutoMock => Self::AutoMock,
            PermissionDecisionDcV1::ManualMock => Self::ManualMock,
            PermissionDecisionDcV1::Allow => Self::Allow,
            PermissionDecisionDcV1::BreakOutResumeNext => {
                Self::BreakOutResumeNext
            }
        }
    }
}

impl WasmResourceInterruptionDcV1 {
    fn try_from_runtime(intr: &WasmResourceInterruption) -> Result<Self> {
        Ok(match intr {
            WasmResourceInterruption::ComputeQuotaExhausted { limit } => {
                Self::ComputeQuotaExhausted(*limit)
            }
            WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages,
                max_pages,
            } => Self::MemoryLimitExceeded(ResourceBoundPairDcV1 {
                observed: usize_to_u64(*requested_pages, "requested_pages")?,
                limit: usize_to_u64(*max_pages, "max_pages")?,
            }),
            WasmResourceInterruption::TableLimitExceeded {
                requested_elements,
                max_elements,
            } => Self::TableLimitExceeded(ResourceBoundPairDcV1 {
                observed: usize_to_u64(
                    *requested_elements,
                    "requested_elements",
                )?,
                limit: usize_to_u64(*max_elements, "max_elements")?,
            }),
            WasmResourceInterruption::StepOutputSliceTooLarge {
                output_bytes,
                max_step_output_bytes,
            } => Self::StepOutputSliceTooLarge(ResourceBoundPairDcV1 {
                observed: usize_to_u64(*output_bytes, "output_bytes")?,
                limit: usize_to_u64(
                    *max_step_output_bytes,
                    "max_step_output_bytes",
                )?,
            }),
            WasmResourceInterruption::SessionOutputBudgetExceeded {
                cumulative_output_bytes,
                max_session_output_bytes,
            } => Self::SessionOutputBudgetExceeded(ResourceBoundPairDcV1 {
                observed: usize_to_u64(
                    *cumulative_output_bytes,
                    "cumulative_output_bytes",
                )?,
                limit: usize_to_u64(
                    *max_session_output_bytes,
                    "max_session_output_bytes",
                )?,
            }),
            WasmResourceInterruption::CapabilityPayloadTooLarge {
                payload_bytes,
                max_capability_payload_bytes,
            } => Self::CapabilityPayloadTooLarge(ResourceBoundPairDcV1 {
                observed: usize_to_u64(*payload_bytes, "payload_bytes")?,
                limit: usize_to_u64(
                    *max_capability_payload_bytes,
                    "max_capability_payload_bytes",
                )?,
            }),
            WasmResourceInterruption::TraceBufferBudgetExceeded {
                cumulative_trace_bytes,
                max_trace_bytes,
            } => Self::TraceBufferBudgetExceeded(ResourceBoundPairDcV1 {
                observed: usize_to_u64(
                    *cumulative_trace_bytes,
                    "cumulative_trace_bytes",
                )?,
                limit: usize_to_u64(*max_trace_bytes, "max_trace_bytes")?,
            }),
        })
    }

    fn into_runtime(self) -> Result<WasmResourceInterruption> {
        Ok(match self {
            Self::ComputeQuotaExhausted(limit) => {
                WasmResourceInterruption::ComputeQuotaExhausted { limit }
            }
            Self::MemoryLimitExceeded(p) => {
                WasmResourceInterruption::MemoryLimitExceeded {
                    requested_pages: u64_to_usize(
                        p.observed,
                        "requested_pages",
                    )?,
                    max_pages: u64_to_usize(p.limit, "max_pages")?,
                }
            }
            Self::TableLimitExceeded(p) => {
                WasmResourceInterruption::TableLimitExceeded {
                    requested_elements: u64_to_usize(
                        p.observed,
                        "requested_elements",
                    )?,
                    max_elements: u64_to_usize(p.limit, "max_elements")?,
                }
            }
            Self::StepOutputSliceTooLarge(p) => {
                WasmResourceInterruption::StepOutputSliceTooLarge {
                    output_bytes: u64_to_usize(p.observed, "output_bytes")?,
                    max_step_output_bytes: u64_to_usize(
                        p.limit,
                        "max_step_output_bytes",
                    )?,
                }
            }
            Self::SessionOutputBudgetExceeded(p) => {
                WasmResourceInterruption::SessionOutputBudgetExceeded {
                    cumulative_output_bytes: u64_to_usize(
                        p.observed,
                        "cumulative_output_bytes",
                    )?,
                    max_session_output_bytes: u64_to_usize(
                        p.limit,
                        "max_session_output_bytes",
                    )?,
                }
            }
            Self::CapabilityPayloadTooLarge(p) => {
                WasmResourceInterruption::CapabilityPayloadTooLarge {
                    payload_bytes: u64_to_usize(p.observed, "payload_bytes")?,
                    max_capability_payload_bytes: u64_to_usize(
                        p.limit,
                        "max_capability_payload_bytes",
                    )?,
                }
            }
            Self::TraceBufferBudgetExceeded(p) => {
                WasmResourceInterruption::TraceBufferBudgetExceeded {
                    cumulative_trace_bytes: u64_to_usize(
                        p.observed,
                        "cumulative_trace_bytes",
                    )?,
                    max_trace_bytes: u64_to_usize(p.limit, "max_trace_bytes")?,
                }
            }
        })
    }
}

impl WasmTraceEventDcV1 {
    fn try_from_runtime(ev: &WasmTraceEvent) -> Result<Self> {
        Ok(match ev {
            WasmTraceEvent::YieldFrame {
                logical_step,
                frame,
            } => Self::YieldFrame(WasmTraceYieldFrameDcV1 {
                logical_step: usize_to_u64(*logical_step, "logical_step")?,
                frame_dcmm: encode_dcmst_payload(frame),
            }),
            WasmTraceEvent::CapabilityInteraction {
                logical_step,
                privilege,
                request,
                decision,
                response,
            } => Self::CapabilityInteraction(
                WasmTraceCapabilityInteractionDcV1 {
                    logical_step: usize_to_u64(*logical_step, "logical_step")?,
                    privilege: PrivilegeDcV1::from(privilege),
                    request_dcmm: encode_dcmst_payload(request),
                    decision: PermissionDecisionDcV1::from(*decision),
                    response_dcmm: encode_dcmst_payload(response),
                },
            ),
            WasmTraceEvent::ResourceInterruption {
                after_logical_steps,
                interruption,
                decision,
            } => Self::ResourceInterruption(WasmTraceResourceInterruptionDcV1 {
                after_logical_steps: usize_to_u64(
                    *after_logical_steps,
                    "after_logical_steps",
                )?,
                interruption: match interruption {
                    Some(intr) => Some(
                        WasmResourceInterruptionDcV1::try_from_runtime(intr)?,
                    ),
                    None => None,
                },
                decision: PermissionDecisionDcV1::from(*decision),
            }),
            WasmTraceEvent::NonResourceTrap {
                after_logical_steps,
                trap_message,
            } => Self::NonResourceTrap(WasmTraceNonResourceTrapDcV1 {
                after_logical_steps: usize_to_u64(
                    *after_logical_steps,
                    "after_logical_steps",
                )?,
                trap_message: trap_message.clone(),
            }),
            WasmTraceEvent::Complete {
                logical_step,
                output,
            } => Self::Complete(WasmTraceCompleteDcV1 {
                logical_step: usize_to_u64(*logical_step, "logical_step")?,
                output_dcmm: encode_dcmst_payload(output),
            }),
        })
    }

    fn into_runtime(self) -> Result<WasmTraceEvent> {
        Ok(match self {
            Self::YieldFrame(y) => WasmTraceEvent::YieldFrame {
                logical_step: u64_to_usize(y.logical_step, "logical_step")?,
                frame: decode_dcmst_payload(y.frame_dcmm, "yield_frame.frame")?,
            },
            Self::CapabilityInteraction(c) => {
                WasmTraceEvent::CapabilityInteraction {
                    logical_step: u64_to_usize(c.logical_step, "logical_step")?,
                    privilege: Privilege::from(c.privilege),
                    request: decode_dcmst_payload(
                        c.request_dcmm,
                        "capability_interaction.request",
                    )?,
                    decision: PermissionDecision::from(c.decision),
                    response: decode_dcmst_payload(
                        c.response_dcmm,
                        "capability_interaction.response",
                    )?,
                }
            }
            Self::ResourceInterruption(r) => {
                WasmTraceEvent::ResourceInterruption {
                    after_logical_steps: u64_to_usize(
                        r.after_logical_steps,
                        "after_logical_steps",
                    )?,
                    interruption: match r.interruption {
                        Some(intr) => Some(intr.into_runtime()?),
                        None => None,
                    },
                    decision: PermissionDecision::from(r.decision),
                }
            }
            Self::NonResourceTrap(t) => WasmTraceEvent::NonResourceTrap {
                after_logical_steps: u64_to_usize(
                    t.after_logical_steps,
                    "after_logical_steps",
                )?,
                trap_message: t.trap_message,
            },
            Self::Complete(c) => WasmTraceEvent::Complete {
                logical_step: u64_to_usize(c.logical_step, "logical_step")?,
                output: decode_dcmst_payload(c.output_dcmm, "complete.output")?,
            },
        })
    }
}

impl WasmExecutionTrace {
    /// Serializes this execution trace into a canonical, strictly validated,
    /// versioned Document Character document (`Dc 547 "Begin operation session
    /// description"` .. `Dc 548 "End operation session description"`, schema
    /// version [`WASM_EXECUTION_TRACE_DC_SCHEMA_VERSION`]).
    ///
    /// # Errors
    /// Returns an error if any host `usize` count overflows 64-bit wire fields
    /// or Document Character encoding fails.
    pub fn to_dc_document(&self) -> Result<DcMstring> {
        let mut wire_events = Vec::with_capacity(self.events.len());
        for ev in &self.events {
            wire_events.push(WasmTraceEventDcV1::try_from_runtime(ev)?);
        }
        let wire_frames: Vec<BinaryPayload> = self
            .result
            .frames
            .iter()
            .map(|f| encode_dcmst_payload(f))
            .collect();
        let envelope =
            WasmExecutionTraceDcEnvelope::V1(WasmExecutionTraceDcV1 {
                schema_version: WASM_EXECUTION_TRACE_DC_SCHEMA_VERSION,
                result: WasmExecutionResultDcV1 {
                    output_dcmm: encode_dcmst_payload(&self.result.output),
                    frames_dcmm: wire_frames,
                    broke_out_early: self.result.broke_out_early,
                },
                events: wire_events,
                supervisor_revision_node_id: self.supervisor_revision_node_id,
                dependency_snapshot_node_ids: self
                    .dependency_snapshot_node_ids
                    .clone(),
                accounting_version: self.accounting_version,
                effective_config_bytes: BinaryPayload(
                    self.effective_config_bytes.clone(),
                ),
                last_interrupted_op_ordinal: self.last_interrupted_op_ordinal,
                last_interrupted_op_required_cost: self
                    .last_interrupted_op_required_cost,
                cumulative_trace_bytes: usize_to_u64(
                    self.cumulative_trace_bytes,
                    "cumulative_trace_bytes",
                )?,
            });
        let mut out = DcMstring::new();
        envelope.encode_dc_mixed(&mut out)?;
        Ok(out)
    }

    /// Deserializes a [`WasmExecutionTrace`] from a canonical versioned Document
    /// Character trace document produced by [`Self::to_dc_document`].
    ///
    /// # Errors
    /// Returns an error if `doc` fails strict Dc syntax/schema validation,
    /// declares an unsupported trace schema version, or contains malformed
    /// embedded `.dcmm` payloads.
    pub fn from_dc_document(doc: &DcMstr) -> Result<Self> {
        let strict = DcProjectionPolicy::strict();
        let envelope = doc
            .decode::<WasmExecutionTraceDcEnvelope>(&strict)
            .context(
                "Failed to decode WasmExecutionTrace Dc document envelope",
            )?;
        match envelope {
            WasmExecutionTraceDcEnvelope::V1(v1) => {
                ensure!(
                    v1.schema_version == WASM_EXECUTION_TRACE_DC_SCHEMA_VERSION,
                    "Unsupported WasmExecutionTrace Dc schema_version {} (supported: {})",
                    v1.schema_version,
                    WASM_EXECUTION_TRACE_DC_SCHEMA_VERSION
                );
                let output =
                    decode_dcmst_payload(v1.result.output_dcmm, "result.output")?;
                let mut frames =
                    Vec::with_capacity(v1.result.frames_dcmm.len());
                for f in v1.result.frames_dcmm {
                    frames.push(decode_dcmst_payload(f, "result.frames")?);
                }
                let mut events = Vec::with_capacity(v1.events.len());
                for ev in v1.events {
                    events.push(ev.into_runtime()?);
                }
                Ok(Self {
                    result: WasmExecutionResult {
                        output,
                        frames,
                        broke_out_early: v1.result.broke_out_early,
                    },
                    events,
                    supervisor_revision_node_id: v1.supervisor_revision_node_id,
                    dependency_snapshot_node_ids: v1
                        .dependency_snapshot_node_ids,
                    accounting_version: v1.accounting_version,
                    effective_config_bytes: v1.effective_config_bytes.0,
                    last_interrupted_op_ordinal: v1.last_interrupted_op_ordinal,
                    last_interrupted_op_required_cost: v1
                        .last_interrupted_op_required_cost,
                    cumulative_trace_bytes: u64_to_usize(
                        v1.cumulative_trace_bytes,
                        "cumulative_trace_bytes",
                    )?,
                })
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
    reason = "Standard test module relaxation"
)]
mod tests {
    use super::*;
    use crate::ExecutionContext;
    use ctb_formats_dcstring::DcChar;
    use ctb_formats_dcstring::DcDocumentNavigator;
    use ctb_formats_dcstring::converters::wasm::{
        DcWasmResourceLimits, DcWasmSession, WASM_RESOURCE_ACCOUNTING_VERSION,
    };

    fn mk_dcmst(s: &str) -> DcMstring {
        let mut m = DcMstring::new();
        for ch in s.chars() {
            m.push_char(DcChar::from_char(ch));
        }
        m
    }

    #[crate::ctb_test]
    fn test_wasm_execution_trace_dc_document_roundtrip_all_variants_and_strict_validation()
    -> Result<()> {
        let limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(12_345)
            .with_max_memory_pages(8);
        let f1 = mk_dcmst("frame-0");
        let req = mk_dcmst("FileIo");
        let resp = mk_dcmst("mock-file-contents");
        let out = mk_dcmst("final-output");

        let events = vec![
            WasmTraceEvent::YieldFrame {
                logical_step: 0,
                frame: f1.clone(),
            },
            WasmTraceEvent::CapabilityInteraction {
                logical_step: 1,
                privilege: Privilege::FileIo,
                request: req,
                decision: PermissionDecision::ManualMock,
                response: resp,
            },
            WasmTraceEvent::CapabilityInteraction {
                logical_step: 2,
                privilege: Privilege::Custom("custom_op".to_owned()),
                request: mk_dcmst("custom_op"),
                decision: PermissionDecision::Deny,
                response: DcMstring::new(),
            },
            WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 3,
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: 12_345,
                    },
                ),
                decision: PermissionDecision::Allow,
            },
            WasmTraceEvent::ResourceInterruption {
                after_logical_steps: 3,
                interruption: Some(
                    WasmResourceInterruption::MemoryLimitExceeded {
                        requested_pages: 9,
                        max_pages: 8,
                    },
                ),
                decision: PermissionDecision::BreakOutResumeNext,
            },
            WasmTraceEvent::NonResourceTrap {
                after_logical_steps: 3,
                trap_message: "integer divide by zero".to_owned(),
            },
            WasmTraceEvent::Complete {
                logical_step: 3,
                output: out.clone(),
            },
        ];
        let cumulative_trace_bytes = events
            .iter()
            .map(WasmTraceEvent::estimated_trace_bytes)
            .sum();

        let trace = WasmExecutionTrace {
            result: WasmExecutionResult {
                output: out,
                frames: vec![f1],
                broke_out_early: false,
            },
            events,
            supervisor_revision_node_id: Some(8_590_029_659),
            dependency_snapshot_node_ids: vec![8_589_934_600, 8_590_029_659],
            accounting_version: WASM_RESOURCE_ACCOUNTING_VERSION,
            effective_config_bytes: limits.encode_canonical_config_bytes(),
            last_interrupted_op_ordinal: Some(42),
            last_interrupted_op_required_cost: Some(17),
            cumulative_trace_bytes,
        };

        let dc_doc = trace.to_dc_document()?;
        DcDocumentNavigator::from_mstr(&dc_doc).validate_document_strict()?;

        let decoded = WasmExecutionTrace::from_dc_document(&dc_doc)?;
        assert_eq!(decoded, trace);

        // Bumping `schema_version` to an unsupported version (`2`) must fail deterministically:
        let bad_v2 = WasmExecutionTraceDcEnvelope::V1(WasmExecutionTraceDcV1 {
            schema_version: 2,
            result: WasmExecutionResultDcV1 {
                output_dcmm: encode_dcmst_payload(&trace.result.output),
                frames_dcmm: Vec::new(),
                broke_out_early: false,
            },
            events: Vec::new(),
            supervisor_revision_node_id: None,
            dependency_snapshot_node_ids: Vec::new(),
            accounting_version: WASM_RESOURCE_ACCOUNTING_VERSION,
            effective_config_bytes: BinaryPayload(
                limits.encode_canonical_config_bytes(),
            ),
            last_interrupted_op_ordinal: None,
            last_interrupted_op_required_cost: None,
            cumulative_trace_bytes: 0,
        });
        let mut bad_doc = DcMstring::new();
        bad_v2.encode_dc_mixed(&mut bad_doc)?;
        let err = WasmExecutionTrace::from_dc_document(&bad_doc).unwrap_err();
        assert!(
            err.to_string()
                .contains("Unsupported WasmExecutionTrace Dc schema_version 2"),
            "Unexpected error on unsupported schema_version: {err:#}"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_effectful_wasm_session_trace_dc_roundtrip_and_replay() -> Result<()>
    {
        // Multi-step effectful WASM session yielding a capability request, resuming with host
        // response, and completing — serialized to a Dc document, decoded, and replayed!
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (global $__heap_ptr (export "__heap_ptr") (mut i32) (i32.const 256))
              (func $__ctb_capability_yield (export "__ctb_capability_yield"))
              (func (export "step") (result i32)
                (local $in_ptr i32)
                (local $in_len i32)
                (local $r_ptr i32)
                (local $r_len i32)
                (local.set $in_ptr (i32.load (i32.const 0)))
                (local.set $in_len (i32.load (i32.const 4)))
                ;; Request capability echoing initial input ("FileIo"):
                (i32.store (i32.const 8) (local.get $in_ptr))
                (i32.store (i32.const 12) (local.get $in_len))
                (call $__ctb_capability_yield)
                ;; Read capability response and return it as final Complete output:
                (local.set $r_ptr (i32.load (i32.const 0)))
                (local.set $r_len (i32.load (i32.const 4)))
                (i32.store (i32.const 8) (local.get $r_ptr))
                (i32.store (i32.const 12) (local.get $r_len))
                (i32.const 0)))
        "#;
        let wasm_bytes =
            ctb_formats_dcstring::converters::wat::wat_to_wasm(wat)?;
        let input = mk_dcmst("FileIo");
        let limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(50_000);

        let mut record_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_bytes,
            &input,
            None,
            limits,
        )?;
        let mut record_ctx = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::FileIo,
                PermissionDecision::AutoMock,
            );
        let recorded_trace = record_ctx
            .execute_wasm_session_default_with_trace(
                &mut record_session,
                &input,
            )?;
        assert!(recorded_trace.events.iter().any(|ev| matches!(
            ev,
            WasmTraceEvent::CapabilityInteraction {
                privilege: Privilege::FileIo,
                decision: PermissionDecision::AutoMock,
                ..
            }
        )));

        // Persist trace as a canonical Dc document and decode it fresh:
        let persisted_dc = recorded_trace.to_dc_document()?;
        DcDocumentNavigator::from_mstr(&persisted_dc)
            .validate_document_strict()?;
        let loaded_trace = WasmExecutionTrace::from_dc_document(&persisted_dc)?;
        assert_eq!(loaded_trace, recorded_trace);

        // Replay a brand-new session strictly from the deserialized Dc trace (even under a
        // differently configured ExecutionContext, proving replay uses recorded trace responses):
        let mut replay_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_bytes,
            &input,
            None,
            limits,
        )?;
        let mut replay_ctx = ExecutionContext::new(false);
        let replayed = replay_ctx.replay_wasm_session_trace(
            &mut replay_session,
            &input,
            &loaded_trace,
        )?;
        assert_eq!(replayed, loaded_trace);
        Ok(())
    }
}
