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

//! System-graph Dc-WASM shorthand expansion and built-in routine execution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

fn strip_nested_wasm_program_delimiters<'a>(
    tokens: &'a [ctb_storage_minimal::shorthand::DcShorthand],
    wasm_prog_depth: usize,
    resolver: &dyn SyntaxRuleResolver,
) -> &'a [ctb_storage_minimal::shorthand::DcShorthand] {
    if wasm_prog_depth > 0
        && tokens.len() >= 2
        && let (Some(first), Some(last)) = (tokens.first(), tokens.last())
        && let (Ok(first_gid), Ok(last_gid)) =
            (first.to_global_id(), last.to_global_id())
        && resolver.token_fills_role(first_gid, DcRole::BeginWasmProgram)
        && resolver.token_fills_role(last_gid, DcRole::EndWasmProgram)
        && let Some(inner) = tokens.get(1..tokens.len().saturating_sub(1))
    {
        return inner;
    }
    tokens
}

fn is_non_helper_wasm_stream_token(
    gid: u128,
    resolver: &dyn SyntaxRuleResolver,
) -> bool {
    if resolver.token_fills_role(gid, DcRole::RequestHostCapabilityOp) {
        return false;
    }
    if resolver.token_fills_role(gid, DcRole::DeterministicWasmToken)
        || resolver.matches_script(".WASM", gid)
    {
        return true;
    }
    [
        DcRole::LangSay,
        DcRole::BeginLiteral,
        DcRole::LangAssign,
        DcRole::ReferenceNamedObject,
        DcRole::RoutineInvocation,
        DcRole::LangInvoke,
        DcRole::ReferenceBoundValue,
        DcRole::EnterIdentifierScope,
        DcRole::HasA,
        DcRole::IsEqualTo,
        DcRole::HasValue,
        DcRole::EvaluateValueAsAtom,
        DcRole::DistributeStatementOverEach,
        DcRole::DcDocumentExecutionKernel,
        DcRole::CollectiveToolboxWorkspace,
    ]
    .into_iter()
    .any(|role| resolver.token_fills_role(gid, role))
}

pub(super) fn expand_graph_wasm_shorthands(
    shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    resolver: &dyn SyntaxRuleResolver,
    out_doc: &mut DcMstring,
) -> Result<()> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    struct WasmExpansionFrame<'a> {
        iter: std::slice::Iter<'a, DcShorthand>,
        node_id: Option<u128>,
        shorthand: Option<DcShorthand>,
    }

    let mut visited_nodes = std::collections::HashSet::new();
    let mut visited_shorthands = std::collections::HashSet::new();
    let mut wasm_prog_depth = 0usize;
    let mut expanded_dc_str =
        DcString::with_capacity(shorthands.len().saturating_mul(4));
    let mut frames = vec![WasmExpansionFrame {
        iter: shorthands.iter(),
        node_id: None,
        shorthand: None,
    }];
    while let Some(frame) = frames.last_mut() {
        let Some(&sh) = frame.iter.next() else {
            if let Some(popped) = frames.pop() {
                if let Some(node_id) = popped.node_id {
                    visited_nodes.remove(&node_id);
                }
                if let Some(short_tok) = popped.shorthand {
                    visited_shorthands.remove(&short_tok);
                }
            }
            continue;
        };
        let gid = sh
            .to_global_id()
            .map_err(|e| anyhow!("Invalid graph WASM shorthand {sh}: {e}"))?;
        if resolver.token_fills_role(gid, DcRole::Escape)
            || resolver.token_fills_role(gid, DcRole::QuoteFollowingDcAsAtom)
        {
            out_doc.push_char(DcChar::from_u128(gid));
            let escaped_sh = frame.iter.next().copied().context(
                "Dangling escape or atom quote in graph WASM definition",
            )?;
            let escaped_gid = escaped_sh.to_global_id().map_err(|e| {
                anyhow!(
                    "Invalid escaped graph WASM shorthand {escaped_sh}: {e}"
                )
            })?;
            out_doc.push_char(DcChar::from_u128(escaped_gid));
            continue;
        }
        if let DcShorthand::Long(node_id) = sh {
            if let Some(block_desc) = ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(node_id) {
                bail!(
                    "Graph WASM helper or value reference l{node_id} targets unsupported graph block ({block_desc})"
                );
            }
            let Some(sg) = resolver.seed_graph() else {
                bail!(
                    "Graph WASM helper or value reference l{node_id} requires a seed graph snapshot on the active SyntaxRuleResolver"
                );
            };
            if let Some(pin_id) = sg.system_block_most_recent_node_id()
                && node_id > pin_id
            {
                bail!(
                    "Graph WASM helper or value reference l{node_id} exceeds pinned System graph snapshot l{pin_id}"
                );
            }
            let Some(node) = sg.get_active_node(node_id) else {
                if sg.retracted_by(node_id).is_some() {
                    bail!(
                        "Graph WASM helper or value node l{node_id} was retracted in the active System graph snapshot"
                    );
                }
                bail!(
                    "Graph WASM helper or value node l{node_id} is not present or active in the System graph snapshot"
                );
            };
            if let Some(pin_id) = sg.system_block_most_recent_node_id()
                && node.id > pin_id
            {
                bail!(
                    "Graph WASM helper or value reference l{} exceeds pinned System graph snapshot l{pin_id}",
                    node.id
                );
            }
            if sg.get_entity_class(node_id).is_some() {
                if let Some((opt_node_id, helper_tokens)) =
                    sg.resolve_wasm_helper_shorthand(sh)?
                {
                    ensure!(
                        visited_shorthands.insert(sh),
                        "Cycle detected while expanding graph WASM helper shorthand {sh}"
                    );
                    if let Some(nid) = opt_node_id {
                        ensure!(
                            visited_nodes.insert(nid),
                            "Cycle detected while expanding graph WASM helper node l{nid}"
                        );
                    }
                    let child_tokens = strip_nested_wasm_program_delimiters(
                        helper_tokens,
                        wasm_prog_depth,
                        resolver,
                    );
                    frames.push(WasmExpansionFrame {
                        iter: child_tokens.iter(),
                        node_id: opt_node_id,
                        shorthand: Some(sh),
                    });
                    continue;
                }
                bail!(
                    "Graph entity l{node_id} has no active WASM decomposition in the System graph snapshot"
                );
            }
            ensure!(
                visited_nodes.insert(node.id),
                "Cycle detected while expanding graph WASM helper node l{}",
                node.id
            );
            let child_tokens = strip_nested_wasm_program_delimiters(
                &node.tokens,
                wasm_prog_depth,
                resolver,
            );
            frames.push(WasmExpansionFrame {
                iter: child_tokens.iter(),
                node_id: Some(node.id),
                shorthand: None,
            });
            continue;
        }
        if matches!(sh, DcShorthand::Short(_) | DcShorthand::Format(_))
            && !is_non_helper_wasm_stream_token(gid, resolver)
        {
            if let Some(sg) = resolver.seed_graph() {
                if let Some((opt_node_id, helper_tokens)) =
                    sg.resolve_wasm_helper_shorthand(sh)?
                {
                    ensure!(
                        visited_shorthands.insert(sh),
                        "Cycle detected while expanding graph WASM helper shorthand {sh}"
                    );
                    if let Some(nid) = opt_node_id {
                        ensure!(
                            visited_nodes.insert(nid),
                            "Cycle detected while expanding graph WASM helper node l{nid}"
                        );
                    }
                    let child_tokens = strip_nested_wasm_program_delimiters(
                        helper_tokens,
                        wasm_prog_depth,
                        resolver,
                    );
                    frames.push(WasmExpansionFrame {
                        iter: child_tokens.iter(),
                        node_id: opt_node_id,
                        shorthand: Some(sh),
                    });
                    continue;
                }
            } else if let Some(def_tokens) =
                resolver.resolve_wasm_definition_tokens(gid)
            {
                ensure!(
                    visited_shorthands.insert(sh),
                    "Cycle detected while expanding graph WASM helper shorthand {sh}"
                );
                let child_tokens = strip_nested_wasm_program_delimiters(
                    def_tokens,
                    wasm_prog_depth,
                    resolver,
                );
                frames.push(WasmExpansionFrame {
                    iter: child_tokens.iter(),
                    node_id: None,
                    shorthand: Some(sh),
                });
                continue;
            }
        }
        if resolver.token_fills_role(gid, DcRole::BeginWasmProgram)
            || resolver.token_fills_role(gid, DcRole::BeginLiteral)
        {
            wasm_prog_depth = wasm_prog_depth.saturating_add(1);
        } else if resolver.token_fills_role(gid, DcRole::EndWasmProgram)
            || resolver.token_fills_role(gid, DcRole::EndLiteral)
        {
            wasm_prog_depth = wasm_prog_depth.saturating_sub(1);
        }
        expanded_dc_str.push(DcChar::from_u128(gid));
    }
    let parsed_mstr = DcMstring::from_dc_str_with_policy_and_resolver(
        &expanded_dc_str,
        &DcProjectionPolicy::strict(),
        resolver,
    )?;
    if out_doc.is_empty() {
        *out_doc = parsed_mstr;
    } else {
        let mut combined = out_doc.to_dc_string_with_policy_and_resolver(
            &DcProjectionPolicy::strict(),
            resolver,
        )?;
        combined.push_dc_str(&expanded_dc_str);
        *out_doc = DcMstring::from_dc_str_with_policy_and_resolver(
            &combined,
            &DcProjectionPolicy::strict(),
            resolver,
        )?;
    }
    Ok(())
}

/// Expands a slice of [`ctb_storage_minimal::shorthand::DcShorthand`] graph WASM tokens
/// (resolving nested helper shorthands and standalone `Routine` entities) into an executable
/// [`DcMstring`] Dc-WASM document.
///
/// # Errors
/// Returns an error if any helper shorthand or graph reference fails to resolve or forms a cycle.
pub fn expand_graph_wasm_shorthands_to_dcmstring(
    wasm_shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let mut wasm_doc = DcMstring::new();
    expand_graph_wasm_shorthands(wasm_shorthands, resolver, &mut wasm_doc)?;
    Ok(wasm_doc)
}

/// Runs a pure-compute Dc-WASM conversion from a slice of [`ctb_storage_minimal::shorthand::DcShorthand`]
/// tokens (such as a `.WASM` definition stored in the system graph) over `input_tokens`.
///
/// # Errors
/// Returns an error if the shorthand tokens cannot be converted or if the WASM conversion fails.
pub fn run_graph_wasm_tokens_on_dc_slice(
    wasm_shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    input_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    run_graph_wasm_tokens_on_dc_slice_with_quota(
        wasm_shorthands,
        input_tokens,
        resolver,
        None,
    )
}

pub(super) fn lookup_graph_target_substitute_any_backend(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    target: &ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget,
) -> Result<Option<WasmSubstituteDescriptor>> {
    #[cfg(not(any(test, feature = "wasm-substitutes")))]
    {
        let _ = (sg, target);
        return Ok(None);
    }

    #[cfg(any(test, feature = "wasm-substitutes"))]
    {
        ctb_wasm_substitutes::ensure_registered();

        let kind_tag = target.kind.abi_kind_tag();
        if sg.is_pure_bundled_system_snapshot()
            && let Some(pin_id) = sg.system_block_most_recent_node_id()
            && let Some(hit) =
                ctb_wasm_substitute_rt::lookup_substitute_by_bundled_pin(
                    WASM_RESOURCE_ACCOUNTING_VERSION,
                    target.global_id,
                    kind_tag,
                    pin_id,
                )
        {
            return Ok(Some(hit));
        }

        static TARGET_SUB_CACHE: std::sync::OnceLock<
            std::sync::Mutex<
                std::collections::HashMap<
                    ((u64, u128), u128, u8),
                    Option<WasmSubstituteDescriptor>,
                >,
            >,
        > = std::sync::OnceLock::new();
        let key = (seed_graph_cache_identity(sg), target.global_id, kind_tag);
        let cache = TARGET_SUB_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        if let Ok(guard) = cache.lock()
            && let Some(&cached) = guard.get(&key)
        {
            return Ok(cached);
        }
        let rev_sha256 = sg.compute_substitute_target_revision_sha256(target)?;
        let found = lookup_substitute_by_graph_revision(
            WASM_RESOURCE_ACCOUNTING_VERSION,
            target.global_id,
            &rev_sha256,
        );
        if let Ok(mut guard) = cache.lock() {
            if guard.len() >= 1024 {
                guard.clear();
            }
            guard.insert(key, found);
        }
        Ok(found)
    }
}

pub(super) fn lookup_cached_graph_target_substitute(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    target: &ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget,
) -> Result<Option<WasmSubstituteDescriptor>> {
    if effective_wasm_execution_backend(DcWasmExecutionBackend::Auto)
        == DcWasmExecutionBackend::ForceTinyWasm
    {
        return Ok(None);
    }
    lookup_graph_target_substitute_any_backend(sg, target)
}

/// Runs a pure-compute Dc-WASM conversion from a slice of [`ctb_storage_minimal::shorthand::DcShorthand`]
/// tokens over `input_tokens` using an optional [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if the shorthand tokens cannot be converted or if the WASM conversion fails.
pub fn run_graph_wasm_tokens_on_dc_slice_with_quota(
    wasm_shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    input_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    static GRAPH_WASM_SHORTHANDS_BYTECODE_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<
                (u64, Option<u128>, [u8; 32]),
                std::sync::Arc<Vec<u8>>,
            >,
        >,
    > = std::sync::OnceLock::new();

    let mut input_doc = DcMstring::new();
    for &tok in input_tokens {
        input_doc.push_char(tok);
    }

    if let Some(sg) = resolver.seed_graph() {
        let most_recent = sg.system_block_most_recent_node_id();
        let mut hasher = Sha256::new();
        hasher.update(b"ctb-graph-wasm-sh-v1");
        let mut all_valid = true;
        for sh in wasm_shorthands {
            if let Ok(gid) = sh.to_global_id() {
                hasher.update(gid.to_le_bytes());
            } else {
                all_valid = false;
                break;
            }
        }
        if all_valid {
            let sh_digest: [u8; 32] = hasher.finalize().into();
            let key = (sg.instance_id(), most_recent, sh_digest);
            let cache =
                GRAPH_WASM_SHORTHANDS_BYTECODE_CACHE.get_or_init(|| {
                    std::sync::Mutex::new(std::collections::HashMap::new())
                });
            let cached_bytes =
                cache.lock().ok().and_then(|g| g.get(&key).cloned());
            if let Some(wasm_bytes) = cached_bytes {
                return run_wasm_bytes_pure_conversion_with_quota(
                    &wasm_bytes,
                    &input_doc,
                    most_recent,
                    shared_quota,
                );
            }
            let mut wasm_doc = DcMstring::new();
            expand_graph_wasm_shorthands(
                wasm_shorthands,
                resolver,
                &mut wasm_doc,
            )?;
            let assembled = std::sync::Arc::new(
                dcmstring_to_wasm_with_resolver(&wasm_doc, resolver)?,
            );
            if let Ok(mut guard) = cache.lock() {
                const MAX_GRAPH_WASM_SHORTHANDS_CACHE_ENTRIES: usize =
                    if cfg!(target_pointer_width = "32") {
                        64
                    } else {
                        512
                    };
                if guard.len() >= MAX_GRAPH_WASM_SHORTHANDS_CACHE_ENTRIES {
                    guard.clear();
                }
                guard.insert(key, std::sync::Arc::clone(&assembled));
            }
            return run_wasm_bytes_pure_conversion_with_quota(
                &assembled,
                &input_doc,
                most_recent,
                shared_quota,
            );
        }
    }

    let mut wasm_doc = DcMstring::new();
    expand_graph_wasm_shorthands(wasm_shorthands, resolver, &mut wasm_doc)?;

    run_dc_wasm_pure_conversion_with_resolver_and_quota(
        &wasm_doc,
        &input_doc,
        resolver,
        shared_quota,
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
    use crate::{DcMixedEncode, DcMstring};
    use ctb_formats_dcdata::DcShorthand;
    use ctb_formats_dcdata::tinywasm::{Module, Store};


    #[crate::ctb_test]
    fn test_gate1_transitive_short_and_long_wasm_helper_expansion_and_direct_lowering()
    -> Result<()> {
        use ctb_formats_dcdata::ctbnbdl::LedgerNode;
        use ctb_storage_minimal::shorthand::DcShorthand;

        let i32_dc = i32_type_dc();
        let pin_id: u128 = 8_589_999_950;

        // Build a leaf WASM routine node `l<leaf_node_id>` that writes 'Z' (90) at linear memory 64,
        // sets out_ptr = 64, out_len = 1, and returns 0 (Complete).
        let mut leaf_mstr = DcMstring::new();
        leaf_mstr.push_char(DcChar::from_short(260));
        leaf_mstr.push_char(DcChar::from_short(262));
        leaf_mstr.push_char(DcChar::from_short(280));
        leaf_mstr.push_char(i32_dc);
        leaf_mstr.push_char(DcChar::from_short(263));
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&90, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(705)); // i32.store8
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&2, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&2, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(261));

        let leaf_tokens: Vec<DcShorthand> = leaf_mstr
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let leaf_node_id = 8_589_999_941_u128;
        let mid_node_id = 8_589_999_944_u128;
        let retracted_node_id = 8_589_999_947_u128;

        let mut nodes =
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()?
                .nodes()
                .to_vec();
        // 1. Leaf node `l<leaf_node_id>` (wasm_routine literal)
        nodes.push(LedgerNode {
            id: leaf_node_id,
            tokens: leaf_tokens.clone(),
            comment: String::new(),
            created_ns: None,
        });
        // 2. Short(3930) has Dc 611 "Canonical decomposition" -> l<leaf_node_id>
        nodes.push(LedgerNode {
            id: 8_589_999_942,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3930),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_943,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(8_589_999_942),
                DcShorthand::Long(leaf_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        // 3. Mid node `l<mid_node_id>` wraps `1927 Short(3930) 1928`, and Short(3931) has Dc 611 -> l<mid_node_id>
        nodes.push(LedgerNode {
            id: mid_node_id,
            tokens: vec![
                DcShorthand::Short(1927),
                DcShorthand::Short(3930),
                DcShorthand::Short(1928),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_945,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3931),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_946,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(8_589_999_945),
                DcShorthand::Long(mid_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        // 4. Short(3932) had Dc 611 -> l<retracted_node_id>, which was retracted via Dc 592 "Retracts"
        nodes.push(LedgerNode {
            id: retracted_node_id,
            tokens: leaf_tokens,
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_948,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3932),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_949,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(8_589_999_948),
                DcShorthand::Long(retracted_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: pin_id,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(retracted_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });

        let sg = std::sync::Arc::new(
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::from_nodes(nodes),
        );
        let mut resolver = (**default_syntax_resolver()).clone();
        resolver.set_seed_graph(sg);
        let resolver_arc = std::sync::Arc::new(resolver);
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            pin_id,
            std::sync::Arc::clone(&resolver_arc),
        );

        // A. Transitive expansion via `run_graph_wasm_tokens_on_dc_slice_with_quota`:
        // `Short(3931)` -> `l<mid_node_id>` (`1927 Short(3930) 1928`) -> `Short(3930)` -> `l<leaf_node_id>`!
        let out_mstr = run_graph_wasm_tokens_on_dc_slice_with_quota(
            &[DcShorthand::Short(3931)],
            &[],
            resolver_arc.as_ref(),
            None,
        )?;
        assert_eq!(
            out_mstr.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(90)]
        );

        // B. Calling `dcmstring_to_wasm_with_resolver` directly on a Dc-WASM document referencing
        //    both `Long(leaf_node_id)` and transitive `Short(3931)` (with and without leading `641 l<pin_id>`):
        let mut direct_long_doc = DcMstring::new();
        direct_long_doc.push_char(DcChar::from_short(1927));
        direct_long_doc.push_char(DcChar::from_long(leaf_node_id));
        direct_long_doc.push_char(DcChar::from_short(1928));
        let wasm_bytes_long = dcmstring_to_wasm_with_resolver(
            &direct_long_doc,
            resolver_arc.as_ref(),
        )?;
        let WasmStepOutcome::Complete(out_long) =
            DcWasmSession::from_wasm_bytes(
                &wasm_bytes_long,
                &DcMstring::new(),
                None,
            )?
            .step()?
        else {
            bail!("Expected Complete outcome from wasm_bytes_long");
        };
        assert_eq!(
            out_long.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(90)]
        );

        let mut pinned_short_doc = DcMstring::new();
        pinned_short_doc.push_char(DcChar::from_short(641));
        pinned_short_doc.push_char(DcChar::from_long(pin_id));
        pinned_short_doc.push_char(DcChar::from_short(1927));
        pinned_short_doc.push_char(DcChar::from_short(3931));
        pinned_short_doc.push_char(DcChar::from_short(1928));
        let wasm_bytes_short = dcmstring_to_wasm_with_resolver(
            &pinned_short_doc,
            default_syntax_resolver().as_ref(),
        )?;
        let WasmStepOutcome::Complete(out_short) =
            DcWasmSession::from_wasm_bytes(
                &wasm_bytes_short,
                &DcMstring::new(),
                None,
            )?
            .step()?
        else {
            bail!("Expected Complete outcome from wasm_bytes_short");
        };
        assert_eq!(
            out_short.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(90)]
        );

        // C. Retracted Short-Dc WASM helper `Short(3932)` must fail expansion with a retraction error:
        let mut retracted_doc = DcMstring::new();
        retracted_doc.push_char(DcChar::from_short(1927));
        retracted_doc.push_char(DcChar::from_short(3932));
        retracted_doc.push_char(DcChar::from_short(1928));
        let retracted_err = dcmstring_to_wasm_with_resolver(
            &retracted_doc,
            resolver_arc.as_ref(),
        )
        .expect_err("Retracted Short-Dc WASM helper must be rejected");
        assert!(
            retracted_err.to_string().contains("retracted"),
            "Unexpected error for retracted Short-Dc WASM helper: {retracted_err}"
        );

        Ok(())
    }


    fn build_lang_say_wasm_shorthands() -> Result<Vec<DcShorthand>> {
        let i32_dc = i32_type_dc();
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(1927));
        doc.push_char(DcChar::from_short(260));
        doc.push_char(DcChar::from_short(262));
        doc.push_char(DcChar::from_short(280));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(263));

        // 7 i32 locals: 0=pos, 1=body_end, 2=dst, 3=out_start, 4=b0, 5=tok_len, 6=last_is_lf
        doc.push_char(DcChar::from_short(310));
        doc.push_char(DcChar::from_short(565));
        for idx in 0..7 {
            if idx > 0 {
                doc.push_char(DcChar::from_short(312));
            }
            doc.push_char(i32_dc);
        }
        doc.push_char(DcChar::from_short(311));

        let emit_op = |out: &mut DcMstring, op: u32| {
            out.push_char(DcChar::from_short(op));
        };
        let emit_u32 = |out: &mut DcMstring, op: u32, val: u32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_i32 = |out: &mut DcMstring, op: u32, val: i32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_mem = |out: &mut DcMstring,
                        op: u32,
                        align: u32,
                        offset: u32|
         -> Result<()> {
            out.push_char(DcChar::from_short(op));
            0u32.encode_dc_mixed(out)?;
            align.encode_dc_mixed(out)?;
            offset.encode_dc_mixed(out)
        };
        let emit_trap_if = |out: &mut DcMstring| {
            out.push_char(DcChar::from_short(651));
            out.push_char(DcChar::from_short(316));
            out.push_char(DcChar::from_short(647));
            out.push_char(DcChar::from_short(658));
        };
        let emit_dctf_len_at_pos = |out: &mut DcMstring| -> Result<()> {
            emit_u32(out, 679, 0)?; // local.get 0 (pos)
            emit_mem(out, 692, 0, 0)?; // i32.load8_u
            emit_u32(out, 681, 4)?; // local.tee 4 (b0)
            emit_i32(out, 712, 128)?;
            emit_op(out, 720); // i32.lt_u
            emit_op(out, 651); // if (result i32)
            out.push_char(i32_dc);
            emit_i32(out, 712, 1)?;
            emit_op(out, 652); // else
            emit_u32(out, 679, 4)?; // local.get 4 (b0)
            emit_i32(out, 712, 255)?;
            emit_op(out, 720); // i32.lt_u
            emit_op(out, 651); // if (result i32)
            out.push_char(i32_dc);
            emit_i32(out, 712, 255)?;
            emit_u32(out, 679, 4)?;
            emit_op(out, 754); // i32.sub
            emit_i32(out, 712, 24)?;
            emit_op(out, 763); // i32.shl
            emit_op(out, 750); // i32.clz
            emit_op(out, 652); // else
            emit_i32(out, 712, 8)?;
            emit_u32(out, 679, 0)?; // local.get 0 (pos)
            emit_mem(out, 692, 0, 1)?; // i32.load8_u offset=1
            emit_i32(out, 712, 2)?;
            emit_op(out, 765); // i32.shr_u
            emit_i32(out, 712, 15)?;
            emit_op(out, 760); // i32.and
            emit_op(out, 753); // i32.add
            emit_op(out, 658); // end inner if
            emit_op(out, 658); // end outer if
            emit_u32(out, 680, 5) // local.set 5 (tok_len)
        };

        // 1. Check in_len >= 29
        emit_i32(&mut doc, 712, 4)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_u32(&mut doc, 681, 1)?; // local.tee 1 (in_len)
        emit_i32(&mut doc, 712, 29)?;
        emit_op(&mut doc, 720); // i32.lt_u
        emit_trap_if(&mut doc);

        // 2. pos = in_ptr, out_start = dst = in_ptr + in_len, body_end = out_start - 8, mem[8] = out_start
        emit_i32(&mut doc, 712, 0)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_u32(&mut doc, 681, 0)?; // local.tee 0 (pos)
        emit_u32(&mut doc, 679, 1)?; // local.get 1 (in_len)
        emit_op(&mut doc, 753); // i32.add
        emit_u32(&mut doc, 681, 3)?; // local.tee 3 (out_start)
        emit_u32(&mut doc, 680, 2)?; // local.set 2 (dst)
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 8)?;
        emit_op(&mut doc, 754); // i32.sub
        emit_u32(&mut doc, 680, 1)?; // local.set 1 (body_end)
        emit_i32(&mut doc, 712, 8)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_mem(&mut doc, 701, 2, 0)?; // mem[8] = out_start

        // 3. Skip token 0 (routine identifier)
        emit_dctf_len_at_pos(&mut doc)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 5)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;

        // 4. Verify pos + 20 <=_u body_end
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 20)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);

        let dctf_i32 = |short_id: u32| -> Result<i32> {
            let mut s = DcMstring::new();
            s.push_char(DcChar::from_short(short_id));
            let dc_str = s.to_dc_string()?;
            let bytes: [u8; 4] =
                dc_str.as_bytes().try_into().map_err(|_| {
                    anyhow!("Expected 4-byte DcTF for short Dc {short_id}")
                })?;
            Ok(i32::from_le_bytes(bytes))
        };

        // 5. Verify header tokens 258, 260, 262, 264, 263 at pos + 0..16
        for (offset, short_id) in
            [(0u32, 258u32), (4, 260), (8, 262), (12, 264), (16, 263)]
        {
            emit_u32(&mut doc, 679, 0)?;
            emit_mem(&mut doc, 687, 0, offset)?;
            emit_i32(&mut doc, 712, dctf_i32(short_id)?)?;
            emit_op(&mut doc, 718); // i32.ne
            emit_trap_if(&mut doc);
        }

        // 6. Verify closing tokens 261, 259 at body_end + 0..4
        for (offset, short_id) in [(0u32, 261u32), (4, 259)] {
            emit_u32(&mut doc, 679, 1)?;
            emit_mem(&mut doc, 687, 0, offset)?;
            emit_i32(&mut doc, 712, dctf_i32(short_id)?)?;
            emit_op(&mut doc, 718); // i32.ne
            emit_trap_if(&mut doc);
        }

        // 7. pos += 20
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 20)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;

        // 8. Payload loop: block { loop { ... } }
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 717); // i32.eq
        emit_u32(&mut doc, 660, 1)?; // br_if 1

        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);

        // If pos + 4 <=_u body_end: check premature 261 and escape 255
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 4)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 724); // i32.le_u
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 687, 0, 0)?;
        emit_i32(&mut doc, 712, dctf_i32(261)?)?; // 261
        emit_op(&mut doc, 717);
        emit_trap_if(&mut doc);

        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 687, 0, 0)?;
        emit_i32(&mut doc, 712, dctf_i32(255)?)?; // 255
        emit_op(&mut doc, 717);
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 4)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 681, 0)?; // pos += 4
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 726); // i32.ge_u
        emit_trap_if(&mut doc);
        emit_op(&mut doc, 658); // end if 255

        emit_op(&mut doc, 658); // end if pos + 4 <= body_end

        // Decode tok_len of payload token at pos
        emit_dctf_len_at_pos(&mut doc)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 5)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);

        // Update last_is_lf = (tok_len == 1 && b0 == 10) || (tok_len == 4 && i32.load(pos) == Dc 120)
        emit_u32(&mut doc, 679, 5)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 679, 4)?;
        emit_i32(&mut doc, 712, 10)?;
        emit_op(&mut doc, 717);
        emit_op(&mut doc, 760); // i32.and
        emit_u32(&mut doc, 679, 5)?;
        emit_i32(&mut doc, 712, 4)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 687, 0, 0)?;
        emit_i32(&mut doc, 712, dctf_i32(120)?)?; // Dc 120 ("LF")
        emit_op(&mut doc, 717);
        emit_op(&mut doc, 760); // i32.and
        emit_op(&mut doc, 761); // i32.or
        emit_u32(&mut doc, 680, 6)?; // local.set 6 (last_is_lf)

        // Copy tok_len bytes from pos to dst
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 5)?;
        emit_op(&mut doc, 716); // i32.eqz
        emit_u32(&mut doc, 660, 1)?; // br_if 1
        emit_u32(&mut doc, 679, 2)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 692, 0, 0)?;
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_u32(&mut doc, 679, 5)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 754);
        emit_u32(&mut doc, 680, 5)?;
        emit_u32(&mut doc, 659, 0)?; // br 0
        emit_op(&mut doc, 658); // end inner loop
        emit_op(&mut doc, 658); // end inner block

        emit_u32(&mut doc, 659, 0)?; // br 0 (outer payload loop)
        emit_op(&mut doc, 658); // end outer loop
        emit_op(&mut doc, 658); // end outer block

        // 9. Append '\n' if last_is_lf == 0
        emit_u32(&mut doc, 679, 6)?;
        emit_op(&mut doc, 716); // i32.eqz
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 10)?;
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_op(&mut doc, 658);

        // 10. mem[12] = dst - out_start; return 0
        emit_i32(&mut doc, 712, 12)?;
        emit_u32(&mut doc, 679, 2)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_op(&mut doc, 754);
        emit_mem(&mut doc, 701, 2, 0)?;
        emit_i32(&mut doc, 712, 0)?;

        doc.push_char(DcChar::from_short(261));
        doc.push_char(DcChar::from_short(1928));

        Ok(doc
            .to_dc_string()?
            .chars()
            .map(|ch| DcShorthand::from_global_id(ch.to_u128()))
            .collect())
    }

    fn build_supervisor_wasm_shorthands() -> Result<Vec<DcShorthand>> {
        let i32_dc = i32_type_dc();
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(1927));
        doc.push_char(DcChar::from_short(260));
        doc.push_char(DcChar::from_short(262));
        doc.push_char(DcChar::from_short(280));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(263));

        // 5 i32 locals: 0=pos, 1=in_end, 2=idx, 3=b0, 4=dst
        doc.push_char(DcChar::from_short(310));
        doc.push_char(DcChar::from_short(565));
        for idx in 0..5 {
            if idx > 0 {
                doc.push_char(DcChar::from_short(312));
            }
            doc.push_char(i32_dc);
        }
        doc.push_char(DcChar::from_short(311));

        let emit_op = |out: &mut DcMstring, op: u32| {
            out.push_char(DcChar::from_short(op));
        };
        let emit_u32 = |out: &mut DcMstring, op: u32, val: u32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_i32 = |out: &mut DcMstring, op: u32, val: i32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_i64 = |out: &mut DcMstring, op: u32, val: i64| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_mem = |out: &mut DcMstring,
                        op: u32,
                        align: u32,
                        offset: u32|
         -> Result<()> {
            out.push_char(DcChar::from_short(op));
            0u32.encode_dc_mixed(out)?;
            align.encode_dc_mixed(out)?;
            offset.encode_dc_mixed(out)
        };
        let emit_trap_if = |out: &mut DcMstring| {
            out.push_char(DcChar::from_short(651));
            out.push_char(DcChar::from_short(316));
            out.push_char(DcChar::from_short(647));
            out.push_char(DcChar::from_short(658));
        };

        // 1. pos = in_ptr, in_end = dst = in_ptr + in_len, mem[8] = dst
        emit_i32(&mut doc, 712, 0)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_u32(&mut doc, 681, 0)?; // local.tee 0 (pos)
        emit_i32(&mut doc, 712, 4)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_op(&mut doc, 753); // i32.add
        emit_u32(&mut doc, 681, 1)?; // local.tee 1 (in_end)
        emit_u32(&mut doc, 680, 4)?; // local.set 4 (dst)
        emit_i32(&mut doc, 712, 8)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_mem(&mut doc, 701, 2, 0)?; // mem[8] = dst

        // 2. If in_len == 0 (pos == in_end): synthesize default 76-byte config at mem[64..140]
        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 717); // i32.eq
        emit_op(&mut doc, 651); // if
        doc.push_char(DcChar::from_short(316));

        emit_i32(&mut doc, 712, 64)?;
        emit_i32(&mut doc, 712, 3)?;
        emit_mem(&mut doc, 701, 2, 0)?; // accounting_version = 3
        for (addr, val) in [
            (68i32, 10_000_000_i64),
            (76, 256),
            (84, -1),
            (92, 65_536),
            (100, -1),
            (108, 4_194_304),
            (116, 16_777_216),
            (124, 1_048_576),
            (132, 16_777_216),
        ] {
            emit_i32(&mut doc, 712, addr)?;
            emit_i64(&mut doc, 713, val)?;
            emit_mem(&mut doc, 702, 0, 0)?;
        }

        emit_op(&mut doc, 652); // else: decode UTF-8 bytes from pos..in_end into mem[64..140]
        emit_i32(&mut doc, 712, 0)?;
        emit_u32(&mut doc, 680, 2)?; // idx = 0
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 660, 1)?; // br_if 1

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 76)?;
        emit_op(&mut doc, 726); // i32.ge_u
        emit_trap_if(&mut doc);

        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 692, 0, 0)?;
        emit_u32(&mut doc, 681, 3)?; // b0
        emit_i32(&mut doc, 712, 128)?;
        emit_op(&mut doc, 720); // i32.lt_u
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;
        emit_op(&mut doc, 652); // else: 2-byte UTF-8
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 2)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 254)?;
        emit_op(&mut doc, 760);
        emit_i32(&mut doc, 712, 194)?;
        emit_op(&mut doc, 718); // i32.ne
        emit_trap_if(&mut doc);
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 3)?;
        emit_op(&mut doc, 760);
        emit_i32(&mut doc, 712, 6)?;
        emit_op(&mut doc, 763);
        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 692, 0, 1)?;
        emit_i32(&mut doc, 712, 63)?;
        emit_op(&mut doc, 760);
        emit_op(&mut doc, 761);
        emit_u32(&mut doc, 680, 3)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 2)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;
        emit_op(&mut doc, 658); // end if b0 < 128

        emit_u32(&mut doc, 679, 2)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_mem(&mut doc, 705, 0, 64)?; // mem[64 + idx] = byte
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_u32(&mut doc, 659, 0)?; // br 0
        emit_op(&mut doc, 658); // end loop
        emit_op(&mut doc, 658); // end block

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 76)?;
        emit_op(&mut doc, 718); // i32.ne
        emit_trap_if(&mut doc);

        emit_op(&mut doc, 658); // end if in_len == 0

        // 3. Validate accounting_version in {2, 3}, max_instructions_per_step > 0, max_memory_pages > 0
        emit_i32(&mut doc, 712, 64)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_i32(&mut doc, 712, 3)?;
        emit_op(&mut doc, 718);
        emit_i32(&mut doc, 712, 64)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_i32(&mut doc, 712, 2)?;
        emit_op(&mut doc, 718);
        emit_op(&mut doc, 760); // i32.and
        emit_trap_if(&mut doc);

        emit_i32(&mut doc, 712, 68)?;
        emit_mem(&mut doc, 688, 0, 0)?;
        emit_op(&mut doc, 727); // i64.eqz
        emit_trap_if(&mut doc);

        emit_i32(&mut doc, 712, 76)?;
        emit_mem(&mut doc, 688, 0, 0)?;
        emit_op(&mut doc, 727); // i64.eqz
        emit_trap_if(&mut doc);

        // 4. Encode mem[64..140] as 76 UTF-8 characters into dst
        emit_i32(&mut doc, 712, 0)?;
        emit_u32(&mut doc, 680, 2)?; // idx = 0
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 76)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 660, 1)?; // br_if 1

        emit_u32(&mut doc, 679, 2)?;
        emit_mem(&mut doc, 692, 0, 64)?;
        emit_u32(&mut doc, 681, 3)?; // b0
        emit_i32(&mut doc, 712, 128)?;
        emit_op(&mut doc, 720); // i32.lt_u
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 4)?;
        emit_op(&mut doc, 652); // else: 2-byte UTF-8
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 6)?;
        emit_op(&mut doc, 765);
        emit_i32(&mut doc, 712, 192)?;
        emit_op(&mut doc, 761);
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 63)?;
        emit_op(&mut doc, 760);
        emit_i32(&mut doc, 712, 128)?;
        emit_op(&mut doc, 761);
        emit_mem(&mut doc, 705, 0, 1)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_i32(&mut doc, 712, 2)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 4)?;
        emit_op(&mut doc, 658);

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_u32(&mut doc, 659, 0)?; // br 0
        emit_op(&mut doc, 658); // end loop
        emit_op(&mut doc, 658); // end block

        // 5. mem[12] = dst - in_end; return 0
        emit_i32(&mut doc, 712, 12)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 754);
        emit_mem(&mut doc, 701, 2, 0)?;
        emit_i32(&mut doc, 712, 0)?;

        doc.push_char(DcChar::from_short(261));
        doc.push_char(DcChar::from_short(1928));

        Ok(doc
            .to_dc_string()?
            .chars()
            .map(|ch| DcShorthand::from_global_id(ch.to_u128()))
            .collect())
    }

    #[crate::ctb_test]
    fn test_builtin_graph_wasm_routines() -> Result<()> {
        let resolver = default_syntax_resolver();
        let lang_say_shorthands = build_lang_say_wasm_shorthands()?;
        let sup_shorthands = build_supervisor_wasm_shorthands()?;

        // 1. Verify lang.say .WASM routine across all cases:
        for (payload, expected) in [
            (Vec::new(), vec![DcChar::from('\n')]),
            (
                vec![DcChar::from('A')],
                vec![DcChar::from('A'), DcChar::from('\n')],
            ),
            (
                vec![DcChar::from('A'), DcChar::from('\n')],
                vec![DcChar::from('A'), DcChar::from('\n')],
            ),
            (
                vec![DcChar::from('\r'), DcChar::from('\n')],
                vec![DcChar::from('\r'), DcChar::from('\n')],
            ),
            (
                vec![DcChar::from('\r')],
                vec![DcChar::from('\r'), DcChar::from('\n')],
            ),
            (vec![DcChar::from_short(120)], vec![DcChar::from_short(120)]),
            (
                vec![DcChar::from_short(255), DcChar::from_short(261)],
                vec![
                    DcChar::from_short(255),
                    DcChar::from_short(261),
                    DcChar::from('\n'),
                ],
            ),
        ] {
            let mut call = DcMstring::new();
            call.push_char(DcChar::from_short(256));
            call.push_char(DcChar::from_short(258));
            let text: DcMstring = payload.into_iter().collect();
            text.encode_dc_mixed(&mut call)?;
            call.push_char(DcChar::from_short(259));
            let call_tokens: Vec<DcChar> =
                call.to_dc_string()?.chars().collect();
            let out_doc = run_graph_wasm_tokens_on_dc_slice_with_quota(
                &lang_say_shorthands,
                &call_tokens,
                resolver.as_ref(),
                None,
            )?;
            let actual: Vec<DcChar> = out_doc.to_dc_string()?.chars().collect();
            assert_eq!(actual, expected);

            // Missing trailing 259 must trap:
            assert!(
                run_graph_wasm_tokens_on_dc_slice_with_quota(
                    &lang_say_shorthands,
                    &call_tokens[..call_tokens.len() - 1],
                    resolver.as_ref(),
                    None,
                )
                .is_err()
            );
        }

        // Non-string literal type (280) must trap:
        let non_string_tokens = [
            DcChar::from_short(256),
            DcChar::from_short(258),
            DcChar::from_short(260),
            DcChar::from_short(262),
            DcChar::from_short(280),
            DcChar::from_short(263),
            DcChar::from('A'),
            DcChar::from_short(261),
            DcChar::from_short(259),
        ];
        assert!(
            run_graph_wasm_tokens_on_dc_slice_with_quota(
                &lang_say_shorthands,
                &non_string_tokens,
                resolver.as_ref(),
                None,
            )
            .is_err()
        );

        // 2. Verify supervisor .WASM routine (empty input -> default limits; valid config -> roundtrip; invalid -> trap):
        let empty_out = run_graph_wasm_tokens_on_dc_slice_with_quota(
            &sup_shorthands,
            &[],
            resolver.as_ref(),
            None,
        )?;
        let empty_bytes: Vec<u8> = empty_out
            .to_dc_string()?
            .chars()
            .map(|c| u8::try_from(c.to_unicode().unwrap()).unwrap())
            .collect();
        assert_eq!(
            DcWasmResourceLimits::decode_canonical_config_bytes(&empty_bytes)?,
            DcWasmResourceLimits::default()
        );

        let custom_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(5_000)
            .with_max_memory_pages(32);
        let custom_tokens: Vec<DcChar> = custom_limits
            .encode_canonical_config_bytes()
            .into_iter()
            .map(|b| DcChar::from_unicode(u32::from(b)).unwrap())
            .collect();
        let custom_out = run_graph_wasm_tokens_on_dc_slice_with_quota(
            &sup_shorthands,
            &custom_tokens,
            resolver.as_ref(),
            None,
        )?;
        let custom_out_bytes: Vec<u8> = custom_out
            .to_dc_string()?
            .chars()
            .map(|c| u8::try_from(c.to_unicode().unwrap()).unwrap())
            .collect();
        assert_eq!(
            DcWasmResourceLimits::decode_canonical_config_bytes(
                &custom_out_bytes
            )?,
            custom_limits
        );

        for invalid in [
            DcWasmResourceLimits {
                accounting_version: 1,
                ..DcWasmResourceLimits::default()
            },
            DcWasmResourceLimits {
                accounting_version: 4,
                ..DcWasmResourceLimits::default()
            },
            DcWasmResourceLimits::default().with_max_instructions_per_step(0),
            DcWasmResourceLimits::default().with_max_memory_pages(0),
        ] {
            let bad_tokens: Vec<DcChar> = invalid
                .encode_canonical_config_bytes()
                .into_iter()
                .map(|b| DcChar::from_unicode(u32::from(b)).unwrap())
                .collect();
            assert!(
                run_graph_wasm_tokens_on_dc_slice_with_quota(
                    &sup_shorthands,
                    &bad_tokens,
                    resolver.as_ref(),
                    None,
                )
                .is_err()
            );
        }

        // Dc 256 (lang.say) belongs to Stage 2 (impls/) in the VSO language, so it has no Stage 0 .wat definition yet.
        assert_eq!(
            resolver.resolve_wasm_definition_tokens(
                DcChar::from_short(256).to_u128()
            ),
            None,
            "Dc 256 (lang.say) belongs in Stage 2 (impls/), not Stage 0 (.wat)"
        );
        let sg = resolver
            .seed_graph()
            .expect("Default syntax resolver must expose SeedGraphIndex");
        assert_eq!(
            resolver
                .resolve_wasm_definition_tokens(
                    DcChar::from_short(1936).to_u128()
                )
                .map(|tokens| sg.expand_interned_string_nodes(tokens))
                .as_deref(),
            Some(sup_shorthands.as_slice()),
            "Dc 1936 (Dc document execution kernel) expanded graph .WASM definition must match build_supervisor_wasm_shorthands()"
        );
        assert_eq!(
            resolver
                .resolve_wasm_definition_tokens(
                    DcChar::from_short(1937).to_u128()
                )
                .map(|tokens| sg.expand_interned_string_nodes(tokens))
                .as_deref(),
            Some(sup_shorthands.as_slice()),
            "Dc 1937 (Collective Toolbox Workspace) expanded graph .WASM definition must match build_supervisor_wasm_shorthands()"
        );
        Ok(())
    }
}
