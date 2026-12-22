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

//! Pure host capability handlers for [`Dc 1939`] (`Minimal query of system
//! graph`) and [`Dc 1940`] (`Execute pure WASM program`) under the shared
//! `DcWasmSession` Option B suspension ABI.
//!
//! [`Dc 1939`]: ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY
//! [`Dc 1940`]: ctb_formats_dcdata::dc::DC_EXECUTE_PURE_WASM_PROGRAM

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

use anyhow::{Context, Result, anyhow, bail, ensure};
use ctb_formats_dcdata::dc::{
    DC_BEGIN_ERROR_RECORD, DC_BEGIN_LITERAL, DC_BEGIN_PIN_DESCRIPTION,
    DC_BEGIN_TYPE_DEF, DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH,
    DC_END_ERROR_RECORD, DC_END_LITERAL, DC_END_PIN_DESCRIPTION,
    DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
    DC_MINIMAL_SYSTEM_GRAPH_QUERY, DC_RESOLVE_TO_PIN, DC_TYPE_STRING,
};
use ctb_formats_dcdata::minimal_query::eval_direct_raw_system_graph_query_tokens;
use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
use ctb_formats_dcdata::syntax::{
    DcRole, SyntaxRuleResolver, SyntaxTerm, default_syntax_resolver,
};
use sha2::{Digest, Sha256};

use super::wasm::{
    DcWasmExecutionBackend, DcWasmResourceLimits, DcWasmSession,
    SharedWasmTaskQuota, WasmResourceInterruption, WasmStepOutcome,
};
use crate::navigator::{
    DcByteSpan, SyntaxEvalContext, tokens_match_named_construct_with_resolver,
};
use crate::{
    DcChar, DcCharExt, DcDocumentNavigator, DcMstr, DcMstring,
    DcProjectionPolicy, DcStr, DcString,
};

/// Maximum nested invocation depth permitted for [`Dc 1940`].
///
/// [`Dc 1940`]: ctb_formats_dcdata::dc::DC_EXECUTE_PURE_WASM_PROGRAM
pub const MAX_PURE_WASM_NESTING_DEPTH: usize = 16;

/// Blocking graph or node resolution condition that prevents the host from
/// computing the deterministic canonical outcome of a graph query right now.
///
/// From a running or replaying document's perspective, graph queries and node
/// retrievals are deterministic, infallible, and blocking; when resolution is
/// blocked, execution freezes in place at the pending request rather than
/// delivering an error record or mock value to the guest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmGraphResolutionBlocked {
    /// Active syntax/graph resolver has no `SeedGraphIndex` available.
    GraphUnavailable,
    /// Required historical graph data, nodes, or computed indices are not
    /// available locally (e.g., missing `system_graph_history.rsrc` or offline
    /// node dependency).
    NodesOrIndicesUnavailable {
        /// Host-only diagnostic summary (never delivered to guest).
        detail: String,
    },
    /// Queried node in a local or team graph has been deleted and replaced with
    /// a tombstone.
    NodeTombstoned {
        /// Deleted node identifier, if known.
        node_id: Option<u128>,
    },
    /// Node or graph access is blocked by user or organization policy
    /// configuration (e.g., confidential document or blocked graph policy).
    PolicyBlocked {
        /// Host-only diagnostic summary (never delivered to guest).
        detail: String,
    },
}

impl std::fmt::Display for WasmGraphResolutionBlocked {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::GraphUnavailable => {
                f.write_str("Graph resolution blocked: graph is unavailable")
            }
            Self::NodesOrIndicesUnavailable { detail } => write!(
                f,
                "Graph resolution blocked: required nodes or indices are unavailable ({detail})"
            ),
            Self::NodeTombstoned { node_id: Some(id) } => write!(
                f,
                "Graph resolution blocked: node l{id} was deleted and tombstoned"
            ),
            Self::NodeTombstoned { node_id: None } => f.write_str(
                "Graph resolution blocked: queried node was deleted and tombstoned",
            ),
            Self::PolicyBlocked { detail } => write!(
                f,
                "Graph resolution blocked by host policy ({detail})"
            ),
        }
    }
}

impl std::error::Error for WasmGraphResolutionBlocked {}

/// Closed set of canonical guest-visible error messages for deterministic
/// guest-side pure-capability faults (malformed capability operands, monotonic
/// `Dc 1938` pin violations, or deterministic `Dc 1940` child WASM traps),
/// isolating guest semantics from internal Rust/`tinywasm`/substitute error
/// formatting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PureCapabilityGuestError {
    EmptyRequest,
    Dc1938PinExceedsSnapshot,
    Dc1938MissingPinDescription,
    Dc1938InvalidPinDescription,
    Dc1938ExpectedDc641,
    Dc1938MissingNodeIdAfterDc641,
    Dc1938TruncatedRequest,
    Dc1938MissingInnerOperand,
    Dc1939MaxNestingDepthExceeded,
    Dc1940MaxNestingDepthExceeded,
    Dc1940InvalidWasmProgramOperand,
    Dc1940InvalidStringInputOperand,
    Dc1940FailedToAssembleWasmProgram,
    Dc1940FailedToInstantiateChildWasm,
    Dc1940ChildWasmExecutionFailed,
}

impl PureCapabilityGuestError {
    const fn as_str(self) -> &'static str {
        match self {
            Self::EmptyRequest => "Empty pure capability request",
            Self::Dc1938PinExceedsSnapshot => {
                "Dc 1938 pin exceeds active System graph snapshot"
            }
            Self::Dc1938MissingPinDescription => {
                "Missing [pin_description] in Dc 1938 capability request"
            }
            Self::Dc1938InvalidPinDescription => {
                "Invalid [pin_description] in Dc 1938 capability request"
            }
            Self::Dc1938ExpectedDc641 => {
                "Expected Dc 641 in Dc 1938 capability [pin_description]"
            }
            Self::Dc1938MissingNodeIdAfterDc641 => {
                "Missing node ID operand after Dc 641 in Dc 1938 capability request"
            }
            Self::Dc1938TruncatedRequest => {
                "Truncated Dc 1938 capability request"
            }
            Self::Dc1938MissingInnerOperand => {
                "Dc 1938 capability request is missing its inner capability operand"
            }
            Self::Dc1939MaxNestingDepthExceeded => {
                "Dc 1939 exceeded maximum nesting depth (16)"
            }
            Self::Dc1940MaxNestingDepthExceeded => {
                "Exceeded maximum Dc 1940 pure WASM nesting depth (16)"
            }
            Self::Dc1940InvalidWasmProgramOperand => {
                "Invalid [wasm_program] operand in Dc 1940 capability request"
            }
            Self::Dc1940InvalidStringInputOperand => {
                "Expected valid [string] input operand after [wasm_program] in Dc 1940"
            }
            Self::Dc1940FailedToAssembleWasmProgram => {
                "Failed to assemble Dc 1940 [wasm_program]"
            }
            Self::Dc1940FailedToInstantiateChildWasm => {
                "Failed to instantiate Dc 1940 child WASM"
            }
            Self::Dc1940ChildWasmExecutionFailed => {
                "Dc 1940 child WASM execution failed"
            }
        }
    }

    fn to_error_record(self) -> DcMstring {
        encode_capability_error_record(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SeedGraphFingerprint {
    synthetic_instance_id: u64,
    watermark: Option<u128>,
    node_count: usize,
    tail_digest: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CompiledWasmCacheKey {
    graph: SeedGraphFingerprint,
    wasm_doc_sha256: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct PureResultCacheKey {
    accounting_version: u32,
    wasm_bytes_sha256: [u8; 32],
    input_bytes_sha256: [u8; 32],
    force_tinywasm: bool,
    used_native_substitute: bool,
    max_memory_pages: usize,
    physical_max_memory_pages: usize,
    max_table_elements: usize,
    physical_max_table_elements: usize,
}

#[derive(Debug, Clone)]
struct CachedPureWasmResult {
    output_bytes: Arc<Vec<u8>>,
    instructions: u64,
    max_step_output_bytes: usize,
    total_output_payload_bytes: usize,
    peak_memory_pages: usize,
    peak_table_elements: usize,
}

#[derive(Debug, Clone, Copy)]
struct PureChildRunMetrics {
    cap_yields: usize,
    max_step_output_bytes: usize,
    total_output_payload_bytes: usize,
}

const MAX_PURE_WASM_BYTECODE_CACHE_BYTES: usize =
    if cfg!(target_pointer_width = "32") {
        8 * 1024 * 1024
    } else {
        32 * 1024 * 1024
    };
const MAX_PURE_WASM_RESULT_INPUT_BYTES: usize =
    if cfg!(target_pointer_width = "32") {
        256 * 1024
    } else {
        8 * 1024 * 1024
    };
const MAX_PURE_WASM_RESULT_OUTPUT_BYTES: usize =
    if cfg!(target_pointer_width = "32") {
        1024 * 1024
    } else {
        16 * 1024 * 1024
    };
const MAX_PURE_WASM_CAP_CACHE_ENTRIES: usize =
    if cfg!(target_pointer_width = "32") {
        64
    } else {
        512
    };
const MAX_SYSTEM_GRAPH_QUERY_CACHE_ENTRIES: usize =
    if cfg!(target_pointer_width = "32") {
        4096
    } else {
        65_536
    };

static PURE_WASM_BYTECODE_CACHE: OnceLock<
    Mutex<HashMap<CompiledWasmCacheKey, (Arc<Vec<u8>>, [u8; 32])>>,
> = OnceLock::new();

static PURE_WASM_RESULT_CACHE: OnceLock<
    Mutex<HashMap<PureResultCacheKey, CachedPureWasmResult>>,
> = OnceLock::new();

fn fingerprint_seed_graph(sg: Option<&SeedGraphIndex>) -> SeedGraphFingerprint {
    type FastKey = (u64, bool, Option<u128>, usize);
    static CACHE: OnceLock<std::sync::RwLock<HashMap<FastKey, SeedGraphFingerprint>>> =
        OnceLock::new();

    let Some(index) = sg else {
        return SeedGraphFingerprint {
            synthetic_instance_id: 0,
            watermark: None,
            node_count: 0,
            tail_digest: [0u8; 32],
        };
    };
    let is_pure_bundled = index.is_pure_bundled_system_snapshot();
    let watermark = index.system_block_most_recent_node_id();
    let nodes = index.nodes();
    let fast_key: FastKey =
        (index.instance_id(), is_pure_bundled, watermark, nodes.len());
    let cache =
        CACHE.get_or_init(|| std::sync::RwLock::new(HashMap::new()));
    if let Ok(guard) = cache.read()
        && let Some(hit) = guard.get(&fast_key)
    {
        return hit.clone();
    }

    let synthetic_instance_id = if is_pure_bundled {
        0
    } else {
        index.instance_id()
    };
    let mut hasher = Sha256::new();
    for sample in [nodes.first(), nodes.get(nodes.len() >> 1), nodes.last()]
        .into_iter()
        .flatten()
    {
        hasher.update(sample.id.to_le_bytes());
        // Reason for fallback: slice lengths always fit in u64 on 32/64-bit targets.
        let tok_len = u64::try_from(sample.tokens.len()).unwrap_or(u64::MAX);
        hasher.update(tok_len.to_le_bytes());
        for tok in &sample.tokens {
            if let Ok(gid) = tok.to_global_id() {
                hasher.update(gid.to_le_bytes());
            }
        }
    }
    let fp = SeedGraphFingerprint {
        synthetic_instance_id,
        watermark,
        node_count: nodes.len(),
        tail_digest: hasher.finalize().into(),
    };
    if let Ok(mut guard) = cache.write() {
        if guard.len() >= 256 {
            guard.clear();
        }
        guard.insert(fast_key, fp.clone());
    }
    fp
}

/// Encodes `chars` as a typed `[string]` literal
/// (`Dc 260 262 264 263 <payload> 261`), protecting any payload `Dc 261`,
/// `Dc 255`, or `Dc 2239` with `Dc 255`.
#[must_use]
pub fn encode_dc_string_literal(chars: &[DcChar]) -> DcMstring {
    let mut out = DcMstring::new();
    out.push_char(DC_BEGIN_LITERAL);
    out.push_char(DC_BEGIN_TYPE_DEF);
    out.push_char(DC_TYPE_STRING);
    out.push_char(DC_END_TYPE_DEF);
    for &ch in chars {
        if ch == DC_END_LITERAL
            || ch == DC_ESCAPE
            || ch == ctb_formats_dcdata::dc::DC_QUOTE_FOLLOWING_DC_AS_ATOM
        {
            out.push_char(DC_ESCAPE);
        }
        out.push_char(ch);
    }
    out.push_char(DC_END_LITERAL);
    out
}

/// Decodes the `[string]` literal transport operand of `Dc 1940`
/// (`[Dc 260, (Dc 262, Dc 264, Dc 263)?, ...Dc-255-escaped payload..., Dc 261]`)
/// into its raw unescaped child input [`DcMstring`] without evaluating
/// prose/expression constructs inside the literal payload.
fn decode_dc_1940_string_literal_payload(
    str_slice: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let is_role = |ch: DcChar, role: DcRole, canon: DcChar| -> bool {
        ch == canon || ch.fills_role_with(role, resolver)
    };
    let Some(&open) = str_slice.first() else {
        bail!("Empty [string] operand in Dc 1940");
    };
    ensure!(
        is_role(open, DcRole::BeginLiteral, DC_BEGIN_LITERAL),
        "Expected Dc 260 opening [string] operand in Dc 1940"
    );
    let mut idx = 1usize;
    if let Some(&t1) = str_slice.get(idx) {
        if is_role(t1, DcRole::TypeString, DC_TYPE_STRING) {
            idx = idx.saturating_add(1);
        } else if is_role(t1, DcRole::BeginTypeDef, DC_BEGIN_TYPE_DEF) {
            let Some(&t2) = str_slice.get(idx.saturating_add(1)) else {
                bail!("Truncated [type_definition] in Dc 1940 [string] operand");
            };
            let Some(&t3) = str_slice.get(idx.saturating_add(2)) else {
                bail!("Truncated [type_definition] in Dc 1940 [string] operand");
            };
            ensure!(
                is_role(t2, DcRole::TypeString, DC_TYPE_STRING)
                    && is_role(t3, DcRole::EndTypeDef, DC_END_TYPE_DEF),
                "Expected [string] type definition (Dc 262 264 263) in Dc 1940 [string] operand"
            );
            idx = idx.saturating_add(3);
        }
    }

    let mut out = DcMstring::new();
    let mut closed = false;
    while let Some(&ch) = str_slice.get(idx) {
        if is_role(ch, DcRole::Escape, DC_ESCAPE) {
            let next_idx = idx.saturating_add(1);
            let Some(&escaped) = str_slice.get(next_idx) else {
                bail!("Dangling Dc 255 escape in Dc 1940 [string] operand");
            };
            out.push_char(escaped);
            idx = next_idx.saturating_add(1);
            continue;
        }
        if is_role(ch, DcRole::EndLiteral, DC_END_LITERAL) {
            ensure!(
                idx.saturating_add(1) == str_slice.len(),
                "Unexpected trailing tokens after closing Dc 261 in Dc 1940 [string] operand"
            );
            closed = true;
            break;
        }
        out.push_char(ch);
        idx = idx.saturating_add(1);
    }
    ensure!(closed, "Unclosed Dc 260..Dc 261 [string] operand in Dc 1940");
    Ok(out)
}

/// Encodes an error message inside a structured `Dc 552 .. Dc 553` error
/// record.
#[must_use]
pub fn encode_capability_error_record(msg: &str) -> DcMstring {
    let mut out = DcMstring::new();
    out.push_char(DC_BEGIN_ERROR_RECORD);
    for ch in msg.chars() {
        let dc = DcChar::from_char(ch);
        if dc == DC_END_ERROR_RECORD || dc == DC_ESCAPE {
            out.push_char(DC_ESCAPE);
        }
        out.push_char(dc);
    }
    out.push_char(DC_END_ERROR_RECORD);
    out
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct CachedSystemGraphQueryKey {
    graph: SeedGraphFingerprint,
    explicit_pin: Option<u128>,
    force_tinywasm: bool,
    query_sha256: [u8; 32],
}

static SYSTEM_GRAPH_QUERY_CACHE: OnceLock<
    Mutex<HashMap<CachedSystemGraphQueryKey, Arc<DcMstring>>>,
> = OnceLock::new();

fn eval_direct_raw_system_graph_query(
    rest: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    explicit_pin: Option<u128>,
) -> Result<DcMstring> {
    const MAX_RAW_QUERY_REQ_TOKENS: usize = 512;
    const MAX_RAW_QUERY_RESP_BYTES: usize = 2 * 1024 * 1024;
    type RawPayloadKey = (u64, Option<u128>, Vec<u128>);
    static RAW_PAYLOAD_CACHE: OnceLock<
        std::sync::RwLock<HashMap<RawPayloadKey, Arc<DcMstring>>>,
    > = OnceLock::new();

    let Some(sg) = resolver.seed_graph() else {
        return Err(anyhow::Error::new(
            WasmGraphResolutionBlocked::GraphUnavailable,
        ));
    };
    if let Some(pin_id) = explicit_pin
        && let Some(wm) = sg.system_block_most_recent_node_id()
        && pin_id > wm
    {
        return Ok(PureCapabilityGuestError::Dc1938PinExceedsSnapshot
            .to_error_record());
    };
    let is_pure_bundled = sg.is_pure_bundled_system_snapshot();
    let target_sg: &SeedGraphIndex = if is_pure_bundled
        && let Some(pin_id) = explicit_pin
        && sg
            .system_block_most_recent_node_id()
            .is_some_and(|wm| pin_id < wm)
    {
        let hist = SeedGraphIndex::shared_with_history().map_err(|err| {
            anyhow::Error::new(
                WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                    detail: format!("{err:#}"),
                },
            )
        })?;
        hist.verify_complete_history_up_to(pin_id).map_err(|err| {
            anyhow::Error::new(
                WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                    detail: format!("{err:#}"),
                },
            )
        })?;
        hist.as_ref()
    } else {
        sg
    };
    let rest_u128s: Vec<u128> = rest.iter().map(|c| c.to_u128()).collect();
    let can_cache = rest_u128s.len() <= MAX_RAW_QUERY_REQ_TOKENS;
    let cache_key = can_cache.then(|| {
        (target_sg.instance_id(), explicit_pin, rest_u128s.clone())
    });
    if let Some(ref key) = cache_key {
        let cache = RAW_PAYLOAD_CACHE
            .get_or_init(|| std::sync::RwLock::new(HashMap::new()));
        if let Ok(guard) = cache.read()
            && let Some(hit) = guard.get(key)
        {
            return Ok((**hit).clone());
        }
    }
    let resp_tokens = eval_direct_raw_system_graph_query_tokens(
        target_sg,
        explicit_pin,
        &rest_u128s,
    )?;
    let mut out = DcMstring::new();
    for tok in resp_tokens {
        out.push_char(DcChar::from_u128(tok.0));
    }
    if let Some(key) = cache_key
        && out.payload_bytes().len() <= MAX_RAW_QUERY_RESP_BYTES
    {
        let cache = RAW_PAYLOAD_CACHE
            .get_or_init(|| std::sync::RwLock::new(HashMap::new()));
        if let Ok(mut guard) = cache.write() {
            if guard.len() >= MAX_SYSTEM_GRAPH_QUERY_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(key, Arc::new(out.clone()));
        }
    }
    Ok(out)
}

fn eval_system_graph_query(
    rest: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    explicit_pin: Option<u128>,
    depth: usize,
    backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    let backend = super::wasm::effective_wasm_execution_backend(backend);
    const DC_1939_MAX_INSTRUCTIONS: u64 = 500_000_000;
    const DC_1939_MAX_MEMORY_PAGES: usize = 2048;
    const DC_1939_MAX_OUTPUT_BYTES: usize = 16 * 1024 * 1024;

    if depth >= MAX_PURE_WASM_NESTING_DEPTH {
        return Ok(
            PureCapabilityGuestError::Dc1939MaxNestingDepthExceeded
                .to_error_record(),
        );
    }
    let Some(sg) = resolver.seed_graph() else {
        return Err(anyhow::Error::new(
            WasmGraphResolutionBlocked::GraphUnavailable,
        ));
    };
    if let Some(pin_id) = explicit_pin
        && let Some(wm) = sg.system_block_most_recent_node_id()
        && pin_id > wm
    {
        return Ok(PureCapabilityGuestError::Dc1938PinExceedsSnapshot
            .to_error_record());
    }

    let default_res;
    let routine_holder;
    const FALLBACK_FIRST_IN_GRAPH_DC_1939_PIN: u128 = 8_590_046_225;
    let first_dc_1939_pin = super::wasm::kernel_pin_constant_u128(
        "firstInGraphDc1939Pin",
    )
    // Reason for fallback: matches frozen firstInGraphDc1939Pin floor in synthetic test graphs.
    .unwrap_or(FALLBACK_FIRST_IN_GRAPH_DC_1939_PIN);
    let (routine_res, raw_backing_res, eff_pin): (
        &dyn SyntaxRuleResolver,
        &dyn SyntaxRuleResolver,
        Option<u128>,
    ) = if sg.is_pure_bundled_system_snapshot() {
        default_res = default_syntax_resolver();
        let head_wm = default_res
            .seed_graph()
            .and_then(SeedGraphIndex::system_block_most_recent_node_id);
        let pin = explicit_pin.or_else(|| {
            let sg_wm = sg.system_block_most_recent_node_id()?;
            (Some(sg_wm) < head_wm).then_some(sg_wm)
        });
        let r_res = if let Some(pin_id) = pin {
            let clamped = pin_id.max(first_dc_1939_pin);
            if Some(clamped) < head_wm {
                routine_holder =
                    crate::syntax::syntax_resolver_at_most_recent(clamped)
                        .map_err(|err| {
                            anyhow::Error::new(
                                WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                                    detail: format!("{err:#}"),
                                },
                            )
                        })?;
                routine_holder.as_ref()
            } else {
                default_res.as_ref()
            }
        } else {
            default_res.as_ref()
        };
        (r_res, default_res.as_ref(), pin)
    } else if sg
        .resolve_stagel_decomposition_tokens(
            ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                DC_MINIMAL_SYSTEM_GRAPH_QUERY.to_u128(),
            ),
        )?
        .is_some()
    {
        (resolver, resolver, explicit_pin)
    } else {
        routine_holder =
            crate::syntax::syntax_resolver_at_most_recent(first_dc_1939_pin)
                .map_err(|err| {
                    anyhow::Error::new(
                        WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                            detail: format!("{err:#}"),
                        },
                    )
                })?;
        (routine_holder.as_ref(), resolver, explicit_pin)
    };

    let mut query_input = DcMstring::new();
    if let Some(pin_id) = eff_pin {
        query_input.push_char(DC_RESOLVE_TO_PIN);
        let pin_tokens = crate::DcPinDescription::from_system_node_id(pin_id)
            .encode_tokens_for_resolver(routine_res)?;
        for tok in pin_tokens {
            query_input.push_char(tok);
        }
    }
    query_input.push_char(DC_MINIMAL_SYSTEM_GRAPH_QUERY);
    for &ch in rest {
        query_input.push_char(ch);
    }

    let cache_key = CachedSystemGraphQueryKey {
        graph: fingerprint_seed_graph(raw_backing_res.seed_graph()),
        explicit_pin: eff_pin,
        force_tinywasm: backend == DcWasmExecutionBackend::ForceTinyWasm,
        query_sha256: Sha256::digest(query_input.as_bytes()).into(),
    };
    let query_cache =
        SYSTEM_GRAPH_QUERY_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit_doc) = query_cache
        .lock()
        .map_err(|_| anyhow!("SYSTEM_GRAPH_QUERY_CACHE mutex poisoned"))?
        .get(&cache_key)
        .cloned()
    {
        return Ok((*hit_doc).clone());
    }

    let dc1939_limits = DcWasmResourceLimits::default()
        .with_max_instructions_per_step(DC_1939_MAX_INSTRUCTIONS)
        .with_max_memory_pages(DC_1939_MAX_MEMORY_PAGES)
        .with_max_step_output_bytes(DC_1939_MAX_OUTPUT_BYTES)
        .with_max_session_output_bytes(DC_1939_MAX_OUTPUT_BYTES)
        .with_max_capability_payload_bytes(DC_1939_MAX_OUTPUT_BYTES);

    let out_doc: DcMstring = if let Some((desc, most_recent)) =
        super::wasm::try_lookup_stager_dcs_routine_substitute(
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            routine_res,
            backend,
        )
    {
        let child_depth = depth.saturating_add(1);
        let (out_bytes, _, _, _) =
            super::wasm::run_substitute_descriptor_inline_with_capability_fn(
                desc,
                query_input.payload_bytes(),
                most_recent,
                dc1939_limits,
                &mut |req_bytes: &[u8]| -> Result<Vec<u8>> {
                    let req_chars: Vec<DcChar> =
                        if let Ok(dc_str) = DcStr::from_bytes(req_bytes) {
                            dc_str.chars().collect()
                        } else {
                            super::wasm::worker_decode_output_bytes(req_bytes)?
                                .to_dc_string()?
                                .chars()
                                .collect()
                        };
                    let resp = eval_pure_graph_capability_tokens_with_backend(
                        &req_chars,
                        raw_backing_res,
                        None,
                        child_depth,
                        backend,
                    )?;
                    Ok(resp.payload_bytes().to_vec())
                },
            )?;
        if let Ok(dc_str) = DcStr::from_bytes(&out_bytes) {
            let mut pure_dctf = DcMstring::with_capacity(
                crate::dc_mixed::DCMM_HEADER_LEN.saturating_add(dc_str.len()),
            );
            pure_dctf.push_dc_str(dc_str);
            pure_dctf
        } else {
            let doc = super::wasm::worker_decode_output_bytes(&out_bytes)?;
            let dc_str = doc.to_dc_string()?;
            let mut pure_dctf = DcMstring::with_capacity(
                crate::dc_mixed::DCMM_HEADER_LEN.saturating_add(dc_str.len()),
            );
            pure_dctf.push_dc_str(&dc_str);
            pure_dctf
        }
    } else if let Some(mut dc1939_session) =
        super::wasm::instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            &query_input,
            routine_res,
            dc1939_limits,
            backend,
        )?
    {
        let (doc, _) = run_wasm_session_pure_with_graph_capabilities_inner(
            &mut dc1939_session,
            raw_backing_res,
            None,
            depth.saturating_add(1),
        )?;
        let dc_str = doc.to_dc_string()?;
        let mut pure_dctf = DcMstring::with_capacity(
            crate::dc_mixed::DCMM_HEADER_LEN.saturating_add(dc_str.len()),
        );
        pure_dctf.push_dc_str(&dc_str);
        pure_dctf
    } else {
        return Err(anyhow::Error::new(
            WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                detail: "Missing Dc 1939 graph routine in active System graph"
                    .to_owned(),
            },
        ));
    };

    if query_input.as_bytes().len() <= MAX_PURE_WASM_RESULT_INPUT_BYTES
        && out_doc.as_bytes().len() <= MAX_PURE_WASM_RESULT_OUTPUT_BYTES
    {
        let mut guard = query_cache
            .lock()
            .map_err(|_| anyhow!("SYSTEM_GRAPH_QUERY_CACHE mutex poisoned"))?;
        if guard.len() >= MAX_SYSTEM_GRAPH_QUERY_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(cache_key, Arc::new(out_doc.clone()));
    }
    Ok(out_doc)
}

mod pure_wasm;
pub use pure_wasm::run_wasm_session_pure_with_graph_capabilities;
use pure_wasm::{
    eval_execute_pure_wasm, run_wasm_session_pure_with_graph_capabilities_inner,
};

fn eval_pure_graph_capability_tokens_with_backend(
    req_chars: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    depth: usize,
    backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    let [head, rest @ ..] = req_chars else {
        return Ok(PureCapabilityGuestError::EmptyRequest.to_error_record());
    };
    let head_u = head.to_u128();
    if head_u == ctb_formats_dcdata::dc::DC_RESOLVE_TO_PIN.to_u128()
        && let [
            pin_open,
            pin_tag,
            pin_atom,
            pin_close,
            inner_head,
            inner_rest @ ..,
        ] = rest
        && *pin_open == DC_BEGIN_PIN_DESCRIPTION
        && *pin_tag == DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
        && *pin_close == DC_END_PIN_DESCRIPTION
        && (ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START
            ..=ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_END)
            .contains(&pin_atom.to_u128())
    {
        let pin_id = pin_atom.to_u128();
        if *inner_head == DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH {
            return eval_direct_raw_system_graph_query(
                inner_rest,
                resolver,
                Some(pin_id),
            );
        }
        if *inner_head == DC_MINIMAL_SYSTEM_GRAPH_QUERY {
            return eval_system_graph_query(
                inner_rest,
                resolver,
                Some(pin_id),
                depth,
                backend,
            );
        }
    }
    if head_u == ctb_formats_dcdata::dc::DC_RESOLVE_TO_PIN.to_u128()
        && let [pin_tag, pin_atom, inner_head, inner_rest @ ..] = rest
        && *pin_tag == DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
        && (ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START
            ..=ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_END)
            .contains(&pin_atom.to_u128())
        && resolver.seed_graph().is_none_or(|sg| {
            sg.query_raw_nodes_containing_all_tokens_at(
                &[ctb_storage_minimal::shorthand::DcShorthand::Short(1965)],
                None,
                1,
                Some(pin_atom.to_u128()),
            )
            .is_empty()
        })
    {
        let pin_id = pin_atom.to_u128();
        if *inner_head == DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH {
            return eval_direct_raw_system_graph_query(
                inner_rest,
                resolver,
                Some(pin_id),
            );
        }
        if *inner_head == DC_MINIMAL_SYSTEM_GRAPH_QUERY {
            return eval_system_graph_query(
                inner_rest,
                resolver,
                Some(pin_id),
                depth,
                backend,
            );
        }
    }
    if resolver.token_fills_role(head_u, DcRole::ResolveToPin)
        || head_u == ctb_formats_dcdata::dc::DC_RESOLVE_TO_PIN.to_u128()
    {
        let Some(&first_pin) = rest.first() else {
            return Ok(
                PureCapabilityGuestError::Dc1938MissingPinDescription
                    .to_error_record(),
            );
        };
        let mut legacy_pre_cutover_641_id: Option<u128> = None;
        let pin_len = if !first_pin.fills_role_with(
            DcRole::BeginPinDescription,
            resolver,
        ) && first_pin != DC_BEGIN_PIN_DESCRIPTION
            && (first_pin.fills_role_with(
                DcRole::GlobalGraphSystemBlockMostRecentNodeId,
                resolver,
            ) || DcRole::GlobalGraphSystemBlockMostRecentNodeId
                .matches_canonical(first_pin.to_u128()))
        {
            let Some(&sec) = rest.get(1) else {
                return Ok(
                    PureCapabilityGuestError::Dc1938MissingNodeIdAfterDc641
                        .to_error_record(),
                );
            };
            let (cand_len, cand_atom) = if sec
                .fills_role_with(DcRole::Escape, resolver)
                || DcRole::Escape.matches_canonical(sec.to_u128())
            {
                (3usize, rest.get(2).copied())
            } else if sec
                .fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
                || DcRole::QuoteFollowingDcAsAtom
                    .matches_canonical(sec.to_u128())
            {
                if rest.get(2).is_some_and(|c| {
                    c.fills_role_with(DcRole::Escape, resolver)
                        || DcRole::Escape.matches_canonical(c.to_u128())
                }) {
                    (4usize, rest.get(3).copied())
                } else {
                    (3usize, rest.get(2).copied())
                }
            } else {
                (2usize, Some(sec))
            };
            let Some(atom_ch) = cand_atom else {
                return Ok(
                    PureCapabilityGuestError::Dc1938TruncatedRequest
                        .to_error_record(),
                );
            };
            let cand_id = atom_ch.to_u128();
            let predates_1965 = resolver.seed_graph().is_none_or(|sg| {
                sg.query_raw_nodes_containing_all_tokens_at(
                    &[ctb_storage_minimal::shorthand::DcShorthand::Short(1965)],
                    None,
                    1,
                    Some(cand_id),
                )
                .is_empty()
            });
            if !predates_1965 {
                return Ok(
                    PureCapabilityGuestError::Dc1938InvalidPinDescription
                        .to_error_record(),
                );
            }
            legacy_pre_cutover_641_id = Some(cand_id);
            cand_len
        } else if resolver
            .resolve_named_type("pin_description")
            .is_some()
        {
            let mut rest_dc_str = DcString::new();
            for &ch in rest {
                rest_dc_str.push(ch);
            }
            let mut nav = DcDocumentNavigator::from_dc_str(&rest_dc_str);
            let start_pos = nav.position();
            let mut ctx = SyntaxEvalContext::new(resolver, None);
            let matched = nav.eval_term_single(
                &SyntaxTerm::NamedConstruct {
                    name: "pin_description".to_owned(),
                    subtype: None,
                    capture_var: None,
                },
                &mut ctx,
            )?;
            if !matched || ctx.has_errors || nav.position() <= start_pos {
                return Ok(
                    PureCapabilityGuestError::Dc1938InvalidPinDescription
                        .to_error_record(),
                );
            }
            let pin_end = nav.position();
            nav.read_tokens_in_span(DcByteSpan::new(start_pos, pin_end))?
                .len()
        } else {
            return Ok(
                PureCapabilityGuestError::Dc1938ExpectedDc641
                    .to_error_record(),
            );
        };
        let (Some(pin_slice), Some(inner_req)) =
            (rest.get(..pin_len), rest.get(pin_len..))
        else {
            return Ok(
                PureCapabilityGuestError::Dc1938TruncatedRequest
                    .to_error_record(),
            );
        };
        if inner_req.is_empty() {
            return Ok(
                PureCapabilityGuestError::Dc1938MissingInnerOperand
                    .to_error_record(),
            );
        }
        let pin_id = if let Some(pre_id) = legacy_pre_cutover_641_id {
            pre_id
        } else {
            match crate::navigator::extract_pin_node_id_from_pin_description(
                pin_slice,
                resolver,
                shared_quota.clone(),
            ) {
                Ok(id) => id,
                Err(err) => {
                    if err
                        .downcast_ref::<super::wasm::WasmResourceInterruption>()
                        .is_some()
                        || err
                            .downcast_ref::<super::wasm::WasmOuterComputeQuotaExhausted>()
                            .is_some()
                        || err
                            .downcast_ref::<WasmGraphResolutionBlocked>()
                            .is_some()
                    {
                        return Err(err);
                    }
                    return Ok(
                        PureCapabilityGuestError::Dc1938InvalidPinDescription
                            .to_error_record(),
                    );
                }
            }
        };
        if !(ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START
            ..=ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_END)
            .contains(&pin_id)
        {
            return Ok(
                PureCapabilityGuestError::Dc1938InvalidPinDescription
                    .to_error_record(),
            );
        }
        if let Some((&inner_head, inner_rest)) = inner_req.split_first() {
            let inner_u = inner_head.to_u128();
            if resolver.token_fills_role(
                inner_u,
                DcRole::DirectRawQueryOfSystemBlockOfGlobalGraph,
            ) || inner_u
                == DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH.to_u128()
            {
                return eval_direct_raw_system_graph_query(
                    inner_rest,
                    resolver,
                    Some(pin_id),
                );
            }
            if resolver.token_fills_role(inner_u, DcRole::MinimalSystemGraphQuery)
                || inner_u == DC_MINIMAL_SYSTEM_GRAPH_QUERY.to_u128()
            {
                return eval_system_graph_query(
                    inner_rest,
                    resolver,
                    Some(pin_id),
                    depth,
                    backend,
                );
            }
        }
        let Some(sg) = resolver.seed_graph() else {
            return Err(anyhow::Error::new(
                WasmGraphResolutionBlocked::GraphUnavailable,
            ));
        };
        if let Some(wm) = sg.system_block_most_recent_node_id()
            && pin_id > wm
        {
            return Ok(
                PureCapabilityGuestError::Dc1938PinExceedsSnapshot
                    .to_error_record(),
            );
        }
        let pinned_res = match crate::navigator::resolve_pinned_syntax_resolver(
            resolver, pin_id,
        ) {
            Ok(r) => r,
            Err(err) => {
                return Err(anyhow::Error::new(
                    WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                        detail: format!("{err:#}"),
                    },
                ));
            }
        };
        return eval_pure_graph_capability_tokens_with_backend(
            inner_req,
            pinned_res.as_ref(),
            shared_quota,
            depth,
            backend,
        );
    }
    if resolver.token_fills_role(
        head_u,
        DcRole::DirectRawQueryOfSystemBlockOfGlobalGraph,
    ) || head_u
        == DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH.to_u128()
    {
        return eval_direct_raw_system_graph_query(rest, resolver, None);
    }
    if resolver.token_fills_role(head_u, DcRole::MinimalSystemGraphQuery)
        || head_u == DC_MINIMAL_SYSTEM_GRAPH_QUERY.to_u128()
    {
        return eval_system_graph_query(rest, resolver, None, depth, backend);
    }
    if resolver.token_fills_role(head_u, DcRole::ExecutePureWasmProgram)
        || head_u
            == ctb_formats_dcdata::dc::DC_EXECUTE_PURE_WASM_PROGRAM.to_u128()
    {
        return eval_execute_pure_wasm(
            rest,
            resolver,
            shared_quota,
            depth,
            backend,
        );
    }
    bail!(
        "Pure WASM capability runner rejected non-pure capability request starting with Dc {head}"
    )
}

/// Evaluates a single pure host capability request (`Dc 1939` system graph
/// query, `Dc 1940` pure child WASM execution, or `Dc 1938`-scoped capability
/// request) against `resolver` under the shared quota.
///
/// # Errors
/// Propagates [`WasmResourceInterruption`](super::wasm::WasmResourceInterruption)
/// or rejects unsupported capability requests.
pub fn eval_pure_graph_capability_request(
    request: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    depth: usize,
) -> Result<DcMstring> {
    eval_pure_graph_capability_request_with_backend(
        request,
        resolver,
        shared_quota,
        depth,
        DcWasmExecutionBackend::Auto,
    )
}

/// Same as [`eval_pure_graph_capability_request`], explicitly selecting `backend`
/// (`Auto` vs. `ForceTinyWasm` for historical V2 bytecode-metered replay logs).
///
/// # Errors
/// Propagates [`WasmResourceInterruption`](super::wasm::WasmResourceInterruption)
/// or rejects unsupported capability requests.
pub fn eval_pure_graph_capability_request_with_backend(
    request: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    depth: usize,
    backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    if request
        .chunks()
        .all(|c| matches!(c, crate::DcMixedChunk::Text(_)))
    {
        let req_chars: Vec<DcChar> = request.to_dc_string()?.chars().collect();
        return eval_pure_graph_capability_tokens_with_backend(
            &req_chars,
            resolver,
            shared_quota,
            depth,
            backend,
        );
    }
    pure_wasm::eval_pure_graph_capability_mixed_request_with_backend(
        request,
        resolver,
        shared_quota,
        depth,
        backend,
    )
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
    use crate::DcShorthand;
    use ctb_formats_dcdata::dc::{
        DC_BEGIN_GRAPH_NODE_DEFINITION, DC_BEGIN_LIST, DC_BOOLEAN_TRUE,
        DC_CANONICAL_NAME, DC_END_GRAPH_NODE_DEFINITION, DC_END_LIST,
        DC_END_WASM_PROGRAM, DC_EXECUTE_PURE_WASM_PROGRAM,
        DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_HAS_A,
        DC_HAS_VALUE, DC_IS_STABLE, DC_MINIMAL_SYSTEM_GRAPH_QUERY,
        DC_OPTIONAL_ABSENT, DC_WILDCARD_PATTERN,
    };
    use ctb_formats_dcdata::graph_ledger::{
        LedgerNode, encode_statement_tokens,
    };
    use ctb_formats_dcdata::syntax::{
        DatasetRuleResolver, default_syntax_resolver,
    };

    fn mstr_from_dcs(dcs: &[DcChar]) -> DcMstring {
        let mut m = DcMstring::new();
        for &dc in dcs {
            m.push_char(dc);
        }
        m
    }

    fn sh(dc: DcChar) -> DcShorthand {
        DcShorthand::from_global_id(dc.to_u128())
    }

    fn build_echo_or_constant_wasm_doc(
        out_byte: Option<u8>,
    ) -> Result<DcMstring> {
        let wat = if let Some(b) = out_byte {
            format!(
                r#"(module
                  (memory (export "memory") 1)
                  (data (i32.const 32) "{}")
                  (func (export "step") (result i32)
                    (i32.store (i32.const 8) (i32.const 32))
                    (i32.store (i32.const 12) (i32.const 1))
                    (i32.const 0)))"#,
                char::from(b)
            )
        } else {
            r#"(module
              (memory (export "memory") 1)
              (func (export "step") (result i32)
                (i32.store (i32.const 8) (i32.load (i32.const 0)))
                (i32.store (i32.const 12) (i32.load (i32.const 4)))
                (i32.const 0)))"#
                .to_owned()
        };
        crate::converters::wat::wat_to_dcmstring(&wat)
    }

    #[crate::ctb_test]
    fn test_dc_1939_queries_and_pin_isolation() -> Result<()> {
        let live_res = default_syntax_resolver();
        let live_sg =
            live_res.seed_graph().context("Missing live seed graph")?;
        let mut nodes = live_sg.nodes().to_vec();
        let base = live_sg
            .system_block_most_recent_node_id()
            .unwrap_or(8_589_934_592)
            .saturating_add(1);
        let val1 = base;
        let has_a = base.saturating_add(1);
        let has_val = base.saturating_add(2);
        let val2 = base.saturating_add(3);
        let has_val2 = base.saturating_add(4);
        let tok1 = vec![
            DcShorthand::Short(260),
            DcShorthand::Unicode(0x58),
            DcShorthand::Short(261),
        ];
        nodes.push(LedgerNode {
            id: val1,
            tokens: tok1.clone(),
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: has_a,
            tokens: encode_statement_tokens(
                sh(DC_HAS_A),
                DcShorthand::Long(val1),
                sh(DC_CANONICAL_NAME),
            ),
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: has_val,
            tokens: encode_statement_tokens(
                sh(DC_HAS_VALUE),
                DcShorthand::Long(has_a),
                DcShorthand::Long(val1),
            ),
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: val2,
            tokens: encode_statement_tokens(
                sh(DC_IS_STABLE),
                DcShorthand::Long(val1),
                sh(DC_BOOLEAN_TRUE),
            ),
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: has_val2,
            tokens: vec![],
            comment: String::new(),
            created_ns: None,
        });

        let pinned_sg =
            Arc::new(SeedGraphIndex::from_nodes_at_most_recent(nodes, has_val));
        let pinned_res = DatasetRuleResolver::from_seed_graph(&pinned_sg)?;

        // 1. Watermark: 1939 641 600 -> 641 l<has_val>
        let wm_req = mstr_from_dcs(&[
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            DC_WILDCARD_PATTERN,
        ]);
        let wm_resp =
            eval_pure_graph_capability_request(&wm_req, &pinned_res, None, 0)?;
        assert_eq!(
            wm_resp,
            mstr_from_dcs(&[
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DcChar::from_u128(has_val),
            ])
        );

        // 2. Verbatim read active vs above pin
        let read_ok = mstr_from_dcs(&[
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            DC_BEGIN_GRAPH_NODE_DEFINITION,
            DcChar::from_u128(val1),
            DC_WILDCARD_PATTERN,
            DC_END_GRAPH_NODE_DEFINITION,
        ]);
        let read_resp =
            eval_pure_graph_capability_request(&read_ok, &pinned_res, None, 0)?;
        assert_eq!(
            read_resp,
            encode_dc_string_literal(&[
                DC_BEGIN_LITERAL,
                DcChar::from_char('X'),
                DC_END_LITERAL,
            ])
        );
        let read_above_pin = mstr_from_dcs(&[
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            DC_BEGIN_GRAPH_NODE_DEFINITION,
            DcChar::from_u128(val2),
            DC_WILDCARD_PATTERN,
            DC_END_GRAPH_NODE_DEFINITION,
        ]);
        assert_eq!(
            eval_pure_graph_capability_request(
                &read_above_pin,
                &pinned_res,
                None,
                0
            )?,
            mstr_from_dcs(&[DC_OPTIONAL_ABSENT])
        );

        // 3. Exact reverse lookup: 1939 617 600 <tok1> 618 -> 310 l<val1> 311
        let rev_req = mstr_from_dcs(&[
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            DC_BEGIN_GRAPH_NODE_DEFINITION,
            DC_WILDCARD_PATTERN,
            DC_BEGIN_LITERAL,
            DcChar::from_char('X'),
            DC_END_LITERAL,
            DC_END_GRAPH_NODE_DEFINITION,
        ]);
        assert_eq!(
            eval_pure_graph_capability_request(&rev_req, &pinned_res, None, 0)?,
            mstr_from_dcs(&[
                DC_BEGIN_LIST,
                DcChar::from_u128(val1),
                DC_END_LIST,
            ])
        );

        // 4. Relationship triple wildcard: 1939 584 l<val1> 600 and 1939 600 l<val1> 600
        let rel_req = mstr_from_dcs(&[
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            DC_HAS_A,
            DcChar::from_u128(val1),
            DC_WILDCARD_PATTERN,
        ]);
        let expected_rel = mstr_from_dcs(&[
            DC_BEGIN_LIST,
            DC_BEGIN_GRAPH_NODE_DEFINITION,
            DcChar::from_u128(has_a),
            DC_HAS_A,
            DcChar::from_u128(val1),
            DC_CANONICAL_NAME,
            DC_END_GRAPH_NODE_DEFINITION,
            DC_END_LIST,
        ]);
        assert_eq!(
            eval_pure_graph_capability_request(&rel_req, &pinned_res, None, 0)?,
            expected_rel
        );
        let rel_wild_verb_req = mstr_from_dcs(&[
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            DC_WILDCARD_PATTERN,
            DcChar::from_u128(val1),
            DC_WILDCARD_PATTERN,
        ]);
        assert_eq!(
            eval_pure_graph_capability_request(
                &rel_wild_verb_req,
                &pinned_res,
                None,
                0,
            )?,
            expected_rel
        );

        Ok(())
    }

    struct GraphlessTestResolver;

    impl SyntaxRuleResolver for GraphlessTestResolver {
        fn resolve_rule(
            &self,
            target: &ctb_formats_dcdata::syntax::CharTarget,
        ) -> Option<&ctb_formats_dcdata::syntax::DcSyntaxRule> {
            default_syntax_resolver().resolve_rule(target)
        }

        fn resolve_named_type(
            &self,
            name: &str,
        ) -> Option<&ctb_formats_dcdata::syntax::SyntaxPattern> {
            default_syntax_resolver().resolve_named_type(name)
        }

        fn matches_script(&self, script_name: &str, token: u128) -> bool {
            default_syntax_resolver().matches_script(script_name, token)
        }
    }

    #[crate::ctb_test]
    fn test_dc_1939_and_dc_1961_block_with_graph_unavailable_when_seed_graph_missing()
    -> Result<()> {
        let graphless = GraphlessTestResolver;
        assert!(graphless.seed_graph().is_none());

        for req in [
            mstr_from_dcs(&[
                DC_MINIMAL_SYSTEM_GRAPH_QUERY,
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DC_WILDCARD_PATTERN,
            ]),
            mstr_from_dcs(&[
                DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH,
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DC_WILDCARD_PATTERN,
            ]),
            mstr_from_dcs(&[
                DC_RESOLVE_TO_PIN,
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DcChar::from_u128(8_589_934_593),
                DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH,
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DC_WILDCARD_PATTERN,
            ]),
        ] {
            let err = eval_pure_graph_capability_request(
                &req,
                &graphless,
                None,
                0,
            )
            .expect_err(
                "Graphless resolver must block graph queries rather than returning an in-band guest result",
            );
            assert_eq!(
                err.downcast_ref::<WasmGraphResolutionBlocked>(),
                Some(&WasmGraphResolutionBlocked::GraphUnavailable),
                "Expected GraphUnavailable, got: {err:#}"
            );
        }
        Ok(())
    }
}
