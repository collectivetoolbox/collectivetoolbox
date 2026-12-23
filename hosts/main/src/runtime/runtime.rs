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

//! Subprocess runtime, job supervisor, and execution environment manager.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace crate prelude"
)]
pub(crate) use ctb_utilities::*;

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace prelude"
)]
pub use ctb_utilities::ipc::service_prelude::*;

#[cfg(feature = "cli")]
pub mod cli;
pub mod trace_dc_schema;
pub use trace_dc_schema::{
    WASM_REPLAY_LOG_SCHEMA_VERSION, WasmPrefixReplayOutcome,
    WasmReplayHostResponse, WasmReplayLog, WasmReplayObservation,
};

use ctb_utilities::ipc::service_traits::{
    ChildIpcContext, renderer::RenderSettings,
};
use serde::{Deserialize, Serialize};

mod execution_context;
mod supervisor_admission;
mod trace_replay;

pub use execution_context::*;
pub use supervisor_admission::*;
pub use ctb_formats_dcstring::{
    WasmGraphResolutionBlocked, WasmOuterComputeQuotaExhausted,
    WasmPreemptCheckpointReached,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct Document {
    data: Vec<u8>,
}

const NETWORK_SERVICE_NAME: &str = "network";
const NETWORK_METHOD_ECHO: &str = "echo";

/// Start a document runtime with the provided document data.
///
/// This initializes the runtime environment for document processing,
/// setting up the event loop and IPC orchestration infrastructure.
#[ipc_method]
pub fn start(#[ipc(shm)] document: Vec<u8>) -> i32 {
    let doc = Document { data: document };
    log_fmt!("runtime started with {} bytes", doc.data.len());
    0
}

/// Post a rendered frame to the workspace.
///
/// The workspace can attribute the frame to a subprocess via the sender
/// context included in the IPC message envelope.
pub async fn post_frame_to_workspace(
    ipc: &dyn ChildIpcContext,
    bytes: Vec<u8>,
    content_type: &str,
) -> Result<()> {
    ipc.send_data_plane_message(bytes, content_type).await
}

/// Loads a serialized document into native [`ctb_formats_dcstring::DcMstring`]
/// representation via [`ctb_formats_conversion`].
///
/// # Errors
/// Returns an error if format autodetection or conversion fails.
#[cfg(feature = "cli")]
pub fn load_document(
    bytes: &[u8],
    filename_hint: Option<&str>,
    from: Option<ctb_formats_conversion::convert_api::SupportedDcInputFormat>,
    permissive: bool,
) -> Result<ctb_formats_conversion::convert_api::DcConversionResult> {
    use ctb_formats_conversion::convert_api::{
        DcConversionOptions, FormatSpec, convert_bytes_to_dcmstring,
    };

    ctb_wasm_substitutes::ensure_registered();
    let options = DcConversionOptions {
        format: match from {
            Some(fmt) => FormatSpec::Format(fmt),
            None => FormatSpec::Auto,
        },
        allow_binary_encapsulation: false,
        permissive,
    };
    convert_bytes_to_dcmstring(bytes, filename_hint, &options)
}

/// Constructs a validated drawable display frame from an evaluated [`DcMstr`]
/// document by delegating directly to the graph-resident StageR 3
/// `std/runtime/kernel_entry::preparePinnedDisplayFrame` (and
/// `std/runtime/runtime::prepareDisplayFrame`) routine.
///
/// # Errors
/// Returns an error if graph display-frame lowering fails.
pub fn prepare_display_frame_with_resolver(
    doc: &ctb_formats_dcstring::DcMstr,
    resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
) -> Result<ctb_formats_dcstring::DcMstring> {
    use ctb_formats_dcstring::{DcChar, SeedGraphIndex};

    ctb_wasm_substitutes::ensure_registered();
    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let is_bundled = resolver
        .seed_graph()
        .is_some_and(SeedGraphIndex::is_pure_bundled_system_snapshot);
    if !is_bundled
        && let Some(routine_dc) = lookup_graph_runtime_display_routine(resolver)
    {
        return ctb_formats_dcstring::converters::wasm::run_graph_stager_dcs_routine_with_quota(
            routine_dc,
            &chars,
            resolver,
            None,
        )?
        .context(
            "std/runtime/runtime::prepareDisplayFrame has no active StageR decomposition",
        );
    }

    let head_res = ctb_formats_dcstring::syntax::default_syntax_resolver();
    let kernel_routine = lookup_graph_kernel_display_routine(head_res.as_ref())
        .context(
            "Missing std/runtime/kernel_entry::preparePinnedDisplayFrame in System graph",
        )?;
    let mut req_chars = Vec::new();
    let opt_doc_pin =
        SystemSupervisorAdmission::scan_first_pin_description(doc, resolver)?;
    if opt_doc_pin.is_none()
        && let Some(sg) = resolver.seed_graph()
        && let Some(res_pin) = sg.system_block_most_recent_node_id()
    {
        req_chars.push(ctb_formats_dcstring::dc::DC_BEGIN_PIN_DESCRIPTION);
        req_chars.push(
            ctb_formats_dcstring::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
        );
        req_chars.push(DcChar::from_u128(res_pin));
        req_chars.push(ctb_formats_dcstring::dc::DC_END_PIN_DESCRIPTION);
    }
    req_chars.extend_from_slice(&chars);
    let out = ctb_formats_dcstring::converters::wasm::run_graph_stager_dcs_routine_with_quota(
        kernel_routine,
        &req_chars,
        head_res.as_ref(),
        None,
    )?
    .context(
        "std/runtime/kernel_entry::preparePinnedDisplayFrame has no active StageR decomposition",
    )?;
    if opt_doc_pin.is_none() && req_chars.len() > chars.len() {
        let out_str = out.to_dc_string()?;
        let out_chars: Vec<DcChar> = out_str.chars().collect();
        let strip_len = if out_chars.first().copied()
            == Some(ctb_formats_dcstring::dc::DC_BEGIN_PIN_DESCRIPTION)
            && out_chars.get(1).copied()
                == Some(
                    ctb_formats_dcstring::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                )
            && out_chars.get(3).copied()
                == Some(ctb_formats_dcstring::dc::DC_END_PIN_DESCRIPTION)
        {
            Some(4usize)
        } else if out_chars.first().copied()
            == Some(
                ctb_formats_dcstring::dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            )
            && out_chars.len() >= 2
        {
            Some(2usize)
        } else {
            None
        };
        if let Some(skip) = strip_len {
            let mut stripped = ctb_formats_dcstring::DcMstring::new();
            for &ch in out_chars.get(skip..).into_iter().flatten() {
                stripped.push_char(ch);
            }
            return Ok(stripped);
        }
    }
    Ok(out)
}

fn lookup_graph_kernel_display_routine(
    resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
) -> Option<ctb_formats_dcstring::DcChar> {
    const PREPARE_PINNED_DISPLAY_FRAME_ID: u128 = 8_590_058_659;
    let sg = resolver.seed_graph()?;
    let direct = DcShorthand::from_global_id(PREPARE_PINNED_DISPLAY_FRAME_ID);
    if sg
        .resolve_stagel_decomposition_tokens(direct)
        .ok()
        .flatten()
        .is_some()
    {
        return Some(ctb_formats_dcstring::DcChar::from_u128(
            PREPARE_PINNED_DISPLAY_FRAME_ID,
        ));
    }
    let ns = [
        "std".to_string(),
        "runtime".to_string(),
        "kernel_entry".to_string(),
    ];
    let exports = sg.resolve_stagel_namespace_exports(&ns).ok()?;
    let subj_sh = *exports.get("preparePinnedDisplayFrame")?.first()?;
    let gid = subj_sh.to_global_id().ok()?;
    Some(ctb_formats_dcstring::DcChar::from_u128(gid))
}

fn lookup_graph_runtime_display_routine(
    resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
) -> Option<ctb_formats_dcstring::DcChar> {
    const PREPARE_DISPLAY_FRAME_ID: u128 = 8_590_013_773;
    let sg = resolver.seed_graph()?;
    let direct = DcShorthand::from_global_id(PREPARE_DISPLAY_FRAME_ID);
    if sg
        .resolve_stagel_decomposition_tokens(direct)
        .ok()
        .flatten()
        .is_some()
    {
        return Some(ctb_formats_dcstring::DcChar::from_u128(
            PREPARE_DISPLAY_FRAME_ID,
        ));
    }
    let ns = [
        "std".to_string(),
        "runtime".to_string(),
        "runtime".to_string(),
    ];
    let exports = sg.resolve_stagel_namespace_exports(&ns).ok()?;
    let subj_sh = *exports.get("prepareDisplayFrame")?.first()?;
    let gid = subj_sh.to_global_id().ok()?;
    Some(ctb_formats_dcstring::DcChar::from_u128(gid))
}

/// Test function demonstrating nested document runtime spawning via
/// dependency-injected IPC.
///
/// In real use, the document runtime would send a request to the workspace to
/// spawn a sub-document process and pass the workspace the node ID to render
/// in a single `start_document()` (or something like that) call. The workspace
/// would then handle most interaction with the subprocess (including the final
/// render of multiple documents composed together), because the runtime for one
/// document shouldn't have access to the runtimes for nested documents data or
/// state beyond the initial node ID or passed through secure message passing.
///
/// # Arguments
///
/// * `document` - The document content to process
/// * `ipc` - The IPC context for communicating with the workspace
///
/// # Returns
///
/// A formatted string combining the original document with the subprocess
/// response.
#[ipc_method]
pub async fn test_simple_nested_document(
    #[ipc(shm)] document: String,
    settings: RenderSettings,
) -> Result<i32> {
    let ipc = ipc!();
    let renderer = ipc.request_spawn_renderer(None).await?;
    let response_str = renderer
        .render_from_string(document.as_str(), settings)
        .await?;
    let subruntime = ipc.request_spawn_runtime(None).await?;
    let subruntime_response = subruntime
        .test_prepend(
            response_str.clone(),
            "Prepend example 12345: ".to_string(),
        )
        .await?;

    // First, send a rendered frame back to the workspace.
    let frame = format!(
        "Runtime input document: {document}. Rendered: {response_str}. With subdocument: {subruntime_response}."
    );
    post_frame_to_workspace(ipc, frame.into_bytes(), "text/plain").await?;

    // Denial test: attempt an unauthorized direct call to the network service.
    // The workspace capability router should reject this and log an ERROR.
    let denial_args = postcard_helpers::encode(
        &b"unauthorized network request".to_vec(),
        "network echo request",
    )?;

    // Best-effort: we expect this to fail due to runtime capabilities.
    let _ = ipc
        .call_raw(NETWORK_SERVICE_NAME, NETWORK_METHOD_ECHO, denial_args)
        .await;

    // Then, request that the workspace shuts down.
    ipc.request_workspace_shutdown(Some(
        "runtime requested shutdown after posting frame".into(),
    ))
    .await?;

    // Finally, return an exit code.
    Ok(0)
}

#[expect(clippy::unused_async, reason = "IPC method interface requirement")]
#[ipc_method]
/// Test method: prepend a string to the document.
///
/// This is a test helper for IPC routing verification during example
/// development.
pub async fn test_prepend(document: String, prepend: String) -> String {
    format!("{prepend}{document}")
}

use ctb_formats_dcstring::{
    DcChar, DcMstr, DcMstring, DcRole, DcShorthand, DcString,
    DcWasmResourceLimits, DcWasmSession, DcWasmWatchdogLimits, SeedGraphIndex,
    SyntaxRuleResolver, WASM_RESOURCE_ACCOUNTING_VERSION,
    WASM_V2_BYTECODE_ACCOUNTING_VERSION,
    WasmResourceInterruption, WasmStepOutcome,
    converters::eval_pure_graph_capability_request, dc,
};
use std::collections::HashMap;

/// Authenticated System supervisor bootstrap admission and compiled local resource counters.
///
/// The runtime supervisor is not an ordinary user document: it is instantiated only by the host
/// bootstrap entrypoint from an unpinned single-Short-Dc document whose active definition and
/// transitive dependency subgraph carry authenticated bundled System provenance. User quota
/// configuration is validated and compiled once at admission (or at an explicit task/step
/// boundary) into compact local integer counters (`compiled_limits`) so execution never reads
/// mutable graph state per instruction.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SystemSupervisorAdmission {
    /// Short Dc entry point of the System supervisor base document.
    pub entry_dc: DcChar,
    /// Active System-block graph node ID holding the supervisor's canonical decomposition.
    pub supervisor_revision_node_id: u128,
    /// Sorted, deduplicated System-block node IDs in the supervisor's transitive dependency snapshot.
    pub dependency_snapshot_node_ids: Vec<u128>,
    /// Deterministic resource-accounting rule version (`WASM_RESOURCE_ACCOUNTING_VERSION`).
    pub accounting_version: u32,
    /// Compiled local integer resource counters (clamped by emergency host watchdog bounds).
    pub compiled_limits: DcWasmResourceLimits,
    /// Canonical 76-byte serialized snapshot of `compiled_limits` recorded in execution traces.
    pub effective_config_bytes: Vec<u8>,
}

/// Native Document Character runtime value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RuntimeValue {
    /// Document Character string representation without premature UTF-8
    /// decoding.
    DcStr(DcString),
    /// Numeric value.
    Number(i64),
    /// Structured list of runtime values.
    List(Vec<RuntimeValue>),
    /// 0-bit unit value for statements or void routines.
    Unit,
    /// Unreachable value.
    Never,
}

mod serde_opt_dc_char {
    use super::DcChar;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    pub(super) fn serialize<S: Serializer>(
        val: &Option<DcChar>,
        serializer: S,
    ) -> std::result::Result<S::Ok, S::Error> {
        val.map(DcChar::to_u128).serialize(serializer)
    }

    pub(super) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Option<DcChar>, D::Error> {
        Option::<u128>::deserialize(deserializer)
            .map(|opt| opt.map(DcChar::from_u128))
    }
}

/// Capability privilege requested by a running document.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Privilege {
    /// Filesystem input/output (`Dc 1957`).
    FileIo,
    /// Network communication (`Dc 1958`).
    Network,
    /// High-resolution timers or clock operations (`Dc 1959`).
    HighResolutionTimers,
    /// Compute-quota exhaustion or explicit additional compute-quota request (`Dc 1960`).
    ExcessiveCompute,
    /// Read-only minimal query of the active System graph (`Dc 1939`).
    SystemGraphQuery,
    /// Read-only direct raw query of unfolded System-block graph nodes (`Dc 1961`).
    DirectRawSystemGraphQuery,
    /// Pure child WebAssembly execution (`Dc 1940`) under shared task quotas.
    ExecutePureWasm,
    /// Unrecognized or malformed capability request head token (fail-closed).
    Unrecognized(#[serde(with = "serde_opt_dc_char")] Option<DcChar>),
}

impl Privilege {
    /// Classifies a capability request `DcMstr` emitted by a WASM module
    /// (`WasmStepStatus::RequestCapability`) against `resolver`.
    #[must_use]
    pub fn from_request_dc_with_resolver(
        request: &DcMstr,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Self {
        let mut chars: Vec<DcChar> = Vec::new();
        for chunk in request.chunks() {
            match chunk {
                ctb_formats_dcstring::DcMixedChunk::Text(text) => {
                    chars.extend(text.chars().take(32));
                    if chars.len() >= 32 {
                        break;
                    }
                }
                ctb_formats_dcstring::DcMixedChunk::Binary { .. }
                | ctb_formats_dcstring::DcMixedChunk::BinaryWithMetadata {
                    ..
                } => break,
            }
        }
        let first = chars.first().copied();
        let verb_ch = if let Some(ch) = first
            && resolver.token_fills_role(ch.to_u128(), DcRole::ResolveToPin)
        {
            if chars.get(1).is_some_and(|c| {
                resolver
                    .token_fills_role(c.to_u128(), DcRole::BeginPinDescription)
            }) {
                let mut cur = 2usize;
                let mut found_verb = None;
                while let Some(&tok) = chars.get(cur) {
                    if resolver.token_fills_role(
                        tok.to_u128(),
                        DcRole::Escape,
                    ) {
                        cur = cur.saturating_add(2);
                        continue;
                    }
                    cur = cur.saturating_add(1);
                    if resolver.token_fills_role(
                        tok.to_u128(),
                        DcRole::EndPinDescription,
                    ) {
                        found_verb = chars.get(cur).copied();
                        break;
                    }
                }
                found_verb.or(first)
            } else if chars.get(1).is_some_and(|c| {
                resolver.token_fills_role(
                    c.to_u128(),
                    DcRole::GlobalGraphSystemBlockMostRecentNodeId,
                )
            }) {
                if chars.get(2).is_some_and(|c| {
                    resolver.token_fills_role(c.to_u128(), DcRole::Escape)
                }) {
                    chars.get(4).copied().or(first)
                } else {
                    chars.get(3).copied().or(first)
                }
            } else {
                first
            }
        } else {
            first
        };
        if let Some(ch) = verb_ch {
            let first_u = ch.to_u128();
            if resolver
                .token_fills_role(first_u, DcRole::MinimalSystemGraphQuery)
            {
                return Self::SystemGraphQuery;
            }
            if resolver.token_fills_role(
                first_u,
                DcRole::DirectRawQueryOfSystemBlockOfGlobalGraph,
            ) {
                return Self::DirectRawSystemGraphQuery;
            }
            if resolver
                .token_fills_role(first_u, DcRole::ExecutePureWasmProgram)
            {
                return Self::ExecutePureWasm;
            }
            if resolver
                .token_fills_role(first_u, DcRole::HostFilesystemOperation)
            {
                return Self::FileIo;
            }
            if resolver.token_fills_role(first_u, DcRole::HostNetworkOperation)
            {
                return Self::Network;
            }
            if resolver
                .token_fills_role(first_u, DcRole::HostClockTimerOperation)
            {
                return Self::HighResolutionTimers;
            }
            if resolver.token_fills_role(
                first_u,
                DcRole::RequestAdditionalComputeQuota,
            ) {
                return Self::ExcessiveCompute;
            }
        }
        Self::Unrecognized(first)
    }

    /// Classifies a capability request `DcMstr` emitted by a WASM module
    /// (`WasmStepStatus::RequestCapability`) using the default syntax resolver.
    #[must_use]
    pub fn from_request_dc(request: &DcMstr) -> Self {
        let default_res =
            ctb_formats_dcstring::syntax::default_syntax_resolver();
        Self::from_request_dc_with_resolver(request, default_res.as_ref())
    }

    /// Returns `true` if `self` is a deterministic, infallible, blocking
    /// System-graph query or pure child WebAssembly capability (`Dc 1939`,
    /// `Dc 1961`, or `Dc 1940`).
    #[must_use]
    pub const fn is_deterministic_graph_or_pure_wasm(&self) -> bool {
        matches!(
            self,
            Self::SystemGraphQuery
                | Self::DirectRawSystemGraphQuery
                | Self::ExecutePureWasm
        )
    }
}

/// Result of running a [`DcWasmSession`] under [`ExecutionContext`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmExecutionResult {
    /// Final output `DcMstring` (or empty if execution broke out early via `BreakOutResumeNext`).
    pub output: DcMstring,
    /// Intermediate frame outputs emitted via `WasmStepStatus::YieldFrame` (`1`).
    pub frames: Vec<DcMstring>,
    /// True if execution broke out early via `PermissionDecision::BreakOutResumeNext`
    /// (e.g., due to `Privilege::ExcessiveCompute`).
    pub broke_out_early: bool,
}

/// Multi-state capability permission decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PermissionDecision {
    /// Deny the permission visibly to the document.
    Deny,
    /// Automatically return spoofed/mocked data.
    AutoMock,
    /// Provide a custom replacement interface with user-specified mock
    /// methods.
    ManualMock,
    /// Allow the permission (gated behind warning UI when parse errors exist).
    Allow,
    /// Break out of infinite loops or excessive compute and resume executing
    /// and printing the document on the next Dc.
    BreakOutResumeNext,
}

/// Observable execution trace event recorded during a [`DcWasmSession`] run.
///
/// Distinguishes logical document progress (`YieldFrame`, `CapabilityInteraction`, `Complete`)
/// from external physical VM resource interruptions (`ResourceInterruption`). A changed
/// compiler's physical instruction count is never treated as proof that replay reached the
/// same logical point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmTraceEvent {
    /// Emitted a streaming frame (`WasmStepStatus::YieldFrame`) at the given logical step index.
    YieldFrame {
        /// 0-based logical step index (`YieldFrame` / `RequestCapability` / `Complete` ordinal).
        logical_step: usize,
        /// Emitted frame document.
        frame: DcMstring,
    },
    /// Requested a host capability (`WasmStepStatus::RequestCapability`) and received a
    /// host authorization decision and response payload.
    CapabilityInteraction {
        /// 0-based logical step index at which the capability was requested.
        logical_step: usize,
        /// Classified capability privilege.
        privilege: Privilege,
        /// Raw capability request document emitted by the WASM module.
        request: DcMstring,
        /// Host capability decision applied during this run.
        decision: PermissionDecision,
        /// Response/mock document written back to the module's input mailbox (empty if broke out early).
        response: DcMstring,
    },
    /// External resource interruption raised by VM budgets (`ComputeQuotaExhausted`,
    /// `MemoryLimitExceeded`, `TableLimitExceeded`, `StepOutputSliceTooLarge`,
    /// `SessionOutputBudgetExceeded`, `CapabilityPayloadTooLarge`,
    /// `TraceBufferBudgetExceeded`) or host step budget exhaustion.
    ResourceInterruption {
        /// Number of completed logical steps before the interruption occurred.
        after_logical_steps: usize,
        /// Physical VM resource interruption (or `None` if triggered by the outer host step counter).
        interruption: Option<WasmResourceInterruption>,
        /// Host decision for `Privilege::ExcessiveCompute`.
        decision: PermissionDecision,
        /// Quota layer (`OuterSupervisor` vs `PinnedDocument`), if triggered by compute-quota enforcement.
        quota_layer: Option<QuotaLayer>,
        /// Compute-quota units granted when `decision == PermissionDecision::Allow` on `ComputeQuotaExhausted`.
        granted_units: Option<u64>,
    },
    /// Non-resource guest WebAssembly trap (e.g., `unreachable`, integer divide by zero,
    /// out-of-bounds memory access) captured after `after_logical_steps` completed logical steps
    /// while preserving all prior yielded frames and capability events in the trace.
    NonResourceTrap {
        /// Number of completed logical steps before the trap occurred.
        after_logical_steps: usize,
        /// Diagnostic trap message captured from the WebAssembly runtime.
        trap_message: String,
    },
    /// Completed execution (`WasmStepStatus::Complete`) with the final output document.
    Complete {
        /// 0-based logical step index of completion.
        logical_step: usize,
        /// Final output document.
        output: DcMstring,
    },
    /// Execution froze at a pending deterministic graph or pure-WASM request
    /// (`WasmStepStatus::RequestCapability`) because the canonical graph/node
    /// outcome cannot currently be resolved (`GraphUnavailable`,
    /// `NodesOrIndicesUnavailable`, `NodeTombstoned`, or `PolicyBlocked`).
    ///
    /// No response or error record was delivered to the guest mailbox, so the
    /// `DcWasmSession` remains suspended in place until the required graph data
    /// or policy becomes available.
    GraphResolutionBlocked {
        /// 0-based logical step index at which execution froze.
        logical_step: usize,
        /// Classified capability privilege.
        privilege: Privilege,
        /// Pending capability request document retained on the frozen session.
        request: DcMstring,
        /// Host reason why canonical graph resolution is currently blocked.
        reason: WasmGraphResolutionBlocked,
    },
    /// Asynchronous host push event (`Dc 1984`) delivered to the guest either
    /// at a step boundary (`op_ordinal: None`, after `after_logical_steps`
    /// completed steps) or at an intra-step metered checkpoint
    /// (`op_ordinal: Some(ord)` during logical step `after_logical_steps`).
    PushEvent {
        /// Number of completed logical steps before the push event occurred.
        after_logical_steps: usize,
        /// Optional 1-based metered operation checkpoint ordinal (`None` for
        /// step-boundary delivery).
        op_ordinal: Option<u64>,
        /// Push event Dc document delivered to the guest mailbox.
        payload: DcMstring,
    },
}

impl WasmTraceEvent {
    /// Deterministic byte size of this trace event for `max_trace_bytes` accounting.
    #[must_use]
    pub fn estimated_trace_bytes(&self) -> usize {
        match self {
            Self::YieldFrame { frame, .. } => {
                16usize.saturating_add(frame.as_bytes().len())
            }
            Self::CapabilityInteraction {
                request, response, ..
            } => 24usize
                .saturating_add(request.as_bytes().len())
                .saturating_add(response.as_bytes().len()),
            Self::ResourceInterruption { .. } => 32usize,
            Self::NonResourceTrap { trap_message, .. } => {
                24usize.saturating_add(trap_message.len())
            }
            Self::Complete { output, .. } => {
                16usize.saturating_add(output.as_bytes().len())
            }
            Self::GraphResolutionBlocked { request, .. } => {
                32usize.saturating_add(request.as_bytes().len())
            }
            Self::PushEvent { payload, .. } => {
                24usize.saturating_add(payload.as_bytes().len())
            }
        }
    }
}

/// Complete observable execution trace and result of a [`DcWasmSession`] run,
/// including the active System supervisor revision, dependency snapshot, accounting version,
/// and canonical resource configuration snapshot required for deterministic replay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmExecutionTrace {
    /// Final execution result (`output`, `frames`, `broke_out_early`).
    pub result: WasmExecutionResult,
    /// Ordered sequence of logical trace events, resource interruptions, and non-resource traps.
    pub events: Vec<WasmTraceEvent>,
    /// Active System-block graph node ID of the System supervisor base document (if admitted).
    pub supervisor_revision_node_id: Option<u128>,
    /// System-block most-recent node ID pin resolved at admission for this session (`Dc 641` / `Dc 1946`).
    pub kernel_pin_most_recent_node_id: Option<u128>,
    /// Sorted, deduplicated System-block node IDs in the supervisor's transitive dependency snapshot.
    pub dependency_snapshot_node_ids: Vec<u128>,
    /// Deterministic resource-accounting rule version (`WASM_RESOURCE_ACCOUNTING_VERSION`).
    pub accounting_version: u32,
    /// Canonical 76-byte serialized snapshot of effective [`DcWasmResourceLimits`].
    pub effective_config_bytes: Vec<u8>,
    /// 1-based ordinal of the last operation interrupted by `ComputeQuotaExhausted` (if any).
    pub last_interrupted_op_ordinal: Option<u64>,
    /// Required cost of the last operation interrupted by `ComputeQuotaExhausted` (if any).
    pub last_interrupted_op_required_cost: Option<u64>,
    /// Cumulative trace buffer bytes consumed across `events`.
    pub cumulative_trace_bytes: usize,
}

impl WasmExecutionTrace {
    /// Returns the terminal `ResourceInterruption` event if execution was halted by a denied
    /// resource interruption (`decision != PermissionDecision::BreakOutResumeNext` and
    /// `decision != PermissionDecision::Allow`).
    #[must_use]
    pub fn denied_resource_interruption(
        &self,
    ) -> Option<(usize, Option<&WasmResourceInterruption>, PermissionDecision)>
    {
        if let Some(WasmTraceEvent::ResourceInterruption {
            after_logical_steps,
            interruption,
            decision,
            ..
        }) = self.events.last()
            && *decision != PermissionDecision::BreakOutResumeNext
            && *decision != PermissionDecision::Allow
        {
            return Some((
                *after_logical_steps,
                interruption.as_ref(),
                *decision,
            ));
        }
        None
    }

    /// Returns the terminal `NonResourceTrap` event if execution terminated due to a non-resource
    /// guest WebAssembly trap.
    #[must_use]
    pub fn non_resource_trap(&self) -> Option<(usize, &str)> {
        if let Some(WasmTraceEvent::NonResourceTrap {
            after_logical_steps,
            trap_message,
        }) = self.events.last()
        {
            return Some((*after_logical_steps, trap_message.as_str()));
        }
        None
    }

    /// Returns the terminal `GraphResolutionBlocked` event if execution froze
    /// awaiting a deterministic graph or node resolution that is currently
    /// unavailable, tombstoned, or blocked by policy.
    #[must_use]
    pub fn blocked_graph_resolution(
        &self,
    ) -> Option<(usize, &Privilege, &DcMstr, &WasmGraphResolutionBlocked)> {
        if let Some(WasmTraceEvent::GraphResolutionBlocked {
            logical_step,
            privilege,
            request,
            reason,
        }) = self.events.last()
        {
            return Some((
                *logical_step,
                privilege,
                request.as_mstr(),
                reason,
            ));
        }
        None
    }

    /// Returns `Err` if the trace terminated due to a denied resource interruption, a
    /// blocked graph resolution, or a non-resource guest WebAssembly trap, or `Ok(())` if
    /// the trace completed or broke out via `PermissionDecision::BreakOutResumeNext`.
    ///
    /// # Errors
    /// Returns an error describing the denied resource interruption, blocked graph
    /// resolution, or non-resource trap.
    pub fn ensure_not_denied(&self) -> Result<()> {
        if let Some((steps, interruption, decision)) =
            self.denied_resource_interruption()
        {
            if let Some(intr) = interruption {
                return Err(anyhow::Error::new(intr.clone()).context(format!(
                    "Execution terminated after {steps} logical steps on VM resource interruption ({intr}); Privilege::ExcessiveCompute decision was {decision:?}"
                )));
            }
            bail!(
                "Execution denied by capability policy after {steps} logical steps ({decision:?})"
            );
        }
        if let Some((steps, privilege, _request, reason)) =
            self.blocked_graph_resolution()
        {
            return Err(anyhow::Error::new(reason.clone()).context(format!(
                "Execution blocked after {steps} logical steps awaiting deterministic graph resolution ({privilege:?}): {reason}"
            )));
        }
        if let Some((steps, trap_message)) = self.non_resource_trap() {
            bail!(
                "Execution terminated after {steps} logical steps on non-resource WebAssembly trap: {trap_message}"
            );
        }
        Ok(())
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
    fn can_start() {
        // Basic test that start() doesn't panic
        start(vec![1, 2, 3]);
    }

    #[crate::ctb_test]
    fn test_permission_steering_on_document_errors() {
        let valid_ctx = ExecutionContext::new(false);
        assert_eq!(
            valid_ctx.request_permission(&Privilege::FileIo),
            PermissionDecision::Deny
        );
        assert_eq!(
            valid_ctx.request_permission(&Privilege::Network),
            PermissionDecision::Deny
        );
        let allowed_ctx = valid_ctx.with_privilege_decision(
            Privilege::FileIo,
            PermissionDecision::Allow,
        );
        assert_eq!(
            allowed_ctx.request_permission(&Privilege::FileIo),
            PermissionDecision::Allow
        );

        let error_ctx = ExecutionContext::new(true);
        assert_eq!(
            error_ctx.request_permission(&Privilege::FileIo),
            PermissionDecision::AutoMock
        );
    }

    #[crate::ctb_test]
    fn test_excessive_compute_breakout() {
        let mut ctx = ExecutionContext::new(false);
        ctx.max_compute_steps = 2;
        assert_eq!(ctx.step().unwrap(), PermissionDecision::Allow);
        assert_eq!(ctx.step().unwrap(), PermissionDecision::Allow);
        // Exceeding budget triggers breakout to resume on next Dc
        assert_eq!(ctx.step().unwrap(), PermissionDecision::BreakOutResumeNext);
    }


    #[crate::ctb_test]
    fn test_option_b_dc_1939_and_dc_1940_execution_context_policies()
    -> Result<()> {
        use ctb_formats_dcstring::converters::encode_dc_string_literal;
        use ctb_formats_dcstring::converters::wat::{
            wat_to_dcmstring, wat_to_wasm,
        };
        use ctb_formats_dcstring::syntax::default_syntax_resolver;

        let resolver = default_syntax_resolver();
        let sg = resolver.seed_graph().context("Missing seed graph")?;
        let watermark = sg
            .system_block_most_recent_node_id()
            .context("Missing seed graph watermark")?;

        let mut wm_req = DcMstring::new();
        wm_req.push_char(dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY);
        wm_req.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        wm_req.push_char(dc::DC_WILDCARD_PATTERN);

        // Build a looping pure child WASM module so quota exhaustion deterministically occurs inside Dc 1940.
        let child_wat = r#"(module
          (memory (export "memory") 1)
          (func (export "step") (result i32)
            (local $i i32)
            (block $done
              (loop $lp
                (br_if $done (i32.ge_u (local.get $i) (i32.const 400)))
                (local.set $i (i32.add (local.get $i) (i32.const 1)))
                (br $lp)))
            (i32.store (i32.const 8) (i32.load (i32.const 0)))
            (i32.store (i32.const 12) (i32.load (i32.const 4)))
            (i32.const 0)))"#;
        let child_wasm_doc = wat_to_dcmstring(child_wat)?;
        let lit_in =
            encode_dc_string_literal(&[DcChar::from('H'), DcChar::from('i')]);
        let mut pure_req = DcMstring::new();
        pure_req.push_char(dc::DC_EXECUTE_PURE_WASM_PROGRAM);
        for ch in child_wasm_doc.to_dc_string()?.chars() {
            pure_req.push_char(ch);
        }
        for ch in lit_in.to_dc_string()?.chars() {
            pure_req.push_char(ch);
        }

        let mut combined_input = wm_req.clone();
        let wm_len = combined_input.payload_bytes().len();
        for ch in pure_req.to_dc_string()?.chars() {
            combined_input.push_char(ch);
        }
        let pure_len =
            combined_input.payload_bytes().len().saturating_sub(wm_len);

        let parent_wat = format!(
            r#"(module
              (memory (export "memory") 1)
              (global $__heap_ptr (mut i32) (i32.const 256))
              (export "__heap_ptr" (global $__heap_ptr))
              (func $__ctb_capability_yield (export "__ctb_capability_yield"))
              (func $copy (param $src i32) (param $dst i32) (param $len i32)
                (local $i i32)
                (block $done
                  (loop $lp
                    (br_if $done (i32.ge_u (local.get $i) (local.get $len)))
                    (i32.store8
                      (i32.add (local.get $dst) (local.get $i))
                      (i32.load8_u (i32.add (local.get $src) (local.get $i))))
                    (local.set $i (i32.add (local.get $i) (i32.const 1)))
                    (br $lp))))
              (func (export "step") (result i32)
                (local $in_ptr i32)
                (local $in_len i32)
                (local $p1 i32)
                (local $l1 i32)
                (local $p2 i32)
                (local $l2 i32)
                (local $out_ptr i32)
                (local.set $in_ptr (i32.load (i32.const 0)))
                (local.set $in_len (i32.load (i32.const 4)))
                (global.set $__heap_ptr
                  (i32.and
                    (i32.add (i32.add (local.get $in_ptr) (local.get $in_len)) (i32.const 63))
                    (i32.const -8)))
                (i32.store (i32.const 8) (local.get $in_ptr))
                (i32.store (i32.const 12) (i32.const {wm_len}))
                (call $__ctb_capability_yield)
                (local.set $p1 (i32.load (i32.const 0)))
                (local.set $l1 (i32.load (i32.const 4)))
                (i32.store (i32.const 8) (i32.add (local.get $in_ptr) (i32.const {wm_len})))
                (i32.store (i32.const 12) (i32.const {pure_len}))
                (call $__ctb_capability_yield)
                (local.set $p2 (i32.load (i32.const 0)))
                (local.set $l2 (i32.load (i32.const 4)))
                (local.set $out_ptr (global.get $__heap_ptr))
                (call $copy (local.get $p1) (local.get $out_ptr) (local.get $l1))
                (call $copy (local.get $p2) (i32.add (local.get $out_ptr) (local.get $l1)) (local.get $l2))
                (i32.store (i32.const 8) (local.get $out_ptr))
                (i32.store (i32.const 12) (i32.add (local.get $l1) (local.get $l2)))
                (i32.const 0)))"#,
        );
        let parent_wasm = wat_to_wasm(&parent_wat)?;

        // 1. Default policy allows both Dc 1939 and Dc 1940.
        let mut expected_allow = DcMstring::new();
        expected_allow
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        expected_allow.push_char(DcChar::from_u128(watermark));
        for ch in lit_in.to_dc_string()?.chars() {
            expected_allow.push_char(ch);
        }
        let mut s_ok = DcWasmSession::from_wasm_bytes_with_limits(
            &parent_wasm,
            &combined_input,
            Some(watermark),
            DcWasmResourceLimits::default(),
        )?;
        let mut ctx_ok = ExecutionContext::new(false);
        let tr_ok = ctx_ok
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut s_ok,
                &combined_input,
                resolver.as_ref(),
            )?;
        assert!(!tr_ok.result.broke_out_early);
        assert_eq!(tr_ok.result.output, expected_allow);
        let cap_privs: Vec<(&Privilege, PermissionDecision)> = tr_ok
            .events
            .iter()
            .filter_map(|e| match e {
                WasmTraceEvent::CapabilityInteraction {
                    privilege,
                    decision,
                    ..
                } => Some((privilege, *decision)),
                _ => None,
            })
            .collect();
        assert_eq!(
            cap_privs,
            vec![
                (&Privilege::SystemGraphQuery, PermissionDecision::Allow),
                (&Privilege::ExecutePureWasm, PermissionDecision::Allow),
            ]
        );

        // 2. Explicit Deny override on SystemGraphQuery freezes the session in place
        //    without delivering an error record or mock value to the guest; resuming
        //    once unblocked resolves the pending query and completes deterministically.
        let mut s_deny = DcWasmSession::from_wasm_bytes_with_limits(
            &parent_wasm,
            &combined_input,
            Some(watermark),
            DcWasmResourceLimits::default(),
        )?;
        let mut ctx_deny = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::SystemGraphQuery,
                PermissionDecision::Deny,
            );
        let tr_deny = ctx_deny
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut s_deny,
                &combined_input,
                resolver.as_ref(),
            )?;
        assert!(tr_deny.result.broke_out_early);
        assert!(tr_deny.result.output.is_empty());
        assert!(s_deny.is_paused_on_capability());
        assert!(s_deny.pending_capability_request().is_some());
        assert!(matches!(
            tr_deny.events.last(),
            Some(WasmTraceEvent::GraphResolutionBlocked {
                privilege: Privilege::SystemGraphQuery,
                reason: WasmGraphResolutionBlocked::PolicyBlocked { .. },
                ..
            })
        ));
        let mut ctx_unblocked = ExecutionContext::new(false);
        let tr_resumed = ctx_unblocked
            .continue_diverged_session_default_with_trace(
                &mut s_deny,
                resolver.as_ref(),
            )?;
        assert!(!tr_resumed.result.broke_out_early);
        let mut expected_unblocked = DcMstring::new();
        expected_unblocked
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        expected_unblocked.push_char(DcChar::from_u128(watermark));
        for ch in lit_in.to_dc_string()?.chars() {
            expected_unblocked.push_char(ch);
        }
        assert_eq!(tr_resumed.result.output, expected_unblocked);

        // 3. Exhausting shared compute quota inside Dc 1940 child WASM records ResourceInterruption.
        let tiny_limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(5);
        let tiny_quota =
            ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
                tiny_limits,
            );
        let mut s_quota = DcWasmSession::from_wasm_bytes_with_limits(
            &parent_wasm,
            &combined_input,
            Some(watermark),
            tiny_limits,
        )?;
        s_quota.set_shared_task_quota(tiny_quota)?;
        let mut ctx_quota = ExecutionContext::new(false)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let tr_quota = ctx_quota
            .execute_wasm_session_default_with_resolver_and_trace(
                &mut s_quota,
                &combined_input,
                resolver.as_ref(),
            )?;
        assert!(tr_quota.result.broke_out_early);
        assert!(tr_quota.events.iter().any(|e| matches!(
            e,
            WasmTraceEvent::ResourceInterruption {
                decision: PermissionDecision::Deny,
                interruption: Some(_),
                ..
            }
        )));
        assert!(tr_quota.ensure_not_denied().is_err());

        Ok(())
    }
}
