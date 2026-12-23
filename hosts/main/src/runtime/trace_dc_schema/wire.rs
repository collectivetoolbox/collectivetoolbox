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

//! Schema v4 (`Dc 1965`..`Dc 1988`) and legacy schema v1–v3 (`Dc 1947`..`Dc 1953`)
//! `#[derive(DcMixed)]` wire projections for [`WasmReplayLog`].

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(begin = 1943, end = 1944, ignore_unknown)]
pub(super) struct WasmReplaySchemaVersionProbe {
    #[dc(1945)]
    pub(super) schema_version: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(begin = 1943, end = 1944)]
pub(super) struct WasmReplayLogDcV4 {
    #[dc(1945)]
    pub(super) schema_version: u32,
    #[dc(1946)]
    pub(super) kernel_pin: DcOptionalPinDescription,
    #[dc(nested = 1968)]
    pub(super) effective_limits: DcResourceLimitsRecord,
    #[dc(1987)]
    pub(super) initial_input: DcMstring,
    #[dc(nested = 1980)]
    pub(super) events: Vec<RecordedSessionEventDcV4>,
    #[dc(nested = 1985)]
    pub(super) observations: Vec<RecordedSessionObservationDcV4>,
    #[dc(extra)]
    pub(super) extra_critical_items: Vec<DcOpaqueNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(begin = 1980, end = 1981)]
pub(super) struct RecordedSessionEventDcV4 {
    #[dc(1982, omit_default)]
    pub(super) completed_logical_steps: Option<u64>,
    #[dc(1983, omit_default)]
    pub(super) op_checkpoint_ordinal: Option<DcOptionalNatural0>,
    #[dc(1988, omit_default)]
    pub(super) capability_response: Option<DcMstring>,
    #[dc(1951, omit_default)]
    pub(super) compute_quota_grant: Option<u64>,
    #[dc(1952, omit_default)]
    pub(super) interruption_termination: Option<TerminationDecisionDcV1>,
    #[dc(1984, omit_default)]
    pub(super) push_event: Option<DcMstring>,
    #[dc(nested = [1954, 1955, 1956])]
    pub(super) step_budget_decision: Option<ReplayDecisionDcV1>,
    #[dc(nested = 1985)]
    pub(super) observations: Vec<RecordedSessionObservationDcV4>,
    #[dc(extra)]
    pub(super) extra_critical_items: Vec<DcOpaqueNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, DcMixed)]
#[dc(begin = 1985, end = 1986)]
pub(super) struct RecordedSessionObservationDcV4 {
    #[dc(extra)]
    pub(super) items: Vec<DcOpaqueNode>,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
#[dc(begin = 1943, end = 1944)]
pub(super) struct WasmReplayLogDcV1 {
    #[dc(1945)]
    pub(super) schema_version: u32,
    #[dc(1946)]
    pub(super) kernel_pin: KernelPinDcV1,
    #[dc(1947)]
    pub(super) effective_config_bytes: BinaryPayload,
    #[dc(1948)]
    pub(super) initial_input_dcmm: BinaryPayload,
    #[dc(1949)]
    pub(super) host_responses: Vec<HostInterruptionResponseDcV1>,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
pub(super) enum KernelPinDcV1 {
    #[dc(641)]
    SystemMostRecent(DcChar),
    #[dc(316)]
    Absent,
}

#[derive(Debug, Clone, PartialEq, Eq, DcMixed)]
pub(super) enum HostInterruptionResponseDcV1 {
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
pub(super) enum TerminationDecisionDcV1 {
    #[dc(1955)]
    Deny,
    #[dc(1956)]
    BreakOutResumeNext,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, DcMixed)]
pub(super) enum ReplayDecisionDcV1 {
    #[dc(1954)]
    Allow,
    #[dc(1955)]
    Deny,
    #[dc(1956)]
    BreakOutResumeNext,
}

impl From<WasmReplayObservation> for RecordedSessionObservationDcV4 {
    fn from(obs: WasmReplayObservation) -> Self {
        Self { items: obs.items }
    }
}

impl From<RecordedSessionObservationDcV4> for WasmReplayObservation {
    fn from(wire: RecordedSessionObservationDcV4) -> Self {
        Self { items: wire.items }
    }
}

impl RecordedSessionEventDcV4 {
    pub(super) fn try_from_response(
        resp: &WasmReplayHostResponse,
    ) -> Result<Self> {
        match resp {
            WasmReplayHostResponse::CapabilityResponse(doc) => Ok(Self {
                completed_logical_steps: None,
                op_checkpoint_ordinal: None,
                capability_response: Some(doc.clone()),
                compute_quota_grant: None,
                interruption_termination: None,
                push_event: None,
                step_budget_decision: None,
                observations: Vec::new(),
                extra_critical_items: Vec::new(),
            }),
            WasmReplayHostResponse::ComputeQuotaGrant(units) => Ok(Self {
                completed_logical_steps: None,
                op_checkpoint_ordinal: None,
                capability_response: None,
                compute_quota_grant: Some(*units),
                interruption_termination: None,
                push_event: None,
                step_budget_decision: None,
                observations: Vec::new(),
                extra_critical_items: Vec::new(),
            }),
            WasmReplayHostResponse::InterruptionTermination(decision) => {
                Ok(Self {
                    completed_logical_steps: None,
                    op_checkpoint_ordinal: None,
                    capability_response: None,
                    compute_quota_grant: None,
                    interruption_termination: Some(
                        TerminationDecisionDcV1::try_from_decision(*decision)?,
                    ),
                    push_event: None,
                    step_budget_decision: None,
                    observations: Vec::new(),
                    extra_critical_items: Vec::new(),
                })
            }
            WasmReplayHostResponse::ExternalStepInterruption {
                after_logical_steps,
                decision,
            } => Ok(Self {
                completed_logical_steps: Some(*after_logical_steps),
                op_checkpoint_ordinal: None,
                capability_response: None,
                compute_quota_grant: None,
                interruption_termination: None,
                push_event: None,
                step_budget_decision: Some(
                    ReplayDecisionDcV1::try_from_decision(*decision)?,
                ),
                observations: Vec::new(),
                extra_critical_items: Vec::new(),
            }),
            WasmReplayHostResponse::PushEvent {
                after_logical_steps,
                op_ordinal,
                payload,
            } => Ok(Self {
                completed_logical_steps: Some(*after_logical_steps),
                op_checkpoint_ordinal: Some(DcOptionalNatural0(*op_ordinal)),
                capability_response: None,
                compute_quota_grant: None,
                interruption_termination: None,
                push_event: Some(payload.clone()),
                step_budget_decision: None,
                observations: Vec::new(),
                extra_critical_items: Vec::new(),
            }),
            WasmReplayHostResponse::AnnotatedEvent {
                completed_logical_steps,
                op_ordinal,
                action,
                observations,
                extra_critical_items,
            } => {
                let mut base = if let Some(act) = action {
                    Self::try_from_response(act)?
                } else {
                    Self {
                        completed_logical_steps: None,
                        op_checkpoint_ordinal: None,
                        capability_response: None,
                        compute_quota_grant: None,
                        interruption_termination: None,
                        push_event: None,
                        step_budget_decision: None,
                        observations: Vec::new(),
                        extra_critical_items: Vec::new(),
                    }
                };
                if completed_logical_steps.is_some() {
                    base.completed_logical_steps = *completed_logical_steps;
                }
                if let Some(ord) = op_ordinal {
                    base.op_checkpoint_ordinal = Some(DcOptionalNatural0(*ord));
                }
                base.observations.extend(
                    observations
                        .iter()
                        .cloned()
                        .map(RecordedSessionObservationDcV4::from),
                );
                base.extra_critical_items
                    .extend(extra_critical_items.iter().cloned());
                Ok(base)
            }
        }
    }

    pub(super) fn into_response(self) -> Result<WasmReplayHostResponse> {
        let mut action_count = 0usize;
        if self.capability_response.is_some() {
            action_count = action_count.saturating_add(1);
        }
        if self.compute_quota_grant.is_some() {
            action_count = action_count.saturating_add(1);
        }
        if self.interruption_termination.is_some() {
            action_count = action_count.saturating_add(1);
        }
        if self.push_event.is_some() {
            action_count = action_count.saturating_add(1);
        }
        if self.step_budget_decision.is_some() {
            action_count = action_count.saturating_add(1);
        }
        ensure!(
            action_count <= 1,
            "RecordedSessionEvent (Dc 1980..1981) contains {action_count} conflicting primary event clauses"
        );

        let primary = if let Some(cap_doc) = self.capability_response {
            Some(WasmReplayHostResponse::CapabilityResponse(cap_doc))
        } else if let Some(grant) = self.compute_quota_grant {
            Some(WasmReplayHostResponse::ComputeQuotaGrant(grant))
        } else if let Some(term) = self.interruption_termination {
            Some(WasmReplayHostResponse::InterruptionTermination(
                term.into_decision(),
            ))
        } else if let Some(push_doc) = self.push_event {
            let after_logical_steps = self.completed_logical_steps.context(
                "HostAsynchronousPushEvent (Dc 1984) inside Dc 1980..1981 requires CompletedLogicalStepCount (Dc 1982)",
            )?;
            let op_ordinal = self.op_checkpoint_ordinal.and_then(|o| o.0);
            Some(WasmReplayHostResponse::PushEvent {
                after_logical_steps,
                op_ordinal,
                payload: push_doc,
            })
        } else if let Some(step_dec) = self.step_budget_decision {
            let after_logical_steps = self.completed_logical_steps.context(
                "Step-budget interruption decision (Dc 1954..1956) inside Dc 1980..1981 requires CompletedLogicalStepCount (Dc 1982)",
            )?;
            Some(WasmReplayHostResponse::ExternalStepInterruption {
                after_logical_steps,
                decision: step_dec.into_decision(),
            })
        } else {
            None
        };

        let has_extra_envelope = !self.observations.is_empty()
            || !self.extra_critical_items.is_empty()
            || (primary.is_none())
            || (self.completed_logical_steps.is_some()
                && !matches!(
                    primary,
                    Some(
                        WasmReplayHostResponse::ExternalStepInterruption { .. }
                            | WasmReplayHostResponse::PushEvent { .. }
                    )
                ))
            || (self.op_checkpoint_ordinal.is_some()
                && !matches!(
                    primary,
                    Some(WasmReplayHostResponse::PushEvent { .. })
                ));

        if !has_extra_envelope && let Some(resp) = primary {
            return Ok(resp);
        }

        Ok(WasmReplayHostResponse::AnnotatedEvent {
            completed_logical_steps: self.completed_logical_steps,
            op_ordinal: self.op_checkpoint_ordinal.map(|o| o.0),
            action: primary.map(Box::new),
            observations: self
                .observations
                .into_iter()
                .map(WasmReplayObservation::from)
                .collect(),
            extra_critical_items: self.extra_critical_items,
        })
    }
}

impl TerminationDecisionDcV1 {
    pub(super) fn try_from_decision(
        decision: PermissionDecision,
    ) -> Result<Self> {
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

    pub(super) const fn into_decision(self) -> PermissionDecision {
        match self {
            Self::Deny => PermissionDecision::Deny,
            Self::BreakOutResumeNext => PermissionDecision::BreakOutResumeNext,
        }
    }
}

impl ReplayDecisionDcV1 {
    pub(super) fn try_from_decision(
        decision: PermissionDecision,
    ) -> Result<Self> {
        match decision {
            PermissionDecision::Allow => Ok(Self::Allow),
            PermissionDecision::Deny => Ok(Self::Deny),
            PermissionDecision::BreakOutResumeNext => {
                Ok(Self::BreakOutResumeNext)
            }
            other => bail!(
                "Step interruption decision requires Allow, Deny, or BreakOutResumeNext, got {other:?}"
            ),
        }
    }

    pub(super) const fn into_decision(self) -> PermissionDecision {
        match self {
            Self::Allow => PermissionDecision::Allow,
            Self::Deny => PermissionDecision::Deny,
            Self::BreakOutResumeNext => PermissionDecision::BreakOutResumeNext,
        }
    }
}

impl KernelPinDcV1 {
    pub(super) fn try_from_opt_pin(opt_pin: Option<u128>) -> Result<Self> {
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

    pub(super) fn into_opt_pin_and_desc(
        self,
    ) -> Result<(Option<u128>, Option<DcPinDescription>)> {
        match self {
            Self::Absent => Ok((None, None)),
            Self::SystemMostRecent(dc) => {
                let pin_id = dc.to_u128();
                ensure!(
                    (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id),
                    "Decoded ExecutionKernelPin (Dc 1946) System-block node ID {pin_id} is outside [{SYSTEM_REGION_START}, {SYSTEM_REGION_END}]"
                );
                Ok((
                    Some(pin_id),
                    Some(DcPinDescription::from_system_node_id(pin_id)),
                ))
            }
        }
    }
}

impl HostInterruptionResponseDcV1 {
    pub(super) fn try_from_response(
        resp: &WasmReplayHostResponse,
        schema_version: u32,
    ) -> Result<Self> {
        match resp {
            WasmReplayHostResponse::CapabilityResponse(payload) => {
                let raw = if schema_version
                    == LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
                {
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
            WasmReplayHostResponse::PushEvent { .. } => bail!(
                "HostAsynchronousPushEvent (Dc 1984) requires WasmReplayLog schema_version >= 4 (got {schema_version})"
            ),
            WasmReplayHostResponse::AnnotatedEvent { .. } => bail!(
                "Annotated Dc 1980..1981 session events require WasmReplayLog schema_version >= 4 (got {schema_version})"
            ),
        }
    }

    pub(super) fn into_response(
        self,
        schema_version: u32,
    ) -> Result<WasmReplayHostResponse> {
        match self {
            Self::CapabilityResponse(payload) => {
                let decoded = if schema_version
                    == LEGACY_V3_MAILBOX_REPLAY_LOG_SCHEMA_VERSION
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
