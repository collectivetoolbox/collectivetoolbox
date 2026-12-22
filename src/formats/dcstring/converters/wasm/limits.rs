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

//! WebAssembly step status, watchdog bounds, resource limits, and interruption types.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

mod semantic_record;
pub use semantic_record::DcResourceLimitsRecord;

/// Status code returned by a pure-compute WebAssembly `step()` quantum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasmStepStatus {
    /// `0 = Complete`: Execution or conversion finished; the output region holds the converted Dc document.
    Complete,
    /// `1 = YieldFrame`: Streaming execution; the output region holds an emitted frame, and the
    /// instance's linear memory and globals remain intact for the next `step()` call.
    YieldFrame,
    /// `2 = RequestCapability`: Execution paused requesting a privileged capability; the output
    /// region holds the capability request Dc document.
    RequestCapability,
}

impl WasmStepStatus {
    /// Converts a raw `i32` return value from `step()` into a [`WasmStepStatus`].
    ///
    /// # Errors
    /// Returns an error if `code` is not `0`, `1`, or `2`.
    pub fn from_i32(code: i32) -> Result<Self> {
        match code {
            WASM_STEP_STATUS_COMPLETE => Ok(Self::Complete),
            WASM_STEP_STATUS_YIELD_FRAME => Ok(Self::YieldFrame),
            WASM_STEP_STATUS_REQUEST_CAPABILITY => Ok(Self::RequestCapability),
            other => bail!(
                "Invalid WASM step() return status code {other}: expected 0 (Complete), 1 (YieldFrame), or 2 (RequestCapability)"
            ),
        }
    }

    /// Returns the canonical `i32` status code (`0`, `1`, or `2`).
    #[must_use]
    pub const fn as_i32(self) -> i32 {
        match self {
            Self::Complete => WASM_STEP_STATUS_COMPLETE,
            Self::YieldFrame => WASM_STEP_STATUS_YIELD_FRAME,
            Self::RequestCapability => WASM_STEP_STATUS_REQUEST_CAPABILITY,
        }
    }
}

/// Legacy V2 WebAssembly bytecode basic-block accounting version retained for
/// historical `WasmReplayLog` (`Dc 1943..Dc 1944`) replay until V2/V3 quota
/// instrumentation moves into `Dc 1936` (`issues/issues.md`).
pub const WASM_V2_BYTECODE_ACCOUNTING_VERSION: u32 = 2;

/// Version identifier for the portable WebAssembly resource-accounting rule set.
pub const WASM_RESOURCE_ACCOUNTING_VERSION: u32 = 3;

/// Default maximum number of portable WASM compute quota units permitted in a [`DcWasmSession`].
pub const DEFAULT_MAX_WASM_INSTRUCTIONS_PER_STEP: u64 = 10_000_000;

/// Default maximum number of 64 KiB linear memory pages permitted for a [`DcWasmSession`] (16 MiB).
pub const DEFAULT_MAX_WASM_MEMORY_PAGES: usize = 256;

/// Default maximum number of table elements permitted across a [`DcWasmSession`] store.
pub const DEFAULT_MAX_WASM_TABLE_ELEMENTS: usize = 65_536;

/// Default maximum byte length permitted for a single step's output mailbox slice (4 MiB).
pub const DEFAULT_MAX_WASM_STEP_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

/// Default maximum cumulative output bytes permitted across a [`DcWasmSession`] (16 MiB).
pub const DEFAULT_MAX_WASM_SESSION_OUTPUT_BYTES: usize = 16 * 1024 * 1024;

/// Default maximum byte length permitted for a single capability request or response payload (1 MiB).
pub const DEFAULT_MAX_WASM_CAPABILITY_PAYLOAD_BYTES: usize = 1024 * 1024;

/// Default maximum cumulative byte length permitted for a retained execution trace buffer (16 MiB).
pub const DEFAULT_MAX_WASM_TRACE_BYTES: usize = 16 * 1024 * 1024;

/// Emergency host physical OS/hardware watchdog bounds that protect the host
/// process from OOM allocation failures, distinct from the System supervisor's
/// logical compute, memory, and output resource policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DcWasmWatchdogLimits {
    /// Physical host cap on 64 KiB linear memory pages across the store.
    pub physical_max_memory_pages: usize,
    /// Physical host cap on table elements across the store.
    pub physical_max_table_elements: usize,
}

impl Default for DcWasmWatchdogLimits {
    fn default() -> Self {
        Self::new()
    }
}

impl DcWasmWatchdogLimits {
    /// Returns the default emergency host watchdog bounds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            physical_max_memory_pages: 4096, // 256 MiB host emergency ceiling
            physical_max_table_elements: 1_048_576,
        }
    }

    /// Returns a copy with `physical_max_memory_pages` set to the given emergency page ceiling.
    #[must_use]
    pub const fn with_physical_max_memory_pages(
        mut self,
        physical_max_memory_pages: usize,
    ) -> Self {
        self.physical_max_memory_pages = physical_max_memory_pages;
        self
    }

    /// Returns a copy with `physical_max_table_elements` set to the given emergency table ceiling.
    #[must_use]
    pub const fn with_physical_max_table_elements(
        mut self,
        physical_max_table_elements: usize,
    ) -> Self {
        self.physical_max_table_elements = physical_max_table_elements;
        self
    }
}

/// Resource budgets enforced on a [`DcWasmSession`] for portable compute quota,
/// linear memory growth, table element capacity, single-step output slice length,
/// cumulative session output bytes, capability request/response payloads, and trace retention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DcWasmResourceLimits {
    /// Deterministic resource-accounting rule version (`WASM_RESOURCE_ACCOUNTING_VERSION`).
    pub accounting_version: u32,
    /// Maximum portable WASM compute quota units allowed before raising [`WasmResourceInterruption::ComputeQuotaExhausted`].
    pub max_instructions_per_step: u64,
    /// Logical maximum number of 64 KiB linear memory pages allowed across the session store.
    pub max_memory_pages: usize,
    /// Physical host allocation limit for 64 KiB linear memory pages (`usize::MAX` unless constrained).
    pub physical_max_memory_pages: usize,
    /// Logical maximum number of table elements allowed across the session store.
    pub max_table_elements: usize,
    /// Physical host allocation limit for table elements (`usize::MAX` unless constrained).
    pub physical_max_table_elements: usize,
    /// Maximum byte length allowed for a single step's output slice (`out_len` in the mailbox).
    pub max_step_output_bytes: usize,
    /// Maximum cumulative output bytes allowed across all steps in a session.
    pub max_session_output_bytes: usize,
    /// Maximum byte length allowed for a single capability request or response payload
    /// (separate from `max_session_output_bytes`).
    pub max_capability_payload_bytes: usize,
    /// Maximum cumulative byte length allowed for a retained execution trace buffer
    /// (separate from `max_session_output_bytes`).
    pub max_trace_bytes: usize,
}

impl Default for DcWasmResourceLimits {
    fn default() -> Self {
        Self::new()
    }
}

impl DcWasmResourceLimits {
    /// Returns the default resource budgets for a [`DcWasmSession`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            accounting_version: WASM_RESOURCE_ACCOUNTING_VERSION,
            max_instructions_per_step: DEFAULT_MAX_WASM_INSTRUCTIONS_PER_STEP,
            max_memory_pages: DEFAULT_MAX_WASM_MEMORY_PAGES,
            physical_max_memory_pages: usize::MAX,
            max_table_elements: DEFAULT_MAX_WASM_TABLE_ELEMENTS,
            physical_max_table_elements: usize::MAX,
            max_step_output_bytes: DEFAULT_MAX_WASM_STEP_OUTPUT_BYTES,
            max_session_output_bytes: DEFAULT_MAX_WASM_SESSION_OUTPUT_BYTES,
            max_capability_payload_bytes:
                DEFAULT_MAX_WASM_CAPABILITY_PAYLOAD_BYTES,
            max_trace_bytes: DEFAULT_MAX_WASM_TRACE_BYTES,
        }
    }

    /// Returns a copy with `accounting_version` set to the given accounting version.
    #[must_use]
    pub const fn with_accounting_version(
        mut self,
        accounting_version: u32,
    ) -> Self {
        self.accounting_version = accounting_version;
        self
    }

    /// Returns a copy with `max_instructions_per_step` set to the given compute quota allowance.
    #[must_use]
    pub const fn with_max_instructions_per_step(
        mut self,
        max_instructions_per_step: u64,
    ) -> Self {
        self.max_instructions_per_step = max_instructions_per_step;
        self
    }

    /// Returns a copy with `max_memory_pages` set to the given logical 64 KiB page cap.
    #[must_use]
    pub const fn with_max_memory_pages(
        mut self,
        max_memory_pages: usize,
    ) -> Self {
        self.max_memory_pages = max_memory_pages;
        self
    }

    /// Returns a copy with `physical_max_memory_pages` set to the given physical 64 KiB page cap.
    #[must_use]
    pub const fn with_physical_max_memory_pages(
        mut self,
        physical_max_memory_pages: usize,
    ) -> Self {
        self.physical_max_memory_pages = physical_max_memory_pages;
        self
    }

    /// Returns a copy with `max_table_elements` set to the given logical table element cap.
    #[must_use]
    pub const fn with_max_table_elements(
        mut self,
        max_table_elements: usize,
    ) -> Self {
        self.max_table_elements = max_table_elements;
        self
    }

    /// Returns a copy with `physical_max_table_elements` set to the given physical table element cap.
    #[must_use]
    pub const fn with_physical_max_table_elements(
        mut self,
        physical_max_table_elements: usize,
    ) -> Self {
        self.physical_max_table_elements = physical_max_table_elements;
        self
    }

    /// Returns a copy with `max_step_output_bytes` set to the given single-step output cap.
    #[must_use]
    pub const fn with_max_step_output_bytes(
        mut self,
        max_step_output_bytes: usize,
    ) -> Self {
        self.max_step_output_bytes = max_step_output_bytes;
        self
    }

    /// Returns a copy with `max_session_output_bytes` set to the given cumulative session output cap.
    #[must_use]
    pub const fn with_max_session_output_bytes(
        mut self,
        max_session_output_bytes: usize,
    ) -> Self {
        self.max_session_output_bytes = max_session_output_bytes;
        self
    }

    /// Returns a copy with `max_capability_payload_bytes` set to the given capability payload cap.
    #[must_use]
    pub const fn with_max_capability_payload_bytes(
        mut self,
        max_capability_payload_bytes: usize,
    ) -> Self {
        self.max_capability_payload_bytes = max_capability_payload_bytes;
        self
    }

    /// Returns a copy with `max_trace_bytes` set to the given retained trace buffer cap.
    #[must_use]
    pub const fn with_max_trace_bytes(
        mut self,
        max_trace_bytes: usize,
    ) -> Self {
        self.max_trace_bytes = max_trace_bytes;
        self
    }

    /// Applies emergency host [`DcWasmWatchdogLimits`] on top of this logical supervisor policy.
    ///
    /// Only physical memory and table ceilings are clamped to the watchdog's physical bounds
    /// (preserving logical `max_memory_pages`, `max_table_elements`, compute quota, and
    /// output budgets so physical exhaustion below logical quota interrupts externally rather
    /// than silently overriding supervisor policy).
    #[must_use]
    pub const fn apply_watchdog_bounds(
        mut self,
        watchdog: DcWasmWatchdogLimits,
    ) -> Self {
        if watchdog.physical_max_memory_pages < self.physical_max_memory_pages {
            self.physical_max_memory_pages = watchdog.physical_max_memory_pages;
        }
        if watchdog.physical_max_table_elements
            < self.physical_max_table_elements
        {
            self.physical_max_table_elements =
                watchdog.physical_max_table_elements;
        }
        self
    }

    /// Serializes these compiled resource limits into a canonical 76-byte little-endian
    /// configuration snapshot for deterministic execution trace recording and replay.
    #[must_use]
    pub fn encode_canonical_config_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(76);
        out.extend_from_slice(&self.accounting_version.to_le_bytes());
        out.extend_from_slice(&self.max_instructions_per_step.to_le_bytes());
        // Reason for fallback: on hypothetical >64-bit platforms, usize caps saturate to u64::MAX.
        let u64_of = |v: usize| u64::try_from(v).unwrap_or(u64::MAX);
        out.extend_from_slice(&u64_of(self.max_memory_pages).to_le_bytes());
        out.extend_from_slice(
            &u64_of(self.physical_max_memory_pages).to_le_bytes(),
        );
        out.extend_from_slice(&u64_of(self.max_table_elements).to_le_bytes());
        out.extend_from_slice(
            &u64_of(self.physical_max_table_elements).to_le_bytes(),
        );
        out.extend_from_slice(
            &u64_of(self.max_step_output_bytes).to_le_bytes(),
        );
        out.extend_from_slice(
            &u64_of(self.max_session_output_bytes).to_le_bytes(),
        );
        out.extend_from_slice(
            &u64_of(self.max_capability_payload_bytes).to_le_bytes(),
        );
        out.extend_from_slice(&u64_of(self.max_trace_bytes).to_le_bytes());
        out
    }

    /// Decodes a canonical 76-byte configuration snapshot produced by
    /// [`Self::encode_canonical_config_bytes`].
    ///
    /// # Errors
    /// Returns an error if `bytes.len() != 76` or if `accounting_version` is unsupported.
    pub fn decode_canonical_config_bytes(bytes: &[u8]) -> Result<Self> {
        ensure!(
            bytes.len() == 76,
            "Invalid canonical resource config byte length: expected 76 bytes, found {}",
            bytes.len()
        );
        let read_u32 = |offset: usize| -> Result<u32> {
            let slice = bytes
                .get(offset..offset.saturating_add(4))
                .context("Out-of-bounds u32 read in canonical config")?;
            let arr: [u8; 4] = slice.try_into()?;
            Ok(u32::from_le_bytes(arr))
        };
        let read_u64 = |offset: usize| -> Result<u64> {
            let slice = bytes
                .get(offset..offset.saturating_add(8))
                .context("Out-of-bounds u64 read in canonical config")?;
            let arr: [u8; 8] = slice.try_into()?;
            Ok(u64::from_le_bytes(arr))
        };
        let read_usize = |offset: usize| -> Result<usize> {
            let v = read_u64(offset)?;
            // Reason for fallback: u64::MAX represents an unbounded usize::MAX cap on 32/64-bit targets.
            Ok(usize::try_from(v).unwrap_or(usize::MAX))
        };
        let accounting_version = read_u32(0)?;
        ensure!(
            accounting_version == WASM_RESOURCE_ACCOUNTING_VERSION
                || accounting_version == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Unsupported WASM resource accounting version {accounting_version} (expected {WASM_RESOURCE_ACCOUNTING_VERSION} or {WASM_V2_BYTECODE_ACCOUNTING_VERSION})"
        );
        Ok(Self {
            accounting_version,
            max_instructions_per_step: read_u64(4)?,
            max_memory_pages: read_usize(12)?,
            physical_max_memory_pages: read_usize(20)?,
            max_table_elements: read_usize(28)?,
            physical_max_table_elements: read_usize(36)?,
            max_step_output_bytes: read_usize(44)?,
            max_session_output_bytes: read_usize(52)?,
            max_capability_payload_bytes: read_usize(60)?,
            max_trace_bytes: read_usize(68)?,
        })
    }
}

/// External resource interruption raised when a [`DcWasmSession`] exceeds a compute or memory/output budget.
///
/// Resource metering is distinct from capability requests: when a compute quota or physical memory
/// limit interrupts execution, the host exposes and records this interruption as an external
/// resource event in the execution trace (`Privilege::ExcessiveCompute`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmResourceInterruption {
    /// Portable compute quota was exhausted before the next WebAssembly operation took effect.
    ComputeQuotaExhausted {
        /// Active compute quota limit that was exhausted.
        limit: u64,
    },
    /// Linear memory page allocation or physical growth exceeded the active page limit.
    MemoryLimitExceeded {
        /// Total 64 KiB pages requested or required.
        requested_pages: usize,
        /// Maximum 64 KiB pages permitted.
        max_pages: usize,
    },
    /// Table element allocation or physical growth exceeded the active element limit.
    TableLimitExceeded {
        /// Total table elements requested or required.
        requested_elements: usize,
        /// Maximum table elements permitted.
        max_elements: usize,
    },
    /// Single-step output slice (`out_len`) exceeded `max_step_output_bytes`.
    StepOutputSliceTooLarge {
        /// Byte length reported in the step's output mailbox (`out_len`).
        output_bytes: usize,
        /// Maximum single-step output byte length permitted.
        max_step_output_bytes: usize,
    },
    /// Cumulative output bytes across the session exceeded `max_session_output_bytes`.
    SessionOutputBudgetExceeded {
        /// Cumulative output bytes including the attempted step output.
        cumulative_output_bytes: usize,
        /// Maximum cumulative session output byte length permitted.
        max_session_output_bytes: usize,
    },
    /// Capability request or response payload exceeded `max_capability_payload_bytes`.
    CapabilityPayloadTooLarge {
        /// Byte length of the capability request or response payload.
        payload_bytes: usize,
        /// Maximum capability payload byte length permitted.
        max_capability_payload_bytes: usize,
    },
    /// Retained execution trace buffer exceeded `max_trace_bytes`.
    TraceBufferBudgetExceeded {
        /// Cumulative trace buffer byte length including the attempted event.
        cumulative_trace_bytes: usize,
        /// Maximum retained trace buffer byte length permitted.
        max_trace_bytes: usize,
    },
}

impl std::fmt::Display for WasmResourceInterruption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ComputeQuotaExhausted { limit } => write!(
                f,
                "WASM compute quota exhausted (limit: {limit} compute units)"
            ),
            Self::MemoryLimitExceeded {
                requested_pages,
                max_pages,
            } => write!(
                f,
                "WASM linear memory limit exceeded: requested {requested_pages} pages (max: {max_pages} pages)"
            ),
            Self::TableLimitExceeded {
                requested_elements,
                max_elements,
            } => write!(
                f,
                "WASM table element limit exceeded: requested {requested_elements} elements (max: {max_elements} elements)"
            ),
            Self::StepOutputSliceTooLarge {
                output_bytes,
                max_step_output_bytes,
            } => write!(
                f,
                "WASM single-step output slice length {output_bytes} bytes exceeds limit ({max_step_output_bytes} bytes)"
            ),
            Self::SessionOutputBudgetExceeded {
                cumulative_output_bytes,
                max_session_output_bytes,
            } => write!(
                f,
                "WASM cumulative session output {cumulative_output_bytes} bytes exceeds budget ({max_session_output_bytes} bytes)"
            ),
            Self::CapabilityPayloadTooLarge {
                payload_bytes,
                max_capability_payload_bytes,
            } => write!(
                f,
                "WASM capability payload length {payload_bytes} bytes exceeds limit ({max_capability_payload_bytes} bytes)"
            ),
            Self::TraceBufferBudgetExceeded {
                cumulative_trace_bytes,
                max_trace_bytes,
            } => write!(
                f,
                "WASM execution trace buffer {cumulative_trace_bytes} bytes exceeds budget ({max_trace_bytes} bytes)"
            ),
        }
    }
}

impl std::error::Error for WasmResourceInterruption {}

/// Outer (`HEAD`) supervisor compute-quota interruption raised mid-step when
/// cumulative session compute consumption reaches `outer_compute_quota_limit`
/// before the inner `PinnedDocument` compute quota is exhausted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasmOuterComputeQuotaExhausted {
    /// Active outer (`HEAD`) supervisor compute-quota limit that was reached.
    pub limit: u64,
}

impl std::fmt::Display for WasmOuterComputeQuotaExhausted {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "WASM outer supervisor compute quota exhausted (limit: {} compute units)",
            self.limit
        )
    }
}

impl std::error::Error for WasmOuterComputeQuotaExhausted {}

/// Intra-step push-preemption checkpoint reached mid-step when execution reaches
/// an armed `preempt_target_op` (or triggers an armed asynchronous preemption flag)
/// before deducting the checkpoint's compute cost.
///
/// The session remains live and suspended in place; call
/// [`DcWasmSession::deliver_push_event`] (and optionally arm a subsequent
/// [`DcWasmSession::set_preempt_target_op`]) before calling [`DcWasmSession::step`]
/// again to resume the interrupted step without repeating earlier instructions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasmPreemptCheckpointReached {
    /// 1-based metered operation ordinal at which execution paused.
    pub op_ordinal: u64,
    /// Compute-unit cost required by the paused checkpoint operation.
    pub required_cost: u64,
}

impl std::fmt::Display for WasmPreemptCheckpointReached {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "WASM intra-step push preemption checkpoint reached at op_ordinal {} (required_cost: {})",
            self.op_ordinal, self.required_cost
        )
    }
}

impl std::error::Error for WasmPreemptCheckpointReached {}

/// Non-resource WebAssembly trap raised while executing the hoisted module `start` function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmStartSectionTrap {
    /// Diagnostic description of the trap raised during `start`.
    pub message: String,
}

impl std::fmt::Display for WasmStartSectionTrap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for WasmStartSectionTrap {}

/// Outcome of a single [`DcWasmSession::step`] invocation, pairing the [`WasmStepStatus`]
/// with the [`DcMstring`] decoded from the WASM instance's output slice in linear memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmStepOutcome {
    /// `0 = Complete`: Conversion or execution finished with the output [`DcMstring`].
    Complete(DcMstring),
    /// `1 = YieldFrame`: Emitted a streaming frame [`DcMstring`]; call `step()` again to continue.
    YieldFrame(DcMstring),
    /// `2 = RequestCapability`: Paused requesting a capability described by [`DcMstring`];
    /// write the response via [`DcWasmSession::provide_input`] and call `step()` again to resume.
    RequestCapability(DcMstring),
}

/// Raw headerless mailbox byte-slice outcome returned by [`DcWasmSession::step_bytes`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmBytesStepOutcome {
    /// `0 = Complete`: Conversion or execution finished with raw output mailbox bytes.
    Complete(Vec<u8>),
    /// `1 = YieldFrame`: Emitted a streaming frame's raw mailbox bytes; call `step_bytes()` again to continue.
    YieldFrame(Vec<u8>),
    /// `2 = RequestCapability`: Paused requesting a capability described by [`DcMstring`].
    RequestCapability(DcMstring),
}

/// Execution backend selection for instantiating a [`DcWasmSession`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DcWasmExecutionBackend {
    /// Automatically dispatch to a registered native safe-Rust substitute when
    /// `(WASM_RESOURCE_ACCOUNTING_VERSION, sha256(wasm))` matches, falling back
    /// cleanly to instrumented `tinywasm` otherwise.
    #[default]
    Auto,
    /// Force instrumented WebAssembly execution on `tinywasm`, bypassing native
    /// substitutes.
    ForceTinyWasm,
}

std::thread_local! {
    static FORCE_TINYWASM_BACKEND_DEPTH: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

pub(super) struct ForceTinyWasmBackendGuard(());

impl Drop for ForceTinyWasmBackendGuard {
    fn drop(&mut self) {
        FORCE_TINYWASM_BACKEND_DEPTH
            .with(|d| d.set(d.get().saturating_sub(1)));
    }
}

#[inline]
#[must_use]
pub(super) fn is_force_tinywasm_backend_active() -> bool {
    FORCE_TINYWASM_BACKEND_DEPTH.with(|d| d.get() != 0)
}

#[must_use]
pub(super) fn push_force_tinywasm_backend_for_worker() -> ForceTinyWasmBackendGuard
{
    FORCE_TINYWASM_BACKEND_DEPTH.with(|d| d.set(d.get().saturating_add(1)));
    ForceTinyWasmBackendGuard(())
}

/// Resolves `requested` against any active [`with_force_tinywasm_backend_for_test`]
/// thread-scoped override (propagated across pooled WASM session workers).
#[inline]
#[must_use]
pub fn effective_wasm_execution_backend(
    requested: DcWasmExecutionBackend,
) -> DcWasmExecutionBackend {
    if is_force_tinywasm_backend_active() {
        DcWasmExecutionBackend::ForceTinyWasm
    } else {
        requested
    }
}

/// Runs `run` with thread-scoped enforcement (propagated into spawned WASM
/// session workers and nested compiler, bundler, capability, runtime, and
/// renderer sessions) that native WASM substitutes are bypassed in favor of
/// `tinywasm` bytecode execution without interfering with sibling test threads.
pub fn with_force_tinywasm_backend_for_test<R>(
    run: impl FnOnce() -> R,
) -> R {
    let _guard = push_force_tinywasm_backend_for_worker();
    run()
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct CtbGlobalAddrs {
    pub(crate) quota_rem: u32,
    pub(crate) quota_consumed: u32,
    pub(crate) exhausted: u32,
    pub(crate) interrupted_op: u32,
    pub(crate) required_cost: u32,
    pub(crate) op_ordinal: u32,
    pub(crate) total_mem_pages: u32,
    pub(crate) max_mem_pages: u32,
    pub(crate) phys_max_mem_pages: u32,
    pub(crate) total_table_elems: u32,
    pub(crate) max_table_elems: u32,
    pub(crate) phys_max_table_elems: u32,
    pub(crate) resume_target_op: u32,
    pub(crate) preempt_target_op: u32,
}

impl CtbGlobalAddrs {
    pub(crate) fn resolve(instance: &ModuleInstance) -> Result<Self> {
        let lookup = |name: &str| -> Result<u32> {
            match instance.export_addr(name) {
                Some(ExternVal::Global(addr)) => Ok(addr),
                other => bail!(
                    "Instrumented WASM module missing exported global '{name}' (found {other:?})"
                ),
            }
        };
        Ok(Self {
            quota_rem: lookup(CTB_QUOTA_REMAINING_EXPORT)?,
            quota_consumed: lookup(CTB_QUOTA_CONSUMED_EXPORT)?,
            exhausted: lookup(CTB_EXHAUSTED_EXPORT)?,
            interrupted_op: lookup(CTB_INTERRUPTED_OP_EXPORT)?,
            required_cost: lookup(CTB_REQUIRED_COST_EXPORT)?,
            op_ordinal: lookup(CTB_OP_ORDINAL_EXPORT)?,
            total_mem_pages: lookup(CTB_TOTAL_MEM_PAGES_EXPORT)?,
            max_mem_pages: lookup(CTB_MAX_MEM_PAGES_EXPORT)?,
            phys_max_mem_pages: lookup(CTB_PHYS_MAX_MEM_PAGES_EXPORT)?,
            total_table_elems: lookup(CTB_TOTAL_TABLE_ELEMS_EXPORT)?,
            max_table_elems: lookup(CTB_MAX_TABLE_ELEMS_EXPORT)?,
            phys_max_table_elems: lookup(CTB_PHYS_MAX_TABLE_ELEMS_EXPORT)?,
            resume_target_op: lookup(CTB_RESUME_TARGET_OP_EXPORT)?,
            preempt_target_op: lookup(CTB_PREEMPT_TARGET_OP_EXPORT)?,
        })
    }
}

pub(crate) type Reply<T> = std::sync::mpsc::Sender<T>;

pub(crate) enum WorkerCommand {
    ConfigureLimits {
        limits: DcWasmResourceLimits,
        reply: Reply<()>,
    },
    ConfigurePreempt {
        target_op: u64,
        async_flag: Option<std::sync::Arc<std::sync::atomic::AtomicBool>>,
        reply: Reply<()>,
    },
    ExportedGlobalI32 {
        name: String,
        reply: Reply<Option<i32>>,
    },
    ExportedGlobalI64 {
        name: String,
        reply: Reply<Option<i64>>,
    },
    ReadMemory {
        offset: usize,
        len: usize,
        reply: Reply<Result<Vec<u8>>>,
    },
    ReadOutputMailboxHeader {
        reply: Reply<Result<(usize, usize)>>,
    },
    ReadCurrentMemoryPages {
        reply: Reply<Result<usize>>,
    },
    ReadCurrentTableElements {
        reply: Reply<usize>,
    },
    ReadExportedMemoryPages {
        reply: Reply<Result<usize>>,
    },
    ReadQuotaConsumed {
        reply: Reply<u64>,
    },
    WriteInput {
        input_ptr: usize,
        payload: Vec<u8>,
        header: [u8; 32],
        required_mem_bytes: usize,
        total_store_pages: usize,
        other_mem_pages: usize,
        effective_max_pages: usize,
        reply: Reply<Result<()>>,
    },
    WritePushInput {
        payload: Vec<u8>,
        effective_max_pages: usize,
        reply: Reply<Result<(u32, u32, u32)>>,
    },
    StartStep {
        entry_func_name: String,
        in_ptr_i32: i32,
        in_len_i32: i32,
        default_output_ptr: u32,
        quota_rem: u64,
        limits: DcWasmResourceLimits,
    },
    ResumeStep {
        quota_rem: u64,
        limits: DcWasmResourceLimits,
    },
    ResumeCapability {
        response_bytes: Vec<u8>,
        quota_rem: u64,
        limits: DcWasmResourceLimits,
    },
    ResumePreempt {
        push_bytes: Vec<u8>,
        quota_rem: u64,
        limits: DcWasmResourceLimits,
        next_preempt_target_op: u64,
    },
    Shutdown,
}

pub(crate) enum WorkerEvent {
    StepPausedOnQuota {
        consumed: u64,
        remaining: u64,
        interrupted_op: u64,
        required_cost: u64,
    },
    StepPausedOnPreempt {
        consumed: u64,
        remaining: u64,
        interrupted_op: u64,
        required_cost: u64,
    },
    StepPausedOnCapability {
        consumed: u64,
        remaining: u64,
        out_ptr: usize,
        out_len: usize,
    },
    StepFinished {
        call_res: std::result::Result<i32, String>,
        consumed: u64,
        remaining: u64,
        exhausted: i32,
        interrupted_op: u64,
        required_cost: u64,
    },
}

pub(crate) struct WorkerInitSuccess {
    pub(crate) entry_func_name: String,
    pub(crate) base_io_offset: usize,
    pub(crate) remaining_compute_quota: u64,
    pub(crate) total_instructions_executed: u64,
}

pub(crate) struct SessionWorkerHandle {
    pub(crate) cmd_tx: std::sync::mpsc::Sender<WorkerCommand>,
    pub(crate) evt_rx: std::sync::mpsc::Receiver<WorkerEvent>,
}

impl std::fmt::Debug for SessionWorkerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionWorkerHandle")
            .finish_non_exhaustive()
    }
}

impl Drop for SessionWorkerHandle {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(WorkerCommand::Shutdown);
    }
}

/// Lazy `.wasm` materializer for substitute-backed [`DcWasmSession`]s.
pub(crate) struct LazyRawWasmLoader(
    pub(crate) std::sync::Arc<dyn Fn() -> Result<Vec<u8>> + Send + Sync>,
);

impl std::fmt::Debug for LazyRawWasmLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("LazyRawWasmLoader(<fn>)")
    }
}

/// Pure-compute WebAssembly execution state machine (`step() -> StatusCode`) backed by
/// either `tinywasm` (with portable bytecode compute-quota instrumentation) or a
/// bit-for-bit equivalent Guix-style compiled safe-Rust substitute.
///
/// Owns a persistent worker thread whose call stack, locals, linear memory, tables,
/// and globals survive across `step()` calls and mid-step compute-quota pauses without
/// re-executing earlier instructions.
#[derive(Debug)]
pub struct DcWasmSession {
    pub(crate) raw_wasm_bytes: Vec<u8>,
    pub(crate) instrumented_bytes: std::sync::OnceLock<Vec<u8>>,
    pub(crate) used_native_substitute: bool,
    pub(crate) execution_backend: DcWasmExecutionBackend,
    pub(crate) worker: std::sync::Mutex<SessionWorkerHandle>,
    pub(crate) entry_func_name: String,
    pub(crate) base_io_offset: usize,
    pub(crate) current_input_ptr: u32,
    pub(crate) current_input_len: u32,
    pub(crate) default_output_ptr: u32,
    pub(crate) most_recent_node_id: Option<u128>,
    pub(crate) resource_limits: DcWasmResourceLimits,
    pub(crate) remaining_compute_quota: u64,
    pub(crate) current_compute_quota_limit: u64,
    pub(crate) cumulative_output_bytes: usize,
    pub(crate) last_step_instructions: u64,
    pub(crate) total_instructions_executed: u64,
    pub(crate) last_interrupted_op_ordinal: Option<u64>,
    pub(crate) last_interrupted_op_required_cost: Option<u64>,
    pub(crate) last_resource_interruption: Option<WasmResourceInterruption>,
    pub(crate) current_input_doc: DcMstring,
    pub(crate) paused_on_compute_quota: bool,
    pub(crate) paused_on_outer_compute_quota: bool,
    pub(crate) paused_on_capability: bool,
    pub(crate) paused_on_preempt: bool,
    pub(crate) last_preempted_op_ordinal: Option<u64>,
    pub(crate) last_preempted_op_required_cost: Option<u64>,
    pub(crate) armed_preempt_target_op: u64,
    pub(crate) pending_preempt_push_bytes: Option<Vec<u8>>,
    pub(crate) pending_capability_request: Option<DcMstring>,
    pub(crate) pending_capability_response: Option<Vec<u8>>,
    pub(crate) pending_quota_increase_since_pause: u64,
    pub(crate) outer_compute_quota_limit: Option<u64>,
    pub(crate) pending_outer_quota_increase_since_pause: u64,
    pub(crate) shared_task_quota: Option<SharedWasmTaskQuota>,
    pub(crate) lazy_raw_wasm_loader: Option<LazyRawWasmLoader>,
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
    use crate::{DcMixedEncode, DcMstring};
    use ctb_formats_dcdata::DcShorthand;
    use ctb_formats_dcdata::tinywasm::{Module, Store};


    #[crate::ctb_test]
    fn test_gate2_wasm_intra_step_instruction_compute_quota_stops_tight_loop()
    -> Result<()> {
        let looping_start = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01,
            0x60, 0x00, 0x00, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00,
            0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y',
            0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x08, 0x01,
            0x00, 0x0a, 0x09, 0x01, 0x07, 0x00, 0x03, 0x40, 0x0c, 0x00, 0x0b,
            0x0b,
        ];
        let start_error = DcWasmSession::from_wasm_bytes_with_limits(
            &looping_start,
            &DcMstring::new(),
            None,
            DcWasmResourceLimits::default().with_max_instructions_per_step(400),
        )
        .err()
        .expect("Looping start function must exhaust bootstrap compute_quota");
        assert_eq!(
            start_error.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                limit: 400
            }),
        );
        let i32_dc = i32_type_dc();
        // Build a tight infinite loop inside a single `step()` call:
        // `loop (empty blocktype: Dc 316 = 0x40) br 0 end i32.const 0`
        let mut loop_doc = DcMstring::new();
        loop_doc.push_char(DcChar::from_short(260));
        loop_doc.push_char(DcChar::from_short(262));
        loop_doc.push_char(DcChar::from_short(280));
        loop_doc.push_char(i32_dc);
        loop_doc.push_char(DcChar::from_short(263));
        loop_doc.push_char(DcChar::from_short(650)); // WASM loop (0x03)
        loop_doc.push_char(DcChar::from_short(316)); // empty blocktype (Dc 316 -> 0x40)
        loop_doc.push_char(DcChar::from_short(659)); // WASM br (0x0C)
        u32::encode_dc_mixed(&0, &mut loop_doc)?;
        loop_doc.push_char(DcChar::from_short(658)); // WASM end (0x0B)
        loop_doc.push_char(DcChar::from_short(712)); // WASM i32.const 0
        i32::encode_dc_mixed(&0, &mut loop_doc)?;
        loop_doc.push_char(DcChar::from_short(261));

        let input = DcMstring::new();
        let limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(400);
        let mut session = DcWasmSession::from_dc_wasm(&loop_doc, &input, None)?
            .with_resource_limits(limits);

        let err = session
            .step()
            .expect_err("Tight infinite WASM loop must exhaust compute quota");
        let interruption = err
            .downcast_ref::<WasmResourceInterruption>()
            .expect("Error must downcast to WasmResourceInterruption");
        assert_eq!(
            interruption,
            &WasmResourceInterruption::ComputeQuotaExhausted { limit: 400 }
        );
        assert_eq!(
            session.last_resource_interruption(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                limit: 400
            })
        );
        assert_eq!(session.last_step_instructions(), 400);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_wasm_start_section_runs_once_without_export_conventions()
    -> Result<()> {
        for has_start in [false, true] {
            let mut wasm = vec![
                0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08,
                0x02, 0x60, 0x00, 0x00, 0x60, 0x00, 0x01, 0x7f, 0x03, 0x03,
                0x02, 0x00, 0x01, 0x05, 0x03, 0x01, 0x00, 0x01, 0x06, 0x06,
                0x01, 0x7f, 0x01, 0x41, 0x00, 0x0b, 0x07, 0x1a, 0x03, 0x06,
                b'm', b'e', b'm', b'o', b'r', b'y', 0x02, 0x00, 0x04, b'm',
                b'a', b'i', b'n', 0x00, 0x01, 0x06, b'_', b's', b't', b'a',
                b'r', b't', 0x00, 0x00,
            ];
            if has_start {
                wasm.extend_from_slice(&[0x08, 0x01, 0x00]);
            }
            wasm.extend_from_slice(&[
                0x0a, 0x19, 0x02, 0x09, 0x00, 0x23, 0x00, 0x41, 0x01, 0x6a,
                0x24, 0x00, 0x0b, 0x0d, 0x00, 0x23, 0x00, 0x41,
            ]);
            wasm.push(u8::from(has_start));
            wasm.extend_from_slice(&[
                0x47, 0x04, 0x40, 0x00, 0x0b, 0x41, 0x00, 0x0b,
            ]);
            let mut session =
                DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), None)?;
            assert!(matches!(session.step()?, WasmStepOutcome::Complete(_)));
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_wasm_memory_page_cap_on_provide_input_and_memory_grow()
    -> Result<()> {
        let i32_dc = i32_type_dc();
        // Routine that calls `memory.grow(4)` (Dc 711 = 0x40 `memory.grow 0x00`), stores the
        // returned page count (`-1` when capped) into `mem[64]`, and returns `0` (`Complete`).
        let mut grow_doc = DcMstring::new();
        grow_doc.push_char(DcChar::from_short(260));
        grow_doc.push_char(DcChar::from_short(262));
        grow_doc.push_char(DcChar::from_short(280));
        grow_doc.push_char(i32_dc);
        grow_doc.push_char(DcChar::from_short(263));
        // i32.const 64 (destination address for memory.grow result)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut grow_doc)?;
        // i32.const 4 (request 4 additional pages)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut grow_doc)?;
        // memory.grow 0 (Dc 711 = 647 + 0x40)
        grow_doc.push_char(DcChar::from_short(711));
        u8::encode_dc_mixed(&0, &mut grow_doc)?;
        // i32.store mem[64] = grow_result
        grow_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        u32::encode_dc_mixed(&2, &mut grow_doc)?;
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        // Check that mem[64] == -1; if not, trap via unreachable (Dc 647)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        u32::encode_dc_mixed(&2, &mut grow_doc)?;
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&-1, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(718)); // i32.ne (647 + 0x47)
        grow_doc.push_char(DcChar::from_short(651)); // if (empty blocktype: Dc 316 -> 0x40)
        grow_doc.push_char(DcChar::from_short(316));
        grow_doc.push_char(DcChar::from_short(647)); // unreachable
        grow_doc.push_char(DcChar::from_short(658)); // end
        // return 0 (Complete)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(261));

        let input = DcMstring::new();
        let limits = DcWasmResourceLimits::default().with_max_memory_pages(2);
        let mut session = DcWasmSession::from_dc_wasm(&grow_doc, &input, None)?
            .with_resource_limits(limits);

        // 1. WASM `memory.grow(4)` is denied (returns -1) when max_memory_pages == 2
        let outcome = session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(session.current_memory_pages()?, 1);

        // 2. `provide_input` with an input requiring > 2 pages (128 KiB) fails with `MemoryLimitExceeded`
        let mut large_input = DcMstring::new();
        large_input.push_str(&"A".repeat(60_000));
        let err = session
            .provide_input(&large_input)
            .expect_err("Input exceeding max_memory_pages must be rejected");
        let interruption = err
            .downcast_ref::<WasmResourceInterruption>()
            .expect("Must downcast to WasmResourceInterruption");
        assert!(matches!(
            interruption,
            WasmResourceInterruption::MemoryLimitExceeded { max_pages: 2, .. }
        ));
        session.set_resource_limits(limits.with_max_memory_pages(0));
        let err = session.step().expect_err(
            "Lowering the cap must reject existing over-budget memory",
        );
        assert!(matches!(
            err.downcast_ref::<WasmResourceInterruption>(),
            Some(WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: 1,
                max_pages: 0,
            })
        ));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_wasm_step_output_slice_and_cumulative_session_output_budgets()
    -> Result<()> {
        let i32_dc = i32_type_dc();
        // Routine that echoes its input mailbox (0..8) to output mailbox (8..16) and returns 1 (`YieldFrame`).
        let mut yield_echo_doc = DcMstring::new();
        yield_echo_doc.push_char(DcChar::from_short(260));
        yield_echo_doc.push_char(DcChar::from_short(262));
        yield_echo_doc.push_char(DcChar::from_short(280));
        yield_echo_doc.push_char(i32_dc);
        yield_echo_doc.push_char(DcChar::from_short(263));
        // mem[8] = mem[0]
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        // mem[12] = mem[4]
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        // return 1 (YieldFrame)
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(261));

        let mut payload = DcMstring::new();
        payload.push_str("0123456789"); // 10 bytes of DcTF payload

        // 1. Single-step output slice limit (`max_step_output_bytes = 5`)
        let step_limits =
            DcWasmResourceLimits::default().with_max_step_output_bytes(5);
        let mut step_session =
            DcWasmSession::from_dc_wasm(&yield_echo_doc, &payload, None)?
                .with_resource_limits(step_limits);
        let step_err = step_session.step().expect_err(
            "Step output exceeding max_step_output_bytes must fail",
        );
        assert_eq!(
            step_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::StepOutputSliceTooLarge {
                output_bytes: 10,
                max_step_output_bytes: 5,
            })
        );

        // 2. Cumulative session output budget (`max_step_output_bytes = 16`, `max_session_output_bytes = 25`)
        let session_limits = DcWasmResourceLimits::default()
            .with_max_step_output_bytes(16)
            .with_max_session_output_bytes(25);
        let mut cum_session =
            DcWasmSession::from_dc_wasm(&yield_echo_doc, &payload, None)?
                .with_resource_limits(session_limits);
        assert!(matches!(
            cum_session.step()?,
            WasmStepOutcome::YieldFrame(_)
        ));
        assert_eq!(cum_session.cumulative_output_bytes(), 10);
        assert!(matches!(
            cum_session.step()?,
            WasmStepOutcome::YieldFrame(_)
        ));
        assert_eq!(cum_session.cumulative_output_bytes(), 20);
        let cum_err = cum_session.step().expect_err(
            "3rd 10-byte step exceeding 25-byte cumulative session limit must fail",
        );
        assert_eq!(
            cum_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::SessionOutputBudgetExceeded {
                cumulative_output_bytes: 30,
                max_session_output_bytes: 25,
            })
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_bootstrap_kernel_version_selection_and_validation()
    -> Result<()> {
        use crate::navigator::{
            BootstrapKernelVersion, DcDocumentNavigator, DcProjectionPolicy,
        };

        assert_eq!(BootstrapKernelVersion::CURRENT, BootstrapKernelVersion::V1);
        assert_eq!(BootstrapKernelVersion::V1.as_u32(), 1);
        assert_eq!(
            BootstrapKernelVersion::try_from_u32(1)?,
            BootstrapKernelVersion::V1
        );
        assert!(BootstrapKernelVersion::try_from_u32(0).is_err());
        assert!(BootstrapKernelVersion::try_from_u32(2).is_err());

        let policy =
            DcProjectionPolicy::strict().try_with_kernel_version_number(1)?;
        assert_eq!(policy.kernel_version, BootstrapKernelVersion::V1);
        assert!(
            DcProjectionPolicy::strict()
                .try_with_kernel_version_number(99)
                .is_err()
        );

        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(517));
        assert!(
            DcDocumentNavigator::try_from_mstr_with_kernel_version_number(
                &doc, 0
            )
            .is_err()
        );
        assert!(
            DcDocumentNavigator::try_from_mstr_with_kernel_version_number(
                &doc, 2
            )
            .is_err()
        );
        let mut nav =
            DcDocumentNavigator::try_from_mstr_with_kernel_version_number(
                &doc, 1,
            )?;
        assert_eq!(nav.kernel_version(), BootstrapKernelVersion::V1);
        assert_eq!(
            nav.select_bootstrap_kernel_version(1)?,
            BootstrapKernelVersion::V1
        );
        assert!(nav.select_bootstrap_kernel_version(2).is_err());

        let dc_str = doc.to_dc_string()?;
        assert!(
            DcDocumentNavigator::try_from_dc_str_with_kernel_version_number(
                &dc_str, 99
            )
            .is_err()
        );
        let nav_str =
            DcDocumentNavigator::try_from_dc_str_with_kernel_version_number(
                &dc_str, 1,
            )?;
        assert_eq!(nav_str.kernel_version(), BootstrapKernelVersion::V1);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_zero_filled_static_data_segment_not_overwritten_by_mailbox_input()
    -> Result<()> {
        // Build a Dc-WASM program (`Dc 1927`..`Dc 1928`) with a 512-byte ALL-ZERO static data
        // segment (`zero_buf`) at offset 32..544, and a `step` routine that verifies
        // `mem[32]` and `mem[540]` are still `0` before echoing the input mailbox to output.
        let i32_dc = i32_type_dc();
        let mut prog = DcMstring::new();
        prog.push_char(DcChar::from_short(1927)); // Begin WASM program
        prog.push_char(DcChar::from_short(559)); // Begin key-value map
        prog.push_char(DcChar::from_short(275)); // keyType = *
        prog.push_char(DcChar::from_short(275)); // valType = *

        // Pair 1: `zero_buf` -> 512-byte all-zero binary data segment (placed at 32..544)
        prog.push_char(DcChar::from_short(514));
        prog.push_char(DcChar::from_short(270));
        prog.push_str("zero_buf");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        crate::BinaryPayload(vec![0u8; 512]).encode_dc_mixed(&mut prog)?;
        prog.push_char(DcChar::from_short(515));

        // Pair 2: `step` -> verifies mem[32] == 0 and mem[540] == 0, then echoes input -> output
        prog.push_char(DcChar::from_short(514));
        prog.push_char(DcChar::from_short(270));
        prog.push_str("step");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        prog.push_char(DcChar::from_short(260));
        prog.push_char(DcChar::from_short(262));
        prog.push_char(DcChar::from_short(280));
        prog.push_char(i32_dc);
        prog.push_char(DcChar::from_short(263));
        // If mem[32] != 0, trap (`unreachable`)
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&32, &mut prog)?;
        prog.push_char(DcChar::from_short(687)); // i32.load
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(651)); // if (empty blocktype Dc 316)
        prog.push_char(DcChar::from_short(316));
        prog.push_char(DcChar::from_short(647)); // unreachable
        prog.push_char(DcChar::from_short(658));
        // If mem[540] != 0, trap (`unreachable`)
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&540, &mut prog)?;
        prog.push_char(DcChar::from_short(687)); // i32.load
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(651));
        prog.push_char(DcChar::from_short(316));
        prog.push_char(DcChar::from_short(647));
        prog.push_char(DcChar::from_short(658));
        // Echo input mailbox (0..8) -> output mailbox (8..16)
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut prog)?;
        prog.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(261));
        prog.push_char(DcChar::from_short(515));

        prog.push_char(DcChar::from_short(560)); // End key-value map
        prog.push_char(DcChar::from_short(1928)); // End WASM program

        let mut input = DcMstring::new();
        input.push_str("NONZERO_INPUT_PAYLOAD_KEEP_ZERO_BSS_INTACT");

        let mut session = DcWasmSession::from_dc_wasm(&prog, &input, None)?;
        assert!(
            session.base_io_offset() >= 544,
            "base_io_offset ({}) must place input mailbox above zero-filled static data segment (32..544)",
            session.base_io_offset()
        );
        let outcome = session.step()?;
        assert_eq!(outcome, WasmStepOutcome::Complete(input));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_table_element_cap_and_multi_memory_aggregate_cap()
    -> Result<()> {
        // 1. Module with a funcref table of initial size 8, calling `table.grow(10)` in `main`
        //    and returning `table.grow` result (which must be -1 when `max_table_elements == 8`).
        let wasm_with_table_grow = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: () -> i32
            0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7f,
            // Function section: 1 func of type 0
            0x03, 0x02, 0x01, 0x00,
            // Table section: 1 table (funcref 0x70, initial 8, no max)
            0x04, 0x04, 0x01, 0x70, 0x00, 0x08,
            // Memory section: 1 memory of 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" + "main"
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00,
            // Code section: ref.null funcref (0xd0 0x70), i32.const 10 (0x41 0x0a),
            // table.grow 0 (0xfc 0x0f 0x00), i32.const -1 (0x41 0x7f), i32.ne (0x47),
            // if (0x04 0x40) unreachable (0x00) end (0x0b), i32.const 0 (0x41 0x00), end (0x0b)
            0x0a, 0x14, 0x01, 0x12, 0x00, 0xd0, 0x70, 0x41, 0x0a, 0xfc, 0x0f,
            0x00, 0x41, 0x7f, 0x47, 0x04, 0x40, 0x00, 0x0b, 0x41, 0x00, 0x0b,
        ];
        let input = DcMstring::new();

        // Initial table size 8 > max_table_elements 4 -> fails with TableLimitExceeded
        let init_err = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_with_table_grow,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_table_elements(4),
        )
        .expect_err("Initial table size 8 must exceed max_table_elements = 4");
        assert_eq!(
            init_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::TableLimitExceeded {
                requested_elements: 8,
                max_elements: 4,
            })
        );

        // With max_table_elements = 12, initial table (8) succeeds, and `table.grow(10)`
        // is denied (`-1`) so `current_table_elements()` remains 8.
        let mut tbl_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_with_table_grow,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_table_elements(12),
        )?;
        assert_eq!(tbl_session.current_table_elements(), 8);
        let outcome = tbl_session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(tbl_session.current_table_elements(), 8);

        // 2. Module with two linear memories (1 page each = 2 pages total in store):
        //    - Rejected when `max_memory_pages == 1`
        //    - Accepted when `max_memory_pages == 2`, and `memory.grow(1)` on memory 0 returns `-1`
        let wasm_two_memories = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00,
            // Memory section: 2 memories, each 1 initial page
            0x05, 0x05, 0x02, 0x00, 0x01, 0x00, 0x01, 0x07, 0x11, 0x02, 0x06,
            b'm', b'e', b'm', b'o', b'r', b'y', 0x02, 0x00, 0x04, b'm', b'a',
            b'i', b'n', 0x00, 0x00,
            // Code section: i32.const 1, memory.grow 0 (0x40 0x00), i32.const -1, i32.ne,
            // if unreachable end, i32.const 0, end
            0x0a, 0x11, 0x01, 0x0f, 0x00, 0x41, 0x01, 0x40, 0x00, 0x41, 0x7f,
            0x47, 0x04, 0x40, 0x00, 0x0b, 0x41, 0x00, 0x0b,
        ];
        let mem_init_err = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_two_memories,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_memory_pages(1),
        )
        .expect_err(
            "2 memories of 1 page each must exceed store cap of 1 page",
        );
        assert_eq!(
            mem_init_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: 2,
                max_pages: 1,
            })
        );

        let mut two_mem_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_two_memories,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_memory_pages(2),
        )?;
        assert_eq!(two_mem_session.current_memory_pages()?, 2);
        let outcome = two_mem_session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(two_mem_session.current_memory_pages()?, 2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_bootstrap_kernel_v1_conformance_suite() -> Result<()> {
        use ctb_formats_dcdata::graph_ledger::LedgerNode;
        use ctb_formats_dcdata::seed_graph::{
            SeedGraphIndex, compute_effective_inactive_ids,
        };
        use ctb_formats_dcdata::shorthand::DcShorthand;

        // 1. DcTF (`f641`) 1..7-byte and `0xFF` 8..23-byte (`k = 0..=15`) canonical boundaries
        //    plus overlong/truncated rejection.
        let boundary_cases: &[(u128, usize)] = &[
            (0x0, 1),
            (0x7F, 1),
            (0x80, 2),
            (0x7FF, 2),
            (0x800, 3),
            (0xFFFF, 3),
            (0x1_0000, 4),
            (0x1F_FFFF, 4),
            (0x20_0000, 5),
            (0x3FF_FFFF, 5),
            (0x400_0000, 6),
            (0x7FFF_FFFF, 6),
            (0x8000_0000, 7),
            (0xF_FFFF_FFFF, 7),
            (0x10_0000_0000, 8), // 0xFF tier k = 0 (8 bytes total)
            (u128::MAX, 23),     // 0xFF tier k = 15 (23 bytes total)
        ];
        for &(val, expected_len) in boundary_cases {
            let mut buf = [0u8; ctb_formats_dctf::MAX_DCTF_LEN];
            let written = ctb_formats_dctf::encode_dctf_buf(&mut buf, val);
            assert_eq!(
                written, expected_len,
                "Canonical DcTF byte length mismatch for {val:#x}"
            );
            crate::validate_dctf(&buf[..written])?;
            let (decoded, consumed) =
                ctb_formats_dctf::decode_dctf_buf(&buf[..written])
                    .with_context(|| {
                        format!("decode_dctf_buf failed for {val:#x}")
                    })?;
            assert_eq!(decoded, val);
            assert_eq!(consumed, written);
            // Truncating the last byte must fail decoding
            assert!(
                ctb_formats_dctf::decode_dctf_buf(&buf[..written - 1])
                    .is_none(),
                "Truncated DcTF sequence for {val:#x} must be rejected"
            );
            if written > 1 {
                assert!(
                    crate::validate_dctf(&buf[..written - 1]).is_err(),
                    "Truncated multi-byte DcTF sequence for {val:#x} must fail validate_dctf"
                );
            }
        }
        // Overlong encodings must be rejected:
        // - `0x7F` encoded in 2 bytes (`[0xC1, 0xBF]`)
        assert!(ctb_formats_dctf::decode_dctf_buf(&[0xC1, 0xBF]).is_none());
        assert!(crate::validate_dctf(&[0xC1, 0xBF]).is_err());
        // - `0xFF` tier `k = 0` carrying all-zero payload bits (`<= 0xF_FFFF_FFFF`)
        assert!(
            ctb_formats_dctf::decode_dctf_buf(&[
                0xFF, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x81
            ])
            .is_none()
        );
        assert!(
            crate::validate_dctf(&[
                0xFF, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x81
            ])
            .is_err()
        );

        // 2. `.dcmm` (`DcMixed2` `f643`) binary encapsulation (`type 0`, `type 2`, `type 3`)
        let mut doc_inline = DcMstring::new();
        crate::BinaryPayload(vec![0xAA; 16])
            .encode_dc_mixed(&mut doc_inline)?;
        crate::validate_dcmst(doc_inline.as_bytes())?;

        let mut doc_type3 = DcMstring::new();
        crate::BinaryPayload(vec![0x55; 64]).encode_dc_mixed(&mut doc_type3)?;
        crate::validate_dcmst(doc_type3.as_bytes())?;
        // Corrupting the digest of a type 3 frame must fail validation
        let mut corrupted_type3 = doc_type3.as_bytes().to_vec();
        let last_idx = corrupted_type3.len() - 1;
        corrupted_type3[last_idx] ^= 0xFF;
        assert!(
            crate::validate_dcmst(&corrupted_type3).is_err(),
            "Corrupted digest in .dcmm type 3 binary frame must fail"
        );

        // 3. `SeedGraphIndex` active triple lifecycle (`Dc 584`, `Dc 610`, `Dc 591`, `Dc 592`)
        //    including retracted retractions and retracted supersessions.
        let base_id = 8_589_934_592_u128;
        let n0 = LedgerNode {
            id: base_id,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(517),
                DcShorthand::Short(572),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n1_old_val = LedgerNode {
            id: base_id + 1,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(base_id),
                DcShorthand::Short(518),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n2_new_val = LedgerNode {
            id: base_id + 2,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(base_id),
                DcShorthand::Short(517),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n3_supersede = LedgerNode {
            id: base_id + 3,
            tokens: vec![
                DcShorthand::Short(591),
                DcShorthand::Long(base_id + 2),
                DcShorthand::Long(base_id + 1),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n4_retract_supersede = LedgerNode {
            id: base_id + 4,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(base_id + 3),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n5_retract_n0 = LedgerNode {
            id: base_id + 5,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(base_id),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n6_retract_n5 = LedgerNode {
            id: base_id + 6,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(base_id + 5),
            ],
            comment: String::new(),
            created_ns: None,
        };

        // Snapshot at n3: n1 is superseded by n2
        let (inactive_at_n3, sup_at_n3, _) = compute_effective_inactive_ids(&[
            n0.clone(),
            n1_old_val.clone(),
            n2_new_val.clone(),
            n3_supersede.clone(),
        ]);
        assert!(inactive_at_n3.contains(&(base_id + 1)));
        assert_eq!(sup_at_n3.get(&(base_id + 1)), Some(&(base_id + 2)));

        // Snapshot at n4: n3 (supersession) is retracted by n4 -> n1 is active again!
        let (inactive_at_n4, sup_at_n4, _) = compute_effective_inactive_ids(&[
            n0.clone(),
            n1_old_val.clone(),
            n2_new_val.clone(),
            n3_supersede.clone(),
            n4_retract_supersede.clone(),
        ]);
        assert!(
            !inactive_at_n4.contains(&(base_id + 1)),
            "Retracting a Supersedes statement must restore the superseded statement"
        );
        assert!(!sup_at_n4.contains_key(&(base_id + 1)));

        // Snapshot at n6: n5 retracted n0, and n6 retracted n5 -> n0 is active again!
        let (inactive_at_n6, _, _) = compute_effective_inactive_ids(&[
            n0.clone(),
            n1_old_val.clone(),
            n2_new_val.clone(),
            n3_supersede.clone(),
            n4_retract_supersede.clone(),
            n5_retract_n0.clone(),
            n6_retract_n5.clone(),
        ]);
        assert!(
            !inactive_at_n6.contains(&base_id),
            "Retracting a Retracts statement must restore the retracted statement"
        );
        let index_at_n6 = SeedGraphIndex::from_nodes(vec![
            n0,
            n1_old_val,
            n2_new_val,
            n3_supersede,
            n4_retract_supersede,
            n5_retract_n0,
            n6_retract_n5,
        ]);
        assert_eq!(index_at_n6.resolve_latest_node_id(base_id), Some(base_id));

        // 4. Dc-WASM numeric/trap semantics (`i32.div_s` divide-by-zero and `i32::MIN / -1` overflow)
        let i32_dc = i32_type_dc();
        for (lhs, rhs) in [(10_i32, 0_i32), (i32::MIN, -1_i32)] {
            let mut trap_doc = DcMstring::new();
            trap_doc.push_char(DcChar::from_short(260));
            trap_doc.push_char(DcChar::from_short(262));
            trap_doc.push_char(DcChar::from_short(280));
            trap_doc.push_char(i32_dc);
            trap_doc.push_char(DcChar::from_short(263));
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&lhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&rhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(756)); // i32.div_s (647 + 0x6D)
            trap_doc.push_char(DcChar::from_short(261));
            let mut trap_session = DcWasmSession::from_dc_wasm(
                &trap_doc,
                &DcMstring::new(),
                None,
            )?;
            assert!(
                trap_session.step().is_err(),
                "i32.div_s({lhs}, {rhs}) must trap deterministically"
            );
        }

        // 5. Active graph `<equiv>` (`Dc 597`) resolution and leading `Dc 641` pin discovery
        //    under `BootstrapKernelVersion::V1`.
        let resolver = default_syntax_resolver();
        // `Dc 296` ("Logical NOT") and Unicode `!` (`U+0021`) or `<equiv>` pairs resolve via `is_equivalent_to`:
        let canon_517 =
            resolver.canonical_token(DcChar::from_short(517).to_u128());
        assert!(
            resolver
                .is_equivalent_to(DcChar::from_short(517).to_u128(), canon_517)
        );
        let head_pin = SeedGraphIndex::shared()?
            .system_block_most_recent_node_id()
            .unwrap();
        let mut pinned_nav_doc = DcMstring::new();
        pinned_nav_doc.push_char(DcChar::from_short(641));
        pinned_nav_doc.push_char(DcChar::from_u128(head_pin));
        pinned_nav_doc.push_char(DcChar::from_short(517));
        let nav = crate::DcDocumentNavigator::from_mstr_with_policy(
            &pinned_nav_doc,
            &crate::DcProjectionPolicy::strict()
                .with_kernel_version(crate::BootstrapKernelVersion::V1),
        );
        assert_eq!(nav.kernel_version(), crate::BootstrapKernelVersion::V1);
        assert_eq!(nav.document_most_recent_node_id(), Some(head_pin));

        // 6. `.Semantic:Pattern` operators (`parse_dc_syntax` / `SyntaxPattern`):
        //    - Choice and backtracking (`|` / `Dc 601 "Pattern alternative"`)
        //    - Capture scope (`(...)` / `Dc 603`..`Dc 604` + `=>` / `Dc 608`)
        //    - Recursive references (`[expr]`)
        //    - Range arity (`{min,max}` / `Dc 605`..`Dc 607` and `a..z` / `Dc 614`)
        //    - Malformed pattern diagnostics
        let choice_rule = ctb_formats_dcdata::syntax::parse_dc_syntax(
            ":~ ([number] 517 | [number] 518)",
        )
        .expect("Valid choice pattern must parse");
        assert!(matches!(
            choice_rule.pattern,
            ctb_formats_dcdata::syntax::SyntaxPattern::Sequence(_)
        ));
        let range_rule = ctb_formats_dcdata::syntax::parse_dc_syntax(
            ":~ [u61..u7a]{2,4} [string $x] : lang.say($x)",
        )
        .expect("Valid character range + bounded quantifier + capture replacement must parse");
        assert!(range_rule.action.is_some());
        if let ctb_formats_dcdata::syntax::SyntaxPattern::Sequence(elems) =
            &range_rule.pattern
        {
            assert_eq!(elems.len(), 3);
            assert_eq!(
                elems[1].quantifier,
                ctb_formats_dcdata::syntax::Quantifier::Range {
                    min: 2,
                    max: Some(4),
                }
            );
            assert!(matches!(
                &elems[2].term,
                ctb_formats_dcdata::syntax::SyntaxTerm::NamedConstruct {
                    capture_var: Some(c),
                    ..
                } if c == "x"
            ));
        } else {
            bail!("Expected sequence pattern for range_rule");
        }
        assert!(
            ctb_formats_dcdata::syntax::parse_dc_syntax(":~ (517").is_err(),
            "Unclosed capture group must be rejected as malformed pattern"
        );

        // 7. `BootstrapKernelVersion::V1` opcode gating:
        //    Rejects `0xFB` GC (`Dc 903`..`Dc 1158`), exception-handling (`Dc 655` `throw`,
        //    `Dc 657` `throw_ref`, `Dc 678` `try_table`), and `0xFD` Relaxed SIMD (`Dc 1671`..`Dc 1926`)
        //    in both Dc-WASM lowering and raw WASM instrumentation.
        for gated_dc in [
            DcChar::from_short(655),  // WASM throw (0x08)
            DcChar::from_short(657),  // WASM throw_ref (0x0A)
            DcChar::from_short(678),  // WASM try_table (0x1F)
            DcChar::from_short(903),  // WASM struct.new (0xFB 0x00)
            DcChar::from_short(1158), // WASM Reserved 0xFB 0xFF 0x01
            DcChar::from_short(1671), // WASM i8x16.relaxed_swizzle (0xFD 0x100)
            DcChar::from_short(1926), // WASM Reserved 0xFD 0xFF 0x03
        ] {
            let mut gated_doc = DcMstring::new();
            gated_doc.push_char(DcChar::from_short(260));
            gated_doc.push_char(DcChar::from_short(262));
            gated_doc.push_char(DcChar::from_short(280));
            gated_doc.push_char(i32_dc);
            gated_doc.push_char(DcChar::from_short(263));
            gated_doc.push_char(gated_dc);
            gated_doc.push_char(DcChar::from_short(261));
            assert!(
                dcmstring_to_wasm_with_resolver(&gated_doc, resolver.as_ref())
                    .is_err(),
                "Gated opcode {gated_dc} must be rejected under BootstrapKernelVersion::V1"
            );
        }
        // Raw WASM binary with `0xFD 0x80 0x02` (`i8x16.relaxed_swizzle`, subopcode 256)
        // must also be rejected by `instrument_wasm_module_bytes`:
        let raw_relaxed_simd_wasm = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01,
            0x00, 0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r',
            b'y', 0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x0a,
            0x08, 0x01, 0x06, 0x00, 0xfd, 0x80, 0x02, 0x41, 0x00, 0x0b,
        ];
        assert!(
            crate::converters::wasm::instrument_wasm_module_bytes(
                &raw_relaxed_simd_wasm
            )
            .is_err(),
            "Raw 0xFD Relaxed SIMD must be rejected by BootstrapKernelVersion::V1"
        );
        Ok(())
    }
}
