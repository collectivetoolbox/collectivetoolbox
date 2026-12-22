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

//! Extensible semantic resource-limits configuration record
//! (`Dc 1968` `"Begin resource limits description"` ..
//! `Dc 1969` `"End resource limits description"`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Open, semantically encoded resource-limits configuration record
/// (`Dc 1968` .. `Dc 1969`) shared across `Dc 1936` kernel quota validation,
/// graph quota configuration nodes, and `WasmReplayLog` schema v4+.
///
/// Contains zero `Dc 203` binary encapsulation frames on the wire: finite
/// ceilings are `[number:Natural0]` (`Dc 6`..`Dc 7`) and unbounded ceilings
/// (`usize::MAX` / `u64::MAX`) are `Dc 316` (`Optional value absent`).
#[derive(Debug, Clone, PartialEq, Eq, crate::DcMixed)]
#[dc(begin = 1968, end = 1969)]
pub struct DcResourceLimitsRecord {
    /// Deterministic instruction and memory accounting rule version (`Dc 1970`).
    #[dc(1970)]
    pub accounting_version: u32,
    /// Per-step portable compute-quota ceiling (`Dc 1971`, or `Dc 316` when unbounded).
    #[dc(1971)]
    pub max_compute_quota_per_step: crate::DcOptionalNatural0,
    /// Deterministic guest-visible 64 KiB linear-memory page ceiling (`Dc 1972`, or `Dc 316`).
    #[dc(1972)]
    pub max_logical_linear_memory_pages: crate::DcOptionalNatural0,
    /// Host physical 64 KiB linear-memory watchdog page ceiling (`Dc 1973`, or `Dc 316`).
    #[dc(1973)]
    pub max_physical_linear_memory_pages: crate::DcOptionalNatural0,
    /// Deterministic guest-visible WebAssembly table element ceiling (`Dc 1974`, or `Dc 316`).
    #[dc(1974)]
    pub max_logical_table_elements: crate::DcOptionalNatural0,
    /// Host physical WebAssembly table element watchdog ceiling (`Dc 1975`, or `Dc 316`).
    #[dc(1975)]
    pub max_physical_table_elements: crate::DcOptionalNatural0,
    /// Single-step output payload byte ceiling (`Dc 1976`, or `Dc 316`).
    #[dc(1976)]
    pub max_step_output_bytes: crate::DcOptionalNatural0,
    /// Cumulative session output payload byte ceiling (`Dc 1977`, or `Dc 316`).
    #[dc(1977)]
    pub max_session_output_bytes: crate::DcOptionalNatural0,
    /// Single capability request/response payload byte ceiling (`Dc 1978`, or `Dc 316`).
    #[dc(1978)]
    pub max_capability_payload_bytes: crate::DcOptionalNatural0,
    /// Retained execution trace byte ceiling (`Dc 1979`, or `Dc 316`).
    #[dc(1979)]
    pub max_execution_trace_bytes: crate::DcOptionalNatural0,
    /// Unrecognized or future resource-limit statements preserved losslessly on
    /// decode/encode and failing closed on execution/replay enforcement.
    #[dc(extra)]
    pub extra_limits: Vec<crate::DcOpaqueNode>,
}

impl Default for DcResourceLimitsRecord {
    fn default() -> Self {
        Self::from(&DcWasmResourceLimits::default())
    }
}

impl From<&DcWasmResourceLimits> for DcResourceLimitsRecord {
    fn from(limits: &DcWasmResourceLimits) -> Self {
        let opt_u64 = |v: u64| {
            crate::DcOptionalNatural0((v != u64::MAX).then_some(v))
        };
        let opt_usize = |v: usize| {
            crate::DcOptionalNatural0(if v == usize::MAX {
                None
            } else {
                // Reason for fallback: on hypothetical >64-bit targets, values >= u64::MAX map to unbounded None.
                u64::try_from(v).ok().filter(|&n| n != u64::MAX)
            })
        };
        Self {
            accounting_version: limits.accounting_version,
            max_compute_quota_per_step: opt_u64(
                limits.max_instructions_per_step,
            ),
            max_logical_linear_memory_pages: opt_usize(limits.max_memory_pages),
            max_physical_linear_memory_pages: opt_usize(
                limits.physical_max_memory_pages,
            ),
            max_logical_table_elements: opt_usize(limits.max_table_elements),
            max_physical_table_elements: opt_usize(
                limits.physical_max_table_elements,
            ),
            max_step_output_bytes: opt_usize(limits.max_step_output_bytes),
            max_session_output_bytes: opt_usize(
                limits.max_session_output_bytes,
            ),
            max_capability_payload_bytes: opt_usize(
                limits.max_capability_payload_bytes,
            ),
            max_execution_trace_bytes: opt_usize(limits.max_trace_bytes),
            extra_limits: Vec::new(),
        }
    }
}

impl From<DcWasmResourceLimits> for DcResourceLimitsRecord {
    fn from(limits: DcWasmResourceLimits) -> Self {
        Self::from(&limits)
    }
}

impl DcResourceLimitsRecord {
    /// Validates and compiles `self` into enforced [`DcWasmResourceLimits`],
    /// failing closed on any unrecognized `extra_limits`, unsupported
    /// `accounting_version`, or zero compute-quota / logical memory-page
    /// ceilings.
    ///
    /// # Errors
    /// Returns an error if any resource-limit ceiling is invalid or cannot be
    /// enforced by this runtime.
    pub fn try_into_enforced_limits(&self) -> Result<DcWasmResourceLimits> {
        if let Some(first_extra) = self.extra_limits.first() {
            bail!(
                "Unrecognized resource limit clause {} in Dc 1968..Dc 1969: execution fails closed when active resource ceilings cannot be enforced",
                first_extra.head_dc
            );
        }
        ensure!(
            self.accounting_version == WASM_RESOURCE_ACCOUNTING_VERSION
                || self.accounting_version
                    == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Unsupported WASM resource accounting version {} in Dc 1968..Dc 1969 (expected {} or {})",
            self.accounting_version,
            WASM_RESOURCE_ACCOUNTING_VERSION,
            WASM_V2_BYTECODE_ACCOUNTING_VERSION
        );
        // Reason for fallback: None (Dc 316) represents an unbounded u64::MAX compute ceiling.
        let max_instructions_per_step =
            self.max_compute_quota_per_step.0.unwrap_or(u64::MAX);
        ensure!(
            max_instructions_per_step > 0,
            "Resource limits compute_quota (Dc 1971) must be > 0"
        );
        let to_usize_cap = |opt: crate::DcOptionalNatural0| -> usize {
            match opt.0 {
                // Reason for fallback: values exceeding 32-bit usize::MAX represent ceilings above 32-bit addressable space.
                Some(n) => usize::try_from(n).unwrap_or(usize::MAX),
                None => usize::MAX,
            }
        };
        let max_memory_pages =
            to_usize_cap(self.max_logical_linear_memory_pages);
        ensure!(
            max_memory_pages > 0,
            "Resource limits max_logical_linear_memory_pages (Dc 1972) must be > 0"
        );
        Ok(DcWasmResourceLimits {
            accounting_version: self.accounting_version,
            max_instructions_per_step,
            max_memory_pages,
            physical_max_memory_pages: to_usize_cap(
                self.max_physical_linear_memory_pages,
            ),
            max_table_elements: to_usize_cap(self.max_logical_table_elements),
            physical_max_table_elements: to_usize_cap(
                self.max_physical_table_elements,
            ),
            max_step_output_bytes: to_usize_cap(self.max_step_output_bytes),
            max_session_output_bytes: to_usize_cap(
                self.max_session_output_bytes,
            ),
            max_capability_payload_bytes: to_usize_cap(
                self.max_capability_payload_bytes,
            ),
            max_trace_bytes: to_usize_cap(self.max_execution_trace_bytes),
        })
    }

    /// Serializes `self` into a standalone [`crate::DcMstring`] containing zero
    /// `Dc 203` binary frames when `extra_limits` is empty.
    ///
    /// # Errors
    /// Returns an error if `DcMixed` encoding fails.
    pub fn to_dcmstring(&self) -> Result<crate::DcMstring> {
        let mut out = crate::DcMstring::new();
        crate::DcMixedEncode::encode_dc_mixed(self, &mut out)?;
        Ok(out)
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
    use crate::{DcChar, DcMixedChunk, DcMixedEncode, DcProjectionPolicy};

    #[crate::ctb_test]
    fn test_dc_resource_limits_record_zero_binary_roundtrip_and_fail_closed()
    -> Result<()> {
        let strict = DcProjectionPolicy::strict();
        let limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(5_000_000)
            .with_max_memory_pages(128)
            .with_physical_max_memory_pages(64);
        let rec = DcResourceLimitsRecord::from(&limits);
        let encoded = rec.to_dcmstring()?;

        // Must contain zero DcMM binary encapsulation chunks on the wire.
        assert!(
            encoded
                .chunks()
                .all(|c| matches!(c, DcMixedChunk::Text(_))),
            "Semantic Dc 1968..1969 resource limits must contain zero binary frames"
        );

        let decoded: DcResourceLimitsRecord = encoded.decode(&strict)?;
        assert_eq!(decoded, rec);
        assert_eq!(decoded.try_into_enforced_limits()?, limits);

        // Unknown future limit clause inside open 1968..1969 round-trips losslessly
        // and fails closed on enforcement.
        let mut raw_extra = crate::DcMstring::new();
        let inner_chars: Vec<DcChar> =
            encoded.to_dc_string()?.chars().collect();
        for &ch in &inner_chars[..inner_chars.len() - 1] {
            raw_extra.push_char(ch);
        }
        raw_extra.push_char(DcChar::from_short(327));
        1024u64.encode_dc_mixed(&mut raw_extra)?;
        raw_extra.push_char(
            ctb_formats_dcdata::dc::DC_END_RESOURCE_LIMITS_DESCRIPTION,
        );

        let decoded_extra: DcResourceLimitsRecord = raw_extra.decode(&strict)?;
        assert_eq!(decoded_extra.extra_limits.len(), 1);
        assert!(decoded_extra.try_into_enforced_limits().is_err());

        let reencoded = decoded_extra.to_dcmstring()?;
        assert_eq!(reencoded.as_bytes(), raw_extra.as_bytes());

        Ok(())
    }
}
