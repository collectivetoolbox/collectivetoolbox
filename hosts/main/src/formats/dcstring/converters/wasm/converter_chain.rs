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

//! System-graph active converter step and multi-step converter chain execution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

/// Executes a single [`ctb_formats_dcdata::seed_graph::ActiveConverterStep`] from `sg`
/// (either a Stage 0 `.WASM` converter or a Stage 1 StageL Token-Dc converter compiled
/// via the active StageL-to-WASM converter) on `input_tokens` under `shared_quota`.
///
/// When `shared_quota` is `None` (direct host document transformation outside a supervisor
/// session), a bounded converter-step [`SharedWasmTaskQuota`] is allocated so self-hosted
/// Stage 0 / Stage 1 compiler transforms have sufficient compute, memory, and output budget.
///
/// # Errors
/// Returns an error if dependency bundling, StageL-to-WASM compilation, or WASM execution fails.
pub fn run_active_converter_step_on_dc_slice_with_quota(
    step: &ctb_formats_dcdata::seed_graph::ActiveConverterStep,
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    run_active_converter_step_on_dc_slice_inner(
        step,
        input_tokens,
        sg,
        resolver,
        shared_quota,
        false,
    )
}

fn run_active_converter_step_on_dc_slice_inner(
    step: &ctb_formats_dcdata::seed_graph::ActiveConverterStep,
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    prebundled_stager_input: bool,
) -> Result<DcMstring> {
    use ctb_formats_dcdata::seed_graph::ActiveConverterBody;
    use ctb_storage_minimal::shorthand::DcShorthand;

    const DEFAULT_CONVERTER_MAX_INSTRUCTIONS: u64 = 4_000_000_000;
    const DEFAULT_CONVERTER_MAX_MEMORY_PAGES: usize = 32768;
    const DEFAULT_CONVERTER_MAX_STEP_OUTPUT_BYTES: usize = 256 * 1024 * 1024;
    const DEFAULT_CONVERTER_MAX_SESSION_OUTPUT_BYTES: usize = 512 * 1024 * 1024;

    let caller_has_shared_quota = shared_quota.is_some();
    // Reason for fallback: Direct host document transformations without an enclosing
    // supervisor SharedWasmTaskQuota use a bounded compiler-step quota sufficient to
    // compile and run self-hosted Stage 0 / Stage 1 transformations (`f1680`, `f1681`).
    let shared_quota = Some(shared_quota.unwrap_or_else(|| {
        SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(
                    DEFAULT_CONVERTER_MAX_INSTRUCTIONS,
                )
                .with_max_memory_pages(DEFAULT_CONVERTER_MAX_MEMORY_PAGES)
                .with_max_step_output_bytes(
                    DEFAULT_CONVERTER_MAX_STEP_OUTPUT_BYTES,
                )
                .with_max_session_output_bytes(
                    DEFAULT_CONVERTER_MAX_SESSION_OUTPUT_BYTES,
                ),
        )
    }));

    let wasm_dst_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
    );
    let stagel_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
    );
    let stager_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
    );

    let first_structural_tok = {
        let mut idx = 0usize;
        let mut found = None;
        while let Some(&tok) = input_tokens.get(idx) {
            let is_single = tok
                .fills_role_with(DcRole::BeginSingleLineComment, resolver)
                || tok.fills_role_with(
                    DcRole::BeginSingleLineCommentNewLine,
                    resolver,
                );
            let is_block = tok
                .fills_role_with(DcRole::BeginBlockComment, resolver)
                || tok.fills_role_with(
                    DcRole::BeginBlockCommentNewLine,
                    resolver,
                );
            if !is_single && !is_block {
                found = Some(tok);
                break;
            }
            let close_role = if is_single {
                DcRole::EndSingleLineComment
            } else {
                DcRole::EndBlockComment
            };
            idx = idx.saturating_add(1);
            while let Some(&inner) = input_tokens.get(idx) {
                idx = idx.saturating_add(1);
                if inner.fills_role_with(DcRole::Escape, resolver) {
                    idx = idx.saturating_add(1);
                    continue;
                }
                if inner.fills_role_with(close_role, resolver) {
                    break;
                }
            }
        }
        found
    };

    let bundled_storage: Option<Vec<DcChar>> = if step.dst == wasm_dst_sh
        && first_structural_tok
            .is_some_and(|c| c.fills_role_with(DcRole::BeginModule, resolver))
    {
        Some(bundle_stage1_for_wasm_in_graph(
            input_tokens,
            sg,
            resolver,
        )?)
    } else if !prebundled_stager_input
        && step.src == stager_src_sh
        && first_structural_tok.is_some_and(|c| {
            c.fills_role_with(DcRole::BeginStagerModule, resolver)
                || c.fills_role_with(DcRole::BeginModule, resolver)
        })
    {
        Some(bundle_module_deps_in_graph(
            input_tokens,
            None,
            sg,
            resolver,
        )?)
    } else {
        None
    };
    let converter_input: &[DcChar] = if let Some(ref bundled) = bundled_storage
    {
        bundled.as_slice()
    } else {
        input_tokens
    };

    match &step.body {
        ActiveConverterBody::Wasm(wasm_tokens) => {
            if let Ok(subject_gid) = step.subject.to_global_id() {
                let target =
                    ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
                        subject: step.subject,
                        global_id: subject_gid,
                        defining_node_id: 0,
                        kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::WasmConverter {
                            src: step.src,
                            dst: step.dst,
                        },
                    };
                if let Ok(Some(desc)) =
                    lookup_cached_graph_target_substitute(sg, &target)
                {
                    let mut input_doc = DcMstring::new();
                    for &tok in converter_input {
                        input_doc.push_char(tok);
                    }
                    return run_substitute_descriptor_pure_conversion_with_quota(
                        desc,
                        &input_doc,
                        sg.system_block_most_recent_node_id(),
                        shared_quota,
                    )
                    .with_context(|| {
                        format!(
                            "WASM converter step {} ({} -> {}) failed",
                            step.subject, step.src, step.dst
                        )
                    });
                }
            }
            run_graph_wasm_tokens_on_dc_slice_with_quota(
                wasm_tokens,
                converter_input,
                resolver,
                shared_quota,
            )
            .with_context(|| {
                format!(
                    "WASM converter step {} ({} -> {}) failed",
                    step.subject, step.src, step.dst
                )
            })
        }
        ActiveConverterBody::StageL(tokens) => {
            let stripped_body =
                ctb_formats_dcdata::stagel3::dc_tokens::strip_comment_frames(
                    tokens,
                );
            let is_dcs_routine = (stripped_body.first()
                == Some(&ctb_formats_dcdata::dc::DC_BEGIN_ROUTINE)
                && stripped_body.get(1..4)
                    == Some(&[
                        ctb_formats_dcdata::dc::DC_TYPE_STRING,
                        ctb_formats_dcdata::dc::DC_ROUTINE_PARAM,
                        ctb_formats_dcdata::dc::DC_TYPE_STRING,
                    ]))
                || (stripped_body.first()
                    == Some(&ctb_formats_dcdata::dc::DC_BEGIN_ROUTINE_DECL)
                    && {
                        let ret_idx = if stripped_body.get(2)
                            == Some(&ctb_formats_dcdata::dc::DC_TYPED_VALUE_REF)
                        {
                            4usize
                        } else {
                            3usize
                        };
                        stripped_body.get(ret_idx)
                            == Some(&ctb_formats_dcdata::dc::DC_TYPE_STRING)
                    });
            if is_dcs_routine {
                let converter_dc =
                    DcChar::from_u128(step.subject.to_global_id()?);
                return super::stager_and_substitutes::run_graph_stager_dcs_routine_with_quota(
                    converter_dc,
                    converter_input,
                    resolver,
                    shared_quota,
                )?
                .with_context(|| {
                    format!(
                        "Cannot execute StageR (dcs -> dcs) converter {} ({} -> {}): missing active decomposition in System graph snapshot",
                        step.subject, step.src, step.dst
                    )
                });
            }

            if !caller_has_shared_quota
                && let Ok(subject_gid) = step.subject.to_global_id()
            {
                let target =
                    ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
                        subject: step.subject,
                        global_id: subject_gid,
                        defining_node_id: 0,
                        kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::StageLConverter {
                            src: step.src,
                            dst: step.dst,
                        },
                    };
                if let Ok(Some(desc)) =
                    lookup_cached_graph_target_substitute(sg, &target)
                {
                    let mut input_doc = DcMstring::new();
                    for &tok in converter_input {
                        input_doc.push_char(tok);
                    }
                    return run_substitute_descriptor_pure_conversion_with_quota(
                        desc,
                        &input_doc,
                        sg.system_block_most_recent_node_id(),
                        shared_quota,
                    )
                    .with_context(|| {
                        format!(
                            "Executing compiled StageL converter {} ({} -> {}) failed",
                            step.subject, step.src, step.dst
                        )
                    });
                }
            }

            #[derive(Clone)]
            struct CachedStageLConverterWasm {
                wasm_bytes: std::sync::Arc<Vec<u8>>,
                compile_instructions: u64,
                compile_output_bytes: usize,
            }

            static STAGEL_CONVERTER_CACHE: std::sync::OnceLock<
                std::sync::Mutex<
                    std::collections::HashMap<
                        [u8; 32],
                        CachedStageLConverterWasm,
                    >,
                >,
            > = std::sync::OnceLock::new();
            static STAGEL_CONVERTER_COMPILE_LOCK: std::sync::OnceLock<
                std::sync::Mutex<()>,
            > = std::sync::OnceLock::new();

            let converter_dc = DcChar::from_u128(step.subject.to_global_id()?);
            let bundled_converter_entry =
                cached_bundle_stagel_converter_entry_for_wasm(
                    converter_dc,
                    sg,
                    resolver,
                )?;
            let Some((_, stagel_to_wasm_tokens)) = sg
                .resolve_active_converter_routine(stagel_src_sh, wasm_dst_sh)?
            else {
                bail!(
                    "Cannot execute StageL converter {}: no active StageL-to-WASM converter ([Dc 302 {stagel_src_sh} {wasm_dst_sh}]) in System graph snapshot",
                    step.subject
                );
            };
            let most_recent = sg.system_block_most_recent_node_id();
            let cache_key = hash_stagel_converter_cache_key(
                stagel_to_wasm_tokens,
                &bundled_converter_entry,
            )?;
            let cache_map = STAGEL_CONVERTER_CACHE.get_or_init(|| {
                std::sync::Mutex::new(std::collections::HashMap::new())
            });
            let try_use_cached = |entry: CachedStageLConverterWasm| -> Result<
                Option<std::sync::Arc<Vec<u8>>>,
            > {
                let Some(ref quota) = shared_quota else {
                    return Ok(Some(entry.wasm_bytes));
                };
                let charged = quota.with_lock(|st| {
                    let next_out = st
                        .cumulative_output_bytes
                        .saturating_add(entry.compile_output_bytes);
                    if st.remaining_compute_quota >= entry.compile_instructions
                        && entry.compile_output_bytes
                            <= st.active_limits.max_step_output_bytes
                        && next_out <= st.max_session_output_bytes
                        && st.active_limits.max_memory_pages >= 256
                        && st.active_limits.physical_max_memory_pages >= 256
                    {
                        st.remaining_compute_quota = st
                            .remaining_compute_quota
                            .saturating_sub(entry.compile_instructions);
                        st.total_instructions_executed = st
                            .total_instructions_executed
                            .saturating_add(entry.compile_instructions);
                        st.cumulative_output_bytes = next_out;
                        true
                    } else {
                        false
                    }
                })?;
                Ok(charged.then_some(entry.wasm_bytes))
            };

            let maybe_cached_entry = cache_map
                .lock()
                .map_err(|_| anyhow!("STAGEL_CONVERTER_CACHE mutex poisoned"))?
                .get(&cache_key)
                .cloned();
            let mut converter_wasm_bytes = match maybe_cached_entry {
                Some(cached) => try_use_cached(cached)?,
                None => None,
            };

            let wasm_bytes = if let Some(bytes) = converter_wasm_bytes {
                bytes
            } else {
                let _compile_guard = STAGEL_CONVERTER_COMPILE_LOCK
                    .get_or_init(|| std::sync::Mutex::new(()))
                    .lock()
                    .map_err(|_| {
                        anyhow!("STAGEL_CONVERTER_COMPILE_LOCK mutex poisoned")
                    })?;
                let recheck_entry = cache_map
                    .lock()
                    .map_err(|_| {
                        anyhow!("STAGEL_CONVERTER_CACHE mutex poisoned")
                    })?
                    .get(&cache_key)
                    .cloned();
                converter_wasm_bytes = match recheck_entry {
                    Some(cached) => try_use_cached(cached)?,
                    None => None,
                };
                if let Some(bytes) = converter_wasm_bytes {
                    bytes
                } else {
                    let before_snap = match shared_quota {
                        Some(ref q) => Some(q.snapshot()?),
                        None => None,
                    };
                    let raw_converter_wasm =
                        run_graph_wasm_tokens_on_dc_slice_with_quota(
                            stagel_to_wasm_tokens,
                            &bundled_converter_entry,
                            resolver,
                            shared_quota.clone(),
                        )
                        .with_context(|| {
                            format!(
                                "StageL-to-WASM compilation of converter {} ({} -> {}) failed",
                                step.subject, step.src, step.dst
                            )
                        })?;
                    let after_snap = match shared_quota {
                        Some(ref q) => Some(q.snapshot()?),
                        None => None,
                    };
                    let raw_wasm_chars: Vec<DcChar> =
                        raw_converter_wasm.to_dc_string()?.chars().collect();
                    let raw_wasm_shorthands: Vec<DcShorthand> = raw_wasm_chars
                        .iter()
                        .map(|c| DcShorthand::from_global_id(c.to_u128()))
                        .collect();
                    let compiled_converter_wasm =
                        expand_graph_wasm_shorthands_to_dcmstring(
                            &raw_wasm_shorthands,
                            resolver,
                        )?;
                    let assembled_bytes =
                        std::sync::Arc::new(dcmstring_to_wasm_with_resolver(
                            &compiled_converter_wasm,
                            resolver,
                        )?);
                    #[cfg(any(test, feature = "wasm-substitutes"))]
                    if let Ok(subject_gid) = step.subject.to_global_id() {
                        let sub_target =
                            ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
                                subject: step.subject,
                                global_id: subject_gid,
                                defining_node_id: 0,
                                kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::StageLConverter {
                                    src: step.src,
                                    dst: step.dst,
                                },
                            };
                        if let Ok(Some(desc)) =
                            lookup_graph_target_substitute_any_backend(
                                sg,
                                &sub_target,
                            )
                        {
                            let wasm_sha256: [u8; 32] =
                                sha2::Sha256::digest(assembled_bytes.as_slice())
                                    .into();
                            ctb_wasm_substitute_rt::register_substitute_wasm_sha256_alias(
                                desc,
                                wasm_sha256,
                            );
                        }
                    }
                    if let (Some(b), Some(a)) = (before_snap, after_snap) {
                        let compile_instructions = a
                            .total_instructions_executed
                            .saturating_sub(b.total_instructions_executed);
                        let compile_output_bytes = a
                            .cumulative_output_bytes
                            .saturating_sub(b.cumulative_output_bytes);
                        let mut guard = cache_map.lock().map_err(|_| {
                            anyhow!("STAGEL_CONVERTER_CACHE mutex poisoned")
                        })?;
                        const MAX_STAGEL_CONVERTER_CACHE_ENTRIES: usize =
                            if cfg!(target_pointer_width = "32") {
                                8
                            } else {
                                64
                            };
                        if guard.len() >= MAX_STAGEL_CONVERTER_CACHE_ENTRIES {
                            guard.clear();
                        }
                        guard.insert(
                            cache_key,
                            CachedStageLConverterWasm {
                                wasm_bytes: assembled_bytes.clone(),
                                compile_instructions,
                                compile_output_bytes,
                            },
                        );
                    }
                    assembled_bytes
                }
            };

            let mut input_doc = DcMstring::new();
            for &tok in converter_input {
                input_doc.push_char(tok);
            }
            run_wasm_bytes_pure_conversion_with_quota(
                &wasm_bytes,
                &input_doc,
                most_recent,
                shared_quota,
            )
            .with_context(|| {
                format!(
                    "Executing compiled StageL converter {} ({} -> {}) failed",
                    step.subject, step.src, step.dst
                )
            })
        }
    }
}

/// Executes an ordered multi-step chain of [`ctb_formats_dcdata::seed_graph::ActiveConverterStep`]s
/// sequentially on `input_tokens` under a shared [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if `chain` is empty or if any step fails.
pub fn run_graph_converter_chain_on_dc_slice_with_quota(
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    run_graph_converter_chain_inner(
        chain,
        input_tokens,
        sg,
        resolver,
        shared_quota,
        false,
    )
}

pub(super) fn run_graph_converter_chain_on_prebundled_dc_slice_with_quota(
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    run_graph_converter_chain_inner(
        chain,
        input_tokens,
        sg,
        resolver,
        shared_quota,
        true,
    )
}

fn run_graph_converter_chain_inner(
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    first_step_prebundled: bool,
) -> Result<DcMstring> {
    ensure!(!chain.is_empty(), "Converter chain must not be empty");
    let mut current_tokens: Vec<DcChar> = input_tokens.to_vec();
    let mut last_doc = DcMstring::new();
    for (idx, step) in chain.iter().enumerate() {
        last_doc = run_active_converter_step_on_dc_slice_inner(
            step,
            &current_tokens,
            sg,
            resolver,
            shared_quota.clone(),
            idx == 0 && first_step_prebundled,
        )?;
        if let Some(err_msg) =
            decode_dc_error_record_if_present(&last_doc, resolver)?
        {
            bail!(
                "Converter step {} ({} -> {}) failed: {err_msg}",
                step.subject,
                step.src,
                step.dst
            );
        }
        if idx.saturating_add(1) < chain.len() {
            current_tokens = last_doc.to_dc_string()?.chars().collect();
        }
    }
    Ok(last_doc)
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
    fn test_gate1_wasm_transitive_snapshot_isolation_and_supersedence()
    -> Result<()> {
        use ctb_formats_dcdata::ctbnbdl::GraphNode;
        use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
        use ctb_storage_minimal::shorthand::DcShorthand;
        use std::sync::Arc;

        let i32_dc = i32_type_dc();
        // Build two WASM routines for `run_graph_wasm_tokens_on_dc_slice`:
        // - `routine_v1` sets `output_ptr = mem[0]` and `output_len = 0` (emits empty output), returning 0 (`Complete`).
        // - `routine_v2_doc` copies `input_ptr (mem[0]) -> output_ptr (mem[8])` and `input_len (mem[4]) -> output_len (mem[12])`
        //   (echoing the input slice `[518]`), returning 0 (`Complete`).
        let mut routine_v1 = DcMstring::new();
        routine_v1.push_char(DcChar::from_short(260));
        routine_v1.push_char(DcChar::from_short(262));
        routine_v1.push_char(DcChar::from_short(280));
        routine_v1.push_char(i32_dc);
        routine_v1.push_char(DcChar::from_short(263));
        // mem[8] = mem[0]
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        u32::encode_dc_mixed(&2, &mut routine_v1)?;
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        u32::encode_dc_mixed(&2, &mut routine_v1)?;
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        // mem[12] = 0
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        u32::encode_dc_mixed(&2, &mut routine_v1)?;
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        // return 0 (Complete)
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(261));

        let v1_shorthands: Vec<DcShorthand> = routine_v1
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let mut routine_v2_doc = DcMstring::new();
        routine_v2_doc.push_char(DcChar::from_short(260));
        routine_v2_doc.push_char(DcChar::from_short(262));
        routine_v2_doc.push_char(DcChar::from_short(280));
        routine_v2_doc.push_char(i32_dc);
        routine_v2_doc.push_char(DcChar::from_short(263));
        // mem[8] = mem[0]
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        // mem[12] = mem[4]
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        // return 0 (Complete)
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(261));

        let v2_shorthands: Vec<DcShorthand> = routine_v2_doc
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        // System node IDs:
        // - `node_c_v1` (8_589_934_600): routine v1 (emits 517)
        // - `node_b` (8_589_934_601): transitive wrapper pointing to `Long(node_c_v1)`
        // - `node_a` (8_589_934_602): outer wrapper pointing to `Long(node_b)`
        // - `node_c_v2` (8_589_934_603): routine v2 (emits 518)
        // - `node_supersede_v1` (8_589_934_604): `591 l<node_c_v2> l<node_c_v1>` (`Supersedes`)
        // - `node_retracted` (8_589_934_605): routine v1
        // - `pin_id` (8_589_934_606): `592 615 l<node_retracted>` (`Retracts`)
        // - `node_c_v3` (8_589_934_607): routine v1 AFTER `pin_id`
        // - `node_supersede_v2` (8_589_934_608): `591 l<node_c_v3> l<node_c_v2>` AFTER `pin_id`
        let node_c_v1 = 8_589_934_600_u128;
        let node_b = 8_589_934_601_u128;
        let node_a = 8_589_934_602_u128;
        let node_c_v2 = 8_589_934_603_u128;
        let node_supersede_v1 = 8_589_934_604_u128;
        let node_retracted = 8_589_934_605_u128;
        let pin_id = 8_589_934_606_u128;
        let node_c_v3 = 8_589_934_607_u128;
        let node_supersede_v2 = 8_589_934_608_u128;

        let nodes = vec![
            GraphNode {
                id: node_c_v1,
                tokens: v1_shorthands.clone(),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: node_b,
                tokens: vec![DcShorthand::Long(node_c_v1)],
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: node_a,
                tokens: vec![DcShorthand::Long(node_b)],
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: node_c_v2,
                tokens: v2_shorthands,
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: node_supersede_v1,
                tokens: vec![
                    DcShorthand::Short(591),
                    DcShorthand::Long(node_c_v2),
                    DcShorthand::Long(node_c_v1),
                ],
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: node_retracted,
                tokens: v1_shorthands.clone(),
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: pin_id,
                tokens: vec![
                    DcShorthand::Short(592),
                    DcShorthand::Short(615),
                    DcShorthand::Long(node_retracted),
                ],
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: node_c_v3,
                tokens: v1_shorthands,
                comment: String::new(),
                created_ns: None,
            },
            GraphNode {
                id: node_supersede_v2,
                tokens: vec![
                    DcShorthand::Short(591),
                    DcShorthand::Long(node_c_v3),
                    DcShorthand::Long(node_c_v2),
                ],
                comment: String::new(),
                created_ns: None,
            },
        ];

        let sg_pinned =
            Arc::new(SeedGraphIndex::from_nodes_at_most_recent(nodes, pin_id));
        let mut res_pinned =
            (**ctb_formats_dcdata::syntax::default_syntax_resolver()).clone();
        res_pinned.set_seed_graph(sg_pinned);

        // 1. Transitive expansion `node_a -> node_b -> node_c_v1` resolves `node_c_v1`
        //    through `Dc 591 "Supersedes"` to `node_c_v2` (emitting 518) while ignoring
        //    `node_c_v3 > pin_id`.
        let input_slice = [DcChar::from_short(518)];
        let out = run_graph_wasm_tokens_on_dc_slice(
            &[DcShorthand::Long(node_a)],
            &input_slice,
            &res_pinned,
        )?;
        let out_chars: Vec<DcChar> = out.to_dc_string()?.chars().collect();
        assert_eq!(out_chars, vec![DcChar::from_short(518)]);

        // 2. Referencing `node_c_v3` (`> pin_id`) fails with an explicit snapshot error.
        let err_future = run_graph_wasm_tokens_on_dc_slice(
            &[DcShorthand::Long(node_c_v3)],
            &[],
            &res_pinned,
        )
        .expect_err("Reference to node newer than pin must fail");
        assert!(
            err_future.to_string().contains(&format!("l{node_c_v3}"))
                && err_future.to_string().contains(&format!("l{pin_id}")),
            "Unexpected error for out-of-snapshot node: {err_future}"
        );

        // 3. Referencing `node_retracted` (retracted at `pin_id`) fails with an explicit error.
        let err_retracted = run_graph_wasm_tokens_on_dc_slice(
            &[DcShorthand::Long(node_retracted)],
            &[],
            &res_pinned,
        )
        .expect_err("Reference to retracted node must fail");
        assert!(
            err_retracted
                .to_string()
                .contains(&format!("l{node_retracted}")),
            "Unexpected error for retracted node: {err_retracted}"
        );

        // 4. Referencing unsupported graph blocks fails with an explicit unsupported-block error.
        for bad_block_id in [4_294_967_296_u128, 12_884_901_888_u128] {
            let err_block = run_graph_wasm_tokens_on_dc_slice(
                &[DcShorthand::Long(bad_block_id)],
                &[],
                &res_pinned,
            )
            .expect_err("Reference to unsupported block must fail");
            assert!(
                err_block.to_string().contains("unsupported graph block"),
                "Unexpected error for unsupported block {bad_block_id}: {err_block}"
            );
        }

        let chain_start =
            ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START;
        let mut chain_nodes = Vec::new();
        for index in 0..4096_u128 {
            chain_nodes.push(GraphNode {
                id: chain_start.saturating_add(index),
                tokens: if index == 4095 {
                    vec![DcShorthand::Unicode(65)]
                } else {
                    vec![DcShorthand::Long(
                        chain_start.saturating_add(index).saturating_add(1),
                    )]
                },
                comment: String::new(),
                created_ns: None,
            });
        }
        let mut chain_resolver = res_pinned.clone();
        chain_resolver
            .set_seed_graph(Arc::new(SeedGraphIndex::from_nodes(chain_nodes)));
        let mut chain_output = DcMstring::new();
        expand_graph_wasm_shorthands(
            &[DcShorthand::Long(chain_start)],
            &chain_resolver,
            &mut chain_output,
        )?;
        assert_eq!(
            chain_output.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(65)],
        );
        assert!(
            expand_graph_wasm_shorthands(
                &[DcShorthand::Short(255)],
                &chain_resolver,
                &mut DcMstring::new(),
            )
            .is_err()
        );

        Ok(())
    }
}
