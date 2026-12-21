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

//! [`SystemSupervisorAdmission`] kernel/workspace quota admission, pin scanning, and graph compiler entrypoints.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

impl SystemSupervisorAdmission {
    /// Canonical unpinned 1-Short-Dc bootstrap entry for the standalone Dc document execution
    /// kernel (`Dc 1936` `"Dc document execution kernel"`).
    pub const EXECUTION_KERNEL_ENTRY_DC: DcChar =
        dc::DC_DC_DOCUMENT_EXECUTION_KERNEL;

    /// Canonical unpinned 1-Short-Dc bootstrap entry for the full Collective Toolbox workspace
    /// supervisor (`Dc 1937` `"Collective Toolbox Workspace"`).
    pub const WORKSPACE_SUPERVISOR_ENTRY_DC: DcChar =
        dc::DC_COLLECTIVE_TOOLBOX_WORKSPACE;

    /// Resolves and authenticates the standalone execution kernel (`Dc 1936`
    /// `"Dc document execution kernel"`) from the application-bundled System graph
    /// (`SeedGraphIndex::shared()`), validates `user_limits` through the supervisor Dc-WASM
    /// definition, and clamps emergency host `watchdog` bounds.
    ///
    /// # Errors
    /// Returns an error if loading the bundled System graph fails or `user_limits` is rejected.
    pub fn admit_execution_kernel(
        user_limits: DcWasmResourceLimits,
        watchdog: DcWasmWatchdogLimits,
    ) -> Result<Self> {
        let seed_graph = SeedGraphIndex::shared()?;
        let entry = DcShorthand::from_global_id(
            Self::EXECUTION_KERNEL_ENTRY_DC.to_u128(),
        );
        Self::admit_from_bootstrap_tokens(
            seed_graph,
            &[entry],
            user_limits,
            watchdog,
        )
    }

    /// Resolves and authenticates the standalone execution kernel (`Dc 1936`
    /// `"Dc document execution kernel"`) from the application-bundled System graph with default
    /// resource and watchdog limits.
    ///
    /// # Errors
    /// Returns an error if loading or authenticating the bundled System supervisor fails.
    pub fn admit_execution_kernel_default() -> Result<Self> {
        Self::admit_execution_kernel(
            DcWasmResourceLimits::default(),
            DcWasmWatchdogLimits::default(),
        )
    }

    /// Resolves and validates a graph-backed user quota configuration node (`user_config_node_id`)
    /// through the standalone execution kernel (`Dc 1936` `"Dc document execution kernel"`).
    ///
    /// # Errors
    /// Returns an error if the supervisor or configuration node cannot be resolved or validated.
    pub fn admit_execution_kernel_from_graph_config(
        seed_graph: &SeedGraphIndex,
        user_config_node_id: u128,
        watchdog: DcWasmWatchdogLimits,
    ) -> Result<Self> {
        let entry = DcShorthand::from_global_id(
            Self::EXECUTION_KERNEL_ENTRY_DC.to_u128(),
        );
        Self::admit_from_graph_config_node(
            seed_graph,
            &[entry],
            user_config_node_id,
            watchdog,
        )
    }

    /// Resolves and authenticates the full workspace supervisor (`Dc 1937`
    /// `"Collective Toolbox Workspace"`) from the application-bundled System graph
    /// (`SeedGraphIndex::shared()`), validates `user_limits` through the supervisor Dc-WASM
    /// definition, and clamps emergency host `watchdog` bounds.
    ///
    /// # Errors
    /// Returns an error if loading the bundled System graph fails or `user_limits` is rejected.
    pub fn admit_workspace_supervisor(
        user_limits: DcWasmResourceLimits,
        watchdog: DcWasmWatchdogLimits,
    ) -> Result<Self> {
        let seed_graph = SeedGraphIndex::shared()?;
        let entry = DcShorthand::from_global_id(
            Self::WORKSPACE_SUPERVISOR_ENTRY_DC.to_u128(),
        );
        Self::admit_from_bootstrap_tokens(
            seed_graph,
            &[entry],
            user_limits,
            watchdog,
        )
    }

    /// Resolves and authenticates the full workspace supervisor (`Dc 1937`
    /// `"Collective Toolbox Workspace"`) from the application-bundled System graph with default
    /// resource and watchdog limits.
    ///
    /// # Errors
    /// Returns an error if loading or authenticating the bundled System supervisor fails.
    pub fn admit_workspace_supervisor_default() -> Result<Self> {
        Self::admit_workspace_supervisor(
            DcWasmResourceLimits::default(),
            DcWasmWatchdogLimits::default(),
        )
    }

    /// Resolves and validates a graph-backed user quota configuration node (`user_config_node_id`)
    /// through the full workspace supervisor (`Dc 1937` `"Collective Toolbox Workspace"`).
    ///
    /// # Errors
    /// Returns an error if the supervisor or configuration node cannot be resolved or validated.
    pub fn admit_workspace_supervisor_from_graph_config(
        seed_graph: &SeedGraphIndex,
        user_config_node_id: u128,
        watchdog: DcWasmWatchdogLimits,
    ) -> Result<Self> {
        let entry = DcShorthand::from_global_id(
            Self::WORKSPACE_SUPERVISOR_ENTRY_DC.to_u128(),
        );
        Self::admit_from_graph_config_node(
            seed_graph,
            &[entry],
            user_config_node_id,
            watchdog,
        )
    }

    /// Resolves and authenticates the unpinned 1-Short-Dc System supervisor bootstrap document
    /// from `seed_graph`, validates `user_limits` (executing the System supervisor Dc-WASM
    /// definition when non-empty), clamps emergency host `watchdog` bounds,
    /// and compiles the local integer counters and canonical config snapshot.
    ///
    /// # Errors
    /// Returns an error if `bootstrap_tokens` is pinned with `Dc 641`, contains multiple tokens
    /// or a non-Short Dc, lacks authenticated bundled System provenance, or specifies an invalid
    /// `user_limits` configuration.
    pub fn admit_from_bootstrap_tokens(
        seed_graph: &SeedGraphIndex,
        bootstrap_tokens: &[DcShorthand],
        user_limits: DcWasmResourceLimits,
        watchdog: DcWasmWatchdogLimits,
    ) -> Result<Self> {
        let resolved = seed_graph
            .resolve_trusted_system_supervisor_bootstrap_tokens(
                bootstrap_tokens,
            )?;
        let validated_user_limits =
            Self::validate_limits_with_supervisor_tokens(
                &resolved.definition_tokens,
                user_limits,
            )?;
        ensure!(
            validated_user_limits.accounting_version
                == WASM_RESOURCE_ACCOUNTING_VERSION
                || validated_user_limits.accounting_version
                    == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Unsupported WASM resource accounting version {} in user quota configuration (expected {} or {})",
            validated_user_limits.accounting_version,
            WASM_RESOURCE_ACCOUNTING_VERSION,
            WASM_V2_BYTECODE_ACCOUNTING_VERSION
        );
        ensure!(
            validated_user_limits.max_instructions_per_step > 0,
            "Supervisor compute_quota (max_instructions_per_step) must be > 0"
        );
        ensure!(
            validated_user_limits.max_memory_pages > 0,
            "Supervisor memory_quota_pages (max_memory_pages) must be > 0"
        );
        let compiled_limits =
            validated_user_limits.apply_watchdog_bounds(watchdog);
        let effective_config_bytes =
            compiled_limits.encode_canonical_config_bytes();
        Ok(Self {
            entry_dc: resolved.entry_dc,
            supervisor_revision_node_id: resolved.supervisor_revision_node_id,
            dependency_snapshot_node_ids: resolved.dependency_snapshot_node_ids,
            accounting_version: compiled_limits.accounting_version,
            compiled_limits,
            effective_config_bytes,
        })
    }

    /// Resolves and validates a graph-backed user quota configuration node (`user_config_node_id`)
    /// through the trusted System supervisor bootstrap document (`bootstrap_tokens`).
    ///
    /// # Errors
    /// Returns an error if the supervisor bootstrap tokens fail provenance verification, if the
    /// graph configuration node is missing/retracted or malformed, or if the supervisor rejects
    /// the configuration.
    pub fn admit_from_graph_config_node(
        seed_graph: &SeedGraphIndex,
        bootstrap_tokens: &[DcShorthand],
        user_config_node_id: u128,
        watchdog: DcWasmWatchdogLimits,
    ) -> Result<Self> {
        let active_config_id = seed_graph
            .resolve_latest_node_id(user_config_node_id)
            .with_context(|| {
                format!(
                    "User quota configuration graph node l{user_config_node_id} is retracted or missing"
                )
            })?;
        let config_node = seed_graph
            .get_node(active_config_id)
            .with_context(|| {
                format!(
                    "User quota configuration graph node l{active_config_id} not found in graph"
                )
            })?;
        let parsed_limits =
            Self::decode_graph_quota_config_tokens(&config_node.tokens)?;
        Self::admit_from_bootstrap_tokens(
            seed_graph,
            bootstrap_tokens,
            parsed_limits,
            watchdog,
        )
    }

    /// Encodes `limits` as a graph node token sequence (`Dc 310 "Begin list"` of 76 canonical
    /// config bytes as `DcChar::from_unicode`, terminated by `Dc 311 "End list"`).
    #[must_use]
    pub fn encode_graph_quota_config_tokens(
        limits: &DcWasmResourceLimits,
    ) -> Vec<DcShorthand> {
        let bytes = limits.encode_canonical_config_bytes();
        let mut tokens = Vec::with_capacity(bytes.len().saturating_add(2));
        tokens.push(DcShorthand::from_global_id(dc::DC_BEGIN_LIST.to_u128()));
        for b in bytes {
            tokens.push(DcShorthand::Unicode(u32::from(b)));
        }
        tokens.push(DcShorthand::from_global_id(dc::DC_END_LIST.to_u128()));
        tokens
    }

    /// Decodes a graph-backed user quota configuration token sequence produced by
    /// [`Self::encode_graph_quota_config_tokens`].
    ///
    /// # Errors
    /// Returns an error if `tokens` is not a `Dc 310`..`Dc 311` list of 76 canonical config bytes.
    pub fn decode_graph_quota_config_tokens(
        tokens: &[DcShorthand],
    ) -> Result<DcWasmResourceLimits> {
        let open_list =
            DcShorthand::from_global_id(dc::DC_BEGIN_LIST.to_u128());
        let close_list = DcShorthand::from_global_id(dc::DC_END_LIST.to_u128());
        ensure!(
            tokens.first() == Some(&open_list)
                && tokens.last() == Some(&close_list),
            "Graph user quota configuration node must be enclosed in Dc 310 (Begin list) .. Dc 311 (End list)"
        );
        let inner = tokens
            .get(1..tokens.len().saturating_sub(1))
            .context("Graph user quota configuration node is too short")?;
        let mut bytes = Vec::with_capacity(inner.len());
        for &tok in inner {
            let DcShorthand::Unicode(code) = tok else {
                bail!(
                    "Invalid token {tok} in graph user quota configuration node"
                );
            };
            let byte = u8::try_from(code).with_context(|| {
                format!(
                    "Out-of-range byte U+{code:04X} in graph user quota configuration node"
                )
            })?;
            bytes.push(byte);
        }
        DcWasmResourceLimits::decode_canonical_config_bytes(&bytes)
    }

    fn validate_limits_with_supervisor_tokens(
        definition_tokens: &[DcShorthand],
        user_limits: DcWasmResourceLimits,
    ) -> Result<DcWasmResourceLimits> {
        static SUPERVISOR_LIMITS_CACHE: std::sync::OnceLock<
            std::sync::Mutex<
                std::collections::HashMap<
                    (Vec<DcShorthand>, Vec<u8>),
                    DcWasmResourceLimits,
                >,
            >,
        > = std::sync::OnceLock::new();

        ctb_wasm_substitutes::ensure_registered();
        if definition_tokens.len() <= 2 {
            return Ok(user_limits);
        }
        let encoded_cfg = user_limits.encode_canonical_config_bytes();
        let cache_key = (definition_tokens.to_vec(), encoded_cfg.clone());
        let cache = SUPERVISOR_LIMITS_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        if let Ok(guard) = cache.lock()
            && let Some(&cached) = guard.get(&cache_key)
        {
            return Ok(cached);
        }
        let mut sup_doc = DcMstring::new();
        for &tok in definition_tokens {
            let gid = tok.to_global_id()?;
            sup_doc.push_char(DcChar::from_u128(gid));
        }
        let mut input_doc = DcMstring::new();
        for b in encoded_cfg {
            let ch = DcChar::from_unicode(u32::from(b))?;
            input_doc.push_char(ch);
        }
        let mut session = DcWasmSession::from_dc_wasm(
            &sup_doc, &input_doc, None,
        )
        .context("Failed to instantiate System supervisor Dc-WASM document")?;
        let validated = match session.step()? {
            WasmStepOutcome::Complete(out_doc) => {
                if out_doc.as_bytes().is_empty() {
                    user_limits
                } else {
                    let out_str = out_doc.to_dc_string()?;
                    let mut out_bytes = Vec::with_capacity(76);
                    for ch in out_str.chars() {
                        let code = ch.to_unicode()?;
                        let b = u8::try_from(code).context(
                            "Supervisor output config contains non-byte character",
                        )?;
                        out_bytes.push(b);
                    }
                    DcWasmResourceLimits::decode_canonical_config_bytes(
                        &out_bytes,
                    )?
                }
            }
            other => bail!(
                "System supervisor validation step must return Complete(config), got {other:?}"
            ),
        };
        if let Ok(mut guard) = cache.lock() {
            if guard.len() >= 256 {
                guard.clear();
            }
            guard.insert(cache_key, validated);
        }
        Ok(validated)
    }

    /// Verifies that an ordinary user document does not attempt to claim System supervisor
    /// privilege.
    ///
    /// An ordinary document's leading `Dc 641` graph pin or reference to `supervisor_entry_dc`
    /// is **not** an elevation attempt: valid pinned ordinary documents and ordinary documents
    /// referencing `supervisor_entry_dc` execute normally without supervisor authority.
    /// Actual attempts by an ordinary document to assert workspace supervisor role
    /// (`Dc 527 "Execution environment process role is workspace supervisor"` = `Dc 517 "Boolean true"`)
    /// or inline bundled seed-graph provenance (`Dc 635` = `Dc 636`) are denied.
    ///
    /// # Errors
    /// Returns an error if `ordinary_doc_tokens` explicitly claims supervisor privilege.
    pub fn verify_ordinary_document_cannot_elevate(
        ordinary_doc_tokens: &[DcShorthand],
        _supervisor_entry_dc: DcChar,
    ) -> Result<()> {
        let role_supervisor = DcShorthand::Short(527);
        let bool_true =
            DcShorthand::from_global_id(dc::DC_BOOLEAN_TRUE.to_u128());
        let seed_source = DcShorthand::from_global_id(
            dc::DC_COLLECTIVE_TOOLBOX_SEED_GRAPH_DATA_SOURCE.to_u128(),
        );
        let bundled_csv = DcShorthand::from_global_id(
            dc::DC_COLLECTIVE_TOOLBOX_DC_CSV_SEED_DATABASE.to_u128(),
        );
        let mut idx = 0usize;
        while let Some(&a) = ordinary_doc_tokens.get(idx) {
            if a == DcShorthand::Short(255) {
                idx = idx.saturating_add(2);
                continue;
            }
            if a == DcShorthand::Short(2239) {
                let step = if ordinary_doc_tokens.get(idx.saturating_add(1))
                    == Some(&DcShorthand::Short(255))
                {
                    3
                } else {
                    2
                };
                idx = idx.saturating_add(step);
                continue;
            }
            if a == DcShorthand::Short(203) {
                idx = idx.saturating_add(1);
                let mut depth = 1usize;
                while let Some(&inner) = ordinary_doc_tokens.get(idx) {
                    if inner == DcShorthand::Short(255) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    if inner == DcShorthand::Short(203) {
                        depth = depth.saturating_add(1);
                    } else if inner == DcShorthand::Short(204) {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            idx = idx.saturating_add(1);
                            break;
                        }
                    }
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            let closer = match a {
                DcShorthand::Short(260) => Some(DcShorthand::Short(261)),
                DcShorthand::Short(270) => Some(DcShorthand::Short(271)),
                DcShorthand::Short(246 | 247) => Some(DcShorthand::Short(248)),
                DcShorthand::Short(249 | 250) => Some(DcShorthand::Short(251)),
                _ => None,
            };
            if let Some(end_sh) = closer {
                idx = idx.saturating_add(1);
                while let Some(&inner) = ordinary_doc_tokens.get(idx) {
                    if inner == DcShorthand::Short(255) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    if inner == DcShorthand::Short(2239) {
                        let step = if ordinary_doc_tokens
                            .get(idx.saturating_add(1))
                            == Some(&DcShorthand::Short(255))
                        {
                            3
                        } else {
                            2
                        };
                        idx = idx.saturating_add(step);
                        continue;
                    }
                    idx = idx.saturating_add(1);
                    if inner == end_sh {
                        break;
                    }
                }
                continue;
            }
            if let Some(&b) = ordinary_doc_tokens.get(idx.saturating_add(1)) {
                if a == role_supervisor && b == bool_true {
                    bail!(
                        "Ordinary user document cannot elevate privilege by asserting Dc 527 (Execution environment process role is workspace supervisor) = true"
                    );
                }
                if a == seed_source && b == bundled_csv {
                    bail!(
                        "Ordinary user document cannot elevate privilege by asserting inline Dc 635/636 bundled seed-graph provenance"
                    );
                }
            }
            idx = idx.saturating_add(1);
        }
        Ok(())
    }

    /// Verifies that a raw [`DcMstr`] ordinary document does not attempt to claim System
    /// supervisor privilege.
    ///
    /// # Errors
    /// Returns an error if `ordinary_doc` contains an inline supervisor privilege claim.
    pub fn verify_ordinary_dc_document_cannot_elevate(
        ordinary_doc: &DcMstr,
        supervisor_entry_dc: DcChar,
    ) -> Result<()> {
        let dc_str = ordinary_doc.to_dc_string()?;
        let mut tokens = Vec::with_capacity(dc_str.len());
        for ch in dc_str.chars() {
            tokens.push(DcShorthand::from_global_id(ch.to_u128()));
        }
        Self::verify_ordinary_document_cannot_elevate(
            &tokens,
            supervisor_entry_dc,
        )
    }

    /// Scans `doc` Dc-by-Dc (skipping escaped tokens, literal strings, identifiers, binary
    /// payloads, and source comments) to locate the first unquoted `[pin_description]`
    /// (`Dc 641` System-block revision pin), returning `(pin_tokens, pin_node_id)`.
    ///
    /// # Errors
    /// Returns an error if `doc` contains invalid DcTF bytes or a malformed `[pin_description]`.
    pub fn scan_first_pin_description(
        doc: &DcMstr,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
    ) -> Result<Option<(Vec<DcChar>, u128)>> {
        use ctb_formats_dcstring::global_graph_layout::{
            SYSTEM_REGION_END, SYSTEM_REGION_START,
            unsupported_graph_block_description,
        };
        use ctb_formats_dcstring::syntax::{DcRole, SyntaxTerm};
        use ctb_formats_dcstring::{
            DcByteSpan, DcCharExt, DcDocumentNavigator, SyntaxEvalContext,
        };

        let pin_scan_holder;
        let scan_resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver =
            if resolver
                .resolve_named_type_tokens("pin_description")
                .is_some()
            {
                resolver
            } else {
                pin_scan_holder =
                    ctb_formats_dcstring::syntax::default_syntax_resolver();
                pin_scan_holder.as_ref()
            };

        let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
        let mut idx = 0usize;
        while let Some(&ch) = chars.get(idx) {
            if ch.fills_role_with(DcRole::Escape, scan_resolver) {
                idx = idx.saturating_add(2);
                continue;
            }
            if ch.fills_role_with(DcRole::QuoteFollowingDcAsAtom, scan_resolver)
            {
                let step = if chars
                    .get(idx.saturating_add(1))
                    .is_some_and(|nx| nx.fills_role_with(DcRole::Escape, scan_resolver))
                {
                    3
                } else {
                    2
                };
                idx = idx.saturating_add(step);
                continue;
            }
            if ch.fills_role_with(
                DcRole::StartEncapsulationBinary,
                scan_resolver,
            ) {
                idx = idx.saturating_add(1);
                let mut depth = 1usize;
                while let Some(&inner_ch) = chars.get(idx) {
                    if inner_ch.fills_role_with(DcRole::Escape, scan_resolver) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    if inner_ch.fills_role_with(
                        DcRole::StartEncapsulationBinary,
                        scan_resolver,
                    ) {
                        depth = depth.saturating_add(1);
                    } else if inner_ch.fills_role_with(
                        DcRole::EndEncapsulationBinary,
                        scan_resolver,
                    ) {
                        depth = depth.saturating_sub(1);
                        if depth == 0 {
                            idx = idx.saturating_add(1);
                            break;
                        }
                    }
                    idx = idx.saturating_add(1);
                }
                continue;
            }
            let skip_closer_role = if ch
                .fills_role_with(DcRole::BeginLiteral, scan_resolver)
            {
                Some(DcRole::EndLiteral)
            } else if ch.fills_role_with(DcRole::BeginIdentifier, scan_resolver)
            {
                Some(DcRole::EndIdentifier)
            } else if ch.fills_role_with(
                DcRole::BeginSingleLineComment,
                scan_resolver,
            ) || ch.fills_role_with(
                DcRole::BeginSingleLineCommentNewLine,
                scan_resolver,
            ) {
                Some(DcRole::EndSingleLineComment)
            } else if ch
                .fills_role_with(DcRole::BeginBlockComment, scan_resolver)
                || ch.fills_role_with(
                    DcRole::BeginBlockCommentNewLine,
                    scan_resolver,
                )
            {
                Some(DcRole::EndBlockComment)
            } else {
                None
            };
            if let Some(closer_role) = skip_closer_role {
                idx = idx.saturating_add(1);
                while let Some(&inner_ch) = chars.get(idx) {
                    if inner_ch.fills_role_with(DcRole::Escape, scan_resolver) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    if inner_ch.fills_role_with(
                        DcRole::QuoteFollowingDcAsAtom,
                        scan_resolver,
                    ) {
                        let step = if chars
                            .get(idx.saturating_add(1))
                            .is_some_and(|nx| {
                                nx.fills_role_with(DcRole::Escape, scan_resolver)
                            }) {
                            3
                        } else {
                            2
                        };
                        idx = idx.saturating_add(step);
                        continue;
                    }
                    idx = idx.saturating_add(1);
                    if inner_ch.fills_role_with(closer_role, scan_resolver) {
                        break;
                    }
                }
                continue;
            }
            if ch.fills_role_with(
                DcRole::GlobalGraphSystemBlockMostRecentNodeId,
                scan_resolver,
            ) {
                let mut tail_mstr = DcMstring::new();
                for &tok in chars.get(idx..).into_iter().flatten() {
                    tail_mstr.push_char(tok);
                }
                let mut nav = DcDocumentNavigator::from_mstr(&tail_mstr);
                let start_pos = nav.position();
                let mut ctx = SyntaxEvalContext::new(scan_resolver, None);
                let matched = nav.eval_term_single(
                    &SyntaxTerm::NamedConstruct {
                        name: "pin_description".to_owned(),
                        subtype: None,
                        capture_var: None,
                    },
                    &mut ctx,
                )?;
                ensure!(
                    matched && !ctx.has_errors && nav.position() > start_pos,
                    "Malformed [pin_description] starting at Dc 641 in document"
                );
                let pin_end = nav.position();
                let pin_u128s = nav
                    .read_tokens_in_span(DcByteSpan::new(start_pos, pin_end))?;
                let pin_tokens: Vec<DcChar> =
                    pin_u128s.into_iter().map(DcChar::from_u128).collect();
                let second = pin_tokens.get(1).copied().context(
                    "Missing System-block node ID operand after Dc 641",
                )?;
                let pin_id = if second
                    .fills_role_with(DcRole::Escape, scan_resolver)
                    || second.fills_role_with(
                        DcRole::QuoteFollowingDcAsAtom,
                        scan_resolver,
                    ) {
                    pin_tokens
                        .get(2)
                        .copied()
                        .context("Dangling escape in Dc 641 pin_description")?
                        .to_u128()
                } else {
                    second.to_u128()
                };
                if let Some(block_desc) =
                    unsupported_graph_block_description(pin_id)
                {
                    bail!(
                        "Unsupported graph block pin in Dc 641: node ID l{pin_id} targets {block_desc}"
                    );
                }
                ensure!(
                    (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id),
                    "Invalid System-block most recent node ID {pin_id} for Dc 641: expected System block range {SYSTEM_REGION_START}..={SYSTEM_REGION_END}"
                );
                return Ok(Some((pin_tokens, pin_id)));
            }
            idx = idx.saturating_add(1);
        }
        Ok(None)
    }

    /// Quotes `doc` as a typed Dc `[string]` literal (`Dc 260 "Begin literal value"`,
    /// `Dc 262 "Begin type definition"`, `Dc 264 "Built-in type identifier: String"`,
    /// `Dc 263 "End type definition"`, escaped payload, `Dc 261 "End literal value"`).
    ///
    /// # Errors
    /// Returns an error if `doc` contains malformed DcTF bytes.
    pub fn quote_dc_document_as_string_literal(
        doc: &DcMstr,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
    ) -> Result<Vec<DcChar>> {
        use ctb_formats_dcstring::DcCharExt;
        use ctb_formats_dcstring::syntax::DcRole;

        let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
        let mut out = Vec::with_capacity(chars.len().saturating_add(6));
        out.push(dc::DC_BEGIN_LITERAL);
        out.push(dc::DC_BEGIN_TYPE_DEF);
        out.push(dc::DC_TYPE_STRING);
        out.push(dc::DC_END_TYPE_DEF);
        for ch in chars {
            if ch.fills_role_with(DcRole::Escape, resolver)
                || ch.fills_role_with(DcRole::EndLiteral, resolver)
                || ch.fills_role_with(DcRole::QuoteFollowingDcAsAtom, resolver)
            {
                out.push(dc::DC_ESCAPE);
            }
            out.push(ch);
        }
        out.push(dc::DC_END_LITERAL);
        Ok(out)
    }

    /// Admits the `Dc 1936` (`Dc document execution kernel`) supervisor with
    /// bounded CLI compilation and execution quotas sufficient to self-host
    /// StageR 3 (`f1681`) and StageL 3 (`f1680`) pipelines while still enforcing
    /// deterministic compute, memory, and output limits.
    ///
    /// # Errors
    /// Returns an error if resolving or executing `Dc 1936` fails.
    pub fn admit_cli_execution_kernel() -> Result<Self> {
        let limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(4_000_000_000)
            .with_max_memory_pages(8192)
            .with_max_step_output_bytes(32 * 1024 * 1024)
            .with_max_session_output_bytes(64 * 1024 * 1024)
            .with_max_capability_payload_bytes(32 * 1024 * 1024);
        let watchdog = DcWasmWatchdogLimits::default()
            .with_physical_max_memory_pages(8192);
        Self::admit_execution_kernel(limits, watchdog)
    }

    /// Compiles an ordinary Dc document `doc` into a `Dc 1927`..`Dc 1928` Dc-WASM
    /// program by evaluating `[Dc 1938 <pin_description> [Dc 2608 <quoted_doc>]]` (or unpinned
    /// `[Dc 2608 <quoted_doc>]`) under `shared_quota`.
    ///
    /// # Errors
    /// Returns an error if `doc` attempts privilege elevation, fails pin/converter resolution,
    /// traps during compilation, or exhausts `shared_quota`.
    pub fn compile_dc_document_to_wasm_with_shared_quota(
        &self,
        doc: &DcMstr,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
        shared_quota: ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota,
    ) -> Result<(DcMstring, Option<u128>)> {
        self.compile_dc_document_at_pin_with_shared_quota(
            doc,
            None,
            resolver,
            shared_quota,
        )
    }

    /// Compiles an ordinary Dc document `doc` at an optional outer admission/replay snapshot
    /// `target_pin_id` (`Dc 1946` / `HEAD` watermark) without mutating `doc`'s token stream.
    ///
    /// When `doc` carries no inline `Dc 641` pin and `target_pin_id` is `Some(pin_id)`,
    /// compilation wraps the request in an outer `[Dc 1938, Dc 641, l<pin_id>, ...]` envelope.
    ///
    /// # Errors
    /// Returns an error if `doc` attempts privilege elevation, violates monotonic pin narrowing
    /// (`inline_pin > target_pin_id`), fails compilation, or exhausts `shared_quota`.
    pub fn compile_dc_document_at_pin_with_shared_quota(
        &self,
        doc: &DcMstr,
        target_pin_id: Option<u128>,
        resolver: &dyn ctb_formats_dcstring::SyntaxRuleResolver,
        shared_quota: ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota,
    ) -> Result<(DcMstring, Option<u128>)> {
        use ctb_formats_dcstring::{
            DcExpressionEvaluator, SharedQuotaDcExpressionEvaluator,
        };

        Self::verify_ordinary_dc_document_cannot_elevate(doc, self.entry_dc)?;
        let opt_pin = Self::scan_first_pin_description(doc, resolver)?;
        let inline_pin_id = opt_pin.as_ref().map(|(_, id)| *id);
        if let (Some(inline_id), Some(outer_id)) = (inline_pin_id, target_pin_id)
        {
            ensure!(
                inline_id <= outer_id,
                "Document inline Dc 641 pin l{inline_id} exceeds outer Dc 1938/1946 kernel pin l{outer_id}"
            );
        }
        let eff_pin_id = inline_pin_id.or(target_pin_id);

        let head_res = ctb_formats_dcstring::syntax::default_syntax_resolver();
        let head_wm = head_res
            .seed_graph()
            .and_then(SeedGraphIndex::system_block_most_recent_node_id);
        let res_wm = resolver
            .seed_graph()
            .and_then(SeedGraphIndex::system_block_most_recent_node_id);
        if resolver
            .seed_graph()
            .is_some_and(SeedGraphIndex::is_pure_bundled_system_snapshot)
            && (eff_pin_id.is_some() || res_wm == head_wm)
            && let Some(sg) = head_res.seed_graph()
        {
            const COMPILE_DOCUMENT_WITH_NESTED_KERNEL_ID: u128 = 8_590_058_662;
            let direct =
                DcShorthand::from_global_id(COMPILE_DOCUMENT_WITH_NESTED_KERNEL_ID);
            let gid_opt = if sg
                .resolve_stagel_decomposition_tokens(direct)
                .ok()
                .flatten()
                .is_some()
            {
                Some(COMPILE_DOCUMENT_WITH_NESTED_KERNEL_ID)
            } else {
                sg.resolve_stagel_namespace_exports(&[
                    "std".to_owned(),
                    "runtime".to_owned(),
                    "kernel_entry".to_owned(),
                ])
                .ok()
                .and_then(|exports| {
                    exports
                        .get("compileDocumentWithNestedKernel")
                        .and_then(|v| v.first())
                        .and_then(|sh| sh.to_global_id().ok())
                })
            };
            if let Some(gid) = gid_opt {
                let raw_doc_chars: Vec<DcChar> =
                    doc.to_dc_string()?.chars().collect();
                let req_chars = if inline_pin_id.is_none()
                    && let Some(pin_id) = eff_pin_id
                {
                    let mut wrapped =
                        Vec::with_capacity(raw_doc_chars.len().saturating_add(3));
                    wrapped.push(dc::DC_RESOLVE_TO_PIN);
                    wrapped.push(
                        dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                    );
                    wrapped.push(DcChar::from_u128(pin_id));
                    wrapped.extend(raw_doc_chars);
                    wrapped
                } else {
                    raw_doc_chars
                };
                if let Some(compiled_doc) =
                    ctb_formats_dcstring::converters::wasm::run_graph_stager_dcs_routine_with_quota(
                        DcChar::from_u128(gid),
                        &req_chars,
                        head_res.as_ref(),
                        Some(shared_quota.clone()),
                    )?
                {
                    return Ok((compiled_doc, eff_pin_id));
                }
            }
        }

        let quoted_doc =
            Self::quote_dc_document_as_string_literal(doc, resolver)?;
        let mut dispatch_tokens =
            Vec::with_capacity(quoted_doc.len().saturating_add(6));
        if let Some((pin_tokens, _)) = opt_pin {
            dispatch_tokens.push(dc::DC_RESOLVE_TO_PIN);
            dispatch_tokens.extend(pin_tokens);
        } else if let Some(pin_id) = eff_pin_id {
            dispatch_tokens.push(dc::DC_RESOLVE_TO_PIN);
            dispatch_tokens
                .push(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
            dispatch_tokens.push(DcChar::from_u128(pin_id));
        }
        dispatch_tokens.push(dc::DC_CONVERT_DC_STRING_TO_WASM);
        dispatch_tokens.extend(quoted_doc);

        let evaluator =
            SharedQuotaDcExpressionEvaluator::with_shared_task_quota(
                shared_quota,
            );
        let wasm_chars = evaluator
            .eval_stream_splice(&dispatch_tokens, resolver)?
            .context(
                "ConvertDcStringToWasm did not produce a Dc-WASM program",
            )?;
        let mut wasm_dc_str =
            DcString::with_capacity(wasm_chars.len().saturating_mul(4));
        for ch in wasm_chars {
            wasm_dc_str.push(ch);
        }
        let wasm_doc = DcMstring::from_dc_str_with_policy_and_resolver(
            &wasm_dc_str,
            &ctb_formats_dcstring::DcProjectionPolicy::strict(),
            resolver,
        )?;
        Ok((wasm_doc, eff_pin_id))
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


    fn build_minimal_constant_output_wasm_doc(
        output_byte: u8,
        spin_iters: u32,
    ) -> Result<DcMstring> {
        let spin_wat = if spin_iters == 0 {
            String::new()
        } else {
            format!(
                "(local $i i32)\n    (set $i {spin_iters})\n    (block $done (loop $lp (br_if $done (i32.eqz $i)) (set $i (i32.sub $i 1)) (br $lp)))"
            )
        };
        let wat = format!(
            r#"(module
  (memory (export "memory") 1)
  (func (export "step") (result i32)
    {spin_wat}
    (i32.store8 256 {output_byte})
    (i32.store 8 256)
    (i32.store 12 1)
    (i32.const 0)))"#
        );
        let shorthands = ctb_formats_dcstring::wat_to_dc_shorthands(&wat)?;
        let mut doc = DcMstring::new();
        for sh in shorthands {
            doc.push_char(DcChar::from_u128(sh.to_global_id()?));
        }
        Ok(doc)
    }

    fn build_converter_emitting_constant_wasm_shorthands(
        target_wasm_doc: &DcMstr,
        spin_iters: u32,
    ) -> Result<Vec<DcShorthand>> {
        let dc_str = target_wasm_doc.to_dc_string()?;
        let raw_dctf = dc_str.as_bytes();
        let mut stores = String::new();
        for (idx, &b) in raw_dctf.iter().enumerate() {
            let addr = 512usize.saturating_add(idx);
            stores.push_str(&format!("    (i32.store8 {addr} {b})\n"));
        }
        let spin_wat = if spin_iters == 0 {
            String::new()
        } else {
            format!(
                "    (local $i i32)\n    (set $i {spin_iters})\n    (block $done (loop $lp (br_if $done (i32.eqz $i)) (set $i (i32.sub $i 1)) (br $lp)))\n"
            )
        };
        let wat = format!(
            r#"(module
  (memory (export "memory") 1)
  (func (export "step") (result i32)
{spin_wat}{stores}    (i32.store 8 512)
    (i32.store 12 {})
    (i32.const 0)))"#,
            raw_dctf.len()
        );
        ctb_formats_dcstring::wat_to_dc_shorthands(&wat)
    }


    fn sl3_source_to_dc_document(
        src: &str,
        sg: &SeedGraphIndex,
        pin: Option<u128>,
    ) -> Result<DcMstring> {
        let tokens =
            ctb_formats_dcstring::stagel3::seed_linker::sl3_to_dc_tokens_with_seed_graph(
                src, sg,
            )?;
        let mut dc_str =
            DcString::with_capacity(tokens.len().saturating_mul(4));
        if let Some(pin_id) = pin {
            dc_str.push(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
            dc_str.push(DcChar::from_u128(pin_id));
        }
        for tok in tokens {
            dc_str.push(tok);
        }
        DcMstring::from_dc_str(&dc_str)
    }

    fn admit_high_budget_execution_kernel() -> Result<SystemSupervisorAdmission>
    {
        SystemSupervisorAdmission::admit_cli_execution_kernel()
    }


    #[crate::ctb_test]
    fn test_dc_2608_convert_dc_string_to_wasm_and_dc_1938_resolve_to_pin()
    -> Result<()> {
        use ctb_formats_dcstring::syntax::DatasetRuleResolver;

        let shared_sg = SeedGraphIndex::shared()?;
        let default_res =
            ctb_formats_dcstring::syntax::default_syntax_resolver();

        // 1. `scan_first_pin_description` ignores Dc 641 inside comments and literals.
        let head_pin = shared_sg.system_block_most_recent_node_id().unwrap();
        let mut commented_doc = DcMstring::new();
        commented_doc.push_char(dc::DC_BEGIN_SINGLE_LINE_COMMENT);
        commented_doc
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        commented_doc.push_char(DcChar::from_u128(head_pin));
        commented_doc.push_char(dc::DC_END_SINGLE_LINE_COMMENT);
        commented_doc.push_char(dc::DC_BEGIN_LITERAL);
        commented_doc.push_char(dc::DC_BEGIN_TYPE_DEF);
        commented_doc.push_char(dc::DC_TYPE_STRING);
        commented_doc.push_char(dc::DC_END_TYPE_DEF);
        commented_doc
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        commented_doc.push_char(DcChar::from_u128(head_pin));
        commented_doc.push_char(dc::DC_END_LITERAL);
        assert_eq!(
            SystemSupervisorAdmission::scan_first_pin_description(
                &commented_doc,
                default_res.as_ref()
            )?,
            None
        );

        // 2. Construct an in-memory graph snapshot extending `shared_sg` with two revisions
        //    of a standalone `[Dc 302 262 1927]` converter routine (`pin_v1 < pin_v2`).
        let mut nodes = shared_sg.nodes().to_vec();
        let mut next_id = head_pin.checked_add(1).unwrap();
        let mut alloc_node = |tokens: Vec<DcShorthand>| -> u128 {
            let id = next_id;
            next_id += 1;
            nodes.push(ctb_formats_dcstring::LedgerNode {
                id,
                tokens,
                comment: String::new(),
                created_ns: None,
            });
            id
        };

        let wasm_v1 = build_minimal_constant_output_wasm_doc(b'A', 0)?;
        let wasm_v2 = build_minimal_constant_output_wasm_doc(b'B', 0)?;
        let conv_wasm_v1 =
            build_converter_emitting_constant_wasm_shorthands(&wasm_v1, 0)?;
        let conv_wasm_v2 =
            build_converter_emitting_constant_wasm_shorthands(&wasm_v2, 0)?;

        let fmt_node_id = alloc_node(vec![
            DcShorthand::Short(302),
            DcShorthand::Short(262),
            DcShorthand::Short(1927),
        ]);
        let conv_ent_v1 = alloc_node(vec![
            DcShorthand::Short(586),
            DcShorthand::Short(615),
            DcShorthand::Short(280),
        ]);
        let fmt_has_a_v1 = alloc_node(vec![
            DcShorthand::Short(584),
            DcShorthand::Long(conv_ent_v1),
            DcShorthand::Short(595),
        ]);
        let _fmt_val_v1 = alloc_node(vec![
            DcShorthand::Short(610),
            DcShorthand::Long(fmt_has_a_v1),
            DcShorthand::Long(fmt_node_id),
        ]);
        let wasm_node_v1 = alloc_node(conv_wasm_v1);
        let decomp_has_a_v1 = alloc_node(vec![
            DcShorthand::Short(584),
            DcShorthand::Long(conv_ent_v1),
            DcShorthand::Short(611),
        ]);
        let decomp_val_v1 = alloc_node(vec![
            DcShorthand::Short(610),
            DcShorthand::Long(decomp_has_a_v1),
            DcShorthand::Long(wasm_node_v1),
        ]);
        let pin_v1 = decomp_val_v1;

        // Revision 2 adds a Preferred (`Dc 570`) standalone converter routine for `262 -> 1927`.
        let conv_ent_v2 = alloc_node(vec![
            DcShorthand::Short(586),
            DcShorthand::Short(615),
            DcShorthand::Short(280),
        ]);
        let fmt_has_a_v2 = alloc_node(vec![
            DcShorthand::Short(584),
            DcShorthand::Long(conv_ent_v2),
            DcShorthand::Short(595),
        ]);
        let _fmt_val_v2 = alloc_node(vec![
            DcShorthand::Short(610),
            DcShorthand::Long(fmt_has_a_v2),
            DcShorthand::Long(fmt_node_id),
        ]);
        let wasm_node_v2 = alloc_node(conv_wasm_v2);
        let decomp_has_a_v2 = alloc_node(vec![
            DcShorthand::Short(584),
            DcShorthand::Long(conv_ent_v2),
            DcShorthand::Short(611),
        ]);
        let _decomp_val_v2 = alloc_node(vec![
            DcShorthand::Short(610),
            DcShorthand::Long(decomp_has_a_v2),
            DcShorthand::Long(wasm_node_v2),
        ]);
        let pref_v2 = alloc_node(vec![
            DcShorthand::Short(584),
            DcShorthand::Long(decomp_has_a_v2),
            DcShorthand::Short(570),
        ]);
        let pin_v2 = pref_v2;

        let custom_sg = std::sync::Arc::new(SeedGraphIndex::from_nodes(nodes));
        let custom_res = DatasetRuleResolver::from_seed_graph_arc(custom_sg)?;
        let empty_in = DcMstring::new();

        // Pinned to `pin_v1` -> executes converter V1 -> outputs "A"
        let mut doc_v1 = DcMstring::new();
        doc_v1.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc_v1.push_char(DcChar::from_u128(pin_v1));
        doc_v1.push_char(dc::DC_BEGIN_TYPE_DEF);
        doc_v1.push_char(dc::DC_TYPE_STRING);
        doc_v1.push_char(dc::DC_END_TYPE_DEF);
        let mut env_v1 = ExecutionContext::new(false);
        let trace_v1 = env_v1.execute_dc_document_default_with_trace(
            &doc_v1,
            &empty_in,
            &custom_res,
        )?;
        assert_eq!(trace_v1.result.output.to_dc_string()?.to_string(), "A");

        // Pinned to `pin_v2` (and unpinned) -> executes preferred converter V2 -> outputs "B"
        let mut doc_v2 = DcMstring::new();
        doc_v2.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc_v2.push_char(DcChar::from_u128(pin_v2));
        doc_v2.push_char(dc::DC_BEGIN_TYPE_DEF);
        doc_v2.push_char(dc::DC_TYPE_STRING);
        doc_v2.push_char(dc::DC_END_TYPE_DEF);
        let mut env_v2 = ExecutionContext::new(false);
        let trace_v2 = env_v2.execute_dc_document_default_with_trace(
            &doc_v2,
            &empty_in,
            &custom_res,
        )?;
        assert_eq!(trace_v2.result.output.to_dc_string()?.to_string(), "B");

        let mut doc_unpinned = DcMstring::new();
        doc_unpinned.push_char(dc::DC_BEGIN_TYPE_DEF);
        doc_unpinned.push_char(dc::DC_TYPE_STRING);
        doc_unpinned.push_char(dc::DC_END_TYPE_DEF);
        let mut env_unpinned = ExecutionContext::new(false);
        let trace_unpinned = env_unpinned
            .execute_dc_document_default_with_trace(
                &doc_unpinned,
                &empty_in,
                &custom_res,
            )?;
        assert_eq!(
            trace_unpinned.result.output.to_dc_string()?.to_string(),
            "B"
        );

        // Future pin `pin_v2 + 1` -> rejected!
        let mut doc_future = DcMstring::new();
        doc_future
            .push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc_future.push_char(DcChar::from_u128(pin_v2 + 1));
        doc_future.push_char(dc::DC_BEGIN_TYPE_DEF);
        doc_future.push_char(dc::DC_TYPE_STRING);
        doc_future.push_char(dc::DC_END_TYPE_DEF);
        let mut env_future = ExecutionContext::new(false);
        assert!(
            env_future
                .execute_dc_document_default_with_trace(
                    &doc_future,
                    &empty_in,
                    &custom_res,
                )
                .is_err()
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_1936_shared_quota_across_compilation_and_execution() -> Result<()>
    {
        use ctb_formats_dcstring::syntax::DatasetRuleResolver;

        let shared_sg = SeedGraphIndex::shared()?;
        let head_pin = shared_sg.system_block_most_recent_node_id().unwrap();
        let mut nodes = shared_sg.nodes().to_vec();
        let mut next_id = head_pin.checked_add(1).unwrap();
        let mut alloc_node = |tokens: Vec<DcShorthand>| -> u128 {
            let id = next_id;
            next_id += 1;
            nodes.push(ctb_formats_dcstring::LedgerNode {
                id,
                tokens,
                comment: String::new(),
                created_ns: None,
            });
            id
        };

        // Target WASM spins 120 iterations (> 100 V2 checkpoints); converter spins 80 iterations.
        let target_wasm = build_minimal_constant_output_wasm_doc(b'Q', 120)?;
        let conv_wasm = build_converter_emitting_constant_wasm_shorthands(
            &target_wasm,
            80,
        )?;
        let fmt_node_id = alloc_node(vec![
            DcShorthand::Short(302),
            DcShorthand::Short(262),
            DcShorthand::Short(1927),
        ]);
        let conv_ent = alloc_node(vec![
            DcShorthand::Short(586),
            DcShorthand::Short(615),
            DcShorthand::Short(280),
        ]);
        let fmt_has_a = alloc_node(vec![
            DcShorthand::Short(584),
            DcShorthand::Long(conv_ent),
            DcShorthand::Short(595),
        ]);
        let _fmt_val = alloc_node(vec![
            DcShorthand::Short(610),
            DcShorthand::Long(fmt_has_a),
            DcShorthand::Long(fmt_node_id),
        ]);
        let wasm_node = alloc_node(conv_wasm);
        let decomp_has_a = alloc_node(vec![
            DcShorthand::Short(584),
            DcShorthand::Long(conv_ent),
            DcShorthand::Short(611),
        ]);
        let decomp_val = alloc_node(vec![
            DcShorthand::Short(610),
            DcShorthand::Long(decomp_has_a),
            DcShorthand::Long(wasm_node),
        ]);
        let pin = decomp_val;

        let custom_sg = std::sync::Arc::new(SeedGraphIndex::from_nodes(nodes));
        let custom_res = DatasetRuleResolver::from_seed_graph_arc(custom_sg)?;
        let empty_in = DcMstring::new();

        let mut doc = DcMstring::new();
        doc.push_char(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc.push_char(DcChar::from_u128(pin));
        doc.push_char(dc::DC_BEGIN_TYPE_DEF);
        doc.push_char(dc::DC_TYPE_STRING);
        doc.push_char(dc::DC_END_TYPE_DEF);

        // Measure standalone target execution cost:
        let mut probe_session = DcWasmSession::from_dc_wasm_with_resolver(
            &target_wasm,
            &empty_in,
            Some(pin),
            &custom_res,
        )?;
        let _ = probe_session.step()?;
        let exec_cost = probe_session.total_instructions_executed();
        assert!(exec_cost > 100);

        // Measure compilation cost via SharedWasmTaskQuota:
        let default_adm =
            SystemSupervisorAdmission::admit_execution_kernel_default()?;
        let probe_quota =
            ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
                DcWasmResourceLimits::default(),
            );
        let _ = default_adm.compile_dc_document_to_wasm_with_shared_quota(
            &doc,
            &custom_res,
            probe_quota.clone(),
        )?;
        let compile_cost = probe_quota.snapshot()?.total_instructions_executed;
        assert!(
            compile_cost > 200,
            "Both Dc 2608 unescaping and converter routine must consume metered quota (got {compile_cost})"
        );

        // 1. Budget smaller than `compile_cost`: interrupts with ComputeQuotaExhausted during compilation!
        let mut tiny_limits = DcWasmResourceLimits::default();
        tiny_limits.max_instructions_per_step = compile_cost / 2;
        let tiny_adm = SystemSupervisorAdmission::admit_execution_kernel(
            tiny_limits,
            DcWasmWatchdogLimits::default(),
        )?;
        let mut env_compile_exhaust = ExecutionContext::new(false)
            .with_system_supervisor_admission(tiny_adm)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let trace_compile_exhaust = env_compile_exhaust
            .execute_dc_document_default_with_trace(
                &doc,
                &empty_in,
                &custom_res,
            )?;
        assert!(trace_compile_exhaust.result.broke_out_early);
        assert!(matches!(
            trace_compile_exhaust.events.first(),
            Some(WasmTraceEvent::ResourceInterruption {
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted { .. }
                ),
                decision: PermissionDecision::Deny,
                ..
            })
        ));

        // 2. OuterSupervisor compilation cost never drains the inner
        //    PinnedDocument execution budget: `exec_cost / 2` triggers inner
        //    ComputeQuotaExhausted even when compilation succeeded, while
        //    granting `Allow` finishes cleanly.
        let inner_tight_budget = exec_cost / 2;
        assert!(inner_tight_budget > 0 && inner_tight_budget < exec_cost);
        let mut mid_limits = DcWasmResourceLimits::default();
        mid_limits.max_instructions_per_step = inner_tight_budget;
        let outer_compile_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(compile_cost.saturating_add(1_000));
        let mid_adm = SystemSupervisorAdmission::admit_execution_kernel(
            mid_limits,
            DcWasmWatchdogLimits::default(),
        )?;
        let mut env_mid_deny = ExecutionContext::new(false)
            .with_system_supervisor_admission(mid_adm.clone())
            .with_outer_supervisor_limits(outer_compile_limits)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let trace_mid_deny = env_mid_deny
            .execute_dc_document_default_with_trace(
                &doc,
                &empty_in,
                &custom_res,
            )?;
        assert!(trace_mid_deny.result.broke_out_early);

        // Granting `Allow` on `ExcessiveCompute` resumes and finishes cleanly!
        let mut env_mid_allow = ExecutionContext::new(false)
            .with_system_supervisor_admission(mid_adm)
            .with_outer_supervisor_limits(outer_compile_limits)
            .with_compute_quota_grant(exec_cost)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            );
        let trace_mid_allow = env_mid_allow
            .execute_dc_document_default_with_trace(
                &doc,
                &empty_in,
                &custom_res,
            )?;
        assert!(!trace_mid_allow.result.broke_out_early);
        assert_eq!(
            trace_mid_allow.result.output.to_dc_string()?.to_string(),
            "Q"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_dc_1936_executes_real_stagel3_via_pinned_self_hosted_wat_converter()
    -> Result<()> {
        use ctb_formats_dcstring::stagel_dc_alloc::{
            DiscoveredStagelFile, ImplStage, reconcile_stagel_and_csv_in_memory,
        };
        use ctb_formats_dcstring::syntax::DatasetRuleResolver;
        use std::collections::BTreeSet;
        use std::path::PathBuf;

        // 1. Real StageL 3 document importing `std/bytes` & `std/math` and using n-ary tuples
        //    + positional `struct`s, compiled via `stagel3_to_wasm.wat` in `SeedGraphIndex::shared()`.
        let shared_sg = SeedGraphIndex::shared()?;
        let shared_res = DatasetRuleResolver::from_seed_graph(shared_sg)?;
        let head_pin = shared_sg.system_block_most_recent_node_id().unwrap();
        let high_adm = admit_high_budget_execution_kernel()?;

        let std_app_src = r#"
use std/bytes: explode implode }.
use std/math: canAdd }.

struct pairTag: l/u8 u32.

v/l/u8/step l/u8/input
    let tup: l/l/u8 b }/parts tupNew: explode b"," /input } canAdd u32:10 u32:20 } }.
    if not field /parts u32:1 } } fault.
    let pairTag/pt structNew pairTag: implode b":" field /parts u32:0 } } u32:1 }.
    let pairTag/pt2 with /pt u32:1 u32:2.
    if ne field /pt2 u32:1 } u32:2 } fault.
    concat field /pt2 u32:0 } b"!ok".
"#;
        let pinned_std_doc =
            sl3_source_to_dc_document(std_app_src, shared_sg, Some(head_pin))?;
        let unpinned_std_doc =
            sl3_source_to_dc_document(std_app_src, shared_sg, None)?;
        let mut std_in = DcMstring::new();
        for ch in "one,two,three".chars() {
            std_in.push_char(DcChar::from(ch));
        }

        let mut env_std_pinned = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_std_pinned = env_std_pinned
            .execute_dc_document_default_with_trace(
                &pinned_std_doc,
                &std_in,
                &shared_res,
            )?;
        assert!(
            !trace_std_pinned.result.broke_out_early,
            "unexpected early interruption on pinned std execution: {:?}",
            trace_std_pinned.events
        );
        assert_eq!(
            trace_std_pinned.result.output.to_dc_string()?.to_string(),
            "one:two:three!ok"
        );

        let mut env_std_unpinned = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_std_unpinned = env_std_unpinned
            .execute_dc_document_default_with_trace(
                &unpinned_std_doc,
                &std_in,
                &shared_res,
            )?;
        assert!(
            !trace_std_unpinned.result.broke_out_early,
            "unexpected early interruption on unpinned std execution: {:?}",
            trace_std_unpinned.events
        );
        assert_eq!(
            trace_std_unpinned.result.output.to_dc_string()?.to_string(),
            "one:two:three!ok"
        );

        // 2. Multi-revision historical pin fidelity across StageL 3 dependencies (`Dc 591` & `Dc 592`):
        let dep_v1_src = "ns demo/ver.\n\npub v/l/u8/tag :: b\"v1:\".\npub v/l/u8/onlyInV1 :: b\"legacy:\".\n";
        let mut files_v1 = vec![DiscoveredStagelFile {
            stage: ImplStage::Stage1,
            disk_path: PathBuf::from("demo/ver.sl3"),
            repo_rel_path:
                "src/formats/dcdata/data-src/stage_1_impls/demo/ver.sl3"
                    .to_owned(),
            psr4_rel_path: "demo/ver.sl3".to_owned(),
            raw_bytes: dep_v1_src.as_bytes().to_vec(),
            source: dep_v1_src.to_owned(),
        }];
        let (v1_nodes, _, _) = reconcile_stagel_and_csv_in_memory(
            Vec::new(),
            &mut files_v1,
            &[],
            &[],
            &BTreeSet::new(),
            None,
        )?;
        let v1_len = v1_nodes.len();
        assert!(v1_len > 0);

        // Revision 2 supersedes `tag` (`b"v1:"` -> `b"v2:"`) via `Dc 591` and retracts `onlyInV1` via `Dc 592`.
        let dep_v2_src = files_v1[0].source.replace("b\"v1:\"", "b\"v2:\"");
        let v2_lines: Vec<&str> = dep_v2_src.lines().collect();
        let only_idx = v2_lines
            .iter()
            .position(|l| l.contains("onlyInV1"))
            .expect("onlyInV1 line must exist");
        let dc_comment_idx = only_idx.checked_sub(1).unwrap();
        assert!(v2_lines[dc_comment_idx].trim_start().starts_with(": @dc "));
        let mut trimmed_v2 = String::new();
        for (i, line) in v2_lines.iter().enumerate() {
            if i != dc_comment_idx && i != only_idx {
                trimmed_v2.push_str(line);
                trimmed_v2.push('\n');
            }
        }
        let mut files_v2 = vec![DiscoveredStagelFile {
            stage: ImplStage::Stage1,
            disk_path: PathBuf::from("demo/ver.sl3"),
            repo_rel_path:
                "src/formats/dcdata/data-src/stage_1_impls/demo/ver.sl3"
                    .to_owned(),
            psr4_rel_path: "demo/ver.sl3".to_owned(),
            raw_bytes: trimmed_v2.as_bytes().to_vec(),
            source: trimmed_v2,
        }];
        let (v2_nodes, _, v2_stats) = reconcile_stagel_and_csv_in_memory(
            v1_nodes,
            &mut files_v2,
            &[],
            &[],
            &BTreeSet::new(),
            None,
        )?;
        assert!(v2_stats.nodes_superseded >= 1);
        assert!(v2_stats.nodes_retracted >= 1);

        let sys_start =
            ctb_formats_dcstring::global_graph_layout::SYSTEM_REGION_START;
        let id_shift = (head_pin + 1) - sys_start;
        let mut combined_nodes = shared_sg.nodes().to_vec();
        let mut pin_v1 = 0u128;
        let mut pin_v2 = 0u128;
        for (idx, mut node) in v2_nodes.into_iter().enumerate() {
            node.id += id_shift;
            for tok in &mut node.tokens {
                if let DcShorthand::Long(lid) = tok
                    && *lid >= sys_start
                {
                    *lid += id_shift;
                }
            }
            if idx + 1 == v1_len {
                pin_v1 = node.id;
            }
            pin_v2 = node.id;
            combined_nodes.push(node);
        }
        assert!(pin_v1 > head_pin && pin_v2 > pin_v1);

        let v1_only_nodes: Vec<ctb_formats_dcstring::LedgerNode> =
            combined_nodes
                .iter()
                .filter(|n| n.id <= pin_v1)
                .cloned()
                .collect();
        let snapshot_v1 = SeedGraphIndex::from_nodes(v1_only_nodes);
        let caller_tag_src =
            "use demo/ver: tag }.\nv/l/u8/step l/u8/inp } concat tag } /inp.\n";
        let raw_tag_body =
            sl3_source_to_dc_document(caller_tag_src, &snapshot_v1, None)?;
        let caller_legacy_src = "use demo/ver: onlyInV1 }.\nv/l/u8/step l/u8/inp } concat onlyInV1 } /inp.\n";
        let raw_legacy_body =
            sl3_source_to_dc_document(caller_legacy_src, &snapshot_v1, None)?;
        let snapshot_v1_arc = std::sync::Arc::new(snapshot_v1);
        let res_v1 = DatasetRuleResolver::from_seed_graph_arc(snapshot_v1_arc)?;
        let custom_sg =
            std::sync::Arc::new(SeedGraphIndex::from_nodes(combined_nodes));
        let custom_res = DatasetRuleResolver::from_seed_graph_arc(custom_sg)?;

        let mut doc_tag_v1_str = DcString::new();
        doc_tag_v1_str
            .push(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc_tag_v1_str.push(DcChar::from_u128(pin_v1));
        doc_tag_v1_str.push_dc_str(&raw_tag_body.to_dc_string()?);
        let doc_tag_v1 = DcMstring::from_dc_str(&doc_tag_v1_str)?;

        let mut doc_tag_v2_str = DcString::new();
        doc_tag_v2_str
            .push(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc_tag_v2_str.push(DcChar::from_u128(pin_v2));
        doc_tag_v2_str.push_dc_str(&raw_tag_body.to_dc_string()?);
        let doc_tag_v2 = DcMstring::from_dc_str(&doc_tag_v2_str)?;

        let mut world_in = DcMstring::new();
        for ch in "world".chars() {
            world_in.push_char(DcChar::from(ch));
        }

        let mut env_v1 = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_v1 = env_v1.execute_dc_document_default_with_trace(
            &doc_tag_v1,
            &world_in,
            &custom_res,
        )?;
        assert_eq!(
            trace_v1.result.output.to_dc_string()?.to_string(),
            "v1:world"
        );

        let mut env_v2 = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_v2 = env_v2.execute_dc_document_default_with_trace(
            &doc_tag_v2,
            &world_in,
            &custom_res,
        )?;
        assert_eq!(
            trace_v2.result.output.to_dc_string()?.to_string(),
            "v2:world"
        );

        // Calling `onlyInV1` succeeds when pinned to `pin_v1` and fails cleanly when pinned to `pin_v2`:
        let mut doc_legacy_v1_str = DcString::new();
        doc_legacy_v1_str
            .push(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc_legacy_v1_str.push(DcChar::from_u128(pin_v1));
        doc_legacy_v1_str.push_dc_str(&raw_legacy_body.to_dc_string()?);
        let doc_legacy_v1 = DcMstring::from_dc_str(&doc_legacy_v1_str)?;

        let mut env_leg_v1 = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_leg_v1 = env_leg_v1.execute_dc_document_default_with_trace(
            &doc_legacy_v1,
            &world_in,
            &custom_res,
        )?;
        assert_eq!(
            trace_leg_v1.result.output.to_dc_string()?.to_string(),
            "legacy:world"
        );

        let mut doc_legacy_v2_str = DcString::new();
        doc_legacy_v2_str
            .push(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
        doc_legacy_v2_str.push(DcChar::from_u128(pin_v2));
        doc_legacy_v2_str.push_dc_str(&raw_legacy_body.to_dc_string()?);
        let doc_legacy_v2 = DcMstring::from_dc_str(&doc_legacy_v2_str)?;

        let mut env_leg_v2 = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        assert!(
            env_leg_v2
                .execute_dc_document_default_with_trace(
                    &doc_legacy_v2,
                    &world_in,
                    &custom_res,
                )
                .is_err(),
            "Retracted StageL dependency routine must be rejected when pinned to pin_v2"
        );

        // Unpinned document recorded when HEAD == `pin_v1` stamps `Dc 1946 = pin_v1`
        // and replays `"v1:world"` even after HEAD advances to `pin_v2` (`"v2:world"`),
        // without mutating `raw_tag_body` tokens.
        assert!(
            SystemSupervisorAdmission::scan_first_pin_description(
                &raw_tag_body,
                &res_v1,
            )?
            .is_none()
        );
        let mut env_unpinned_v1 = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_unpinned_v1 = env_unpinned_v1
            .execute_dc_document_default_with_trace(
                &raw_tag_body,
                &world_in,
                &res_v1,
            )?;
        assert_eq!(
            trace_unpinned_v1.kernel_pin_most_recent_node_id,
            Some(pin_v1)
        );
        assert_eq!(
            trace_unpinned_v1.result.output.to_dc_string()?.to_string(),
            "v1:world"
        );
        let unpinned_log_v1 = crate::WasmReplayLog::from_execution(
            &world_in,
            None,
            env_unpinned_v1.compute_quota_grant,
            &trace_unpinned_v1,
        )?;
        assert_eq!(
            unpinned_log_v1.kernel_pin_most_recent_node_id,
            Some(pin_v1)
        );

        let mut env_unpinned_v2 = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_unpinned_v2 = env_unpinned_v2
            .execute_dc_document_default_with_trace(
                &raw_tag_body,
                &world_in,
                &custom_res,
            )?;
        assert_eq!(
            trace_unpinned_v2.result.output.to_dc_string()?.to_string(),
            "v2:world"
        );

        let mut env_replay_on_v2 = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm);
        let replayed_on_v2 = env_replay_on_v2.replay_dc_document_from_log(
            &raw_tag_body,
            &unpinned_log_v1,
            &custom_res,
        )?;
        assert_eq!(replayed_on_v2.result, trace_unpinned_v1.result);
        assert_eq!(
            replayed_on_v2.result.output.to_dc_string()?.to_string(),
            "v1:world"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_1936_real_stagel3_shared_quota_across_compile_and_exec()
    -> Result<()> {
        use ctb_formats_dcstring::syntax::DatasetRuleResolver;

        let shared_sg = SeedGraphIndex::shared()?;
        let shared_res = DatasetRuleResolver::from_seed_graph(shared_sg)?;
        let head_pin = shared_sg.system_block_most_recent_node_id().unwrap();

        let spin_sl3 = r#"
v/l/u8/step l/u8/inp
    let u32/i u32:0.
    let u64/acc u64:0.
    while lt /i u32:1200
        set /acc wrapAdd /acc conv u64: /i.
        set /i add /i u32:1.
    if eq /acc u64:0 } fault.
    concat /inp b":done".
"#;
        let doc =
            sl3_source_to_dc_document(spin_sl3, shared_sg, Some(head_pin))?;
        let mut input = DcMstring::new();
        for ch in "quota".chars() {
            input.push_char(DcChar::from(ch));
        }

        // Measure `stagel3_to_wasm.wat` compilation cost and resulting target `.WASM` execution cost:
        let high_adm = admit_high_budget_execution_kernel()?;
        let mut probe_limits = DcWasmResourceLimits::default();
        probe_limits.max_instructions_per_step = 100_000_000;
        let probe_quota =
            ctb_formats_dcstring::converters::wasm::SharedWasmTaskQuota::new(
                probe_limits,
            );
        let (compiled_wasm, compiled_pin) = high_adm
            .compile_dc_document_to_wasm_with_shared_quota(
                &doc,
                &shared_res,
                probe_quota.clone(),
            )?;
        assert_eq!(compiled_pin, Some(head_pin));
        let compile_cost = probe_quota.snapshot()?.total_instructions_executed;
        assert!(compile_cost > 10_000);

        let mut probe_session = DcWasmSession::from_dc_wasm_with_resolver(
            &compiled_wasm,
            &input,
            Some(head_pin),
            &shared_res,
        )?;
        let _ = probe_session.step()?;
        let exec_cost = probe_session.total_instructions_executed();
        assert!(exec_cost > 1_000);

        // 1. Budget smaller than `compile_cost`: interrupts with ComputeQuotaExhausted during compilation!
        let mut compile_cap_limits = DcWasmResourceLimits::default();
        compile_cap_limits.max_instructions_per_step = compile_cost / 2;
        let compile_cap_adm =
            SystemSupervisorAdmission::admit_execution_kernel(
                compile_cap_limits,
                DcWasmWatchdogLimits::default(),
            )?;
        let mut env_compile_deny = ExecutionContext::new(false)
            .with_system_supervisor_admission(compile_cap_adm)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let trace_compile_deny = env_compile_deny
            .execute_dc_document_default_with_trace(
                &doc,
                &input,
                &shared_res,
            )?;
        assert!(trace_compile_deny.result.broke_out_early);
        assert!(matches!(
            trace_compile_deny.events.first(),
            Some(WasmTraceEvent::ResourceInterruption {
                interruption: Some(
                    WasmResourceInterruption::ComputeQuotaExhausted { .. }
                ),
                decision: PermissionDecision::Deny,
                ..
            })
        ));

        // 2. OuterSupervisor compilation cost never drains the inner
        //    PinnedDocument execution budget: `exec_cost / 2` triggers inner
        //    ComputeQuotaExhausted even when compilation succeeded, while
        //    granting `Allow` finishes cleanly.
        let inner_tight_budget = exec_cost / 2;
        assert!(inner_tight_budget > 0 && inner_tight_budget < exec_cost);
        let mut mid_limits = DcWasmResourceLimits::default();
        mid_limits.max_instructions_per_step = inner_tight_budget;
        let outer_compile_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(compile_cost.saturating_add(1_000));
        let mid_adm = SystemSupervisorAdmission::admit_execution_kernel(
            mid_limits,
            DcWasmWatchdogLimits::default(),
        )?;
        let mut env_mid_deny = ExecutionContext::new(false)
            .with_system_supervisor_admission(mid_adm.clone())
            .with_outer_supervisor_limits(outer_compile_limits)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Deny,
            );
        let trace_mid_deny = env_mid_deny
            .execute_dc_document_default_with_trace(
                &doc,
                &input,
                &shared_res,
            )?;
        assert!(trace_mid_deny.result.broke_out_early);

        // Granting `Allow` on `ExcessiveCompute` resumes and finishes target execution cleanly!
        let mut env_mid_allow = ExecutionContext::new(false)
            .with_system_supervisor_admission(mid_adm.clone())
            .with_outer_supervisor_limits(outer_compile_limits)
            .with_compute_quota_grant(exec_cost)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            );
        let trace_mid_allow = env_mid_allow
            .execute_dc_document_default_with_trace(
                &doc,
                &input,
                &shared_res,
            )?;
        assert!(!trace_mid_allow.result.broke_out_early);
        assert_eq!(
            trace_mid_allow.result.output.to_dc_string()?.to_string(),
            "quota:done"
        );

        // 3. Continuous `QuotaLayer::OuterSupervisor` across compile + target execution:
        //    an outer budget of `compile_cost + exec_cost / 2` exceeds both `compile_cost`
        //    and `exec_cost` individually if `compile_cost > exec_cost / 2`, yet because
        //    `compile_cost` is deducted continuously, target execution hits `OuterSupervisor`.
        let continuous_outer_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(
                compile_cost.saturating_add(exec_cost / 2),
            );
        let mut env_cont_deny = ExecutionContext::new(false)
            .with_system_supervisor_admission(mid_adm.clone())
            .with_outer_supervisor_limits(continuous_outer_limits)
            .with_compute_quota_grant(exec_cost)
            .with_quota_layer_decision(
                crate::QuotaLayer::PinnedDocument,
                PermissionDecision::Allow,
            )
            .with_quota_layer_decision(
                crate::QuotaLayer::OuterSupervisor,
                PermissionDecision::Deny,
            );
        let trace_cont_deny = env_cont_deny
            .execute_dc_document_default_with_trace(&doc, &input, &shared_res)?;
        assert!(trace_cont_deny.result.broke_out_early);
        assert!(trace_cont_deny.events.iter().any(|ev| matches!(
            ev,
            WasmTraceEvent::ResourceInterruption {
                decision: PermissionDecision::Deny,
                quota_layer: Some(crate::QuotaLayer::OuterSupervisor),
                ..
            }
        )));
        let log_cont_deny = crate::WasmReplayLog::from_execution(
            &input,
            None,
            env_cont_deny.compute_quota_grant,
            &trace_cont_deny,
        )?;
        assert!(
            !log_cont_deny.host_responses.iter().any(|r| matches!(
                r,
                crate::WasmReplayHostResponse::InterruptionTermination(_)
            )),
            "OuterSupervisor Deny must never leak into WasmReplayLog Dc 1952"
        );

        let mut env_cont_allow = ExecutionContext::new(false)
            .with_system_supervisor_admission(mid_adm.clone())
            .with_outer_supervisor_limits(continuous_outer_limits)
            .with_compute_quota_grant(exec_cost)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            );
        let trace_cont_allow = env_cont_allow
            .execute_dc_document_default_with_trace(&doc, &input, &shared_res)?;
        assert!(!trace_cont_allow.result.broke_out_early);
        let log_cont_allow = crate::WasmReplayLog::from_execution(
            &input,
            None,
            env_cont_allow.compute_quota_grant,
            &trace_cont_allow,
        )?;
        let mut env_cont_replay = ExecutionContext::new(false)
            .with_system_supervisor_admission(mid_adm)
            .with_outer_supervisor_limits(continuous_outer_limits)
            .with_compute_quota_grant(exec_cost)
            .with_privilege_decision(
                Privilege::ExcessiveCompute,
                PermissionDecision::Allow,
            );
        let replayed_cont_allow = env_cont_replay.replay_dc_document_from_log(
            &doc,
            &log_cont_allow,
            &shared_res,
        )?;
        assert_eq!(replayed_cont_allow.result, trace_cont_allow.result);
        let live_inner_events: Vec<_> = trace_cont_allow
            .events
            .iter()
            .filter(|ev| {
                !matches!(
                    ev,
                    WasmTraceEvent::ResourceInterruption {
                        decision: PermissionDecision::Allow,
                        quota_layer: Some(crate::QuotaLayer::OuterSupervisor),
                        ..
                    }
                )
            })
            .cloned()
            .collect();
        assert_eq!(replayed_cont_allow.events, live_inner_events);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_1936_executes_real_stager3_via_pinned_f1681_and_f1680_chain()
    -> Result<()> {
        use ctb_formats_dcstring::syntax::DatasetRuleResolver;

        let shared_sg = SeedGraphIndex::shared()?;
        let shared_res = DatasetRuleResolver::from_seed_graph(shared_sg)?;
        let head_pin = shared_sg.system_block_most_recent_node_id().unwrap();

        let stager_adm = admit_high_budget_execution_kernel()?;

        let sr3_src = r#"ns app/kernel_stager.

brand u32/tagId.

struct jobSpec:
    tagId/id.
    i32/offset.

enum jobMode:
    :echo.
    i32/boost.

v/result/i32/evalJob jobSpec/spec jobMode/mode
    immu i32/base conv? i32: unwrap field /spec id:.
    immu i32/sum add? /base field /spec offset:.
    match /mode
        case echo: result/i32:ok /sum.
        case boost i32/k: add /sum /k.

pub v/l/u8/step l/u8/input
    immu jobSpec/spec structNew jobSpec:
        offset: i32:-3
        id: wrap tagId: u32:40
    }.
    immu i32/score unwrapOr evalJob /spec jobMode:boost i32:5 } } i32:0.
    immu s/joined implode ":" explode "," "left,right".
    if and eq /score i32:42 } eq /joined "left:right"
        concat b"sr3:" /input.
    else
        b"bad".
"#;
        let sr_tokens =
            ctb_formats_dcstring::stagel3::seed_linker::sr3_to_dc_tokens_with_seed_graph(
                sr3_src, shared_sg,
            )?;
        let build_sr_doc = |pin: Option<u128>| -> Result<DcMstring> {
            let mut dc_str =
                DcString::with_capacity(sr_tokens.len().saturating_mul(4));
            if let Some(pin_id) = pin {
                dc_str
                    .push(dc::DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
                dc_str.push(DcChar::from_u128(pin_id));
            }
            for &tok in &sr_tokens {
                dc_str.push(tok);
            }
            DcMstring::from_dc_str(&dc_str)
        };
        let pinned_sr_doc = build_sr_doc(Some(head_pin))?;
        let unpinned_sr_doc = build_sr_doc(None)?;

        let mut in_doc = DcMstring::new();
        for ch in "payload".chars() {
            in_doc.push_char(DcChar::from(ch));
        }

        let mut env_pinned = ExecutionContext::new(false)
            .with_system_supervisor_admission(stager_adm.clone());
        let trace_pinned = env_pinned.execute_dc_document_default_with_trace(
            &pinned_sr_doc,
            &in_doc,
            &shared_res,
        )?;
        assert!(
            !trace_pinned.result.broke_out_early,
            "pinned StageR 3 execution broke out early (op={:?}, req_cost={:?}); events: {:?}",
            trace_pinned.last_interrupted_op_ordinal,
            trace_pinned.last_interrupted_op_required_cost,
            trace_pinned.events,
        );
        assert_eq!(
            trace_pinned.result.output.to_dc_string()?.to_string(),
            "sr3:payload"
        );

        // Second execution exercises unpinned head resolution (and verifies cached StageL
        // converter quota accounting under `stager_adm`).
        let mut env_unpinned = ExecutionContext::new(false)
            .with_system_supervisor_admission(stager_adm);
        let trace_unpinned = env_unpinned
            .execute_dc_document_default_with_trace(
                &unpinned_sr_doc,
                &in_doc,
                &shared_res,
            )?;
        assert!(
            !trace_unpinned.result.broke_out_early,
            "unpinned StageR 3 execution broke out early (op={:?}, req_cost={:?}); events: {:?}",
            trace_unpinned.last_interrupted_op_ordinal,
            trace_unpinned.last_interrupted_op_required_cost,
            trace_unpinned.events,
        );
        assert_eq!(
            trace_unpinned.result.output.to_dc_string()?.to_string(),
            "sr3:payload"
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_dc_2608_graph_stager_and_pre_migration_fallback() -> Result<()> {
        use ctb_formats_dcstring::converters::encode_dc_string_literal;
        use ctb_formats_dcstring::syntax::DatasetRuleResolver;

        let shared_sg = SeedGraphIndex::shared()?;
        let dc2608_sh = DcShorthand::from_global_id(
            dc::DC_CONVERT_DC_STRING_TO_WASM.to_u128(),
        );
        let mut cur_sg = std::sync::Arc::clone(shared_sg);
        let mut pre_pin: Option<u128> = None;
        while let Some((val_id, _)) =
            cur_sg.resolve_stagel_decomposition_tokens(dc2608_sh)?
        {
            let mut min_id = val_id;
            for pred in [
                dc::DC_CANONICAL_DECOMPOSITION,
                dc::DC_DECOMPOSITION,
                dc::DC_SEMANTIC_DECOMPOSITION,
            ] {
                let pred_sh = DcShorthand::from_global_id(pred.to_u128());
                for entry in cur_sg.get_multi_properties(dc2608_sh, pred_sh) {
                    min_id = min_id.min(entry.has_a_id);
                }
            }
            let next_pin = min_id
                .checked_sub(1)
                .context("Dc 2608 pre-migration pin underflow")?;
            pre_pin = Some(next_pin);
            cur_sg = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                next_pin,
            )?;
        }
        let pre_pin = pre_pin.context(
            "Expected active StageR 3 decomposition on Dc 2608 at HEAD",
        )?;
        assert!(
            cur_sg
                .resolve_stagel_decomposition_tokens(dc2608_sh)?
                .is_none()
        );

        let tiny_sl3 = "v/l/u8/step l/u8/input :: concat b\"ok:\" /input.\n";
        let doc_unpinned =
            sl3_source_to_dc_document(tiny_sl3, shared_sg, None)?;
        let doc_pre_pinned =
            sl3_source_to_dc_document(tiny_sl3, &cur_sg, Some(pre_pin))?;
        let doc_chars: Vec<DcChar> =
            doc_unpinned.to_dc_string()?.chars().collect();
        let encoded_doc_lit = encode_dc_string_literal(&doc_chars);
        let mut call_tokens = vec![dc::DC_CONVERT_DC_STRING_TO_WASM];
        for ch in encoded_doc_lit.to_dc_string()?.chars() {
            call_tokens.push(ch);
        }

        let mut input_hi = DcMstring::new();
        for ch in "hi".chars() {
            input_hi.push_char(DcChar::from(ch));
        }

        let high_adm = admit_high_budget_execution_kernel()?;
        assert!(
            std::ptr::eq(
                ctb_formats_dcstring::syntax::default_syntax_resolver()
                    .seed_graph()
                    .context("Missing default seed graph")?,
                shared_sg.as_ref(),
            ),
            "default_syntax_resolver() must share the process-wide SeedGraphIndex::shared() Arc without cloning"
        );
        let head_res = DatasetRuleResolver::from_seed_graph(shared_sg)?;
        let pre_res = DatasetRuleResolver::from_seed_graph(&cur_sg)?;

        // 1. HEAD pin compiles Dc 2608 via its StageR 3 graph implementation.
        assert!(
            shared_sg
                .resolve_stagel_decomposition_tokens(dc2608_sh)?
                .is_some(),
            "HEAD pin must have an active StageR 3 decomposition on Dc 2608"
        );
        let mut env_head = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_head = env_head.execute_dc_document_default_with_trace(
            &doc_unpinned,
            &input_hi,
            &head_res,
        )?;
        assert!(
            !trace_head.result.broke_out_early,
            "HEAD graph StageR 3 Dc 2608 execution broke out early: {:?}",
            trace_head.events
        );
        assert_eq!(
            trace_head.result.output.to_dc_string()?.to_string(),
            "ok:hi"
        );

        // 2. Pre-migration pin lacks a local Dc 2608 decomposition at `pre_pin`,
        //    and resolves cleanly via the frozen PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID
        //    in-graph StageR 3 implementation against `pre_res`.
        assert!(
            ctb_formats_dcstring::converters::wasm::run_graph_stager_dc_2608_with_quota(
                &call_tokens,
                &pre_res,
                None,
            )?
            .is_some(),
            "Pre-migration pin must resolve via frozen PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID in-graph StageR 3 Dc 2608"
        );
        let mut env_pre_res = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_pre_res = env_pre_res
            .execute_dc_document_default_with_trace(
                &doc_unpinned,
                &input_hi,
                &pre_res,
            )?;
        assert!(
            !trace_pre_res.result.broke_out_early,
            "Pre-migration resolver execution broke out early: {:?}",
            trace_pre_res.events
        );
        assert_eq!(
            trace_pre_res.result.output.to_dc_string()?.to_string(),
            "ok:hi"
        );

        let mut env_pre_doc = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm.clone());
        let trace_pre_doc = env_pre_doc
            .execute_dc_document_default_with_trace(
                &doc_pre_pinned,
                &input_hi,
                &head_res,
            )?;
        assert!(
            !trace_pre_doc.result.broke_out_early,
            "Pre-migration Dc 641 pinned document execution broke out early: {:?}",
            trace_pre_doc.events
        );
        assert_eq!(
            trace_pre_doc.result.output.to_dc_string()?.to_string(),
            "ok:hi"
        );

        let mut env_pre_doc_default = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm);
        let trace_pre_doc_default = env_pre_doc_default
            .execute_dc_document_default_with_trace(
                &doc_pre_pinned,
                &input_hi,
                ctb_formats_dcstring::syntax::default_syntax_resolver()
                    .as_ref(),
            )?;
        assert!(
            !trace_pre_doc_default.result.broke_out_early,
            "Pre-migration Dc 641 pinned document execution against default_syntax_resolver broke out early: {:?}",
            trace_pre_doc_default.events
        );
        assert_eq!(
            trace_pre_doc_default
                .result
                .output
                .to_dc_string()?
                .to_string(),
            "ok:hi"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_mixed_wasm_stream_eval_and_bare_opcode_literal_passthrough()
    -> Result<()> {
        let resolver = ctb_formats_dcstring::syntax::default_syntax_resolver();
        let wasm_sub = build_minimal_constant_output_wasm_doc(b'W', 0)?;
        let wasm_chars: Vec<DcChar> = wasm_sub.to_dc_string()?.chars().collect();

        let mut mixed_doc = DcMstring::new();
        mixed_doc.push_char(dc::DC_BEGIN_DOCUMENT);
        mixed_doc.push_str("A:");
        for &ch in &wasm_chars {
            mixed_doc.push_char(ch);
        }
        mixed_doc.push_str(":");
        // Bare unframed WASM opcodes (Dc 647..648) and stray uncompiled code token (Dc 2242)
        // must pass through literally in forgiving mixed-document evaluation.
        mixed_doc.push_char(DcChar::from_short(647));
        mixed_doc.push_char(DcChar::from_short(648));
        mixed_doc.push_char(DcChar::from_short(2242));
        mixed_doc.push_str(":Z");
        // Trailing unclosed Dc 1927 inside Dc 235..Dc 236 must also pass through literally.
        mixed_doc.push_char(dc::DC_BEGIN_WASM_PROGRAM);
        mixed_doc.push_char(dc::DC_END_DOCUMENT);

        let high_adm = SystemSupervisorAdmission::admit_cli_execution_kernel()?;
        let mut ctx = ExecutionContext::new(false)
            .with_system_supervisor_admission(high_adm);
        let empty_in = DcMstring::new();
        let trace = ctx.execute_dc_document_default_with_trace(
            &mixed_doc,
            &empty_in,
            resolver.as_ref(),
        )?;
        assert!(
            !trace.result.broke_out_early,
            "Mixed WASM + bare-opcode document broke out early: {:?}",
            trace.events
        );

        let out_chars: Vec<DcChar> =
            trace.result.output.to_dc_string()?.chars().collect();
        let expected: Vec<DcChar> = vec![
            DcChar::from_u128(u128::from(b'A')),
            DcChar::from_u128(u128::from(b':')),
            DcChar::from_u128(u128::from(b'W')),
            DcChar::from_u128(u128::from(b':')),
            DcChar::from_short(647),
            DcChar::from_short(648),
            DcChar::from_short(2242),
            DcChar::from_u128(u128::from(b':')),
            DcChar::from_u128(u128::from(b'Z')),
            dc::DC_BEGIN_WASM_PROGRAM,
        ];
        assert_eq!(out_chars, expected);
        Ok(())
    }
}
