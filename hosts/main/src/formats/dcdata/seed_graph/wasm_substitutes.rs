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

//! Native WASM substitute target discovery and deterministic transitive closure revision hashing.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

impl SeedGraphIndex {

    /// Auto-discovers all runnable graph Dcs and standalone `.WASM` value nodes active at
    /// this snapshot (`Dc 1936`, active `.WASM`/StageL/StageR `[Dc 302 src dst]` converters,
    /// standalone uncontextualized `.WASM` modules, standalone `pub dc/<shorthand>`
    /// StageL/StageR routines with `(l/u8 -> l/u8)` or `(dcs -> dcs)` signatures, and
    /// unowned standalone `Dc 1927..Dc 1928` value nodes), sorted deterministically by
    /// ascending `(global_id, defining_node_id)`.
    ///
    /// # Errors
    /// Returns an error if `strict` is `true` and any discovered target fails shorthand
    /// global-ID resolution or decomposition inspection.
    pub fn discover_system_wasm_substitute_targets(
        &self,
    ) -> Result<Vec<SystemWasmSubstituteTarget>> {
        self.discover_wasm_substitute_targets_inner_filtered(true, &|_| true)
    }

    /// Discovers only Stage 0 `.WASM` substitute targets (`SupervisorKernel`,
    /// `StandaloneWasm`, `StandaloneWasmValueNode`, and `WasmConverter`) active at
    /// this snapshot without inspecting StageL/StageR routines or computable Dc documents.
    ///
    /// # Errors
    /// Returns an error if `strict` is `true` and any Stage 0 `.WASM` target fails
    /// shorthand global-ID resolution or decomposition inspection.
    pub fn discover_stage0_wasm_substitute_targets(
        &self,
        strict: bool,
    ) -> Result<Vec<SystemWasmSubstituteTarget>> {
        Ok(self
            .discover_wasm_substitute_targets_inner_filtered(strict, &|_| false)?
            .into_iter()
            .filter(|t| {
                matches!(
                    t.kind,
                    SystemWasmSubstituteTargetKind::SupervisorKernel
                        | SystemWasmSubstituteTargetKind::StandaloneWasm
                        | SystemWasmSubstituteTargetKind::StandaloneWasmValueNode { .. }
                        | SystemWasmSubstituteTargetKind::WasmConverter { .. }
                )
            })
            .collect())
    }

    /// Resolves the [`SystemWasmSubstituteTarget`] descriptor for a single `subject`
    /// without inspecting unrelated StageL/StageR graph routines.
    ///
    /// # Errors
    /// Returns an error if `subject` fails shorthand global-ID resolution or
    /// decomposition inspection.
    pub fn discover_system_wasm_substitute_target_for_subject(
        &self,
        subject: DcShorthand,
    ) -> Result<Option<SystemWasmSubstituteTarget>> {
        let target_gid = subject.to_global_id()?;
        let targets = self.discover_wasm_substitute_targets_inner_filtered(
            true,
            &|gid| gid == target_gid,
        )?;
        Ok(targets.into_iter().find(|t| t.subject == subject))
    }

    pub(super) fn discover_wasm_substitute_targets_inner_filtered(
        &self,
        strict: bool,
        include_stagel_subject_gid: &(dyn Fn(u128) -> bool + Sync),
    ) -> Result<Vec<SystemWasmSubstituteTarget>> {
        use crate::stagel3::stager_runner::{
            StandaloneGraphRoutineKind, inspect_standalone_graph_routine,
        };

        let mut targets: Vec<SystemWasmSubstituteTarget> = Vec::new();
        let mut seen_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
        let mut owned_value_node_ids: HashSet<u128> = HashSet::new();
        for vals in self.has_val_stmt_ids_by_has_a.values() {
            for &(_, val_tok) in vals {
                if let DcShorthand::Long(vid) = val_tok {
                    owned_value_node_ids.insert(vid);
                }
            }
        }
        for (&(_, _, val_tok), _) in &self.active_multi_props {
            if let DcShorthand::Long(vid) = val_tok {
                owned_value_node_ids.insert(vid);
            }
        }
        for &(_, _, val_tok) in self.active_single_props.values() {
            if let DcShorthand::Long(vid) = val_tok {
                owned_value_node_ids.insert(vid);
            }
        }

        // 1. Active single-step converters (`list_all_active_converter_steps`).
        let converter_steps = match self.list_all_active_converter_steps() {
            Ok(steps) => steps,
            Err(err) if !strict => {
                warn_fmt!(
                    "Skipping converter discovery at historical snapshot {:?}: {err:#}",
                    self.system_block_most_recent_node_id
                );
                Vec::new()
            }
            Err(err) => return Err(err),
        };
        for step in converter_steps {
            let step_gid = step.subject.to_global_id()?;
            let kind = match step.body {
                ActiveConverterBody::Wasm(_) => {
                    if !seen_subjects.insert(step.subject) {
                        continue;
                    }
                    SystemWasmSubstituteTargetKind::WasmConverter {
                        src: step.src,
                        dst: step.dst,
                    }
                }
                ActiveConverterBody::StageL(tokens) => {
                    if !seen_subjects.insert(step.subject) {
                        continue;
                    }
                    if !include_stagel_subject_gid(step_gid) {
                        continue;
                    }
                    let inspected = match inspect_standalone_graph_routine(
                        self,
                        step.subject,
                    ) {
                        Ok(v) => v,
                        Err(err) if !strict => {
                            warn_fmt!(
                                "Skipping historical StageL/StageR converter {} at {:?}: {err:#}",
                                step.subject,
                                self.system_block_most_recent_node_id
                            );
                            continue;
                        }
                        Err(err) => return Err(err),
                    };
                    match inspected {
                        Some(StandaloneGraphRoutineKind::StageLDcs) => {
                            SystemWasmSubstituteTargetKind::StageLRoutineDcs
                        }
                        Some(StandaloneGraphRoutineKind::StageRDcs) => {
                            SystemWasmSubstituteTargetKind::StageRRoutineDcs
                        }
                        Some(StandaloneGraphRoutineKind::StageRBytes) => {
                            SystemWasmSubstituteTargetKind::StageRConverter {
                                src: step.src,
                                dst: step.dst,
                            }
                        }
                        Some(StandaloneGraphRoutineKind::StageLBytes) => {
                            SystemWasmSubstituteTargetKind::StageLConverter {
                                src: step.src,
                                dst: step.dst,
                            }
                        }
                        None => {
                            let stripped =
                                crate::stagel3::dc_tokens::strip_comment_frames(
                                    &tokens,
                                );
                            let is_stager = stripped
                                .first()
                                .copied()
                                .is_some_and(|t| {
                                    self.token_fills_canonical_or_equiv_role(
                                        t.to_u128(),
                                        crate::syntax::DcRole::BeginStagerModule,
                                    )
                                });
                            if is_stager {
                                SystemWasmSubstituteTargetKind::StageRConverter {
                                    src: step.src,
                                    dst: step.dst,
                                }
                            } else {
                                SystemWasmSubstituteTargetKind::StageLConverter {
                                    src: step.src,
                                    dst: step.dst,
                                }
                            }
                        }
                    }
                }
            };
            let defining_node_id = self
                .resolve_active_decomposition_defining_node_id(step.subject);
            targets.push(SystemWasmSubstituteTarget {
                subject: step.subject,
                global_id: step_gid,
                defining_node_id,
                kind,
            });
        }

        // Collect all active subjects owning a canonical/decomposition/semantic decomposition.
        let mut decomp_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
        for (&(subj, prop, _), &(has_a_id, has_val_id)) in
            &self.active_multi_props
        {
            if prop != sh(DC_CANONICAL_DECOMPOSITION)
                && prop != sh(DC_DECOMPOSITION)
                && prop != sh(DC_SEMANTIC_DECOMPOSITION)
            {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && (has_a_id > pin_id || has_val_id > pin_id)
            {
                continue;
            }
            if let DcShorthand::Long(nid) = subj
                && let Some(pin_id) = self.system_block_most_recent_node_id
                && nid > pin_id
            {
                continue;
            }
            decomp_subjects.insert(subj);
        }

        let decomp_props = [
            sh(DC_CANONICAL_DECOMPOSITION),
            sh(DC_DECOMPOSITION),
            sh(DC_SEMANTIC_DECOMPOSITION),
        ];

        // 2. Standalone uncontextualized `.WASM` modules on subjects.
        let kernel_sh = sh(DC_DC_DOCUMENT_EXECUTION_KERNEL);
        for &subj in &decomp_subjects {
            if seen_subjects.contains(&subj) {
                continue;
            }
            let has_active_wasm_decomp = decomp_props.iter().any(|&p_sh| {
                self.get_multi_properties(subj, p_sh).into_iter().any(|entry| {
                    self.get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                        && matches!(entry.value, DcShorthand::Long(nid) if self.get_active_node(nid).is_some_and(|n| Self::tokens_start_wasm_definition(&n.tokens)))
                })
            });
            if !has_active_wasm_decomp {
                continue;
            }
            let resolved_helper = match self.resolve_wasm_helper_shorthand(subj)
            {
                Ok(v) => v,
                Err(err) if !strict => {
                    warn_fmt!(
                        "Skipping historical WASM subject {subj} at {:?}: {err:#}",
                        self.system_block_most_recent_node_id
                    );
                    continue;
                }
                Err(err) => return Err(err),
            };
            let Some((direct_node_id, tokens)) = resolved_helper else {
                continue;
            };
            if direct_node_id.is_none()
                || !Self::tokens_start_wasm_definition(tokens)
            {
                continue;
            }
            if let DcShorthand::Long(nid) = subj
                && let Some(pin_id) = self.system_block_most_recent_node_id
                && nid > pin_id
            {
                continue;
            }
            seen_subjects.insert(subj);
            let use_supervisor_kernel = subj == kernel_sh
                && self
                    .resolve_trusted_system_supervisor_bootstrap_tokens(&[subj])
                    .is_ok();
            let kind = if use_supervisor_kernel {
                SystemWasmSubstituteTargetKind::SupervisorKernel
            } else {
                SystemWasmSubstituteTargetKind::StandaloneWasm
            };
            // Reason for fallback: direct_node_id is checked Some above, with decomposition lookup as secondary fallback.
            let defining_node_id = direct_node_id.unwrap_or_else(|| {
                self.resolve_active_decomposition_defining_node_id(subj)
            });
            targets.push(SystemWasmSubstituteTarget {
                subject: subj,
                global_id: subj.to_global_id()?,
                defining_node_id,
                kind,
            });
        }

        // 3. Universal 2-pass character-class + 1-layer decomposition discovery across
        // all live StageL/StageR runnable `(l/u8 -> l/u8)` and `(dcs -> dcs)` routines
        // (`Short`, `Format`, and `Long` subjects uniformly — no hardcoded symbol lists!)
        // plus standalone computable Dc document characters/entities (`ComputableDcDocument`).
        for &subj in &decomp_subjects {
            if seen_subjects.contains(&subj) {
                continue;
            }
            if let DcShorthand::Long(nid) = subj
                && !self.is_node_active(nid)
            {
                continue;
            }
            let subj_gid = subj.to_global_id()?;
            if !include_stagel_subject_gid(subj_gid) {
                continue;
            }
            let has_active_control_decomp = decomp_props.iter().any(|&p_sh| {
                self.get_multi_properties(subj, p_sh).into_iter().any(|entry| {
                    self.get_direct_objects(
                        sh(DC_IN_CONTEXT_OF),
                        DcShorthand::Long(entry.has_a_id),
                    )
                    .is_empty()
                        && matches!(entry.value, DcShorthand::Long(nid) if self.get_active_node(nid).is_some_and(|n| {
                            !n.tokens.is_empty()
                                && self.expand_interned_string_nodes(&n.tokens).iter().any(|&t| self.token_has_non_unicode_control_class(t))
                        }))
                })
            });
            if !has_active_control_decomp {
                continue;
            }
            let mut stagel_decomp_tokens: Option<&[DcShorthand]> = None;
            'find_sl_decomp: for &p_sh in &decomp_props {
                for entry in self.get_multi_properties(subj, p_sh) {
                    if self
                        .get_direct_objects(
                            sh(DC_IN_CONTEXT_OF),
                            DcShorthand::Long(entry.has_a_id),
                        )
                        .is_empty()
                        && let DcShorthand::Long(nid) = entry.value
                        && let Some(n) = self.get_active_node(nid)
                        && self.tokens_are_stagel_item_or_module(&n.tokens)
                    {
                        stagel_decomp_tokens = Some(&n.tokens);
                        break 'find_sl_decomp;
                    }
                }
            }
            if let Some(raw_sl_tokens) = stagel_decomp_tokens {
                // Fast O(1) structural pre-filter matching `bundler_entry.sr3`'s
                // `inspectStandaloneGraphRoutine` (`l/u8 -> l/u8` or `dcs -> dcs`)
                // so structs, enums, brands, constants, private helpers, and non-ABI
                // routines skip the `Dc 1939` host-bridge round-trip.
                let stripped_nc: Vec<DcShorthand> = {
                    let mut out = Vec::with_capacity(8);
                    let mut idx = 0usize;
                    while idx < raw_sl_tokens.len() && out.len() < 7 {
                        let Some(&t) = raw_sl_tokens.get(idx) else {
                            break;
                        };
                        if matches!(t, DcShorthand::Short(245 | 247)) {
                            idx = idx.saturating_add(1);
                            while let Some(&ct) = raw_sl_tokens.get(idx) {
                                idx = idx.saturating_add(1);
                                if ct == DcShorthand::Short(248) {
                                    break;
                                }
                            }
                            continue;
                        }
                        if matches!(t, DcShorthand::Short(246 | 249)) {
                            let mut depth = 1usize;
                            idx = idx.saturating_add(1);
                            while let Some(&ct) = raw_sl_tokens.get(idx) {
                                idx = idx.saturating_add(1);
                                if matches!(ct, DcShorthand::Short(246 | 249)) {
                                    depth = depth.saturating_add(1);
                                } else if ct == DcShorthand::Short(250) {
                                    depth = depth.saturating_sub(1);
                                    if depth == 0 {
                                        break;
                                    }
                                }
                            }
                            continue;
                        }
                        out.push(t);
                        idx = idx.saturating_add(1);
                    }
                    out
                };
                let head_after_tag = if stripped_nc.first()
                    == Some(&DcShorthand::Short(2006))
                {
                    stripped_nc.get(1)
                } else {
                    stripped_nc.first()
                };
                if matches!(
                    head_after_tag,
                    Some(DcShorthand::Short(
                        2199 | 2200 | 2217 | 2223 | 2224 | 2230 | 2231
                    ))
                ) {
                    continue;
                }
                if stripped_nc.first() == Some(&DcShorthand::Short(2203)) {
                    if stripped_nc.get(1) != Some(&DcShorthand::Short(517)) {
                        continue;
                    }
                    let ret_idx = if stripped_nc.get(2)
                        == Some(&DcShorthand::Short(2202))
                    {
                        4usize
                    } else {
                        3usize
                    };
                    let is_dcs_ret =
                        stripped_nc.get(ret_idx) == Some(&DcShorthand::Short(264));
                    let is_bytes_ret = stripped_nc
                        .get(ret_idx..ret_idx.saturating_add(2))
                        == Some(&[
                            DcShorthand::Short(2576),
                            DcShorthand::Format(203),
                        ]);
                    if !is_dcs_ret && !is_bytes_ret {
                        continue;
                    }
                }
                if stripped_nc.first() == Some(&DcShorthand::Short(2240)) {
                    let is_bytes_sig = stripped_nc.get(1..6)
                        == Some(&[
                            DcShorthand::Short(2576),
                            DcShorthand::Format(203),
                            DcShorthand::Short(2205),
                            DcShorthand::Short(2576),
                            DcShorthand::Format(203),
                        ]);
                    let is_dcs_sig = stripped_nc.get(1..4)
                        == Some(&[
                            DcShorthand::Short(264),
                            DcShorthand::Short(2205),
                            DcShorthand::Short(264),
                        ]);
                    if !is_bytes_sig && !is_dcs_sig {
                        continue;
                    }
                }
                let inspected =
                    match inspect_standalone_graph_routine(self, subj) {
                        Ok(v) => v,
                        Err(err) if !strict => {
                            warn_fmt!(
                                "Skipping historical StageL/StageR routine {subj} at {:?}: {err:#}",
                                self.system_block_most_recent_node_id
                            );
                            continue;
                        }
                        Err(err) => return Err(err),
                    };
                let Some(routine_kind) = inspected else {
                    continue;
                };
                let kind = match routine_kind {
                    StandaloneGraphRoutineKind::StageLBytes => {
                        SystemWasmSubstituteTargetKind::StageLRoutineBytes
                    }
                    StandaloneGraphRoutineKind::StageRBytes => {
                        SystemWasmSubstituteTargetKind::StageRRoutineBytes
                    }
                    StandaloneGraphRoutineKind::StageLDcs => {
                        SystemWasmSubstituteTargetKind::StageLRoutineDcs
                    }
                    StandaloneGraphRoutineKind::StageRDcs => {
                        SystemWasmSubstituteTargetKind::StageRRoutineDcs
                    }
                };
                seen_subjects.insert(subj);
                let defining_node_id =
                    self.resolve_active_decomposition_defining_node_id(subj);
                targets.push(SystemWasmSubstituteTarget {
                    subject: subj,
                    global_id: subj_gid,
                    defining_node_id,
                    kind,
                });
                continue;
            }

            if let Some((defining_node_id, _)) =
                self.resolve_computable_dc_document_decomposition_tokens(subj)?
            {
                seen_subjects.insert(subj);
                targets.push(SystemWasmSubstituteTarget {
                    subject: subj,
                    global_id: subj_gid,
                    defining_node_id,
                    kind: SystemWasmSubstituteTargetKind::ComputableDcDocument,
                });
            }
        }

        // 4. Unowned standalone active `Dc 1927..Dc 1928` `.WASM` value nodes (for arbitrary node slices).
        for node in &self.nodes {
            if self.inactive_ids.contains(&node.id)
                || owned_value_node_ids.contains(&node.id)
            {
                continue;
            }
            if let Some(pin_id) = self.system_block_most_recent_node_id
                && node.id > pin_id
            {
                continue;
            }
            if node.tokens.first().copied() == Some(sh(DC_BEGIN_WASM_PROGRAM))
                && node.tokens.last().copied() == Some(sh(DC_END_WASM_PROGRAM))
            {
                let subj = DcShorthand::Long(node.id);
                if seen_subjects.insert(subj) {
                    targets.push(SystemWasmSubstituteTarget {
                        subject: subj,
                        global_id: subj.to_global_id()?,
                        defining_node_id: node.id,
                        kind:
                            SystemWasmSubstituteTargetKind::StandaloneWasmValueNode {
                                node_id: node.id,
                            },
                    });
                }
            }
        }

        targets.sort_by(|a, b| {
            a.global_id
                .cmp(&b.global_id)
                .then_with(|| a.defining_node_id.cmp(&b.defining_node_id))
        });
        Ok(targets)
    }

    /// Computes the deterministic SHA-256 closure digest (`[u8; 32]`) of a
    /// [`SystemWasmSubstituteTarget`] across its active source and compiler dependencies
    /// in this [`SeedGraphIndex`] snapshot.
    ///
    /// # Errors
    /// Returns an error if `target`'s active decomposition or converter chain is missing.
    pub fn compute_substitute_target_revision_sha256(
        &self,
        target: &SystemWasmSubstituteTarget,
    ) -> Result<[u8; 32]> {
        self.compute_substitute_target_revision_sha256_inner(target, None)
    }

    #[allow(
        clippy::too_many_lines,
        reason = "Handles all WASM, StageL, and StageR substitute target kinds uniformly with optional dependency-footprint recording"
    )]
    pub(super) fn compute_substitute_target_revision_sha256_inner(
        &self,
        target: &SystemWasmSubstituteTarget,
        mut watch_out: Option<(
            &mut HashSet<DcShorthand>,
            &mut HashSet<Vec<u32>>,
        )>,
    ) -> Result<[u8; 32]> {
        fn push_sh_bytes(buf: &mut Vec<u8>, tok: DcShorthand) -> Result<()> {
            buf.extend_from_slice(&tok.to_global_id()?.to_le_bytes());
            Ok(())
        }
        fn record_bundled_footprint(
            chars: &[DcChar],
            watch_dcs: &mut HashSet<DcShorthand>,
            watch_fp_sigs: &mut HashSet<Vec<u32>>,
        ) {
            use crate::dc::{
                DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_LIST,
                DC_BEGIN_LITERAL, DC_BEGIN_USE_IMPORT, DC_EM3_MODULE_PATH,
                DC_END_FORMAT_REPRESENTATION, DC_END_LIST, DC_END_LITERAL,
                DC_FILE_PATH_DELIMITER, DC_LIST_ELEMENT_SEPARATOR,
                DC_NAMESPACE_DECL,
            };
            watch_dcs.insert(DcShorthand::Short(2580));
            let mut idx = 0usize;
            while let Some(&ch) = chars.get(idx) {
                let sh_tok = DcShorthand::from_global_id(ch.to_u128());
                watch_dcs.insert(sh_tok);
                if sh_tok == DcShorthand::Short(2535) {
                    watch_dcs.insert(DcShorthand::Short(2536));
                } else if sh_tok == DcShorthand::Short(2536) {
                    watch_dcs.insert(DcShorthand::Short(2535));
                }
                if (ch == DC_NAMESPACE_DECL || ch == DC_BEGIN_USE_IMPORT)
                    && let Some(&next_ch) = chars.get(idx.saturating_add(1))
                {
                    if next_ch == DC_EM3_MODULE_PATH
                        && chars.get(idx.saturating_add(2))
                            == Some(&DC_BEGIN_LIST)
                    {
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(2);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == DC_BEGIN_LIST {
                                depth = depth.saturating_add(1);
                            } else if fch == DC_END_LIST {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_LIST_ELEMENT_SEPARATOR {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    } else if next_ch == DC_BEGIN_FORMAT_REPRESENTATION
                        || next_ch == DC_BEGIN_LITERAL
                    {
                        let close_ch =
                            if next_ch == DC_BEGIN_FORMAT_REPRESENTATION {
                                DC_END_FORMAT_REPRESENTATION
                            } else {
                                DC_END_LITERAL
                            };
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(1);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == next_ch {
                                depth = depth.saturating_add(1);
                            } else if fch == close_ch {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_FILE_PATH_DELIMITER {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    }
                }
                idx = idx.saturating_add(1);
            }
        }
        fn push_dc_chars(
            buf: &mut Vec<u8>,
            chars: &[DcChar],
            watch: &mut Option<(
                &mut HashSet<DcShorthand>,
                &mut HashSet<Vec<u32>>,
            )>,
        ) {
            if let Some((wd, wfp)) = watch.as_mut() {
                record_bundled_footprint(chars, wd, wfp);
            }
            let stripped =
                crate::stagel3::dc_tokens::strip_comment_frames(chars);
            // Reason for fallback: slice length in memory never exceeds u64::MAX on 32/64-bit targets.
            let len_u64 = u64::try_from(stripped.len()).unwrap_or(u64::MAX);
            buf.extend_from_slice(&len_u64.to_le_bytes());
            for ch in stripped {
                buf.extend_from_slice(&ch.to_u128().to_le_bytes());
            }
        }
        fn push_expanded_wasm_tokens(
            sg: &SeedGraphIndex,
            buf: &mut Vec<u8>,
            tokens: &[DcShorthand],
            visited: &mut HashSet<DcShorthand>,
            watch: &mut Option<(
                &mut HashSet<DcShorthand>,
                &mut HashSet<Vec<u32>>,
            )>,
        ) -> Result<()> {
            if let Some((wd, _)) = watch.as_mut() {
                for &raw_tok in tokens {
                    wd.insert(raw_tok);
                }
            }
            let expanded = sg.expand_interned_string_nodes(tokens);
            // Reason for fallback: slice length in memory never exceeds u64::MAX on 32/64-bit targets.
            let len_u64 = u64::try_from(expanded.len()).unwrap_or(u64::MAX);
            buf.extend_from_slice(&len_u64.to_le_bytes());
            for tok in expanded {
                if let Some((wd, _)) = watch.as_mut() {
                    wd.insert(tok);
                }
                push_sh_bytes(buf, tok)?;
                if visited.insert(tok)
                    && let Some((_, _, _, helper_toks)) =
                        sg.resolve_active_wasm_definition_entry(tok)
                {
                    buf.push(0xE1);
                    push_expanded_wasm_tokens(
                        sg,
                        buf,
                        &helper_toks,
                        visited,
                        watch,
                    )?;
                }
            }
            Ok(())
        }

        if let Some((wd, _)) = watch_out.as_mut() {
            wd.insert(target.subject);
        }

        let mut buf: Vec<u8> = Vec::with_capacity(512);
        buf.extend_from_slice(&target.global_id.to_le_bytes());
        let target_dc = DcChar::from_u128(target.global_id);
        match &target.kind {
            SystemWasmSubstituteTargetKind::SupervisorKernel => {
                buf.push(1);
                let resolved = self
                    .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                        target.subject,
                    ])?;
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    &resolved.definition_tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StandaloneWasm => {
                buf.push(2);
                let (_, tokens) = self
                    .resolve_wasm_helper_shorthand(target.subject)?
                    .with_context(|| {
                        format!(
                            "Target {} missing active standalone WASM decomposition",
                            target.subject
                        )
                    })?;
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StandaloneWasmValueNode {
                node_id,
            } => {
                buf.push(3);
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(DcShorthand::Long(*node_id));
                }
                let node = self.get_active_node(*node_id).with_context(|| {
                    format!(
                        "Standalone WASM value node l{node_id} missing from snapshot"
                    )
                })?;
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    &node.tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::WasmConverter { src, dst } => {
                buf.push(4);
                push_sh_bytes(&mut buf, *src)?;
                push_sh_bytes(&mut buf, *dst)?;
                let step = self
                    .list_all_active_converter_steps()?
                    .into_iter()
                    .find(|s| s.subject == target.subject)
                    .with_context(|| {
                        format!(
                            "WASM converter {} missing from snapshot",
                            target.subject
                        )
                    })?;
                let ActiveConverterBody::Wasm(tokens) = step.body else {
                    bail!("Converter {} is not .WASM", target.subject);
                };
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    tokens,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StageLConverter { .. }
            | SystemWasmSubstituteTargetKind::StageLRoutineBytes => {
                buf.push(5);
                if !self.try_push_fast_stagel_closure_digest(
                    target.subject,
                    &[],
                    &mut buf,
                    &mut watch_out,
                )? {
                    let entry_tokens =
                        crate::stagel3::seed_linker::build_entry_module_for_graph_routine_dc(
                            target_dc, self,
                        )?;
                    let bundled =
                        crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                            &entry_tokens,
                            self,
                        )?;
                    push_dc_chars(&mut buf, &bundled, &mut watch_out);
                }
                let (conv_def_id, conv_toks) = self
                    .resolve_active_converter_routine(
                        sh(DC_BEGIN_MODULE),
                        sh(DC_BEGIN_WASM_PROGRAM),
                    )?
                    .context(
                        "Missing active StageL -> WASM converter routine in snapshot",
                    )?;
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(DcShorthand::Long(conv_def_id));
                }
                let mut visited = HashSet::new();
                push_expanded_wasm_tokens(
                    self,
                    &mut buf,
                    conv_toks,
                    &mut visited,
                    &mut watch_out,
                )?;
            }
            SystemWasmSubstituteTargetKind::StageRConverter { .. }
            | SystemWasmSubstituteTargetKind::StageRRoutineBytes
            | SystemWasmSubstituteTargetKind::StageLRoutineDcs
            | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
                const STAGER_STDLIB_NS: &[&str] = &[
                    "std/i128",
                    "std/u128",
                    "std/dc_val",
                    "std/bigint",
                    "std/rat",
                    "std/dcmst",
                    "std/dcs",
                ];
                let is_dcs_abi = matches!(
                    target.kind,
                    SystemWasmSubstituteTargetKind::StageLRoutineDcs
                        | SystemWasmSubstituteTargetKind::StageRRoutineDcs
                );
                buf.push(if is_dcs_abi { 6 } else { 7 });
                if !self.try_push_fast_stagel_closure_digest(
                    target.subject,
                    STAGER_STDLIB_NS,
                    &mut buf,
                    &mut watch_out,
                )? {
                    let entry_tokens = if is_dcs_abi {
                        crate::stagel3::seed_linker::build_stager_dcs_entry_module_for_graph_routine_dc(
                            target_dc, self,
                        )?
                    } else {
                        crate::stagel3::seed_linker::build_stager_bytes_entry_module_for_graph_routine_dc(
                            target_dc, self,
                        )?
                    };
                    let bundled =
                        crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                            &entry_tokens,
                            self,
                        )?;
                    push_dc_chars(&mut buf, &bundled, &mut watch_out);
                }
                let chain = self
                    .resolve_active_converter_chain(
                        sh(DC_BEGIN_STAGER_MODULE),
                        sh(DC_BEGIN_WASM_PROGRAM),
                    )?
                    .context(
                        "Missing active StageR -> WASM converter chain in snapshot",
                    )?;
                for step in &chain {
                    if let Some((wd, _)) = watch_out.as_mut() {
                        wd.insert(step.subject);
                    }
                    push_sh_bytes(&mut buf, step.subject)?;
                    match &step.body {
                        ActiveConverterBody::Wasm(toks) => {
                            let mut visited = HashSet::new();
                            push_expanded_wasm_tokens(
                                self,
                                &mut buf,
                                toks,
                                &mut visited,
                                &mut watch_out,
                            )?;
                        }
                        ActiveConverterBody::StageL(_) => {
                            if !self.try_push_fast_stagel_closure_digest(
                                step.subject,
                                &[],
                                &mut buf,
                                &mut watch_out,
                            )? {
                                let step_dc = DcChar::from_u128(
                                    step.subject.to_global_id()?,
                                );
                                let step_entry = crate::stagel3::seed_linker::build_entry_module_for_graph_routine_dc(
                                    step_dc,
                                    self,
                                )?;
                                let full = crate::stagel3::seed_linker::bundle_dc_module_dependencies(
                                    &step_entry,
                                    self,
                                )?;
                                push_dc_chars(
                                    &mut buf,
                                    &full,
                                    &mut watch_out,
                                );
                            }
                        }
                    }
                }
            }
            SystemWasmSubstituteTargetKind::ComputableDcDocument => {
                const STAGER_STDLIB_NS: &[&str] = &[
                    "std/i128",
                    "std/u128",
                    "std/dc_val",
                    "std/bigint",
                    "std/rat",
                    "std/dcmst",
                    "std/dcs",
                ];
                buf.push(8);
                let (def_node_id, doc_chars) = self
                    .resolve_computable_dc_document_decomposition_tokens(
                        target.subject,
                    )?
                    .with_context(|| {
                        format!(
                            "Computable Dc document {} missing active decomposition",
                            target.subject
                        )
                    })?;
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(DcShorthand::Long(def_node_id));
                }
                push_dc_chars(&mut buf, &doc_chars, &mut watch_out);
                let f1682_sh = DcShorthand::Format(1682);
                if let Some((wd, _)) = watch_out.as_mut() {
                    wd.insert(f1682_sh);
                }
                push_sh_bytes(&mut buf, f1682_sh)?;
                let _ = self.try_push_fast_stagel_closure_digest(
                    f1682_sh,
                    STAGER_STDLIB_NS,
                    &mut buf,
                    &mut watch_out,
                )?;
                let chain = self
                    .resolve_active_converter_chain(
                        sh(DC_BEGIN_STAGER_MODULE),
                        sh(DC_BEGIN_WASM_PROGRAM),
                    )?
                    .context(
                        "Missing active StageR -> WASM converter chain in snapshot",
                    )?;
                for step in &chain {
                    if let Some((wd, _)) = watch_out.as_mut() {
                        wd.insert(step.subject);
                    }
                    push_sh_bytes(&mut buf, step.subject)?;
                }
            }
        }
        Ok(Sha256::digest(&buf).into())
    }

    fn compute_substitute_target_revision_hex(
        &self,
        target: &SystemWasmSubstituteTarget,
    ) -> Result<String> {
        let digest = self.compute_substitute_target_revision_sha256(target)?;
        let mut hex = String::with_capacity(64);
        for b in digest {
            use std::fmt::Write as _;
            let _ = write!(hex, "{b:02x}");
        }
        Ok(hex)
    }

    fn try_push_fast_stagel_closure_digest(
        &self,
        root_subj: DcShorthand,
        extra_namespaces: &[&str],
        buf: &mut Vec<u8>,
        watch_out: &mut Option<(
            &mut HashSet<DcShorthand>,
            &mut HashSet<Vec<u32>>,
        )>,
    ) -> Result<bool> {
        struct StageLItemClosureEntry {
            global_id: u128,
            own_sha256: [u8; 32],
            raw_dcs: Vec<DcShorthand>,
            raw_fp_sigs: Vec<Vec<u32>>,
        }
        struct StageLSnapshotClosureCache {
            items: HashMap<DcShorthand, StageLItemClosureEntry>,
            ns_members: HashMap<Vec<u32>, Vec<DcShorthand>>,
        }

        fn extract_own_ns_sigs(chars: &[DcChar]) -> Vec<Vec<u32>> {
            use crate::dc::{
                DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_LIST,
                DC_BEGIN_LITERAL, DC_EM3_MODULE_PATH,
                DC_END_FORMAT_REPRESENTATION, DC_END_LIST, DC_END_LITERAL,
                DC_FILE_PATH_DELIMITER, DC_LIST_ELEMENT_SEPARATOR,
                DC_NAMESPACE_DECL,
            };
            let mut out = Vec::new();
            let mut idx = 0usize;
            while let Some(&ch) = chars.get(idx) {
                if ch == DC_NAMESPACE_DECL
                    && let Some(&next_ch) = chars.get(idx.saturating_add(1))
                {
                    if next_ch == DC_EM3_MODULE_PATH
                        && chars.get(idx.saturating_add(2))
                            == Some(&DC_BEGIN_LIST)
                    {
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(2);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == DC_BEGIN_LIST {
                                depth = depth.saturating_add(1);
                            } else if fch == DC_END_LIST {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_LIST_ELEMENT_SEPARATOR {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            out.push(sig);
                        }
                    } else if next_ch == DC_BEGIN_FORMAT_REPRESENTATION
                        || next_ch == DC_BEGIN_LITERAL
                    {
                        let close_ch =
                            if next_ch == DC_BEGIN_FORMAT_REPRESENTATION {
                                DC_END_FORMAT_REPRESENTATION
                            } else {
                                DC_END_LITERAL
                            };
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(1);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == next_ch {
                                depth = depth.saturating_add(1);
                            } else if fch == close_ch {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_FILE_PATH_DELIMITER {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            out.push(sig);
                        }
                    }
                }
                idx = idx.saturating_add(1);
            }
            out
        }

        fn record_item_footprint(
            chars: &[DcChar],
        ) -> (Vec<DcShorthand>, Vec<Vec<u32>>) {
            use crate::dc::{
                DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_LIST,
                DC_BEGIN_LITERAL, DC_BEGIN_USE_IMPORT, DC_EM3_MODULE_PATH,
                DC_END_FORMAT_REPRESENTATION, DC_END_LIST, DC_END_LITERAL,
                DC_FILE_PATH_DELIMITER, DC_LIST_ELEMENT_SEPARATOR,
                DC_NAMESPACE_DECL,
            };
            let mut watch_dcs: HashSet<DcShorthand> = HashSet::new();
            let mut watch_fp_sigs: HashSet<Vec<u32>> = HashSet::new();
            watch_dcs.insert(DcShorthand::Short(2580));
            let mut idx = 0usize;
            while let Some(&ch) = chars.get(idx) {
                let sh_tok = DcShorthand::from_global_id(ch.to_u128());
                watch_dcs.insert(sh_tok);
                if sh_tok == DcShorthand::Short(2535) {
                    watch_dcs.insert(DcShorthand::Short(2536));
                } else if sh_tok == DcShorthand::Short(2536) {
                    watch_dcs.insert(DcShorthand::Short(2535));
                }
                if (ch == DC_NAMESPACE_DECL || ch == DC_BEGIN_USE_IMPORT)
                    && let Some(&next_ch) = chars.get(idx.saturating_add(1))
                {
                    if next_ch == DC_EM3_MODULE_PATH
                        && chars.get(idx.saturating_add(2))
                            == Some(&DC_BEGIN_LIST)
                    {
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(2);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == DC_BEGIN_LIST {
                                depth = depth.saturating_add(1);
                            } else if fch == DC_END_LIST {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_LIST_ELEMENT_SEPARATOR {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    } else if next_ch == DC_BEGIN_FORMAT_REPRESENTATION
                        || next_ch == DC_BEGIN_LITERAL
                    {
                        let close_ch =
                            if next_ch == DC_BEGIN_FORMAT_REPRESENTATION {
                                DC_END_FORMAT_REPRESENTATION
                            } else {
                                DC_END_LITERAL
                            };
                        let mut depth = 0usize;
                        let mut cursor = idx.saturating_add(1);
                        let mut sig = Vec::new();
                        while let Some(&fch) = chars.get(cursor) {
                            cursor = cursor.saturating_add(1);
                            if fch == next_ch {
                                depth = depth.saturating_add(1);
                            } else if fch == close_ch {
                                depth = depth.saturating_sub(1);
                                if depth == 0 {
                                    break;
                                }
                            } else if fch == DC_FILE_PATH_DELIMITER {
                                sig.push(u32::from(b'/'));
                            } else if let DcShorthand::Unicode(cp) =
                                DcShorthand::from_global_id(fch.to_u128())
                            {
                                sig.push(cp);
                            }
                        }
                        if !sig.is_empty() {
                            watch_fp_sigs.insert(sig);
                        }
                    }
                }
                idx = idx.saturating_add(1);
            }
            (
                watch_dcs.into_iter().collect(),
                watch_fp_sigs.into_iter().collect(),
            )
        }

        static SNAPSHOT_CLOSURE_CACHE: std::sync::OnceLock<
            std::sync::Mutex<HashMap<u64, Arc<StageLSnapshotClosureCache>>>,
        > = std::sync::OnceLock::new();

        let cache = SNAPSHOT_CLOSURE_CACHE
            .get_or_init(|| std::sync::Mutex::new(HashMap::new()));
        let inst_id = self.instance_id();
        let existing =
            cache.lock().ok().and_then(|g| g.get(&inst_id).cloned());
        let snap_idx = if let Some(hit) = existing {
            hit
        } else {
            let mut decomp_subjects: BTreeSet<DcShorthand> = BTreeSet::new();
            for (&(subj, prop, _), &(has_a_id, has_val_id)) in
                &self.active_multi_props
            {
                if prop != sh(DC_CANONICAL_DECOMPOSITION)
                    && prop != sh(DC_DECOMPOSITION)
                    && prop != sh(DC_SEMANTIC_DECOMPOSITION)
                {
                    continue;
                }
                if let Some(pin_id) = self.system_block_most_recent_node_id
                    && (has_a_id > pin_id || has_val_id > pin_id)
                {
                    continue;
                }
                if let DcShorthand::Long(nid) = subj
                    && (!self.is_node_active(nid)
                        || self
                            .system_block_most_recent_node_id
                            .is_some_and(|p| nid > p))
                {
                    continue;
                }
                decomp_subjects.insert(subj);
            }
            let decomp_props = [
                sh(DC_CANONICAL_DECOMPOSITION),
                sh(DC_DECOMPOSITION),
                sh(DC_SEMANTIC_DECOMPOSITION),
            ];
            let mut items: HashMap<DcShorthand, StageLItemClosureEntry> =
                HashMap::new();
            let mut ns_members: HashMap<Vec<u32>, Vec<DcShorthand>> =
                HashMap::new();
            for subj in decomp_subjects {
                let mut found_node_tokens: Option<&[DcShorthand]> = None;
                'prop_scan: for &p_sh in &decomp_props {
                    for entry in self.get_multi_properties(subj, p_sh) {
                        if self
                            .get_direct_objects(
                                sh(DC_IN_CONTEXT_OF),
                                DcShorthand::Long(entry.has_a_id),
                            )
                            .is_empty()
                            && let DcShorthand::Long(nid) = entry.value
                            && let Some(node) = self.get_active_node(nid)
                            && self.tokens_are_stagel_item_or_module(
                                &node.tokens,
                            )
                        {
                            found_node_tokens = Some(&node.tokens);
                            break 'prop_scan;
                        }
                    }
                }
                let Some(raw_toks) = found_node_tokens else {
                    continue;
                };
                let Ok(gid) = subj.to_global_id() else {
                    continue;
                };
                let expanded_sh = self.expand_interned_string_nodes(raw_toks);
                let mut chars = Vec::with_capacity(expanded_sh.len());
                let mut ok_chars = true;
                for t in expanded_sh {
                    match t.to_global_id() {
                        Ok(g) => chars.push(DcChar::from_u128(g)),
                        Err(_) => {
                            ok_chars = false;
                            break;
                        }
                    }
                }
                if !ok_chars {
                    continue;
                }
                let Ok(meta) = self.resolve_stagel_routine_metadata(subj)
                else {
                    continue;
                };
                let stripped =
                    crate::stagel3::dc_tokens::strip_comment_frames(&chars);
                let mut h = Sha256::new();
                h.update(b"ctb-stagel-item-v3");
                h.update(gid.to_le_bytes());
                h.update([u8::from(meta.is_pub)]);
                if let Some(ref nm) = meta.name {
                    h.update([1]);
                    // Reason for fallback: identifier string length in memory never exceeds u64::MAX.
                    let nm_len = u64::try_from(nm.len()).unwrap_or(u64::MAX);
                    h.update(nm_len.to_le_bytes());
                    h.update(nm.as_bytes());
                } else {
                    h.update([0]);
                }
                if let Some(ref hns) = meta.home_namespace {
                    let hns_joined = hns.join("/");
                    h.update([1]);
                    // Reason for fallback: namespace string length in memory never exceeds u64::MAX.
                    let hns_len =
                        u64::try_from(hns_joined.len()).unwrap_or(u64::MAX);
                    h.update(hns_len.to_le_bytes());
                    h.update(hns_joined.as_bytes());
                    let sig: Vec<u32> =
                        hns_joined.chars().map(u32::from).collect();
                    ns_members.entry(sig).or_default().push(subj);
                } else {
                    h.update([0]);
                }
                for ns_sig in extract_own_ns_sigs(&stripped) {
                    ns_members.entry(ns_sig).or_default().push(subj);
                }
                // Reason for fallback: token slice length in memory never exceeds u64::MAX.
                let stripped_len =
                    u64::try_from(stripped.len()).unwrap_or(u64::MAX);
                h.update(stripped_len.to_le_bytes());
                for ch in &stripped {
                    h.update(ch.to_u128().to_le_bytes());
                }
                let (raw_dcs, raw_fp_sigs) = record_item_footprint(&stripped);
                items.insert(
                    subj,
                    StageLItemClosureEntry {
                        global_id: gid,
                        own_sha256: h.finalize().into(),
                        raw_dcs,
                        raw_fp_sigs,
                    },
                );
            }
            let built = Arc::new(StageLSnapshotClosureCache {
                items,
                ns_members,
            });
            if let Ok(mut guard) = cache.lock() {
                if guard.len() >= 32 {
                    guard.clear();
                }
                guard.insert(inst_id, Arc::clone(&built));
            }
            built
        };

        if !snap_idx.items.contains_key(&root_subj) {
            return Ok(false);
        }

        let mut visited_subjs: HashSet<DcShorthand> = HashSet::new();
        let mut visited_ns: HashSet<Vec<u32>> = HashSet::new();
        let mut queue: Vec<DcShorthand> = vec![root_subj];
        for ns in extra_namespaces {
            let sig: Vec<u32> = ns.chars().map(u32::from).collect();
            if visited_ns.insert(sig.clone()) {
                if let Some((_, wfp)) = watch_out.as_mut() {
                    wfp.insert(sig.clone());
                }
                if let Some(members) = snap_idx.ns_members.get(&sig) {
                    queue.extend(members.iter().copied());
                }
            }
        }

        let mut digests: Vec<(u128, [u8; 32])> = Vec::new();
        while let Some(cur) = queue.pop() {
            if !visited_subjs.insert(cur) {
                continue;
            }
            let Some(entry) = snap_idx.items.get(&cur) else {
                continue;
            };
            digests.push((entry.global_id, entry.own_sha256));
            if let Some((wd, wfp)) = watch_out.as_mut() {
                wd.insert(cur);
                for &d in &entry.raw_dcs {
                    wd.insert(d);
                }
                for sig in &entry.raw_fp_sigs {
                    wfp.insert(sig.clone());
                }
            }
            for &dep_tok in &entry.raw_dcs {
                if !visited_subjs.contains(&dep_tok)
                    && snap_idx.items.contains_key(&dep_tok)
                {
                    queue.push(dep_tok);
                }
            }
            for sig in &entry.raw_fp_sigs {
                if visited_ns.insert(sig.clone())
                    && let Some(members) = snap_idx.ns_members.get(sig)
                {
                    for &m in members {
                        if !visited_subjs.contains(&m) {
                            queue.push(m);
                        }
                    }
                }
            }
        }

        digests.sort_unstable_by_key(|(gid, _)| *gid);
        buf.extend_from_slice(b"ctb-fast-stagel-closure-v3");
        // Reason for fallback: digests length in memory never exceeds u64::MAX on 32/64-bit targets.
        let count_u64 = u64::try_from(digests.len()).unwrap_or(u64::MAX);
        buf.extend_from_slice(&count_u64.to_le_bytes());
        for (gid, sha) in digests {
            buf.extend_from_slice(&gid.to_le_bytes());
            buf.extend_from_slice(&sha);
        }
        Ok(true)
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
    use crate::dc::{
        DC_APPROXIMATE_DECOMPOSITION, DC_BEGIN_GRAPH_NODE_DEFINITION,
        DC_CANONICAL_COMBINING_CLASS, DC_CANONICAL_DECOMPOSITION,
        DC_CASE_MAPPING_PARTNER, DC_COMPATIBILITY_DECOMPOSITION,
        DC_DESCRIPTION, DC_END_GRAPH_NODE_DEFINITION, DC_INFORMAL_ALIAS,
        DC_IS_CLOSING_DELIMITER_FOR, DC_IS_DEPRECATED, DC_IS_SUBTYPE_OF,
        DC_RANGE, DC_SEMANTIC_DECOMPOSITION,
    };
    use crate::dc_def::{BidiClass, DcDefn, GeneralCategory};
    use crate::graph_store::{
        encode_integer_value_tokens, encode_nodes_to_ctbnbdl_bytes,
        encode_statement_tokens, encode_string_value_tokens,
        update_graph_in_memory,
    };
    use crate::syntax::parse_dc_syntax;
    use ctb_utilities::format_id::DC_FILE_EXTENSION;
    use std::collections::BTreeSet;

    fn make_test_defn(short_id: usize, name: &str, desc: &str) -> DcDefn {
        DcDefn {
            dc_id: 1_114_112 + u128::try_from(short_id).unwrap(),
            short_id: Some(short_id),
            ident: Some(format!("DC_TEST_{short_id}")),
            stable_ident: false,
            title: None,
            name: name.to_string(),
            category: "semantic".to_string(),
            combining_class: 0,
            bidi_class: BidiClass::BN,
            casing_partner: None,
            general_category: GeneralCategory::NonUnicodeControl,
            script: ".Semantic".to_string(),
            is_deprecated: false,
            is_deterministic: false,
            decompositions: Vec::new(),
            aliases: vec!["alias-one".to_string()],
            formal_aliases: Vec::new(),
            cross_references: Vec::new(),
            annotations: Vec::new(),
            implies: vec!["571".to_string()],
            based_on: Vec::new(),
            os_associations: Vec::new(),
            magic_names: Vec::new(),
            syntax: Some(parse_dc_syntax(":~ [value]").unwrap()),
            closes: None,
            description: desc.to_string(),
            format: None,
            source_file: "test.csv".to_string(),
            line_number: 2,
        }
    }


    #[crate::ctb_test]
    fn test_discover_system_wasm_substitute_targets_on_default_seed_graph()
    -> Result<()> {
        let sg = SeedGraphIndex::shared()?;
        let targets = sg.discover_system_wasm_substitute_targets()?;
        let short_and_format_subjects: Vec<DcShorthand> = targets
            .iter()
            .map(|t| t.subject)
            .filter(|s| !matches!(s, DcShorthand::Long(_)))
            .collect();
        let long_targets: Vec<&SystemWasmSubstituteTarget> = targets
            .iter()
            .filter(|t| matches!(t.subject, DcShorthand::Long(_)))
            .collect();
        assert_eq!(
            short_and_format_subjects,
            vec![
                DcShorthand::Short(1936),
                DcShorthand::Short(1939),
                DcShorthand::Short(2608),
                DcShorthand::Format(19),
                DcShorthand::Format(1680),
                DcShorthand::Format(1681),
                DcShorthand::Format(1682),
                DcShorthand::Format(1683),
                DcShorthand::Format(1684),
                DcShorthand::Format(1685),
            ]
        );
        assert!(
            long_targets.len() >= 9,
            "Expected universal discovery of runnable Long routines plus computable Dc documents, found {}",
            long_targets.len()
        );
        assert!(
            long_targets.iter().any(|t| {
                t.subject == DcShorthand::Long(8_590_053_886)
                    && t.kind
                        == SystemWasmSubstituteTargetKind::ComputableDcDocument
            }),
            "Expected standalone computable Dc document idiomatic-hello-world (l8590053886) to be auto-discovered from graph"
        );
        for target in &targets {
            assert!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END)
                    .contains(&target.defining_node_id)
            );
        }
        assert_eq!(
            targets[0].kind,
            SystemWasmSubstituteTargetKind::SupervisorKernel
        );
        assert_eq!(
            targets[1].kind,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs
        );
        assert_eq!(
            targets[2].kind,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs
        );
        assert_eq!(
            targets[3].kind,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs
        );
        assert!(matches!(
            targets[4].kind,
            SystemWasmSubstituteTargetKind::WasmConverter { .. }
        ));
        assert!(matches!(
            targets[5].kind,
            SystemWasmSubstituteTargetKind::StageLConverter { .. }
        ));
        assert_eq!(
            targets[9].kind,
            SystemWasmSubstituteTargetKind::StageRRoutineDcs
        );

        // Verify arbitrary-node-slice discovery captures both superseded historical revisions and raw .WASM value nodes.
        let base = SYSTEM_REGION_START;
        let wasm_v1 = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh(DC_BEGIN_ROUTINE_DECL),
            DcShorthand::Unicode(0x41),
            sh(crate::dc::DC_END_ROUTINE_DECL),
            sh(DC_END_WASM_PROGRAM),
        ];
        let wasm_v2 = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh(DC_BEGIN_ROUTINE_DECL),
            DcShorthand::Unicode(0x42),
            sh(crate::dc::DC_END_ROUTINE_DECL),
            sh(DC_END_WASM_PROGRAM),
        ];
        let raw_wasm = vec![
            sh(DC_BEGIN_WASM_PROGRAM),
            sh(DC_BEGIN_ROUTINE_DECL),
            DcShorthand::Unicode(0x43),
            sh(crate::dc::DC_END_ROUTINE_DECL),
            sh(DC_END_WASM_PROGRAM),
        ];
        let subj = DcShorthand::Short(1999);
        let slice = vec![
            GraphNode {
                id: base,
                tokens: wasm_v1,
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: base + 1,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_A),
                    subj,
                    sh(DC_CANONICAL_DECOMPOSITION),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: base + 2,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: base + 100,
                tokens: wasm_v2,
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: base + 101,
                tokens: encode_statement_tokens(
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(base + 1),
                    DcShorthand::Long(base + 100),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: base + 102,
                tokens: encode_statement_tokens(
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(base + 101),
                    DcShorthand::Long(base + 2),
                ),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: base + 205,
                tokens: raw_wasm,
                comment: String::new(),
                created_ns: None,
            },
        ];
        let snaps = discover_graph_wasm_substitute_snapshots(&slice)?;
        assert_eq!(snaps.len(), 3);
        assert_eq!(snaps[0].target.subject, subj);
        assert!(!snaps[0].is_head);
        assert_eq!(snaps[1].target.subject, subj);
        assert!(snaps[1].is_head);
        assert_eq!(snaps[2].target.subject, DcShorthand::Long(base + 205));
        assert!(snaps[2].is_head);

        let inc_snaps = discover_graph_wasm_substitute_snapshots_since(
            &slice,
            Some(snaps[0].pin_node_id),
        )?;
        assert_eq!(inc_snaps.len(), 2);
        assert!(
            inc_snaps
                .iter()
                .all(|s| s.pin_node_id > snaps[0].pin_node_id)
        );
        assert!(
            discover_graph_wasm_substitute_snapshots_since(
                &slice,
                Some(base + 205),
            )?
            .is_empty()
        );
        Ok(())
    }
}
