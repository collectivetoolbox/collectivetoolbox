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

//! Database-syntax-driven hierarchical navigator, reusable syntax arena, and
//! projection policies for Document Character (`Dc`) streams and files.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, Read, Seek, SeekFrom};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::ops::Range;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ctb_formats_dcdata::dc::{
    DC_ASSIGN, DC_BEGIN_CHECKSUMMED_SECTION, DC_BEGIN_FORMAT_REPRESENTATION,
    DC_BEGIN_IDENTIFIER, DC_BEGIN_KV_MAP, DC_BEGIN_KV_PAIR,
    DC_BEGIN_LEGACY_KV_MAP, DC_BEGIN_LIST, DC_BEGIN_LITERAL, DC_BEGIN_NUMBER,
    DC_BEGIN_PARAMETER, DC_BEGIN_TYPE_DEF, DC_END_ENCAPSULATION_BINARY,
    DC_END_FORMAT_REPRESENTATION, DC_END_IDENTIFIER, DC_END_KV_MAP,
    DC_END_KV_PAIR, DC_END_LEGACY_KV_MAP, DC_END_LIST, DC_END_LITERAL,
    DC_END_NUMBER, DC_END_PARAMETER, DC_END_TYPE_DEF,
    DC_EQUIVALENT_REPRESENTATIONS, DC_ESCAPE, DC_LIST_ELEMENT_SEPARATOR,
    DC_OPTIONAL_ABSENT, DC_OPTIONAL_PRESENT,
    DC_PARTIALLY_EQUIVALENT_REPRESENTATIONS, DC_ROUTINE_INVOCATION,
    DC_SECTION_DIGEST, DC_SEQUENCE_IDENTIFIER, DC_START_ENCAPSULATION_BINARY,
    DC_TYPE_ANY, DC_TYPE_INTERSECTION, DC_TYPE_UNION,
};
use ctb_formats_dcdata::dc_char::DcCharExt;
use ctb_formats_dcdata::syntax::{
    CharTarget, DcRole, DcSyntaxRule, NumberSubtypeConstraint, Quantifier,
    SubtypeConstraint, SyntaxDiagnostic, SyntaxElement, SyntaxPattern,
    SyntaxRuleResolver, SyntaxTerm, default_syntax_resolver, parse_dc_syntax,
};
use ctb_formats_dctf::{
    decode_dctf_buf, decode_utf_8e_128_buf, encode_dctf_buf,
    encode_utf_8e_128_buf,
};
use sha2::{Digest, Sha256};

pub use crate::encapsulation::ChecksumSpec as BinaryChecksum;

use crate::{
    BinaryPayload, DCMM_HEADER_LEN, DCMM_MAGIC, DCMM_UUID, DcChar,
    DcMixedDecode, DcMstr, DcMstring, DcProjectionContext, DcStr, DcString,
    Integer, Natural, SharedValueContext,
};

mod arena;
mod eval;
mod policy;
mod resolver;
mod scan;

mod cursor;
mod pinning;
mod sibling_scan;

pub use arena::*;
pub use eval::*;
pub use pinning::{DcOptionalPinDescription, DcPinDescription};
pub use policy::*;
pub use resolver::*;
#[expect(
    unused_imports,
    reason = "Internal scanning helpers shared across navigator submodules"
)]
pub(super) use scan::*;

#[derive(Debug)]
pub(super) enum NavBackend<'a> {
    MemoryMstr(&'a DcMstr),
    MemoryText(&'a DcStr),
    SeekableFile {
        reader: BufReader<File>,
        reader_pos: Option<u64>,
        base_offset: u64,
        end_offset: u64,
        dcmm_version: crate::DcmmVersion,
    },
}

impl<'a> NavBackend<'a> {
    pub(super) const fn memory_bytes(&self) -> Option<&'a [u8]> {
        match self {
            Self::MemoryMstr(mstr) => Some(mstr.as_bytes()),
            Self::MemoryText(text) => Some(text.as_bytes()),
            Self::SeekableFile { .. } => None,
        }
    }
}

/// Generalized hierarchical navigator and seeker over `.dcmm` files, borrowed
/// [`DcMstr`] slices, or [`DcStr`] buffers.
///
/// Supports:
/// - Shallow sibling stepping at the current tree level ([`Self::next_sibling_stub`])
/// - Drilling into and out of container levels ([`Self::enter_frame`], [`Self::exit_frame`])
/// - Random-access seeking to bookmarked stubs or offsets ([`Self::seek_to_stub`], [`Self::seek_to_offset`])
/// - On-demand CST expansion into a reusable [`DcSyntaxArena`] ([`Self::expand_frame`])
/// - Direct typed projection of a frame stub ([`Self::decode_frame`])
pub(super) const MAX_NAV_CACHE_ENTRIES: usize = 65_536;

#[derive(Clone, Copy, Debug)]
pub(super) struct CachedBalancedContainer {
    pub(super) closer_start: u64,
    pub(super) after_closer: u64,
    pub(super) is_spliced: bool,
    pub(super) max_rel_depth: usize,
}

#[derive(Debug, Default)]
pub(super) struct NavScanCache {
    pub(super) resolver_addr: Option<usize>,
    pub(super) balanced_containers:
        std::collections::HashMap<u64, CachedBalancedContainer>,
    pub(super) validated_containers: std::collections::HashSet<(u64, u64)>,
    pub(super) validated_rule_spans:
        std::collections::HashMap<(u128, u64), (u64, bool)>,
    pub(super) spliced_spans:
        std::collections::HashMap<u64, (u64, Vec<DcChar>)>,
    pub(super) assignments_scanned_up_to: Option<u64>,
    pub(super) top_level_assignments: Vec<(u64, DcMstring, DcByteSpan)>,
    pub(super) diagnosed_pin_offsets: std::collections::HashSet<u64>,
    pub(super) diagnosed_unpinned_spans: std::collections::HashSet<u64>,
}

/// Provenance of the active System-block snapshot resolution policy for a
/// [`DcDocumentNavigator`] scope.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DcPinProvenance {
    /// Legacy document omitting `Dc 641`; resolved via the policy's fallback
    /// baseline snapshot (or bundled System graph `HEAD` when unspecified).
    UnpinnedLegacyFallback,
    /// Explicitly pinned via `Dc 641` in the current document or header scope.
    ExplicitPin,
    /// Inherited from an enclosing document scope's `Dc 641` pin.
    InheritedPin,
    /// Explicitly overridden by the caller via [`DcDocumentNavigator::set_pinned_resolver`].
    CallerOverride,
}

#[derive(Debug, Clone)]
pub(super) struct NavLevelState {
    pub(super) parent_span: DcByteSpan,
    pub(super) saved_cursor: u64,
    pub(super) opener_dc: DcChar,
    pub(super) closer_dc: Option<DcChar>,
    pub(super) saved_most_recent_node_id: Option<u128>,
    pub(super) saved_pinned_resolver:
        Option<Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>>,
    pub(super) saved_pin_provenance: DcPinProvenance,
    pub(super) propagates_pin_to_parent: bool,
}

#[derive(Debug, Clone, Copy)]
pub(super) struct HeaderPinCandidate {
    pub(super) tag_offset: u64,
    pub(super) arg_dc: Option<DcChar>,
    pub(super) arg_escaped: bool,
    pub(super) global_dc: Option<DcChar>,
    pub(super) global_escaped: bool,
    pub(super) unknown_clause_dc: Option<DcChar>,
    pub(super) malformed_reason: Option<&'static str>,
}

impl HeaderPinCandidate {
    pub(super) fn fast_bindable_system_node_id(self) -> Option<u128> {
        if self.malformed_reason.is_some()
            || self.arg_escaped
            || self.global_escaped
        {
            return None;
        }
        match (self.arg_dc, self.global_dc) {
            (Some(sys), Some(glob)) => {
                let s = sys.to_u128();
                let g = glob.to_u128();
                (s <= g
                    && (ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START
                        ..=ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_END)
                        .contains(&g))
                .then_some(s)
            }
            (Some(sys), None) => Some(sys.to_u128()),
            (None, Some(glob)) => {
                let g = glob.to_u128();
                (ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_START
                    ..=ctb_formats_dcdata::global_graph_layout::SYSTEM_REGION_END)
                    .contains(&g)
                    .then_some(g)
            }
            (None, None) => None,
        }
    }
}

impl NavScanCache {
    pub(super) fn ensure_resolver(
        &mut self,
        resolver: &dyn SyntaxRuleResolver,
    ) {
        let addr =
            std::ptr::from_ref::<dyn SyntaxRuleResolver>(resolver).addr();
        if self.resolver_addr != Some(addr) {
            self.resolver_addr = Some(addr);
            self.balanced_containers.clear();
            self.validated_containers.clear();
            self.validated_rule_spans.clear();
            self.spliced_spans.clear();
            self.assignments_scanned_up_to = None;
            self.top_level_assignments.clear();
        }
    }
}

#[derive(Debug)]
pub struct DcDocumentNavigator<'a> {
    pub(super) backend: NavBackend<'a>,
    pub(super) cursor: u64,
    pub(super) active_span: DcByteSpan,
    pub(super) level_stack: Vec<NavLevelState>,
    pub(super) diagnostics: Vec<SyntaxDiagnostic>,
    pub(super) spliced_buf: Vec<DcChar>,
    pub(super) spliced_head: usize,
    pub(super) spliced_end: usize,
    pub(super) scan_cache: NavScanCache,
    pub(super) document_most_recent_node_id: Option<u128>,
    pub(super) pinned_resolver:
        Option<Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>>,
    pub(super) pin_provenance: DcPinProvenance,
    pub(super) kernel_version: BootstrapKernelVersion,
    pub(super) root_pin_scan_fallback_id: Option<Option<u128>>,
    pub(super) root_header_pin_candidate: Option<HeaderPinCandidate>,
    pub(super) configured_policy: Option<DcProjectionPolicy>,
    pub(super) shared_wasm_quota: crate::converters::wasm::SharedWasmTaskQuota,
}

impl DcBinaryResolver for DcDocumentNavigator<'_> {
    fn materialize_binary<'a>(
        &mut self,
        payload: &BinaryPayloadRef<'a>,
    ) -> Result<Cow<'a, [u8]>> {
        match &mut self.backend {
            NavBackend::SeekableFile {
                reader, reader_pos, ..
            } => {
                *reader_pos = None;
                payload.materialize(Some(reader))
            }
            NavBackend::MemoryMstr(_) | NavBackend::MemoryText(_) => {
                payload.materialize_bytes()
            }
        }
    }
}

impl<'a> DcDocumentNavigator<'a> {
    /// Creates a navigator over an in-memory [`DcMstr`].
    #[must_use]
    pub fn from_mstr(mstr: &'a DcMstr) -> Self {
        Self::from_mstr_with_kernel_version(
            mstr,
            BootstrapKernelVersion::CURRENT,
        )
    }

    /// Creates a navigator over an in-memory [`DcMstr`], installing `kernel_version`
    /// before any leading header/pin inspection (`Dc 641`) or token decoding occurs.
    #[must_use]
    #[expect(
        clippy::expect_used,
        reason = "DCMM_HEADER_LEN and in-memory DcMstr byte lengths fit within u64 on all supported platforms"
    )]
    pub fn from_mstr_with_kernel_version(
        mstr: &'a DcMstr,
        kernel_version: BootstrapKernelVersion,
    ) -> Self {
        let start = u64::try_from(DCMM_HEADER_LEN)
            .expect("DCMM_HEADER_LEN fits in u64");
        let end =
            u64::try_from(mstr.len()).expect("DcMstr byte length fits in u64");
        let mut nav = Self {
            backend: NavBackend::MemoryMstr(mstr),
            cursor: start,
            active_span: DcByteSpan::new(start, end),
            level_stack: Vec::new(),
            diagnostics: Vec::new(),
            spliced_buf: Vec::new(),
            spliced_head: 0,
            spliced_end: 0,
            scan_cache: NavScanCache::default(),
            document_most_recent_node_id: None,
            pinned_resolver: None,
            pin_provenance: DcPinProvenance::UnpinnedLegacyFallback,
            kernel_version,
            root_pin_scan_fallback_id: None,
            root_header_pin_candidate: None,
            configured_policy: None,
            shared_wasm_quota:
                crate::converters::wasm::SharedWasmTaskQuota::new(
                    crate::DcWasmResourceLimits::default(),
                ),
        };
        nav.detect_leading_document_most_recent();
        nav
    }

    /// Validates an explicit bootstrap kernel version number (`1` for `V1`) and creates
    /// a navigator over `mstr` with that version active before any pin detection or token
    /// decoding runs.
    ///
    /// # Errors
    /// Returns an error immediately if `version` is not a supported bootstrap kernel version.
    pub fn try_from_mstr_with_kernel_version_number(
        mstr: &'a DcMstr,
        version: u32,
    ) -> Result<Self> {
        let selected = BootstrapKernelVersion::try_from_u32(version)?;
        Ok(Self::from_mstr_with_kernel_version(mstr, selected))
    }

    /// Creates a navigator over an in-memory [`DcMstr`] using `policy.kernel_version`
    /// and `policy.unpinned_fallback_most_recent_node_id` before any leading header/pin
    /// inspection (`Dc 641`) or token decoding occurs.
    #[must_use]
    #[expect(
        clippy::expect_used,
        reason = "DCMM_HEADER_LEN and in-memory DcMstr byte lengths fit within u64 on all supported platforms"
    )]
    pub fn from_mstr_with_policy(
        mstr: &'a DcMstr,
        policy: &DcProjectionPolicy,
    ) -> Self {
        let start = u64::try_from(DCMM_HEADER_LEN)
            .expect("DCMM_HEADER_LEN fits in u64");
        let end =
            u64::try_from(mstr.len()).expect("DcMstr byte length fits in u64");
        let mut nav = Self {
            backend: NavBackend::MemoryMstr(mstr),
            cursor: start,
            active_span: DcByteSpan::new(start, end),
            level_stack: Vec::new(),
            diagnostics: Vec::new(),
            spliced_buf: Vec::new(),
            spliced_head: 0,
            spliced_end: 0,
            scan_cache: NavScanCache::default(),
            document_most_recent_node_id: None,
            pinned_resolver: None,
            pin_provenance: DcPinProvenance::UnpinnedLegacyFallback,
            kernel_version: policy.kernel_version,
            root_pin_scan_fallback_id: None,
            root_header_pin_candidate: None,
            configured_policy: Some(policy.clone()),
            shared_wasm_quota:
                crate::converters::wasm::SharedWasmTaskQuota::new(
                    crate::DcWasmResourceLimits::default(),
                ),
        };
        nav.init_root_pin_with_policy(policy);
        nav
    }

    /// Creates a navigator over an in-memory [`DcStr`].
    #[must_use]
    pub fn from_dc_str(text: &'a DcStr) -> Self {
        Self::from_dc_str_with_kernel_version(
            text,
            BootstrapKernelVersion::CURRENT,
        )
    }

    /// Creates a navigator over an in-memory [`DcStr`], installing `kernel_version`
    /// before any leading header/pin inspection (`Dc 641`) or token decoding occurs.
    #[must_use]
    #[expect(
        clippy::expect_used,
        reason = "In-memory DcStr byte lengths fit within u64 on all supported platforms"
    )]
    pub fn from_dc_str_with_kernel_version(
        text: &'a DcStr,
        kernel_version: BootstrapKernelVersion,
    ) -> Self {
        let end =
            u64::try_from(text.len()).expect("DcStr byte length fits in u64");
        let mut nav = Self {
            backend: NavBackend::MemoryText(text),
            cursor: 0,
            active_span: DcByteSpan::new(0, end),
            level_stack: Vec::new(),
            diagnostics: Vec::new(),
            spliced_buf: Vec::new(),
            spliced_head: 0,
            spliced_end: 0,
            scan_cache: NavScanCache::default(),
            document_most_recent_node_id: None,
            pinned_resolver: None,
            pin_provenance: DcPinProvenance::UnpinnedLegacyFallback,
            kernel_version,
            root_pin_scan_fallback_id: None,
            root_header_pin_candidate: None,
            configured_policy: None,
            shared_wasm_quota:
                crate::converters::wasm::SharedWasmTaskQuota::new(
                    crate::DcWasmResourceLimits::default(),
                ),
        };
        nav.detect_leading_document_most_recent();
        nav
    }

    /// Validates an explicit bootstrap kernel version number (`1` for `V1`) and creates
    /// a navigator over `text` with that version active before any pin detection or token
    /// decoding runs.
    ///
    /// # Errors
    /// Returns an error immediately if `version` is not a supported bootstrap kernel version.
    pub fn try_from_dc_str_with_kernel_version_number(
        text: &'a DcStr,
        version: u32,
    ) -> Result<Self> {
        let selected = BootstrapKernelVersion::try_from_u32(version)?;
        Ok(Self::from_dc_str_with_kernel_version(text, selected))
    }

    /// Creates a navigator over an in-memory [`DcStr`] using `policy.kernel_version`
    /// and `policy.unpinned_fallback_most_recent_node_id` before any leading header/pin
    /// inspection (`Dc 641`) or token decoding occurs.
    #[must_use]
    #[expect(
        clippy::expect_used,
        reason = "In-memory DcStr byte lengths fit within u64 on all supported platforms"
    )]
    pub fn from_dc_str_with_policy(
        text: &'a DcStr,
        policy: &DcProjectionPolicy,
    ) -> Self {
        let end =
            u64::try_from(text.len()).expect("DcStr byte length fits in u64");
        let mut nav = Self {
            backend: NavBackend::MemoryText(text),
            cursor: 0,
            active_span: DcByteSpan::new(0, end),
            level_stack: Vec::new(),
            diagnostics: Vec::new(),
            spliced_buf: Vec::new(),
            spliced_head: 0,
            spliced_end: 0,
            scan_cache: NavScanCache::default(),
            document_most_recent_node_id: None,
            pinned_resolver: None,
            pin_provenance: DcPinProvenance::UnpinnedLegacyFallback,
            kernel_version: policy.kernel_version,
            root_pin_scan_fallback_id: None,
            root_header_pin_candidate: None,
            configured_policy: Some(policy.clone()),
            shared_wasm_quota:
                crate::converters::wasm::SharedWasmTaskQuota::new(
                    crate::DcWasmResourceLimits::default(),
                ),
        };
        nav.init_root_pin_with_policy(policy);
        nav
    }

    /// Returns the shared [`crate::converters::wasm::SharedWasmTaskQuota`] debited across
    /// WASM stream splices and helper evaluations on this navigator.
    #[must_use]
    pub const fn shared_wasm_task_quota(
        &self,
    ) -> &crate::converters::wasm::SharedWasmTaskQuota {
        &self.shared_wasm_quota
    }

    /// Replaces the shared [`crate::converters::wasm::SharedWasmTaskQuota`] used for
    /// WASM stream splices and helper evaluations on this navigator.
    pub fn set_shared_wasm_task_quota(
        &mut self,
        shared_quota: crate::converters::wasm::SharedWasmTaskQuota,
    ) {
        self.shared_wasm_quota = shared_quota;
    }

    /// Builder-style method attaching a shared [`crate::converters::wasm::SharedWasmTaskQuota`].
    #[must_use]
    pub fn with_shared_wasm_task_quota(
        mut self,
        shared_quota: crate::converters::wasm::SharedWasmTaskQuota,
    ) -> Self {
        self.shared_wasm_quota = shared_quota;
        self
    }

    pub(super) fn default_expression_evaluator(
        &self,
    ) -> SharedQuotaDcExpressionEvaluator {
        SharedQuotaDcExpressionEvaluator::with_shared_task_quota(
            self.shared_wasm_quota.clone(),
        )
    }

    /// Returns the active [`BootstrapKernelVersion`] governing physical codecs,
    /// `SeedGraphIndex` triple resolution, `.Semantic:Pattern` operators, and Dc-WASM lowering.
    #[must_use]
    pub const fn kernel_version(&self) -> BootstrapKernelVersion {
        self.kernel_version
    }

    /// Sets the [`BootstrapKernelVersion`] for this navigator before document interpretation.
    pub fn set_kernel_version(&mut self, version: BootstrapKernelVersion) {
        self.kernel_version = version;
    }

    /// Selects and validates an explicit bootstrap kernel version number (`1` for `V1`)
    /// during bootstrap before any document or graph interpretation that depends on it.
    ///
    /// # Errors
    /// Returns an error if `version` is not a supported bootstrap kernel version.
    pub fn select_bootstrap_kernel_version(
        &mut self,
        version: u32,
    ) -> Result<BootstrapKernelVersion> {
        let selected = BootstrapKernelVersion::try_from_u32(version)?;
        self.kernel_version = selected;
        Ok(selected)
    }

    /// Returns the System-block most recent node ID (`Dc 641` `"Global graph system block most recent node ID at time of document creation"`)
    /// active in the current scope, if any.
    #[must_use]
    pub const fn document_most_recent_node_id(&self) -> Option<u128> {
        self.document_most_recent_node_id
    }

    /// Returns the provenance of the current scope's System-block snapshot resolution policy.
    #[must_use]
    pub const fn pin_provenance(&self) -> DcPinProvenance {
        self.pin_provenance
    }

    /// Returns parse and validation diagnostics recorded on this navigator.
    #[must_use]
    pub fn diagnostics(&self) -> &[SyntaxDiagnostic] {
        &self.diagnostics
    }

    /// Returns the syntax rule resolver pinned for this document (via `Dc 641` or explicit override),
    /// or the process-wide [`default_syntax_resolver()`] when unpinned.
    #[must_use]
    pub fn effective_resolver(
        &self,
    ) -> Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver> {
        if let Some(ref pinned) = self.pinned_resolver {
            Arc::clone(pinned)
        } else {
            Arc::clone(default_syntax_resolver())
        }
    }

    /// Overrides the pinned syntax rule resolver for this navigator.
    pub fn set_pinned_resolver(
        &mut self,
        resolver: Option<Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>>,
    ) {
        self.pin_provenance = if resolver.is_some() {
            DcPinProvenance::CallerOverride
        } else {
            DcPinProvenance::UnpinnedLegacyFallback
        };
        self.pinned_resolver = resolver;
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
    use crate::DcMixedEncode;
    use ctb_formats_dcdata::syntax::{DatasetRuleResolver, parse_dc_syntax};

    #[crate::ctb_test]
    fn declared_list_length_is_shared_by_validation_and_arena() -> Result<()> {
        let mut document = DcMstring::new();
        document.push_char(DC_BEGIN_LIST);
        2_u32.encode_dc_mixed(&mut document)?;
        document.push_char(DC_TYPE_ANY);
        42_u32.encode_dc_mixed(&mut document)?;
        document.push_char(DC_END_LIST);
        ensure!(
            validate_dc_mixed_strict(&document).is_err(),
            "Standalone validation ignored the declared list length"
        );
        let mut nav = DcDocumentNavigator::from_mstr(&document);
        let mut arena = DcSyntaxArena::new();
        ensure!(
            nav.parse_document_into_arena(
                &mut arena,
                &DcProjectionPolicy::strict()
            )
            .is_err()
        );
        nav.seek_to_offset(nav.active_span().start)?;
        nav.parse_document_into_arena(
            &mut arena,
            &DcProjectionPolicy::forgiving(),
        )?;
        ensure!(!arena.diagnostics().is_empty());
        Ok(())
    }

    #[crate::ctb_test]
    fn forgiving_text_checksum_retains_payload() -> Result<()> {
        let mut text = DcString::new();
        text.push(DC_START_ENCAPSULATION_BINARY);
        text.push_dc_str(&crate::encapsulation::checksum_text(
            ctb_utilities::format_id::DC_SHA256,
            &ctb_formats_checksum::sha256(b"original"),
        )?);
        for short in
            ctb_formats_eite::dc::bytes_to_dc_encapsulated_raw(b"changed")?
        {
            text.push(DcChar::from_short(short));
        }
        text.push(DC_END_ENCAPSULATION_BINARY);
        for policy in [
            DcProjectionPolicy::strict(),
            DcProjectionPolicy::forgiving(),
        ] {
            let mut nav = DcDocumentNavigator::from_dc_str(&text);
            let mut arena = DcSyntaxArena::new();
            let result = nav.parse_node_into_arena(&mut arena, &policy);
            if policy.is_strict() {
                ensure!(result.is_err());
            } else {
                let root = result?;
                let DcSyntaxKind::Binary { payload, .. } =
                    &arena.node(root).context("Missing binary node")?.kind
                else {
                    bail!("Expected binary payload");
                };
                ensure!(payload.materialize_bytes()?.as_ref() == b"changed");
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn grammar_policy_agrees_across_backends_and_preserves_scope() -> Result<()>
    {
        use std::io::Write;

        let strict = DcProjectionPolicy::strict();
        let forgiving = DcProjectionPolicy::forgiving();
        let mut wrong_fourcc = DcMstring::new();
        wrong_fourcc.push_char(DcChar::from_short(403));
        "too long".encode_dc_mixed(&mut wrong_fourcc)?;
        let mut cases = vec![wrong_fourcc];
        for tokens in [
            vec![DC_BEGIN_LIST, DC_END_LIST],
            vec![DC_BEGIN_KV_MAP, DC_END_KV_MAP],
            vec![DC_BEGIN_TYPE_DEF, DC_END_TYPE_DEF],
            vec![DC_BEGIN_FORMAT_REPRESENTATION, DC_END_FORMAT_REPRESENTATION],
            vec![DC_OPTIONAL_PRESENT],
            vec![DcChar::from_short(403)],
            vec![
                DC_BEGIN_LIST,
                DC_TYPE_ANY,
                DC_LIST_ELEMENT_SEPARATOR,
                DC_END_LIST,
            ],
        ] {
            let mut document = DcMstring::new();
            for token in tokens {
                document.push_char(token);
            }
            cases.push(document);
        }
        for document in cases {
            let text = document.to_dc_string()?;
            let mut file = tempfile::tempfile()?;
            file.write_all(document.as_bytes())?;
            for mut nav in [
                DcDocumentNavigator::from_mstr(&document),
                DcDocumentNavigator::from_dc_str(&text),
                DcDocumentNavigator::from_dcmm_file(file, 0)?,
            ] {
                ensure!(nav.validate_document(&strict).is_err());
                let mut arena = DcSyntaxArena::new();
                ensure!(
                    nav.parse_document_into_arena(&mut arena, &strict).is_err()
                );
                nav.seek_to_offset(nav.active_span().start)?;
                nav.parse_document_into_arena(&mut arena, &forgiving)?;
                ensure!(
                    !arena.diagnostics().is_empty(),
                    "Missing grammar diagnostic"
                );
            }
        }
        let mut document = DcMstring::new();
        document.push_char(DcChar::from_short(317));
        document.push_char(DcChar::from_short(401));
        document.push_char(DcChar::from_short(403));
        7_u32.encode_dc_mixed(&mut document)?;
        document.push_char(DcChar::from_short(402));
        document.push_char(DcChar::from_short(327));
        42_u32.encode_dc_mixed(&mut document)?;
        document.push_char(DcChar::from_short(318));
        let mut nav = DcDocumentNavigator::from_mstr(&document);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &forgiving)?;
        let root = *arena.roots().first().context("Missing file root")?;
        let children =
            arena.node(root).context("Missing file node")?.children();
        ensure!(children.len() == 2, "Malformed child leaked into parent");
        ensure!(
            matches!(arena.node(children[0]).context("Missing Finder node")?.kind, DcSyntaxKind::Container { opener, .. } if opener == DcChar::from_short(401))
        );
        ensure!(
            matches!(arena.node(children[1]).context("Missing inode node")?.kind, DcSyntaxKind::Tagged { tag, .. } if tag == DcChar::from_short(327))
        );
        ensure!(!arena.diagnostics().is_empty());
        Ok(())
    }

    #[crate::ctb_test]
    fn file_binary_integrity_rejects_corrupt_sha256() -> Result<()> {
        use std::io::Write;

        let mut document = DcMstring::new();
        document.push_binary(b"changed");
        let mut bytes = document.as_bytes().to_vec();
        let type_offset = DCMM_HEADER_LEN
            .checked_add(crate::dc_mixed::DC_203_BYTES.len())
            .context("Type offset overflow")?;
        *bytes.get_mut(type_offset).context("Missing binary type")? =
            crate::dc_mixed::TYPE_BINARY_SHA256;
        let digest_offset = type_offset
            .checked_add(17)
            .context("Digest offset overflow")?;
        bytes.splice(
            digest_offset..digest_offset,
            ctb_formats_checksum::sha256(b"original"),
        );
        let mut file = tempfile::tempfile()?;
        file.write_all(&bytes)?;
        let mut nav = DcDocumentNavigator::from_dcmm_file(file, 0)?;
        let mut arena = DcSyntaxArena::default();
        let result = nav.parse_document_into_arena(
            &mut arena,
            &DcProjectionPolicy::strict(),
        );
        ensure!(
            result.is_err(),
            "Strict file parsing accepted a corrupt SHA256 payload"
        );
        Ok(())
    }

    fn file_binary_document(
        payload: &[u8],
        algorithm: SupportedHashFormat,
        metadata_encoding: bool,
    ) -> Result<Vec<u8>> {
        let mut bytes = DcMstring::new().as_bytes().to_vec();
        bytes.extend_from_slice(&crate::dc_mixed::DC_203_BYTES);
        bytes.push(if metadata_encoding {
            crate::dc_mixed::TYPE_BINARY_METADATA
        } else {
            crate::dc_mixed::TYPE_BINARY_SHA256
        });
        bytes.extend_from_slice(&u128::try_from(payload.len())?.to_be_bytes());
        let digest = ctb_formats_checksum::hash(payload, algorithm);
        if metadata_encoding {
            let metadata = crate::encapsulation::checksum_text(
                algorithm
                    .to_format_id()
                    .dc_char()
                    .context("Missing checksum format")?,
                &digest,
            )?;
            bytes.extend_from_slice(
                &u128::try_from(metadata.len())?.to_be_bytes(),
            );
            bytes.extend_from_slice(metadata.as_bytes());
        } else {
            bytes.extend_from_slice(&digest);
        }
        bytes.extend_from_slice(payload);
        Ok(bytes)
    }

    fn binary_file_navigator(
        bytes: &[u8],
        base_offset: u64,
    ) -> Result<DcDocumentNavigator<'static>> {
        use std::io::Write;

        let mut file = tempfile::tempfile()?;
        file.write_all(&vec![0; usize::try_from(base_offset)?])?;
        file.write_all(bytes)?;
        DcDocumentNavigator::from_dcmm_file(file, base_offset)
    }

    #[crate::ctb_test]
    fn unsupported_checksum_preserves_payload_across_backends() -> Result<()> {
        let metadata = crate::encapsulation::checksum_text(
            FormatId::Md5.dc_char().context("Missing MD5 type")?,
            &[0_u8; 16],
        )?;
        for length in [
            0,
            7,
            usize::try_from(INLINE_BINARY_THRESHOLD)?.saturating_add(1),
        ] {
            let payload = vec![0x5a_u8; length];
            let mut bytes = DcMstring::new().into_bytes();
            bytes.extend_from_slice(&crate::dc_mixed::DC_203_BYTES);
            bytes.push(crate::dc_mixed::TYPE_BINARY_METADATA);
            bytes.extend_from_slice(
                &u128::try_from(payload.len())?.to_be_bytes(),
            );
            bytes.extend_from_slice(
                &u128::try_from(metadata.len())?.to_be_bytes(),
            );
            bytes.extend_from_slice(metadata.as_bytes());
            bytes.extend_from_slice(&payload);
            ensure!(DcMstr::from_bytes(&bytes).is_err());
            let mut text = DcString::new();
            text.push(DC_START_ENCAPSULATION_BINARY);
            text.push_dc_str(&metadata);
            for short in
                ctb_formats_eite::dc::bytes_to_dc_encapsulated_raw(&payload)?
            {
                text.push(DcChar::from_short(short));
            }
            text.push(DC_END_ENCAPSULATION_BINARY);
            for action in [
                DiagnosticAction::Error,
                DiagnosticAction::Warn,
                DiagnosticAction::Log,
                DiagnosticAction::Ignore,
            ] {
                let policy = DcProjectionPolicy {
                    syntax_error: action,
                    ..DcProjectionPolicy::strict()
                };
                let truncated = bytes
                    .get(..bytes.len().saturating_sub(1))
                    .context("Missing truncated fixture")?;
                ensure!(
                    DcDocumentNavigator::parse_document_arena(
                        truncated,
                        &mut DcSyntaxArena::new(),
                        &policy
                    )
                    .is_err(),
                    "Unsupported checksum recovery accepted a truncated payload"
                );
                if action != DiagnosticAction::Error {
                    let source =
                        DcMstr::from_bytes_with_policy(&bytes, &policy)?;
                    let inspection = source
                        .inspect_with_policy::<crate::LazyBinaryPayload>(
                            &policy,
                        );
                    let restored = inspection.value().context(
                        "Inspection lost unsupported-checksum payload",
                    )?;
                    ensure!(
                        restored.0.materialize_bytes()?.as_ref() == payload
                    );
                }
                for source in [text.as_bytes(), bytes.as_slice()] {
                    let mut arena = DcSyntaxArena::new();
                    let result = DcDocumentNavigator::parse_document_arena(
                        source, &mut arena, &policy,
                    );
                    if action == DiagnosticAction::Error {
                        ensure!(result.is_err());
                    } else {
                        result?;
                        let root = *arena
                            .roots()
                            .first()
                            .context("Missing binary root")?;
                        let DcSyntaxKind::Binary {
                            payload: restored, ..
                        } = &arena
                            .node(root)
                            .context("Missing binary node")?
                            .kind
                        else {
                            bail!("Expected binary payload");
                        };
                        ensure!(
                            restored.materialize_bytes()?.as_ref() == payload
                        );
                    }
                }
                let mut navigator = binary_file_navigator(&bytes, 8)?;
                let mut arena = DcSyntaxArena::new();
                let result =
                    navigator.parse_document_into_arena(&mut arena, &policy);
                if action == DiagnosticAction::Error {
                    ensure!(result.is_err());
                } else {
                    result?;
                    let root = *arena
                        .roots()
                        .first()
                        .context("Missing binary root")?;
                    let DcSyntaxKind::Binary {
                        payload: restored, ..
                    } = &arena.node(root).context("Missing binary node")?.kind
                    else {
                        bail!("Expected binary payload");
                    };
                    match restored {
                        BinaryPayloadRef::FileSpan {
                            file_offset,
                            len,
                            checksum,
                            ..
                        } => {
                            ensure!(checksum.is_none());
                            ensure!(
                                navigator
                                    .read_span_bytes(DcByteSpan::new(
                                        *file_offset,
                                        file_offset
                                            .checked_add(*len)
                                            .context("Payload span overflow")?
                                    ))?
                                    .as_ref()
                                    == payload
                            );
                        }
                        _ => ensure!(
                            restored.materialize_bytes()?.as_ref() == payload
                        ),
                    }
                }
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn unsupported_section_checksum_remains_unverified() -> Result<()> {
        let mut document = DcMstring::new();
        document.push_char(DC_BEGIN_CHECKSUMMED_SECTION);
        document.push_char(DC_BEGIN_IDENTIFIER);
        document.push_str("member");
        document.push_char(DC_END_IDENTIFIER);
        document.push_char(ctb_formats_dcdata::dc::DC_END_CHECKSUMMED_SECTION);
        document.push_char(DC_SECTION_DIGEST);
        document.push_checksum(
            FormatId::Md5.dc_char().context("Missing MD5 type")?,
            &[0_u8; 16],
        )?;
        let text = document.to_dc_string()?;
        for action in [
            DiagnosticAction::Error,
            DiagnosticAction::Warn,
            DiagnosticAction::Log,
            DiagnosticAction::Ignore,
        ] {
            let policy = DcProjectionPolicy {
                syntax_error: action,
                ..DcProjectionPolicy::strict()
            };
            for mut navigator in [
                DcDocumentNavigator::from_mstr(&document),
                DcDocumentNavigator::from_dc_str(&text),
                binary_file_navigator(document.as_bytes(), 8)?,
            ] {
                let result = navigator.next_sibling_stub(&policy);
                if action == DiagnosticAction::Error {
                    ensure!(result.is_err());
                } else {
                    let stub =
                        result?.context("Missing checksummed section")?;
                    ensure!(matches!(
                        stub.header_info,
                        DcFrameHeaderInfo::ChecksummedSection {
                            digest_valid: false,
                            ..
                        }
                    ));
                    ensure!(navigator.diagnostics.iter().any(|diagnostic| {
                        diagnostic.message.contains("unsupported")
                    }));
                    navigator.enter_frame(&stub)?;
                    ensure!(
                        navigator.next_sibling_stub(&policy)?.is_some(),
                        "Lost section contents"
                    );
                }
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn nested_metadata_checksum_policy() -> Result<()> {
        let payload = b"payload";
        let mut digest_metadata = DcString::new();
        digest_metadata.push(ctb_utilities::format_id::DC_SHA256);
        digest_metadata.push_dc_str(&crate::encapsulation::checksum_text(
            ctb_utilities::format_id::DC_SHA256,
            &[0; 32],
        )?);
        let mut metadata = DcString::new();
        crate::encapsulation::write_text(
            &mut metadata,
            &ctb_formats_checksum::sha256(payload),
            &digest_metadata,
        )?;
        let mut bytes = DcMstring::new().as_bytes().to_vec();
        bytes.extend_from_slice(&crate::dc_mixed::DC_203_BYTES);
        bytes.push(crate::dc_mixed::TYPE_BINARY_METADATA);
        bytes.extend_from_slice(&u128::try_from(payload.len())?.to_be_bytes());
        bytes.extend_from_slice(&u128::try_from(metadata.len())?.to_be_bytes());
        bytes.extend_from_slice(metadata.as_bytes());
        bytes.extend_from_slice(payload);
        for policy in [
            DcProjectionPolicy::strict(),
            DcProjectionPolicy::forgiving(),
        ] {
            let mut nav = binary_file_navigator(&bytes, 8)?;
            let result = nav.next_sibling_stub(&policy);
            ensure!(
                result.is_err() == policy.is_strict(),
                "Nested checksum ignored caller policy: {result:?}"
            );
            if !policy.is_strict() {
                let stub = result?.context("Missing binary")?;
                let mut arena = DcSyntaxArena::new();
                nav.expand_frame(&stub, &mut arena, &policy)?;
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn assignment_rhs_uses_database_value_grammar() -> Result<()> {
        let mut source = DcString::new();
        source.push(DC_BEGIN_IDENTIFIER);
        source.push_str("a");
        source.push(DC_END_IDENTIFIER);
        source.push(DC_ASSIGN);
        source.push_str("A");
        let mut nav = DcDocumentNavigator::from_dc_str(&source);
        ensure!(
            nav.next_sibling_stub(&DcProjectionPolicy::strict())
                .is_err(),
            "Assignment accepted bare Unicode RHS"
        );
        let mut nav = DcDocumentNavigator::from_dc_str(&source);
        let stub = nav
            .next_sibling_stub(&DcProjectionPolicy::forgiving())?
            .context("Missing assignment")?;
        ensure!(
            stub.outer_span.end == u64::try_from(source.len())?,
            "Forgiving assignment lost containment"
        );
        ensure!(!nav.diagnostics.is_empty(), "Missing assignment diagnostic");
        ensure!(
            nav.next_sibling_stub(&DcProjectionPolicy::forgiving())?
                .is_none(),
            "Assignment made no progress"
        );
        let mut deep = DcString::new();
        deep.push(DC_BEGIN_IDENTIFIER);
        deep.push_str("a");
        deep.push(DC_END_IDENTIFIER);
        deep.push(DC_ASSIGN);
        for _ in 0..500 {
            deep.push(DC_OPTIONAL_PRESENT);
        }
        deep.push(DC_OPTIONAL_ABSENT);
        let policy = DcProjectionPolicy::strict()
            .with_max_depth(600, DiagnosticAction::Error);
        let mut nav = DcDocumentNavigator::from_dc_str(&deep);
        nav.validate_document(&policy)?;
        let mut nav = DcDocumentNavigator::from_dc_str(&deep);
        let mut arena = DcSyntaxArena::new();
        nav.parse_document_into_arena(&mut arena, &policy)?;
        Ok(())
    }

    #[crate::ctb_test]
    fn assignment_chain_small_stack_subprocess() -> Result<()> {
        const CHILD: &str = "CTB_ASSIGNMENT_STACK_CHILD";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe()?)
                .args([
                    "--exact",
                    "navigator::tests::assignment_chain_small_stack_subprocess",
                    "--nocapture",
                ])
                .env(CHILD, "1")
                .output()?;
            ensure!(
                output.status.success(),
                "Assignment subprocess failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return Ok(());
        }

        std::thread::Builder::new()
            .stack_size(512 * 1024)
            .spawn(|| -> Result<()> {
                let mut source = DcString::new();
                for _ in 0..256 {
                    source.push(DC_BEGIN_IDENTIFIER);
                    source.push_str("a");
                    source.push(DC_END_IDENTIFIER);
                    source.push(DC_ASSIGN);
                }
                source.push(DC_OPTIONAL_ABSENT);
                let policy = DcProjectionPolicy::forgiving_quiet()
                    .with_max_depth(512, DiagnosticAction::Ignore);
                let mut nav = DcDocumentNavigator::from_dc_str(&source);
                let stub =
                    nav.next_sibling_stub(&policy)?.context("Missing chain")?;
                ensure!(
                    stub.outer_span.end == u64::try_from(source.len())?,
                    "Chain truncated"
                );
                ensure!(
                    !nav.diagnostics.is_empty(),
                    "Missing chain diagnostic"
                );
                let mut nav = DcDocumentNavigator::from_dc_str(&source);
                ensure!(
                    nav.next_sibling_stub(&DcProjectionPolicy::strict())
                        .is_err(),
                    "Invalid chain accepted"
                );
                Ok(())
            })?
            .join()
            .map_err(|_| anyhow::anyhow!("Assignment worker panicked"))?
    }

    #[crate::ctb_test]
    fn file_binary_integrity_shallow_large_span_stays_lazy() -> Result<()> {
        use std::io::Write;

        let check_lazy_binary_span = |payload_len: u64,
                                      force_logical_len: bool|
         -> Result<()> {
            let mut header = DcMstring::new().as_bytes().to_vec();
            header.extend_from_slice(&crate::dc_mixed::DC_203_BYTES);
            header.push(crate::dc_mixed::TYPE_BINARY_SHA256);
            header.extend_from_slice(&u128::from(payload_len).to_be_bytes());
            header.extend_from_slice(&[0; 32]);
            let payload_start = u64::try_from(header.len())?;
            let end = payload_start
                .checked_add(payload_len)
                .context("File length overflow")?;
            let mut file = tempfile::tempfile()?;
            ctb_utilities::files::try_set_sparse(&file)?;
            file.write_all(&header)?;
            let mut nav = if force_logical_len {
                let mut nav = DcDocumentNavigator::from_dcmm_file(file, 0)?;
                if let NavBackend::SeekableFile { end_offset, .. } =
                    &mut nav.backend
                {
                    *end_offset = end;
                }
                nav.active_span.end = end;
                nav
            } else {
                file.set_len(end)?;
                DcDocumentNavigator::from_dcmm_file(file, 0)?
            };
            let stub = nav
                .next_sibling_stub(&DcProjectionPolicy::strict())?
                .context("Missing binary span")?;
            let DcFrameHeaderInfo::Binary {
                payload_span,
                checksum,
                ..
            } = stub.header_info
            else {
                bail!("Expected binary header");
            };
            ensure!(
                payload_span == Some(DcByteSpan::new(payload_start, end)),
                "Incorrect large span"
            );
            ensure!(checksum.is_some(), "Shallow scan discarded checksum");
            ensure!(nav.position() == end, "Shallow scan did not skip payload");
            Ok(())
        };

        let supports_sparse_holes = {
            let probe_file = tempfile::tempfile()?;
            ctb_utilities::files::try_set_sparse(&probe_file)?;
            let probe_len = 1_048_576_u64;
            probe_file.set_len(probe_len)?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let allocated_bytes =
                    probe_file.metadata()?.blocks().saturating_mul(512);
                allocated_bytes < 262_144
            }
            #[cfg(not(unix))]
            {
                true
            }
        };

        let large_payload_len = 8_589_934_592_u64;
        if supports_sparse_holes {
            check_lazy_binary_span(large_payload_len, false)?;
        } else {
            // Filesystems without sparse holes (such as HFS+) zero-fill physical
            // blocks on `set_len`; verify real on-disk lazy non-hashing on 1 MiB
            // (> INLINE_BINARY_THRESHOLD) and 64-bit > u32::MAX span bounds logically.
            check_lazy_binary_span(1_048_576_u64, false)?;
            check_lazy_binary_span(large_payload_len, true)?;
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn file_binary_integrity_policy_and_lazy_payloads() -> Result<()> {
        for size in [0, 4095, 4096, 4097, 131073] {
            let payload = vec![42; size];
            for (metadata_encoding, algorithm) in [
                (false, SupportedHashFormat::Sha256),
                (true, SupportedHashFormat::Sha256),
                (true, SupportedHashFormat::XxHash64),
            ] {
                for corrupt in [false, true] {
                    let mut bytes = file_binary_document(
                        &payload,
                        algorithm,
                        metadata_encoding,
                    )?;
                    if corrupt {
                        if let Some(last) =
                            bytes.last_mut().filter(|_| !payload.is_empty())
                        {
                            *last ^= 1;
                        } else {
                            continue;
                        }
                    }
                    for policy in [
                        DcProjectionPolicy::strict(),
                        DcProjectionPolicy::forgiving(),
                    ] {
                        let mut nav = binary_file_navigator(&bytes, 8)?;
                        let stub = nav
                            .next_sibling_stub(&policy)?
                            .context("Missing binary stub")?;
                        let saved_cursor = nav.position();
                        let mut arena = DcSyntaxArena::new();
                        let result =
                            nav.expand_frame(&stub, &mut arena, &policy);
                        ensure!(
                            nav.position() == saved_cursor,
                            "Expansion changed navigator cursor"
                        );
                        if corrupt && policy.is_strict() {
                            ensure!(
                                result.is_err(),
                                "Strict expansion accepted corruption"
                            );
                            nav.seek_to_stub(&stub)?;
                            ensure!(
                                nav.validate_document_strict().is_err(),
                                "Strict validation accepted corruption"
                            );
                            continue;
                        }
                        let root = result?;
                        let DcSyntaxKind::Binary {
                            payload: binary, ..
                        } = &arena
                            .get(root)
                            .context("Missing binary node")?
                            .kind
                        else {
                            bail!("Expected binary node");
                        };
                        ensure!(
                            matches!(binary, BinaryPayloadRef::FileSpan { .. })
                                == (size > 4096),
                            "Wrong eager/lazy payload boundary"
                        );
                        let before_read = match &mut nav.backend {
                            NavBackend::SeekableFile { reader, .. } => {
                                reader.stream_position()?
                            }
                            _ => bail!("Expected file backend"),
                        };
                        let materialized = nav.materialize_binary(binary)?;
                        ensure!(
                            materialized.len() == size,
                            "Payload length changed"
                        );
                        if !corrupt {
                            ensure!(
                                materialized.as_ref() == payload,
                                "Payload bytes changed"
                            );
                        }
                        if matches!(binary, BinaryPayloadRef::FileSpan { .. }) {
                            let NavBackend::SeekableFile { reader, .. } =
                                &mut nav.backend
                            else {
                                bail!("Expected file backend");
                            };
                            ensure!(
                                reader.stream_position()? == before_read,
                                "Materialization changed source cursor"
                            );
                        }
                        if !corrupt {
                            nav.seek_to_stub(&stub)?;
                            nav.validate_document_strict()?;
                        }
                    }
                }
            }
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn file_binary_integrity_deferred_reads_and_errors_restore_cursor()
    -> Result<()> {
        use std::io::Write;

        let payload = vec![42; 4097];
        let bytes =
            file_binary_document(&payload, SupportedHashFormat::Sha256, false)?;
        for policy in [
            DcProjectionPolicy::strict(),
            DcProjectionPolicy::forgiving(),
        ] {
            let mut nav = binary_file_navigator(&bytes, 8)?;
            let mut arena = DcSyntaxArena::new();
            let root = nav.parse_node_into_arena(&mut arena, &policy)?;
            let DcSyntaxKind::Binary {
                payload: binary, ..
            } = &arena.get(root).context("Missing binary node")?.kind
            else {
                bail!("Expected binary node");
            };
            let BinaryPayloadRef::FileSpan { file_offset, .. } = binary else {
                bail!("Expected deferred payload");
            };
            let NavBackend::SeekableFile { reader, .. } = &mut nav.backend
            else {
                bail!("Expected file backend");
            };
            let saved = reader.stream_position()?;
            let mut writer = reader.get_ref().try_clone()?;
            writer.seek(SeekFrom::Start(*file_offset))?;
            writer.write_all(&[43])?;
            reader.seek(SeekFrom::Start(saved))?;
            let result = nav.materialize_binary(binary);
            ensure!(
                result.is_err() == policy.is_strict(),
                "Deferred checksum policy ignored"
            );
            let NavBackend::SeekableFile { reader, .. } = &mut nav.backend
            else {
                bail!("Expected file backend");
            };
            ensure!(
                reader.stream_position()? == saved,
                "Checksum error changed source cursor"
            );
            writer.set_len(
                file_offset
                    .checked_add(1)
                    .context("Truncation offset overflow")?,
            )?;
            reader.seek(SeekFrom::Start(saved))?;
            ensure!(
                nav.materialize_binary(binary).is_err(),
                "Truncation was demoted to a warning"
            );
            let NavBackend::SeekableFile { reader, .. } = &mut nav.backend
            else {
                bail!("Expected file backend");
            };
            ensure!(
                reader.stream_position()? == saved,
                "Read error changed source cursor"
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn file_binary_integrity_metadata_bounds_before_allocation() -> Result<()> {
        for (metadata_len, data_len) in [
            (u128::MAX, 0),
            (u128::from(u64::MAX), 0),
            (u128::try_from(usize::MAX)?, 0),
            (1, u128::from(u64::MAX)),
            (1, 1),
            (0, 1),
        ] {
            let mut bytes = DcMstring::new().as_bytes().to_vec();
            bytes.extend_from_slice(&crate::dc_mixed::DC_203_BYTES);
            bytes.push(crate::dc_mixed::TYPE_BINARY_METADATA);
            bytes.extend_from_slice(&data_len.to_be_bytes());
            bytes.extend_from_slice(&metadata_len.to_be_bytes());
            for policy in [
                DcProjectionPolicy::strict(),
                DcProjectionPolicy::forgiving(),
            ] {
                let mut nav = binary_file_navigator(&bytes, 0)?;
                ensure!(
                    nav.next_sibling_stub(&policy).is_err(),
                    "Forged lengths accepted"
                );
            }
        }
        let bytes =
            file_binary_document(&[42; 8], SupportedHashFormat::Sha256, true)?;
        let mut nav = binary_file_navigator(&bytes, 0)?;
        let stub = nav
            .next_sibling_stub(&DcProjectionPolicy::strict())?
            .context("Missing binary")?;
        let DcFrameHeaderInfo::Binary {
            payload_span: Some(payload_span),
            ..
        } = stub.header_info
        else {
            bail!("Missing binary span");
        };
        let metadata_start = u64::try_from(DCMM_HEADER_LEN)?
            .checked_add(u64::try_from(crate::dc_mixed::DC_203_BYTES.len())?)
            .and_then(|offset| offset.checked_add(33))
            .context("Metadata offset overflow")?;
        let metadata_len = payload_span
            .start
            .checked_sub(metadata_start)
            .context("Invalid metadata span")?;
        for policy in [
            DcProjectionPolicy::strict(),
            DcProjectionPolicy::forgiving(),
        ] {
            let mut nav = binary_file_navigator(&bytes, 0)?;
            let error = nav
                .next_sibling_stub(
                    &policy.clone().with_max_binary_metadata_bytes(
                        metadata_len
                            .checked_sub(1)
                            .context("Empty metadata")?,
                    ),
                )
                .expect_err("Caller metadata limit ignored");
            ensure!(
                error.to_string().contains("resource limit"),
                "Unexpected metadata limit error: {error}"
            );
            let mut nav = binary_file_navigator(&bytes, 0)?;
            ensure!(
                nav.next_sibling_stub(
                    &policy.with_max_binary_metadata_bytes(metadata_len)
                )?
                .is_some(),
                "Exact metadata budget rejected"
            );
        }
        let mut nav = binary_file_navigator(&bytes, 0)?;
        nav.active_span.end = nav
            .active_span
            .end
            .checked_sub(1)
            .context("Invalid test span")?;
        ensure!(
            nav.next_sibling_stub(&DcProjectionPolicy::forgiving())
                .is_err(),
            "Payload escaped active span"
        );

        let mut header = DcMstring::new().as_bytes().to_vec();
        header.extend_from_slice(&crate::dc_mixed::DC_203_BYTES);
        header.push(crate::dc_mixed::TYPE_BINARY_METADATA);
        header.extend_from_slice(&0_u128.to_be_bytes());
        let metadata_len = MAX_BINARY_METADATA_BYTES
            .checked_add(1)
            .context("Metadata limit overflow")?;
        header.extend_from_slice(&u128::from(metadata_len).to_be_bytes());
        let mut nav = binary_file_navigator(&header, 0)?;
        let file_len = u64::try_from(header.len())?
            .checked_add(metadata_len)
            .context("File length overflow")?;
        let NavBackend::SeekableFile {
            reader, end_offset, ..
        } = &mut nav.backend
        else {
            bail!("Expected file backend");
        };
        reader.get_ref().set_len(file_len)?;
        *end_offset = file_len;
        nav.active_span.end = file_len;
        let error = nav
            .next_sibling_stub(&DcProjectionPolicy::forgiving())
            .expect_err("Oversized metadata accepted");
        ensure!(
            error.to_string().contains("resource limit"),
            "Missing explicit resource limit error: {error}"
        );
        Ok(())
    }
}
