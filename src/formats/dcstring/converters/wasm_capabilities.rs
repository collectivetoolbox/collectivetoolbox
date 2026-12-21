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
    DC_BEGIN_ERROR_RECORD, DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF,
    DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH, DC_END_ERROR_RECORD,
    DC_END_LITERAL, DC_END_TYPE_DEF, DC_ESCAPE,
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
        query_input.push_char(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        query_input.push_char(DcChar::from_u128(pin_id));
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

fn compile_cached_wasm_doc(
    wasm_dc_str: &DcStr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<(Arc<Vec<u8>>, [u8; 32])> {
    let sg_fp = fingerprint_seed_graph(resolver.seed_graph());
    let doc_sha: [u8; 32] = Sha256::digest(wasm_dc_str.as_bytes()).into();
    let cache_key = CompiledWasmCacheKey {
        graph: sg_fp,
        wasm_doc_sha256: doc_sha,
    };
    let cache =
        PURE_WASM_BYTECODE_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(hit) = cache
        .lock()
        .map_err(|_| anyhow!("PURE_WASM_BYTECODE_CACHE mutex poisoned"))?
        .get(&cache_key)
        .cloned()
    {
        return Ok(hit);
    }
    let assembled = Arc::new(super::wasm::dcstring_to_wasm_with_resolver(
        wasm_dc_str,
        resolver,
    )?);
    let wasm_sha: [u8; 32] = Sha256::digest(assembled.as_slice()).into();
    if assembled.len() <= MAX_PURE_WASM_BYTECODE_CACHE_BYTES {
        let mut guard = cache
            .lock()
            .map_err(|_| anyhow!("PURE_WASM_BYTECODE_CACHE mutex poisoned"))?;
        if guard.len() >= MAX_PURE_WASM_CAP_CACHE_ENTRIES {
            guard.clear();
        }
        guard.insert(cache_key, (Arc::clone(&assembled), wasm_sha));
    }
    Ok((assembled, wasm_sha))
}

fn charge_cached_pure_wasm_result(
    shared_quota: Option<&SharedWasmTaskQuota>,
    cached: &CachedPureWasmResult,
) -> Result<()> {
    let Some(quota) = shared_quota else {
        return Ok(());
    };
    quota.with_lock(|state| {
        if cached.instructions > state.remaining_compute_quota {
            let err = super::wasm::WasmResourceInterruption::ComputeQuotaExhausted {
                limit: state.current_compute_quota_limit,
            };
            state.last_resource_interruption = Some(err.clone());
            return Err(anyhow::Error::new(err));
        }
        if cached.max_step_output_bytes
            > state.active_limits.max_step_output_bytes
        {
            let err = super::wasm::WasmResourceInterruption::StepOutputSliceTooLarge {
                output_bytes: cached.max_step_output_bytes,
                max_step_output_bytes: state.active_limits.max_step_output_bytes,
            };
            state.last_resource_interruption = Some(err.clone());
            return Err(anyhow::Error::new(err));
        }
        let next_out = state
            .cumulative_output_bytes
            .saturating_add(cached.total_output_payload_bytes);
        if next_out > state.max_session_output_bytes {
            let err = super::wasm::WasmResourceInterruption::SessionOutputBudgetExceeded {
                cumulative_output_bytes: next_out,
                max_session_output_bytes: state.max_session_output_bytes,
            };
            state.last_resource_interruption = Some(err.clone());
            return Err(anyhow::Error::new(err));
        }
        state.remaining_compute_quota = state
            .remaining_compute_quota
            .saturating_sub(cached.instructions);
        state.total_instructions_executed = state
            .total_instructions_executed
            .saturating_add(cached.instructions);
        state.cumulative_output_bytes = next_out;
        Ok(())
    })?
}

fn can_use_cached_pure_wasm_result(
    limits: &DcWasmResourceLimits,
    shared_quota: Option<&SharedWasmTaskQuota>,
    cached: &CachedPureWasmResult,
) -> Result<bool> {
    let max_mem = limits
        .max_memory_pages
        .min(limits.physical_max_memory_pages);
    let max_tbl = limits
        .max_table_elements
        .min(limits.physical_max_table_elements);
    if cached.peak_memory_pages > max_mem
        || cached.peak_table_elements > max_tbl
        || cached.max_step_output_bytes > limits.max_step_output_bytes
    {
        return Ok(false);
    }
    let Some(quota) = shared_quota else {
        return Ok(cached.instructions <= limits.max_instructions_per_step
            && cached.total_output_payload_bytes
                <= limits.max_session_output_bytes);
    };
    quota.with_lock(|state| {
        let within_outer = state
            .outer_compute_quota_limit
            .is_none_or(|outer_lim| {
                state
                    .total_instructions_executed
                    .saturating_add(cached.instructions)
                    <= outer_lim
            });
        within_outer
            && cached.instructions <= state.remaining_compute_quota
            && cached.max_step_output_bytes
                <= state.active_limits.max_step_output_bytes
            && state
                .cumulative_output_bytes
                .saturating_add(cached.total_output_payload_bytes)
                <= state.max_session_output_bytes
    })
}

fn try_fast_split_canonical_wasm_program(rest: &[DcChar]) -> Option<usize> {
    use ctb_formats_dcdata::dc::{
        DC_BEGIN_WASM_PROGRAM, DC_END_WASM_PROGRAM,
        DC_QUOTE_FOLLOWING_DC_AS_ATOM,
    };

    if rest.first().copied() != Some(DC_BEGIN_WASM_PROGRAM) {
        return None;
    }
    let mut depth = 0usize;
    let mut idx = 0usize;
    while let Some(&ch) = rest.get(idx) {
        if ch == DC_ESCAPE || ch == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            idx = idx.saturating_add(2);
            continue;
        }
        idx = idx.saturating_add(1);
        if ch == DC_BEGIN_WASM_PROGRAM {
            depth = depth.saturating_add(1);
        } else if ch == DC_END_WASM_PROGRAM {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                if rest.get(idx) == Some(&DC_BEGIN_LITERAL) {
                    return Some(idx);
                }
                return None;
            }
        }
    }
    None
}

fn eval_execute_pure_wasm(
    rest: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    depth: usize,
    backend: DcWasmExecutionBackend,
) -> Result<DcMstring> {
    let backend = super::wasm::effective_wasm_execution_backend(backend);
    if depth >= MAX_PURE_WASM_NESTING_DEPTH {
        return Ok(
            PureCapabilityGuestError::Dc1940MaxNestingDepthExceeded
                .to_error_record(),
        );
    }

    let boot_holder = if resolver.resolve_named_type("wasm_program").is_none() {
        Some(
            super::wasm::pre_dc_2608_bootstrap_syntax_resolver().map_err(
                |err| {
                    anyhow::Error::new(
                        WasmGraphResolutionBlocked::NodesOrIndicesUnavailable {
                            detail: format!("{err:#}"),
                        },
                    )
                },
            )?,
        )
    } else {
        None
    };
    let env_res: &dyn SyntaxRuleResolver = match boot_holder {
        Some(ref b) => b.as_ref(),
        None => resolver,
    };

    let (wasm_dc_str, str_slice) = if let Some(fast_prog_len) =
        try_fast_split_canonical_wasm_program(rest)
        && let (Some(prog_slice), Some(tail_slice)) =
            (rest.get(..fast_prog_len), rest.get(fast_prog_len..))
    {
        let mut s = DcString::with_capacity(prog_slice.len().saturating_mul(4));
        for &ch in prog_slice {
            s.push(ch);
        }
        (s, tail_slice)
    } else {
        let mut rest_dc_str =
            DcString::with_capacity(rest.len().saturating_mul(4));
        for &ch in rest {
            rest_dc_str.push(ch);
        }
        let mut nav = DcDocumentNavigator::from_dc_str(&rest_dc_str);
        let start_pos = nav.position();
        let mut ctx = SyntaxEvalContext::new(env_res, None);
        let matched_prog = nav.eval_term_single(
            &SyntaxTerm::NamedConstruct {
                name: "wasm_program".to_owned(),
                subtype: None,
                capture_var: None,
            },
            &mut ctx,
        )?;
        if !matched_prog || ctx.has_errors || nav.position() <= start_pos {
            return Ok(
                PureCapabilityGuestError::Dc1940InvalidWasmProgramOperand
                    .to_error_record(),
            );
        }
        let prog_end = nav.position();
        let prog_u128s =
            nav.read_tokens_in_span(DcByteSpan::new(start_pos, prog_end))?;
        let mut s =
            DcString::with_capacity(prog_u128s.len().saturating_mul(4));
        for tok in &prog_u128s {
            s.push(DcChar::from_u128(*tok));
        }
        let Some(tail_slice) = rest.get(prog_u128s.len()..) else {
            return Ok(
                PureCapabilityGuestError::Dc1940InvalidStringInputOperand
                    .to_error_record(),
            );
        };
        (s, tail_slice)
    };
    let raw_child_input =
        match decode_dc_1940_string_literal_payload(str_slice, env_res) {
            Ok(m) => m,
            Err(_err) => {
                return Ok(
                    PureCapabilityGuestError::Dc1940InvalidStringInputOperand
                        .to_error_record(),
                );
            }
        };

    let (wasm_bytes, wasm_sha) =
        match compile_cached_wasm_doc(&wasm_dc_str, env_res) {
            Ok(pair) => pair,
            Err(_err) => {
                return Ok(
                    PureCapabilityGuestError::Dc1940FailedToAssembleWasmProgram
                        .to_error_record(),
                );
            }
        };

    let limits = if let Some(ref q) = shared_quota {
        q.snapshot()?.active_limits
    } else {
        DcWasmResourceLimits::default()
    };

    let sg = resolver.seed_graph();
    let most_recent =
        sg.and_then(SeedGraphIndex::system_block_most_recent_node_id);
    let input_sha: [u8; 32] = Sha256::digest(raw_child_input.as_bytes()).into();
    let force_tw = backend == DcWasmExecutionBackend::ForceTinyWasm;
    if !force_tw
        && limits.accounting_version
            != super::wasm::WASM_V2_BYTECODE_ACCOUNTING_VERSION
    {
        #[cfg(any(test, feature = "wasm-substitutes"))]
        ctb_wasm_substitutes::ensure_registered();
        super::wasm::maybe_hydrate_substitute_wasm_sha256_for_stagel_input(
            &raw_child_input,
            env_res,
        );
    }
    let has_sub = !force_tw
        && limits.accounting_version
            != super::wasm::WASM_V2_BYTECODE_ACCOUNTING_VERSION
        && ctb_wasm_substitute_rt::lookup_substitute(
            super::wasm::WASM_RESOURCE_ACCOUNTING_VERSION,
            &wasm_sha,
        )
        .is_some();
    let result_key = PureResultCacheKey {
        accounting_version: limits.accounting_version,
        wasm_bytes_sha256: wasm_sha,
        input_bytes_sha256: input_sha,
        force_tinywasm: force_tw,
        used_native_substitute: has_sub,
        max_memory_pages: limits.max_memory_pages,
        physical_max_memory_pages: limits.physical_max_memory_pages,
        max_table_elements: limits.max_table_elements,
        physical_max_table_elements: limits.physical_max_table_elements,
    };
    let result_cache =
        PURE_WASM_RESULT_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(cached) = result_cache
        .lock()
        .map_err(|_| anyhow!("PURE_WASM_RESULT_CACHE mutex poisoned"))?
        .get(&result_key)
        .cloned()
        && can_use_cached_pure_wasm_result(
            &limits,
            shared_quota.as_ref(),
            &cached,
        )?
    {
        charge_cached_pure_wasm_result(shared_quota.as_ref(), &cached)?;
        let out_mstr = DcMstring::from_slice(&cached.output_bytes)?;
        let chars: Vec<DcChar> = out_mstr.to_dc_string()?.chars().collect();
        return Ok(encode_dc_string_literal(&chars));
    }

    let mut child_session =
        match DcWasmSession::from_wasm_bytes_with_resolver_and_limits_and_backend(
            wasm_bytes.as_slice(),
            &raw_child_input,
            most_recent,
            Some(resolver),
            limits,
            backend,
        ) {
            Ok(s) => s,
            Err(err) => {
                if err
                    .downcast_ref::<super::wasm::WasmResourceInterruption>()
                    .is_some()
                    || err
                        .downcast_ref::<super::wasm::WasmOuterComputeQuotaExhausted>()
                        .is_some()
                    || err.downcast_ref::<WasmGraphResolutionBlocked>().is_some()
                {
                    return Err(err);
                }
                return Ok(
                    PureCapabilityGuestError::Dc1940FailedToInstantiateChildWasm
                        .to_error_record(),
                );
            }
        };
    if let Some(ref q) = shared_quota {
        child_session.set_shared_task_quota(q.clone())?;
    }

    let child_run = run_wasm_session_pure_with_graph_capabilities_inner(
        &mut child_session,
        resolver,
        shared_quota.clone(),
        depth.saturating_add(1),
    );
    match child_run {
        Ok((output_doc, metrics)) => {
            if metrics.cap_yields == 0
                && raw_child_input.as_bytes().len()
                    <= MAX_PURE_WASM_RESULT_INPUT_BYTES
                && output_doc.as_bytes().len()
                    <= MAX_PURE_WASM_RESULT_OUTPUT_BYTES
            {
                let peak_memory_pages =
                    child_session.current_memory_pages().unwrap_or(usize::MAX); // Reason for fallback: unqueryable worker memory conservatively prevents cache hits under finite memory ceilings.
                let peak_table_elements =
                    child_session.current_table_elements();
                let actual_key = PureResultCacheKey {
                    used_native_substitute: child_session
                        .used_native_substitute(),
                    ..result_key
                };
                let cached = CachedPureWasmResult {
                    output_bytes: Arc::new(output_doc.as_bytes().to_vec()),
                    instructions: child_session.total_instructions_executed(),
                    max_step_output_bytes: metrics.max_step_output_bytes,
                    total_output_payload_bytes: metrics
                        .total_output_payload_bytes,
                    peak_memory_pages,
                    peak_table_elements,
                };
                let mut guard = result_cache.lock().map_err(|_| {
                    anyhow!("PURE_WASM_RESULT_CACHE mutex poisoned")
                })?;
                if guard.len() >= MAX_PURE_WASM_CAP_CACHE_ENTRIES {
                    guard.clear();
                }
                guard.insert(actual_key, cached);
            }
            let out_chars: Vec<DcChar> =
                output_doc.to_dc_string()?.chars().collect();
            Ok(encode_dc_string_literal(&out_chars))
        }
        Err(err) => {
            if err
                .downcast_ref::<super::wasm::WasmResourceInterruption>()
                .is_some()
                || err
                    .downcast_ref::<super::wasm::WasmOuterComputeQuotaExhausted>()
                    .is_some()
                || err.downcast_ref::<WasmGraphResolutionBlocked>().is_some()
            {
                return Err(err);
            }
            Ok(
                PureCapabilityGuestError::Dc1940ChildWasmExecutionFailed
                    .to_error_record(),
            )
        }
    }
}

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
        && let [pin_tag, pin_atom, inner_head, inner_rest @ ..] = rest
        && *pin_tag == DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID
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
    if resolver.token_fills_role(head_u, DcRole::ResolveToPin)
        || head_u == ctb_formats_dcdata::dc::DC_RESOLVE_TO_PIN.to_u128()
    {
        let Some(&first_pin) = rest.first() else {
            return Ok(
                PureCapabilityGuestError::Dc1938MissingPinDescription
                    .to_error_record(),
            );
        };
        let pin_len = if resolver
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
            if !first_pin.fills_role_with(
                DcRole::GlobalGraphSystemBlockMostRecentNodeId,
                resolver,
            ) && !DcRole::GlobalGraphSystemBlockMostRecentNodeId
                .matches_canonical(first_pin.to_u128())
            {
                return Ok(
                    PureCapabilityGuestError::Dc1938ExpectedDc641
                        .to_error_record(),
                );
            }
            let Some(&sec) = rest.get(1) else {
                return Ok(
                    PureCapabilityGuestError::Dc1938MissingNodeIdAfterDc641
                        .to_error_record(),
                );
            };
            if sec.fills_role_with(DcRole::Escape, resolver)
                || DcRole::Escape.matches_canonical(sec.to_u128())
            {
                3usize
            } else if sec
                .fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
                || DcRole::QuoteFollowingDcAsAtom
                    .matches_canonical(sec.to_u128())
            {
                if rest.get(2).is_some_and(|c| {
                    c.fills_role_with(DcRole::Escape, resolver)
                        || DcRole::Escape.matches_canonical(c.to_u128())
                }) {
                    4usize
                } else {
                    3usize
                }
            } else {
                2usize
            }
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
        let pin_id = match crate::navigator::extract_pin_node_id_from_pin_description(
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
                    || err.downcast_ref::<WasmGraphResolutionBlocked>().is_some()
                {
                    return Err(err);
                }
                return Ok(
                    PureCapabilityGuestError::Dc1938InvalidPinDescription
                        .to_error_record(),
                );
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
    let req_chars: Vec<DcChar> = request.to_dc_string()?.chars().collect();
    eval_pure_graph_capability_tokens_with_backend(
        &req_chars,
        resolver,
        shared_quota,
        depth,
        backend,
    )
}

fn run_wasm_session_pure_with_graph_capabilities_inner(
    session: &mut DcWasmSession,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    depth: usize,
) -> Result<(DcMstring, PureChildRunMetrics)> {
    let backend = session.execution_backend();
    let start_cum_out = session.cumulative_output_bytes();
    let mut max_step_output_bytes = 0usize;
    let mut frames_or_empty: Option<DcString> = None;
    let mut cap_yields = 0usize;
    loop {
        match session.step()? {
            WasmStepOutcome::Complete(out_doc) => {
                max_step_output_bytes =
                    max_step_output_bytes.max(out_doc.payload_bytes().len());
                let total_output_payload_bytes = session
                    .cumulative_output_bytes()
                    .saturating_sub(start_cum_out);
                let metrics = PureChildRunMetrics {
                    cap_yields,
                    max_step_output_bytes,
                    total_output_payload_bytes,
                };
                if let Some(mut acc) = frames_or_empty {
                    let final_dc_str = out_doc
                        .to_dc_string_with_policy_and_resolver(
                            &DcProjectionPolicy::strict(),
                            resolver,
                        )?;
                    acc.push_dc_str(&final_dc_str);
                    let combined =
                        match DcMstring::from_dc_str_with_policy_and_resolver(
                            &acc,
                            &DcProjectionPolicy::strict(),
                            resolver,
                        ) {
                            Ok(mst) => mst,
                            Err(_) => {
                                let mut mst = DcMstring::new();
                                for ch in acc.chars() {
                                    mst.push_char(ch);
                                }
                                mst
                            }
                        };
                    return Ok((combined, metrics));
                }
                return Ok((out_doc, metrics));
            }
            WasmStepOutcome::YieldFrame(frame) => {
                max_step_output_bytes =
                    max_step_output_bytes.max(frame.payload_bytes().len());
                let acc = frames_or_empty.get_or_insert_with(DcString::new);
                let frame_dc_str = frame
                    .to_dc_string_with_policy_and_resolver(
                        &DcProjectionPolicy::strict(),
                        resolver,
                    )?;
                acc.push_dc_str(&frame_dc_str);
            }
            WasmStepOutcome::RequestCapability(req_doc) => {
                cap_yields = cap_yields.saturating_add(1);
                let req_chars: Vec<DcChar> =
                    req_doc.to_dc_string()?.chars().collect();
                let resp = eval_pure_graph_capability_tokens_with_backend(
                    &req_chars,
                    resolver,
                    shared_quota.clone(),
                    depth,
                    backend,
                )?;
                session.provide_capability_response(&resp)?;
            }
        }
    }
}

/// Drives `session` to completion, handling only pure `Dc 1939` system graph
/// queries and pure `Dc 1940` child WASM invocations under `shared_quota`.
///
/// # Errors
/// Returns an error if `session` traps, exhausts quota, or attempts any non-pure
/// capability request.
pub fn run_wasm_session_pure_with_graph_capabilities(
    session: &mut DcWasmSession,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let (out, _) = run_wasm_session_pure_with_graph_capabilities_inner(
        session,
        resolver,
        shared_quota,
        0,
    )?;
    Ok(out)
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

    #[crate::ctb_test]
    fn test_dc_1940_execution_shared_quota_cache_and_depth_limit() -> Result<()>
    {
        let resolver = default_syntax_resolver();
        let echo_prog = build_echo_or_constant_wasm_doc(None)?;
        let mut req_dcs: Vec<DcChar> = vec![DC_EXECUTE_PURE_WASM_PROGRAM];
        for ch in echo_prog.to_dc_string()?.chars() {
            req_dcs.push(ch);
        }
        let lit_in = encode_dc_string_literal(&[DcChar::from_char('Z')]);
        for ch in lit_in.to_dc_string()?.chars() {
            req_dcs.push(ch);
        }
        let req = mstr_from_dcs(&req_dcs);

        let shared = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(5_000),
        );
        let resp1 = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(shared.clone()),
            0,
        )?;
        assert_eq!(resp1, encode_dc_string_literal(&[DcChar::from_char('Z')]));
        let after_first = shared.snapshot()?;
        assert!(after_first.total_instructions_executed > 0);
        let cost_one = after_first.total_instructions_executed;

        // Cache hit must still debit `cost_one` deterministically from `shared`.
        let resp2 = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(shared.clone()),
            0,
        )?;
        assert_eq!(resp2, resp1);
        let after_second = shared.snapshot()?;
        assert_eq!(
            after_second.total_instructions_executed,
            cost_one.saturating_mul(2)
        );

        // Recursion limit yields `Dc 552 .. Dc 553` error record.
        let deep = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            None,
            MAX_PURE_WASM_NESTING_DEPTH,
        )?;
        let deep_chars: Vec<DcChar> = deep.to_dc_string()?.chars().collect();
        assert_eq!(deep_chars.first(), Some(&DC_BEGIN_ERROR_RECORD));
        assert_eq!(deep_chars.last(), Some(&DC_END_ERROR_RECORD));

        // Exhausting shared quota propagates `WasmResourceInterruption` instead of hiding it in 552..553.
        let tiny_quota = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(cost_one.saturating_sub(1)),
        );
        let err = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(tiny_quota),
            0,
        )
        .expect_err(
            "Shared quota exhaustion must propagate WasmResourceInterruption",
        );
        assert!(
            err.downcast_ref::<WasmResourceInterruption>().is_some(),
            "Unexpected error: {err:#}"
        );

        let _ = DC_END_WASM_PROGRAM;
        Ok(())
    }

    #[crate::ctb_test]
    fn test_option_b_dc_1939_and_dc_1940_end_to_end() -> Result<()> {
        let resolver = default_syntax_resolver();
        let sg = resolver.seed_graph().context("Missing live seed graph")?;
        let watermark = sg
            .system_block_most_recent_node_id()
            .context("Expected non-empty seed graph watermark")?;

        // Build request 1: Dc 1939 watermark query (`1939 641 600`).
        let wm_req = mstr_from_dcs(&[
            DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            DC_WILDCARD_PATTERN,
        ]);
        // Build request 2: Dc 1940 executing echo WASM on `"OK"`.
        let echo_prog = build_echo_or_constant_wasm_doc(None)?;
        let mut pure_req_dcs = vec![DC_EXECUTE_PURE_WASM_PROGRAM];
        for ch in echo_prog.to_dc_string()?.chars() {
            pure_req_dcs.push(ch);
        }
        let lit_in = encode_dc_string_literal(&[
            DcChar::from_char('O'),
            DcChar::from_char('K'),
        ]);
        for ch in lit_in.to_dc_string()?.chars() {
            pure_req_dcs.push(ch);
        }
        let pure_req = mstr_from_dcs(&pure_req_dcs);

        let mut combined_input = wm_req.clone();
        let wm_len = combined_input.payload_bytes().len();
        for ch in pure_req.to_dc_string()?.chars() {
            combined_input.push_char(ch);
        }
        let pure_len =
            combined_input.payload_bytes().len().saturating_sub(wm_len);

        let wat = format!(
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
                ;; Yield 1: Dc 1939 watermark query at [in_ptr .. in_ptr + wm_len]
                (i32.store (i32.const 8) (local.get $in_ptr))
                (i32.store (i32.const 12) (i32.const {wm_len}))
                (call $__ctb_capability_yield)
                (local.set $p1 (i32.load (i32.const 0)))
                (local.set $l1 (i32.load (i32.const 4)))
                ;; Yield 2: Dc 1940 echo WASM at [in_ptr + wm_len .. + pure_len]
                (i32.store (i32.const 8) (i32.add (local.get $in_ptr) (i32.const {wm_len})))
                (i32.store (i32.const 12) (i32.const {pure_len}))
                (call $__ctb_capability_yield)
                (local.set $p2 (i32.load (i32.const 0)))
                (local.set $l2 (i32.load (i32.const 4)))
                ;; Verify resp2 was placed after resp1 (non-overlapping heap)
                (if (i32.lt_u (local.get $p2) (i32.add (local.get $p1) (local.get $l1)))
                  (then (unreachable)))
                ;; Concatenate resp1 + resp2 at $__heap_ptr
                (local.set $out_ptr (global.get $__heap_ptr))
                (call $copy (local.get $p1) (local.get $out_ptr) (local.get $l1))
                (call $copy (local.get $p2) (i32.add (local.get $out_ptr) (local.get $l1)) (local.get $l2))
                (i32.store (i32.const 8) (local.get $out_ptr))
                (i32.store (i32.const 12) (i32.add (local.get $l1) (local.get $l2)))
                (i32.const 0)))"#,
        );
        let wasm_bytes = crate::converters::wat::wat_to_wasm(&wat)?;
        let shared = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(50_000),
        );
        let mut session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_bytes,
            &combined_input,
            Some(watermark),
            shared.snapshot()?.active_limits,
        )?;
        session.set_shared_task_quota(shared.clone())?;

        let out = run_wasm_session_pure_with_graph_capabilities(
            &mut session,
            resolver.as_ref(),
            Some(shared.clone()),
        )?;
        let mut expected = mstr_from_dcs(&[
            DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
            DcChar::from_u128(watermark),
        ]);
        let expected_lit = encode_dc_string_literal(&[
            DcChar::from_char('O'),
            DcChar::from_char('K'),
        ]);
        for ch in expected_lit.to_dc_string()?.chars() {
            expected.push_char(ch);
        }
        assert_eq!(out, expected);
        assert!(shared.snapshot()?.total_instructions_executed > 0);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_1940_preserves_binary_data_segments_and_input_encapsulation()
    -> Result<()> {
        let resolver = default_syntax_resolver();

        // 1. Child WASM program with an active data segment (`Dc 203..Dc 204` in
        //    the `[wasm_program]` KV map) that prepends the data segment bytes
        //    (`"PREFIX:"`) to the raw child DcTF input stream.
        let child_wat = r#"(module
          (memory (export "memory") 1)
          (data (i32.const 32) "PREFIX:")
          (func (export "step") (result i32)
            (local $in_ptr i32)
            (local $in_len i32)
            (local $out_ptr i32)
            (local $i i32)
            (local.set $in_ptr (i32.load (i32.const 0)))
            (local.set $in_len (i32.load (i32.const 4)))
            (local.set $out_ptr (i32.const 4096))
            (local.set $i (i32.const 0))
            (block $d1
              (loop $l1
                (br_if $d1 (i32.ge_u (local.get $i) (i32.const 7)))
                (i32.store8
                  (i32.add (local.get $out_ptr) (local.get $i))
                  (i32.load8_u (i32.add (i32.const 32) (local.get $i))))
                (local.set $i (i32.add (local.get $i) (i32.const 1)))
                (br $l1)))
            (local.set $i (i32.const 0))
            (block $d2
              (loop $l2
                (br_if $d2 (i32.ge_u (local.get $i) (local.get $in_len)))
                (i32.store8
                  (i32.add (local.get $out_ptr) (i32.add (i32.const 7) (local.get $i)))
                  (i32.load8_u (i32.add (local.get $in_ptr) (local.get $i))))
                (local.set $i (i32.add (local.get $i) (i32.const 1)))
                (br $l2)))
            (i32.store (i32.const 8) (local.get $out_ptr))
            (i32.store (i32.const 12) (i32.add (i32.const 7) (local.get $in_len)))
            (i32.const 0)))"#;
        let child_prog = crate::converters::wat::wat_to_dcmstring(child_wat)?;
        let prog_dc_str = child_prog.to_dc_string()?;
        assert!(
            prog_dc_str
                .chars()
                .any(|c| c
                    == ctb_formats_dcdata::dc::DC_START_ENCAPSULATION_BINARY),
            "Expected data segment in [wasm_program] to encode via Dc 203..Dc 204"
        );

        // Build child input containing a textual `Dc 203 <len> <base64> Dc 204` frame.
        let mut inner_input = DcString::new();
        crate::encapsulation::write_text_with_policy_and_resolver(
            &mut inner_input,
            b"abc",
            &DcString::new(),
            &DcProjectionPolicy::strict(),
            resolver.as_ref(),
        )?;
        let inner_chars: Vec<DcChar> = inner_input.chars().collect();
        let lit_in = encode_dc_string_literal(&inner_chars);

        let mut req_dcs = vec![DC_EXECUTE_PURE_WASM_PROGRAM];
        req_dcs.extend(prog_dc_str.chars());
        req_dcs.extend(lit_in.to_dc_string()?.chars());
        let req = mstr_from_dcs(&req_dcs);

        let resp = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            None,
            0,
        )?;
        let mut expected_chars: Vec<DcChar> =
            "PREFIX:".chars().map(DcChar::from_char).collect();
        expected_chars.extend(inner_chars);
        let resp_chars: Vec<DcChar> = resp.to_dc_string()?.chars().collect();
        assert_eq!(
            resp_chars,
            encode_dc_string_literal(&expected_chars)
                .to_dc_string()?
                .chars()
                .collect::<Vec<_>>()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_1940_result_cache_respects_tighter_memory_ceiling() -> Result<()>
    {
        let resolver = default_syntax_resolver();
        let grow_wat = r#"(module
          (memory (export "memory") 1)
          (func (export "step") (result i32)
            (if (i32.lt_s (memory.grow (i32.const 3)) (i32.const 0))
              (then (unreachable)))
            (i32.store (i32.const 8) (i32.const 256))
            (i32.store (i32.const 12) (i32.const 0))
            (i32.const 0)))"#;
        let child_prog = crate::converters::wat::wat_to_dcmstring(grow_wat)?;
        let prog_dc_str = child_prog.to_dc_string()?;
        let lit_in = encode_dc_string_literal(&[]);
        let mut req_dcs = vec![DC_EXECUTE_PURE_WASM_PROGRAM];
        req_dcs.extend(prog_dc_str.chars());
        req_dcs.extend(lit_in.to_dc_string()?.chars());
        let req = mstr_from_dcs(&req_dcs);

        // 1. Run with generous 16-page ceiling to populate `PURE_WASM_RESULT_CACHE`.
        let wide_limits =
            DcWasmResourceLimits::default().with_max_memory_pages(16);
        let wide_quota = SharedWasmTaskQuota::new(wide_limits);
        let ok_resp = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(wide_quota),
            0,
        )?;
        assert_eq!(
            ok_resp.to_dc_string()?.chars().collect::<Vec<_>>(),
            lit_in.to_dc_string()?.chars().collect::<Vec<_>>()
        );

        // 2. Run identical request with a tight 2-page logical ceiling: must NOT hit the
        // 4-page cached entry (logical denial returns `-1` to `memory.grow`, trapping child).
        let tight_logical =
            DcWasmResourceLimits::default().with_max_memory_pages(2);
        let logical_resp = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(SharedWasmTaskQuota::new(tight_logical)),
            0,
        )?;
        assert_ne!(
            logical_resp, ok_resp,
            "2-page logical ceiling must bypass 4-page cached Dc 1940 result"
        );
        assert_eq!(
            logical_resp.to_dc_string()?.chars().next(),
            Some(DC_BEGIN_ERROR_RECORD)
        );

        // 3. Run identical request with a tight 2-page physical ceiling: must bypass cache
        // and deterministically raise `WasmResourceInterruption::MemoryLimitExceeded`.
        let tight_phys =
            DcWasmResourceLimits::default().with_physical_max_memory_pages(2);
        let err = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(SharedWasmTaskQuota::new(tight_phys)),
            0,
        )
        .expect_err("2-page physical ceiling must raise MemoryLimitExceeded");
        assert!(
            matches!(
                err.downcast_ref::<WasmResourceInterruption>(),
                Some(WasmResourceInterruption::MemoryLimitExceeded { .. })
            ),
            "Expected MemoryLimitExceeded, got: {err:#}"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_pure_wasm_result_cache_bypasses_on_tight_compute_quota() -> Result<()> {
        let resolver = default_syntax_resolver();
        let loop_wat = r#"(module
          (memory (export "memory") 1)
          (func (export "step") (result i32)
            (local $i i32)
            (loop $l
              (local.set $i (i32.add (local.get $i) (i32.const 1)))
              (br_if $l (i32.lt_u (local.get $i) (i32.const 20))))
            (i32.store (i32.const 8) (i32.const 256))
            (i32.store (i32.const 12) (i32.const 0))
            (i32.const 0)))"#;
        let child_prog = crate::converters::wat::wat_to_dcmstring(loop_wat)?;
        let prog_dc_str = child_prog.to_dc_string()?;
        let lit_in = encode_dc_string_literal(&[]);
        let mut req_dcs = vec![DC_EXECUTE_PURE_WASM_PROGRAM];
        req_dcs.extend(prog_dc_str.chars());
        req_dcs.extend(lit_in.to_dc_string()?.chars());
        let req = mstr_from_dcs(&req_dcs);

        // 1. Populate `PURE_WASM_RESULT_CACHE` under generous quota.
        let wide_limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(50_000);
        let wide_quota = SharedWasmTaskQuota::new(wide_limits);
        let _ = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(wide_quota.clone()),
            0,
        )?;
        let cached_cost = wide_quota.with_lock(|s| s.total_instructions_executed)?;
        assert!(cached_cost > 10);

        // 2. Run with quota smaller than `cached_cost`: must bypass cache and
        //    deduct partial instructions up to the exact interruption point
        //    (never short-circuiting with 0 deducted instructions).
        let tight_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(cached_cost / 2);
        let tight_quota = SharedWasmTaskQuota::new(tight_limits);
        let err = eval_pure_graph_capability_request(
            &req,
            resolver.as_ref(),
            Some(tight_quota.clone()),
            0,
        )
        .expect_err("tight quota must interrupt child VM");
        assert!(matches!(
            err.downcast_ref::<WasmResourceInterruption>(),
            Some(WasmResourceInterruption::ComputeQuotaExhausted { .. })
        ));
        let partial_executed =
            tight_quota.with_lock(|s| s.total_instructions_executed)?;
        assert!(
            partial_executed > 0,
            "warm PURE_WASM_RESULT_CACHE must bypass on tight quota and deduct partial instructions (got {partial_executed})"
        );
        Ok(())
    }
}
