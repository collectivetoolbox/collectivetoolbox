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

//! Per-crate `.generated.rs` substitute emitter, manifest v3 verifier, and on-disk synchronization CLI.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[allow(
    clippy::too_many_arguments,
    reason = "Internal helper factoring shared Stage 0 WASM substitute discovery and rev-hash caching across HEAD and historical pin snapshots"
)]
fn collect_stage0_wasm_targets_for_snapshot(
    sg: &SeedGraphIndex,
    res: &DatasetRuleResolver,
    pin_id: u128,
    is_head: bool,
    head_span_min: u128,
    stage0_wasm_sha_by_rev: &mut BTreeMap<(u128, [u8; 32]), [u8; 32]>,
    stage0_wasm_by_sha: &mut BTreeMap<[u8; 32], (String, String)>,
    stage0_regs_by_sha: &mut BTreeMap<[u8; 32], DescriptorRegistration>,
    compiled_target_count: &mut usize,
) -> Result<()> {
    let targets = match sg.discover_stage0_wasm_substitute_targets(is_head) {
        Ok(t) => t,
        Err(err) if !is_head => {
            warn_fmt!(
                "Skipping Stage 0 target discovery at historical pin l{pin_id}: {err:#}"
            );
            return Ok(());
        }
        Err(err) => return Err(err),
    };
    let span = if is_head {
        (head_span_min, pin_id)
    } else {
        (pin_id, pin_id)
    };
    for target in targets {
        let rev_sha256 =
            match sg.compute_substitute_target_revision_sha256(&target) {
                Ok(d) => d,
                Err(err) if !is_head => {
                    warn_fmt!(
                        "Skipping historical Stage 0 revision {} @ l{pin_id}: {err:#}",
                        target.subject
                    );
                    continue;
                }
                Err(err) => return Err(err),
            };
        let wasm_sha256 = if let Some(&cached_sha) =
            stage0_wasm_sha_by_rev.get(&(target.global_id, rev_sha256))
        {
            cached_sha
        } else {
            let wasm_bytes = match compile_system_substitute_target_wasm_bytes(
                &target,
                res,
            ) {
                Ok(b) => b,
                Err(err) if !is_head => {
                    warn_fmt!(
                        "Skipping historical Stage 0 WASM {} @ l{pin_id}: {err:#}",
                        target.subject
                    );
                    continue;
                }
                Err(err) => return Err(err),
            };
            let label = format!("{}@l{pin_id}", target.subject);
            if let Err(err) = validate_wasm_for_substitute(&label, &wasm_bytes)
            {
                if !is_head {
                    continue;
                }
                return Err(err);
            }
            let digest: [u8; 32] = Sha256::digest(&wasm_bytes).into();
            if !stage0_wasm_by_sha.contains_key(&digest) {
                let sha_hex = encode_hex_lower(&digest);
                // Reason for fallback: SHA-256 hex digest is always 64 chars.
                let short_sha = sha_hex.get(..16).unwrap_or(&sha_hex);
                let mod_ident = format!("w_{short_sha}");
                let rust_src = transpile_wasm_to_safe_rust(
                    &wasm_bytes,
                    &TranspileWasmOptions {
                        name: &label,
                        input_sha256_hex: None,
                    },
                )?
                .replace("\nuse crate::utilities::*;\n", "\n");
                stage0_wasm_by_sha.insert(digest, (mod_ident, rust_src));
            }
            stage0_wasm_sha_by_rev
                .insert((target.global_id, rev_sha256), digest);
            digest
        };
        // Reason for fallback: `wasm_sha256` is always present in `stage0_wasm_by_sha` when cached or just inserted.
        let mod_ident = stage0_wasm_by_sha
            .get(&wasm_sha256)
            .map(|(m, _)| m.clone())
            .unwrap_or_default();
        let reg = stage0_regs_by_sha.entry(wasm_sha256).or_insert_with(|| {
            DescriptorRegistration {
                desc_expr: format!(
                    "ctb_sub_std_core::stage0_wasm::{mod_ident}::descriptor()"
                ),
                aliases: BTreeSet::new(),
                pin_spans: Vec::new(),
            }
        });
        reg.aliases.insert((target.global_id, rev_sha256));
        reg.pin_spans.push((
            target.global_id,
            target.kind.abi_kind_tag(),
            span.0,
            span.1,
        ));
        *compiled_target_count = compiled_target_count.saturating_add(1);
    }
    Ok(())
}

/// Generates all per-crate `.generated.rs` files (`<crate_subdir>/<rel_path> -> source`)
/// for an ordered [`GraphNode`] slice.
///
/// # Errors
/// Returns an error if `HEAD` discovery, Stage 0 `.WASM` transpilation, or
/// StageL/StageR `graph_to_rust` transpilation fails.
#[allow(
    clippy::too_many_lines,
    reason = "Coordinates Stage 0 .WASM emission, HEAD StageL/StageR/ComputableDcDocument graph_to_rust compilation, historical test-pin delta generation, and unified registry emission in one deterministic pass"
)]
pub fn generate_crate_files_for_nodes(
    nodes: &[GraphNode],
    repo_root: Option<&Path>,
    seed_without_computable_docs: bool,
    codegen_hex: &str,
) -> Result<(BTreeMap<String, String>, usize)> {
    ensure!(!nodes.is_empty(), "Supplied GraphNode slice must not be empty");
    let mut ordered_nodes = nodes.to_vec();
    ordered_nodes.sort_by_key(|n| n.id);
    let head_id = ordered_nodes
        .last()
        .map(|n| n.id)
        .context("Empty ordered GraphNode slice")?;

    let all_code_events = collect_code_event_node_ids_sorted(&ordered_nodes);
    // Reason for fallback: graphs with zero code-event statements span from the first node ID.
    let head_span_min = all_code_events
        .last()
        .copied()
        .unwrap_or_else(|| ordered_nodes.first().map_or(head_id, |n| n.id));

    let (head_sg, head_resolver) =
        build_snapshot_resolver(&ordered_nodes, head_id, true)?
            .context("Failed building HEAD SeedGraphIndex + DatasetRuleResolver")?;

    // Seed pass only needs HEAD's `std_*` crates + `f1682` so Pass 2 can link
    // `--features use-substitutes`; skip historical pins in the seed pass.
    let allowlisted_pins = if seed_without_computable_docs {
        BTreeSet::new()
    } else {
        collect_allowlisted_test_pins(repo_root, head_id)
    };

    // -------------------------------------------------------------------------
    // Pass A (HEAD): Stage 0 `.WASM` targets at `HEAD` (historical pins are
    // processed in a single snapshot pass alongside Pass C below).
    // -------------------------------------------------------------------------
    let mut stage0_wasm_sha_by_rev: BTreeMap<(u128, [u8; 32]), [u8; 32]> =
        BTreeMap::new();
    let mut stage0_wasm_by_sha: BTreeMap<[u8; 32], (String, String)> =
        BTreeMap::new();
    let mut stage0_regs_by_sha: BTreeMap<[u8; 32], DescriptorRegistration> =
        BTreeMap::new();
    let mut compiled_target_count = 0usize;

    collect_stage0_wasm_targets_for_snapshot(
        &head_sg,
        head_resolver.as_ref(),
        head_id,
        true,
        head_span_min,
        &mut stage0_wasm_sha_by_rev,
        &mut stage0_wasm_by_sha,
        &mut stage0_regs_by_sha,
        &mut compiled_target_count,
    )?;

    // -------------------------------------------------------------------------
    // Pass B: `HEAD` StageL 3 / StageR 3 items & standalone `ComputableDcDocument`s
    // -------------------------------------------------------------------------
    let mut synth_counter = 1u128;
    let (mut head_decls, mut head_scopes, mut head_mod_entry_by_subj) =
        collect_snapshot_raw_decls(
            &head_sg,
            head_resolver.as_ref(),
            true,
            &mut synth_counter,
        )?;
    let head_merkle_by_gid = compute_decl_merkle_hashes(&head_decls, &head_scopes);

    let head_targets = head_sg.discover_system_wasm_substitute_targets()?;
    if !seed_without_computable_docs {
        #[cfg(feature = "use-substitutes")]
        ctb_wasm_substitutes::ensure_registered();

        let f1682_dc =
            DcChar::from_u128(DcShorthand::Format(1682).to_global_id()?);

        for target in &head_targets {
            if target.kind != SystemWasmSubstituteTargetKind::ComputableDcDocument
            {
                continue;
            }
            let (def_node_id, doc_chars) = head_sg
                .resolve_computable_dc_document_decomposition_tokens(
                    target.subject,
                )?
                .with_context(|| {
                    format!(
                        "Computable Dc document {} missing active decomposition",
                        target.subject
                    )
                })?;
            let sr3_mstr = run_graph_stager_dcs_routine_with_quota(
                f1682_dc,
                &doc_chars,
                head_resolver.as_ref(),
                None,
            )
            .with_context(|| {
                format!(
                    "Failed lowering computable Dc document {} via f1682",
                    target.subject
                )
            })?
            .context(
                "Missing active f1682 (Dc string to StageR 3 Dcs) routine in System graph",
            )?;
            let sr3_chars: Vec<DcChar> =
                sr3_mstr.to_dc_string()?.chars().collect();
            let decoded = decode_graph_item_tokens(
                &sr3_chars,
                head_resolver.as_ref(),
                None,
            )
            .with_context(|| {
                format!(
                    "Failed decoding f1682 StageR 3 output for computable Dc document {}",
                    target.subject
                )
            })?;
            let DecodedGraphItem::Module(m) = decoded else {
                bail!(
                    "Expected f1682 output for computable Dc document {} to be a StageR 3 module",
                    target.subject
                );
            };
            let doc_mod_path = vec![
                String::from("other"),
                format!("doc_{}", dc_gid_slug(target.global_id)),
            ];
            let step_gid = ingest_module_into_decls(
                m,
                None,
                def_node_id,
                CrateBucket::Umbrella,
                &doc_mod_path,
                &mut head_decls,
                &mut head_scopes,
                &mut synth_counter,
            )
            .with_context(|| {
                format!(
                    "f1682 StageR 3 module for computable Dc document {} lacked a `step` routine",
                    target.subject
                )
            })?;
            head_mod_entry_by_subj.insert(target.global_id, step_gid);
        }
    }

    let head_env = GraphEnv::build(head_decls, head_scopes)?;
    let mut head_entry_shims = Vec::new();
    let mut graph_desc_specs: Vec<(
        String,
        String,
        [u8; 32],
        u128,
        [u8; 32],
        u8,
        u128,
        u128,
    )> = Vec::new();

    for target in &head_targets {
        if is_stage0_wasm_target(target) {
            continue;
        }
        if seed_without_computable_docs
            && target.kind == SystemWasmSubstituteTargetKind::ComputableDcDocument
        {
            continue;
        }
        // Reason for fallback: per-declaration routine nodes use their own `target.global_id` directly.
        let routine_gid = head_mod_entry_by_subj
            .get(&target.global_id)
            .copied()
            .unwrap_or(target.global_id);
        let rdef = head_env.routines.get(&routine_gid).with_context(|| {
            format!(
                "Discovered runnable graph target {} (routine {}) missing from GraphEnv",
                target.subject,
                dc_gid_slug(routine_gid)
            )
        })?;
        let abi = match target.kind {
            SystemWasmSubstituteTargetKind::StageLConverter { .. }
            | SystemWasmSubstituteTargetKind::StageLRoutineBytes
            | SystemWasmSubstituteTargetKind::StageRConverter { .. }
            | SystemWasmSubstituteTargetKind::StageRRoutineBytes => {
                EntrypointAbiKind::BytesRoutine { routine_gid }
            }
            SystemWasmSubstituteTargetKind::StageLRoutineDcs
            | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
                EntrypointAbiKind::DcsRoutine { routine_gid }
            }
            SystemWasmSubstituteTargetKind::ComputableDcDocument => {
                EntrypointAbiKind::DirectStepRoutine {
                    step_routine_gid: routine_gid,
                }
            }
            _ => continue,
        };
        let kind_tag = target.kind.abi_kind_tag();
        let shim_ident = format!(
            "entry_step_{}_k{kind_tag}",
            dc_gid_slug(target.global_id)
        );
        let shim_loc = RustItemLoc {
            crate_bucket: rdef.loc.crate_bucket,
            mod_path: rdef.loc.mod_path.clone(),
            ident: shim_ident.clone(),
        };
        let step_fn_expr = shim_loc.format_from(CrateBucket::Umbrella);
        head_entry_shims.push(EntrypointShimSpec {
            shim_ident,
            loc: shim_loc,
            abi,
        });
        let rev_sha256 =
            head_sg.compute_substitute_target_revision_sha256(target)?;
        let synth_wasm_sha = synthetic_graph_descriptor_sha256(
            target.global_id,
            &rev_sha256,
            kind_tag,
        );
        graph_desc_specs.push((
            format!("{}@HEAD", target.subject),
            step_fn_expr,
            synth_wasm_sha,
            target.global_id,
            rev_sha256,
            kind_tag,
            head_span_min,
            head_id,
        ));
        compiled_target_count = compiled_target_count.saturating_add(1);
    }

    // -------------------------------------------------------------------------
    // Pass C: Allowlisted Historical Pins (single snapshot build per pin for
    // both Stage 0 `.WASM` and StageR/StageL deltas `>= l8589993123`)
    // -------------------------------------------------------------------------
    let mut historical_pin_files: BTreeMap<String, String> = BTreeMap::new();
    let mut historical_pin_mods: Vec<String> = Vec::new();
    let mut fallback_hist_wasm_mods: Vec<(String, String)> = Vec::new();

    let first_stager_pin = first_stager_dc_2608_pin()?;
    for &pin_id in &allowlisted_pins {
        {
            let Some((pin_sg, pin_res)) =
                build_snapshot_resolver(&ordered_nodes, pin_id, false)?
            else {
                continue;
            };
            collect_stage0_wasm_targets_for_snapshot(
                &pin_sg,
                pin_res.as_ref(),
                pin_id,
                false,
                head_span_min,
                &mut stage0_wasm_sha_by_rev,
                &mut stage0_wasm_by_sha,
                &mut stage0_regs_by_sha,
                &mut compiled_target_count,
            )?;
            if pin_id < first_stager_pin {
                continue;
            }
            let Ok(pin_targets) = pin_sg.discover_system_wasm_substitute_targets()
            else {
                continue;
            };
            let non_wasm_targets: Vec<SystemWasmSubstituteTarget> = pin_targets
                .into_iter()
                .filter(|t| {
                    !is_stage0_wasm_target(t)
                        && t.kind
                            != SystemWasmSubstituteTargetKind::ComputableDcDocument
                })
                .collect();
            if non_wasm_targets.is_empty() {
                continue;
            }

            // First check which targets already have identical closure SHA-256 to HEAD!
            let mut changed_targets = Vec::new();
            for t in non_wasm_targets {
                let Ok(rev_sha) =
                    pin_sg.compute_substitute_target_revision_sha256(&t)
                else {
                    continue;
                };
                let kind_tag = t.kind.abi_kind_tag();
                if let Some((_, step_expr, wasm_sha, _, _, _, _, _)) =
                    graph_desc_specs.iter().find(|spec| {
                        spec.3 == t.global_id
                            && spec.4 == rev_sha
                            && spec.5 == kind_tag
                    })
                {
                    graph_desc_specs.push((
                        format!("{}@l{pin_id}", t.subject),
                        step_expr.clone(),
                        *wasm_sha,
                        t.global_id,
                        rev_sha,
                        kind_tag,
                        pin_id,
                        pin_id,
                    ));
                    compiled_target_count =
                        compiled_target_count.saturating_add(1);
                } else {
                    changed_targets.push((t, rev_sha));
                }
            }
            if changed_targets.is_empty() {
                continue;
            }

            let pin_mod_ident = format!("pin_l{pin_id}");
            let try_graph_delta = (|| -> Result<(
                EmittedCrateTree,
                Vec<(
                    String,
                    String,
                    [u8; 32],
                    u128,
                    [u8; 32],
                    u8,
                    u128,
                    u128,
                )>,
            )> {
                let (mut p_decls, p_scopes, p_mod_entry) =
                    collect_snapshot_raw_decls(
                        &pin_sg,
                        pin_res.as_ref(),
                        false,
                        &mut synth_counter,
                    )?;
                let p_merkle = compute_decl_merkle_hashes(&p_decls, &p_scopes);
                for d in &mut p_decls {
                    if let (Some(pm), Some(hm)) =
                        (p_merkle.get(&d.gid), head_merkle_by_gid.get(&d.gid))
                        && pm == hm
                    {
                        let head_loc_opt = head_env
                            .structs
                            .get(&d.gid)
                            .map(|x| &x.loc)
                            .or_else(|| {
                                head_env.brands.get(&d.gid).map(|x| &x.loc)
                            })
                            .or_else(|| {
                                head_env.enums.get(&d.gid).map(|x| &x.loc)
                            })
                            .or_else(|| {
                                head_env.consts.get(&d.gid).map(|x| &x.loc)
                            })
                            .or_else(|| {
                                head_env.routines.get(&d.gid).map(|x| &x.loc)
                            });
                        if let Some(hloc) = head_loc_opt
                            && hloc.crate_bucket != CrateBucket::Umbrella
                        {
                            d.target_crate = hloc.crate_bucket;
                            d.target_mod_path.clone_from(&hloc.mod_path);
                            continue;
                        }
                    }
                    let mut sub_path = vec![
                        String::from("historical_pins"),
                        pin_mod_ident.clone(),
                    ];
                    sub_path.extend(d.target_mod_path.iter().cloned());
                    d.target_crate = CrateBucket::Umbrella;
                    d.target_mod_path = sub_path;
                }

                let mut p_env = GraphEnv::build(p_decls, p_scopes)?;
                let mut p_shims = Vec::new();
                let mut p_specs = Vec::new();
                for (t, rev_sha) in &changed_targets {
                    // Reason for fallback: per-declaration routine nodes use `t.global_id` directly.
                    let rgid = p_mod_entry
                        .get(&t.global_id)
                        .copied()
                        .unwrap_or(t.global_id);
                    let rdef = p_env
                        .routines
                        .get(&rgid)
                        .context("Missing historical routine in p_env")?;
                    let abi = match t.kind {
                        SystemWasmSubstituteTargetKind::StageLConverter {
                            ..
                        }
                        | SystemWasmSubstituteTargetKind::StageLRoutineBytes
                        | SystemWasmSubstituteTargetKind::StageRConverter {
                            ..
                        }
                        | SystemWasmSubstituteTargetKind::StageRRoutineBytes => {
                            EntrypointAbiKind::BytesRoutine {
                                routine_gid: rgid,
                            }
                        }
                        SystemWasmSubstituteTargetKind::StageLRoutineDcs
                        | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
                            EntrypointAbiKind::DcsRoutine { routine_gid: rgid }
                        }
                        _ => continue,
                    };
                    let kind_tag = t.kind.abi_kind_tag();
                    let shim_ident = format!(
                        "entry_step_{}_k{kind_tag}",
                        dc_gid_slug(t.global_id)
                    );
                    let shim_loc = RustItemLoc {
                        crate_bucket: CrateBucket::Umbrella,
                        mod_path: if rdef.loc.crate_bucket
                            == CrateBucket::Umbrella
                        {
                            rdef.loc.mod_path.clone()
                        } else {
                            vec![
                                String::from("historical_pins"),
                                pin_mod_ident.clone(),
                                String::from("shims"),
                            ]
                        },
                        ident: shim_ident.clone(),
                    };
                    let step_expr = shim_loc.format_from(CrateBucket::Umbrella);
                    p_shims.push(EntrypointShimSpec {
                        shim_ident,
                        loc: shim_loc,
                        abi,
                    });
                    let synth_sha = synthetic_graph_descriptor_sha256(
                        t.global_id,
                        rev_sha,
                        kind_tag,
                    );
                    p_specs.push((
                        format!("{}@l{pin_id}", t.subject),
                        step_expr,
                        synth_sha,
                        t.global_id,
                        *rev_sha,
                        kind_tag,
                        pin_id,
                        pin_id,
                    ));
                }
                prune_unreachable_in_crate(
                    &mut p_env,
                    CrateBucket::Umbrella,
                    &p_shims,
                )?;
                let p_tree = compile_graph_env_single_crate(
                    &p_env,
                    CrateBucket::Umbrella,
                    &p_shims,
                    &[],
                    false,
                )?;
                Ok((p_tree, p_specs))
            })();

            match try_graph_delta {
                Ok((p_tree, p_specs)) => {
                    let mut had_tail_sccs = false;
                    for (rel_p, content) in p_tree.files {
                        if rel_p == "mod.generated.rs" {
                            continue;
                        }
                        let rewritten = content.replace(
                            "crate::__tail_sccs::",
                            &format!(
                                "crate::historical_pins::{pin_mod_ident}::__tail_sccs::"
                            ),
                        );
                        // `p_tree` files already start with `historical_pins/pin_l<pin_id>...`
                        // (plus optional `__tail_sccs.generated.rs` if `p_tree` had mutual tail SCCs).
                        if rel_p == "__tail_sccs.generated.rs" {
                            let scoped_rel = format!(
                                "historical_pins/{pin_mod_ident}/__tail_sccs.generated.rs"
                            );
                            historical_pin_files.insert(scoped_rel, rewritten);
                            had_tail_sccs = true;
                        } else if rel_p != "historical_pins.generated.rs" {
                            historical_pin_files.insert(rel_p, rewritten);
                        }
                    }
                    if had_tail_sccs {
                        let pin_root_key = format!(
                            "historical_pins/{pin_mod_ident}.generated.rs"
                        );
                        let entry = historical_pin_files
                            .entry(pin_root_key)
                            .or_insert_with(|| GENERATED_RUST_HEADER.to_owned());
                        let _ = writeln!(
                            entry,
                            "#[path = \"{pin_mod_ident}/__tail_sccs.generated.rs\"]\npub mod __tail_sccs;"
                        );
                    }
                    historical_pin_mods.push(pin_mod_ident);
                    compiled_target_count =
                        compiled_target_count.saturating_add(p_specs.len());
                    graph_desc_specs.extend(p_specs);
                }
                Err(err) => {
                    eprintln!(
                        "[generate-wasm-substitutes] historical pin l{pin_id} graph_to_rust delta fallback: {err:#}"
                    );
                    if seed_without_computable_docs {
                        continue;
                    }
                    // Pre-invariant early historical pin fallback (e.g. Nov 2026 StageR drafts):
                    // compile only the critical bootstrap/fallback entrypoints at `pin_id` via `wasm_to_rust`.
                    for (t, rev_sha) in &changed_targets {
                        let is_critical_hist = matches!(
                            t.subject,
                            DcShorthand::Short(2608 | 1939)
                                | DcShorthand::Format(1681 | 1684)
                        );
                        if !is_critical_hist {
                            continue;
                        }
                        let Ok(wasm_bytes) =
                            compile_system_substitute_target_wasm_bytes(
                                t,
                                pin_res.as_ref(),
                            )
                        else {
                            continue;
                        };
                        let label = format!("{}@l{pin_id}", t.subject);
                        if validate_wasm_for_substitute(&label, &wasm_bytes)
                            .is_err()
                        {
                            continue;
                        }
                        let wasm_sha: [u8; 32] =
                            Sha256::digest(&wasm_bytes).into();
                        let sha_hex = encode_hex_lower(&wasm_sha);
                        // Reason for fallback: SHA-256 hex digest is always 64 chars.
                        let short_sha = sha_hex.get(..16).unwrap_or(&sha_hex);
                        let fmod = format!("hw_{short_sha}");
                        if !fallback_hist_wasm_mods
                            .iter()
                            .any(|(m, _)| m == &fmod)
                        {
                            let rust_src = transpile_wasm_to_safe_rust(
                                &wasm_bytes,
                                &TranspileWasmOptions {
                                    name: &label,
                                    input_sha256_hex: None,
                                },
                            )?
                            .replace("\nuse crate::utilities::*;\n", "\n");
                            fallback_hist_wasm_mods.push((fmod.clone(), rust_src));
                        }
                        let reg = stage0_regs_by_sha
                            .entry(wasm_sha)
                            .or_insert_with(|| DescriptorRegistration {
                                desc_expr: format!(
                                    "crate::historical_wasm::{fmod}::descriptor()"
                                ),
                                aliases: BTreeSet::new(),
                                pin_spans: Vec::new(),
                            });
                        reg.aliases.insert((t.global_id, *rev_sha));
                        reg.pin_spans.push((
                            t.global_id,
                            t.kind.abi_kind_tag(),
                            pin_id,
                            pin_id,
                        ));
                        compiled_target_count =
                            compiled_target_count.saturating_add(1);
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Pass D: Emit all 5 static overlaid crate trees + Stage 0 + Registry
    // -------------------------------------------------------------------------
    let mut umbrella_extras: Vec<(&str, &str)> =
        vec![("registry", "registry.generated.rs")];
    if !historical_pin_mods.is_empty() {
        umbrella_extras.push(("historical_pins", "historical_pins.generated.rs"));
    }
    if !fallback_hist_wasm_mods.is_empty() {
        umbrella_extras.push(("historical_wasm", "historical_wasm.generated.rs"));
    }

    let crate_trees = compile_graph_env_crates(
        &head_env,
        &head_entry_shims,
        &umbrella_extras,
    )?;

    let mut all_files: BTreeMap<String, String> = BTreeMap::new();
    for (bucket, tree) in crate_trees {
        let sub = bucket.output_subdir();
        for (rel, src) in tree.files {
            all_files.insert(format!("{sub}/{rel}"), src);
        }
    }

    // Emit `std_core/stage0_wasm.generated.rs` and `std_core/stage0_wasm/*.generated.rs`.
    let mut s0_root = GENERATED_RUST_HEADER.to_owned();
    for (mod_ident, src) in stage0_wasm_by_sha.values() {
        all_files.insert(
            format!("std_core/stage0_wasm/{mod_ident}.generated.rs"),
            src.clone(),
        );
        let _ = writeln!(
            s0_root,
            "#[path = \"stage0_wasm/{mod_ident}.generated.rs\"]\npub mod {mod_ident};"
        );
    }
    all_files.insert("std_core/stage0_wasm.generated.rs".to_owned(), s0_root);

    // Emit `umbrella/historical_pins.generated.rs` + children if present.
    if !historical_pin_mods.is_empty() {
        historical_pin_mods.sort();
        historical_pin_mods.dedup();
        let mut hp_root = GENERATED_RUST_HEADER.to_owned();
        for pmod in &historical_pin_mods {
            let _ = writeln!(
                hp_root,
                "#[path = \"historical_pins/{pmod}.generated.rs\"]\npub mod {pmod};"
            );
        }
        all_files.insert(
            "umbrella/historical_pins.generated.rs".to_owned(),
            hp_root,
        );
        for (rel, src) in historical_pin_files {
            all_files.insert(format!("umbrella/{rel}"), src);
        }
    }

    // Emit `umbrella/historical_wasm.generated.rs` + children if present.
    if !fallback_hist_wasm_mods.is_empty() {
        let mut hw_root = GENERATED_RUST_HEADER.to_owned();
        for (fmod, src) in &fallback_hist_wasm_mods {
            all_files.insert(
                format!("umbrella/historical_wasm/{fmod}.generated.rs"),
                src.clone(),
            );
            let _ = writeln!(
                hw_root,
                "#[path = \"historical_wasm/{fmod}.generated.rs\"]\npub mod {fmod};"
            );
        }
        all_files.insert(
            "umbrella/historical_wasm.generated.rs".to_owned(),
            hw_root,
        );
    }

    // Emit `umbrella/registry.generated.rs` (first without trailing manifest hashes,
    // then append deterministic `@file` SHA-256 lines for every sibling file!).
    let mut reg_body = GENERATED_RUST_HEADER.to_owned();
    let _ = writeln!(reg_body, "// codegen-sha256: {codegen_hex}");
    let _ = writeln!(reg_body, "// watermark-node-id: {head_id}");
    let _ = writeln!(
        reg_body,
        "// seeded-only: {}",
        u8::from(seed_without_computable_docs)
    );
    reg_body.push_str(
        "use ctb_wasm_substitute_rt::{\n\
         \x20   GraphSubstituteInstance, SubstituteModuleMeta, WasmSubstituteDescriptor,\n\
         \x20   WasmSubstituteInstance, register_substitute,\n\
         \x20   register_substitute_bundled_pin_span,\n\
         \x20   register_substitute_graph_target_alias,\n\
         };\n\n",
    );

    // Emit static `WasmSubstituteDescriptor` constructors for every unique
    // `(step_fn_expr, synth_wasm_sha)` graph target.
    let mut unique_graph_descs: BTreeMap<
        [u8; 32],
        (
            usize,
            String,
            String,
            BTreeSet<(u128, [u8; 32])>,
            Vec<(u128, u8, u128, u128)>,
        ),
    > = BTreeMap::new();
    for (
        label,
        step_expr,
        synth_sha,
        tgid,
        rev_sha,
        kind_tag,
        min_pin,
        max_pin,
    ) in graph_desc_specs
    {
        let next_idx = unique_graph_descs.len();
        let entry = unique_graph_descs.entry(synth_sha).or_insert_with(|| {
            (
                next_idx,
                label,
                step_expr,
                BTreeSet::new(),
                Vec::new(),
            )
        });
        entry.3.insert((tgid, rev_sha));
        entry.4.push((tgid, kind_tag, min_pin, max_pin));
    }

    for (synth_sha, (d_idx, label, step_expr, aliases, _)) in &unique_graph_descs
    {
        let mut gt_lines = Vec::with_capacity(aliases.len());
        for (tgid, rsha) in aliases {
            gt_lines.push(format!(
                "    ({tgid}u128, {}),",
                format_byte_array_32(rsha)
            ));
        }
        let _ = writeln!(
            reg_body,
            "const GRAPH_TARGETS_{d_idx}: &[(u128, [u8; 32])] = &[\n{}\n];\n\
             const META_{d_idx}: SubstituteModuleMeta = SubstituteModuleMeta {{\n\
             \x20   name: {label:?},\n\
             \x20   accounting_version: {WASM_RESOURCE_ACCOUNTING_VERSION}u32,\n\
             \x20   wasm_sha256: {},\n\
             \x20   entry_func_name: \"step\",\n\
             \x20   has_start_func: false,\n\
             \x20   initial_memory_pages: 1usize,\n\
             \x20   initial_table_elements: 0usize,\n\
             \x20   static_data_end: 64usize,\n\
             \x20   num_memories: 1usize,\n\
             \x20   num_tables: 0usize,\n\
             \x20   graph_targets: GRAPH_TARGETS_{d_idx},\n\
             }};\n\
             fn inst_{d_idx}() -> Box<dyn WasmSubstituteInstance> {{\n\
             \x20   GraphSubstituteInstance::new_boxed(META_{d_idx}, {step_expr})\n\
             }}\n\
             const DESC_{d_idx}: WasmSubstituteDescriptor = WasmSubstituteDescriptor {{\n\
             \x20   meta: META_{d_idx},\n\
             \x20   instantiate: inst_{d_idx},\n\
             }};\n",
            gt_lines.join("\n"),
            format_byte_array_32(synth_sha),
        );
    }

    reg_body.push_str("pub fn register_all() {\n");
    for reg in stage0_regs_by_sha.values() {
        let _ = writeln!(reg_body, "    let d = {};", reg.desc_expr);
        reg_body.push_str("    register_substitute(d);\n");
        for (tgid, rsha) in &reg.aliases {
            let _ = writeln!(
                reg_body,
                "    register_substitute_graph_target_alias(d, {tgid}u128, {});",
                format_byte_array_32(rsha)
            );
        }
        for &(tgid, ktag, min_p, max_p) in &reg.pin_spans {
            let _ = writeln!(
                reg_body,
                "    register_substitute_bundled_pin_span(d, {tgid}u128, {ktag}u8, {min_p}u128, {max_p}u128);"
            );
        }
    }
    for (d_idx, _, _, _, spans) in unique_graph_descs.values() {
        let _ = writeln!(reg_body, "    register_substitute(DESC_{d_idx});");
        for &(tgid, ktag, min_p, max_p) in spans {
            let _ = writeln!(
                reg_body,
                "    register_substitute_bundled_pin_span(DESC_{d_idx}, {tgid}u128, {ktag}u8, {min_p}u128, {max_p}u128);"
            );
        }
    }
    reg_body.push_str("}\n\n");

    // Append deterministic `@manifest-v3` file-hash table covering all sibling files.
    // First compute per-bucket `domain.stamp` purely from that bucket's own generated
    // `.rs` files (including `umbrella/registry.generated.rs` for `Umbrella`, using its
    // pre-manifest body) so Cargo only recompiles crates whose generated Rust actually changed.
    let mut bucket_stamps: BTreeMap<String, String> = BTreeMap::new();
    for bucket in CrateBucket::ALL {
        let sub = bucket.output_subdir();
        let prefix = format!("{sub}/");
        let mut h = Sha256::new();
        h.update(b"ctb-domain-stamp-v2");
        for (rel_path, content) in &all_files {
            if rel_path.starts_with(&prefix) {
                h.update(rel_path.as_bytes());
                h.update([0u8]);
                h.update(content.as_bytes());
                h.update([0u8]);
            }
        }
        if bucket == CrateBucket::Umbrella {
            h.update(b"umbrella/registry.generated.rs");
            h.update([0u8]);
            h.update(reg_body.as_bytes());
            h.update([0u8]);
        }
        let digest: [u8; 32] = h.finalize().into();
        bucket_stamps.insert(
            format!("{sub}/domain.stamp"),
            format!("{}\n", encode_hex_lower(&digest)),
        );
    }
    for (stamp_path, stamp_content) in bucket_stamps {
        all_files.insert(stamp_path, stamp_content);
    }

    let _ = writeln!(reg_body, "{MANIFEST_BEGIN_MARKER}");
    for (rel_path, content) in &all_files {
        let sha: [u8; 32] = Sha256::digest(content.as_bytes()).into();
        let _ = writeln!(
            reg_body,
            "// @file {rel_path} {}",
            encode_hex_lower(&sha)
        );
    }
    let _ = writeln!(reg_body, "{MANIFEST_END_MARKER}");
    all_files.insert("umbrella/registry.generated.rs".to_owned(), reg_body);

    Ok((all_files, compiled_target_count))
}

/// Programmatic entrypoint generating all substitute files for an arbitrary
/// [`GraphNode`] slice.
///
/// # Errors
/// Returns an error if discovery or transpilation fails.
pub fn generate_substitutes_for_nodes(
    nodes: &[GraphNode],
    _input_sha256_hex: Option<&str>,
) -> Result<(BTreeMap<String, String>, usize)> {
    let codegen_hex = encode_hex_lower(&codegen_fingerprint_sha256());
    generate_crate_files_for_nodes(nodes, None, false, &codegen_hex)
}

fn parse_manifest_v3(content: &str) -> Result<Option<PersistedManifestV3>> {
    let mut codegen_hex: Option<String> = None;
    let mut wm_id: Option<u128> = None;
    let mut seeded_only: Option<bool> = None;
    for line in content.lines().take(32) {
        if let Some(rest) = line.strip_prefix("// codegen-sha256: ") {
            codegen_hex = Some(rest.trim().to_owned());
        } else if let Some(rest) = line.strip_prefix("// watermark-node-id: ")
            && let Ok(v) = rest.trim().parse::<u128>()
        {
            wm_id = Some(v);
        } else if let Some(rest) = line.strip_prefix("// seeded-only: ") {
            seeded_only = Some(rest.trim() != "0");
        }
    }
    let (Some(codegen_sha256_hex), Some(watermark_node_id), Some(seeded_only)) =
        (codegen_hex, wm_id, seeded_only)
    else {
        return Ok(None);
    };

    let mut in_manifest = false;
    let mut found_end = false;
    let mut files_sha256 = BTreeMap::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed == MANIFEST_BEGIN_MARKER {
            in_manifest = true;
            continue;
        }
        if trimmed == MANIFEST_END_MARKER {
            if in_manifest {
                found_end = true;
            }
            break;
        }
        if !in_manifest {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("// @file ") {
            let parts: Vec<&str> = rest.split_whitespace().collect();
            let [rel_path, sha_hex] = parts.as_slice() else {
                return Ok(None);
            };
            files_sha256
                .insert((*rel_path).to_owned(), decode_sha256_hex(sha_hex)?);
        }
    }
    if !found_end || files_sha256.is_empty() {
        return Ok(None);
    }
    Ok(Some(PersistedManifestV3 {
        codegen_sha256_hex,
        watermark_node_id,
        seeded_only,
        files_sha256,
    }))
}

fn collect_disk_files_recursive(
    base_dir: &Path,
    dir: &Path,
    out: &mut BTreeSet<String>,
) -> Result<()> {
    if !dir.exists() {
        return Ok(());
    }
    for entry_res in fs::read_dir(dir).with_context(|| {
        format!("Failed to read substitute directory {}", dir.display())
    })? {
        let entry = entry_res?;
        let path = entry.path();
        let ft = entry.file_type()?;
        if ft.is_dir() {
            collect_disk_files_recursive(base_dir, &path, out)?;
        } else if ft.is_file() {
            let Some(fname) = path.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            if fname.starts_with('.') && fname.ends_with(".tmp") {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(base_dir) {
                out.insert(rel.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    Ok(())
}

fn remove_empty_dirs_recursive(base_dir: &Path, dir: &Path) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry_res in fs::read_dir(dir)? {
        let entry = entry_res?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            remove_empty_dirs_recursive(base_dir, &path)?;
        }
    }
    if dir != base_dir && fs::read_dir(dir)?.next().is_none() {
        fs::remove_dir(dir).with_context(|| {
            format!("Failed removing empty directory {}", dir.display())
        })?;
    }
    Ok(())
}

fn verify_disk_matches_manifest(
    out_dir: &Path,
    manifest: &PersistedManifestV3,
) -> Result<()> {
    let mut disk_files = BTreeSet::new();
    collect_disk_files_recursive(out_dir, out_dir, &mut disk_files)?;
    let mut expected_files: BTreeSet<String> =
        manifest.files_sha256.keys().cloned().collect();
    expected_files.insert("umbrella/registry.generated.rs".to_owned());

    if disk_files != expected_files {
        let missing: Vec<&str> = expected_files
            .difference(&disk_files)
            .map(String::as_str)
            .collect();
        let orphaned: Vec<&str> = disk_files
            .difference(&expected_files)
            .map(String::as_str)
            .collect();
        bail!(
            "Generated substitute file set mismatch in {}: missing={missing:?}, orphaned={orphaned:?}",
            out_dir.display()
        );
    }

    for (rel, expected_sha) in &manifest.files_sha256 {
        let path = out_dir.join(rel);
        let bytes = fs::read(&path).with_context(|| {
            format!("Missing generated substitute file {}", path.display())
        })?;
        let actual: [u8; 32] = Sha256::digest(&bytes).into();
        ensure!(
            &actual == expected_sha,
            "Generated substitute file {} content hash mismatch on disk",
            path.display()
        );
    }
    Ok(())
}

fn write_atomic(path: &Path, content: &str) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| {
            format!("Failed to create directory {}", parent.display())
        })?;
    }
    let file_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .with_context(|| format!("Invalid target path {}", path.display()))?;
    let tmp_path = path.with_file_name(format!(".{file_name}.tmp"));
    fs::write(&tmp_path, content.as_bytes()).with_context(|| {
        format!("Failed to write temporary file {}", tmp_path.display())
    })?;
    fs::rename(&tmp_path, path).with_context(|| {
        format!(
            "Failed to move {} into {}",
            tmp_path.display(),
            path.display()
        )
    })?;
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SyncMode {
    VerifiedClean,
    UpToDate,
    Regenerated,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct SyncOutcome {
    mode: SyncMode,
    compiled_targets: usize,
    updated_files: usize,
}

fn sync_substitutes_dir_with_nodes(
    out_dir: &Path,
    repo_root: Option<&Path>,
    head_watermark_id: u128,
    codegen_digest: &[u8; 32],
    opts: &GenerateOptions,
    load_nodes: impl FnOnce() -> Result<Vec<GraphNode>>,
) -> Result<SyncOutcome> {
    let codegen_hex = encode_hex_lower(codegen_digest);
    // Reason for fallback: SHA-256 hex digest is always 64 ASCII chars.
    let short_hex = codegen_hex.get(..12).unwrap_or(&codegen_hex);
    let registry_path = out_dir.join("umbrella/registry.generated.rs");

    if opts.check {
        let reg_str = fs::read_to_string(&registry_path).with_context(|| {
            format!(
                "Substitute registry missing during --check: {}; run ./scripts/generate-wasm-substitutes",
                registry_path.display()
            )
        })?;
        let manifest = parse_manifest_v3(&reg_str)?.with_context(|| {
            format!(
                "Substitute registry {} lacks @manifest-v3 metadata; run ./scripts/generate-wasm-substitutes",
                registry_path.display()
            )
        })?;
        ensure!(
            !manifest.seeded_only,
            "Substitute registry {} is an incomplete bootstrap seed pass; run ./scripts/generate-wasm-substitutes",
            registry_path.display()
        );
        ensure!(
            manifest.codegen_sha256_hex == codegen_hex,
            "Generated substitute codegen-sha256 mismatch; run ./scripts/generate-wasm-substitutes"
        );
        ensure!(
            manifest.watermark_node_id == head_watermark_id,
            "Generated substitutes are at watermark l{}, expected l{head_watermark_id}; run ./scripts/generate-wasm-substitutes",
            manifest.watermark_node_id
        );
        verify_disk_matches_manifest(out_dir, &manifest)?;
        println!(
            "[generate-wasm-substitutes] verified clean ({short_hex} @ l{head_watermark_id}, {} files)",
            manifest.files_sha256.len().saturating_add(1)
        );
        return Ok(SyncOutcome {
            mode: SyncMode::VerifiedClean,
            compiled_targets: 0,
            updated_files: 0,
        });
    }

    if !opts.force
        && let Ok(reg_str) = fs::read_to_string(&registry_path)
        && let Ok(Some(manifest)) = parse_manifest_v3(&reg_str)
        && manifest.codegen_sha256_hex == codegen_hex
        && manifest.watermark_node_id == head_watermark_id
        && manifest.seeded_only == opts.seed_without_computable_docs
        && verify_disk_matches_manifest(out_dir, &manifest).is_ok()
    {
        return Ok(SyncOutcome {
            mode: SyncMode::UpToDate,
            compiled_targets: 0,
            updated_files: 0,
        });
    }

    let nodes = load_nodes()?;
    let (generated_files, compiled_targets) = generate_crate_files_for_nodes(
        &nodes,
        repo_root,
        opts.seed_without_computable_docs,
        &codegen_hex,
    )?;

    let mut existing_disk = BTreeSet::new();
    collect_disk_files_recursive(out_dir, out_dir, &mut existing_disk)?;

    let mut updated_files = 0usize;
    let mut total_bytes = 0usize;
    for (rel, content) in &generated_files {
        total_bytes = total_bytes.saturating_add(content.len());
        let path = out_dir.join(rel);
        if fs::read_to_string(&path).ok().as_deref() != Some(content.as_str()) {
            write_atomic(&path, content)?;
            updated_files = updated_files.saturating_add(1);
        }
    }

    for old_rel in &existing_disk {
        if !generated_files.contains_key(old_rel) {
            // Preserve existing historical pin files during `--seed-without-computable-docs`
            // so Pass 2 sees unchanged mtimes/contents on disk instead of recreating them.
            if opts.seed_without_computable_docs
                && (old_rel.starts_with("umbrella/historical_pins")
                    || old_rel.starts_with("umbrella/historical_wasm"))
            {
                continue;
            }
            let orphan = out_dir.join(old_rel);
            fs::remove_file(&orphan).with_context(|| {
                format!(
                    "Failed removing orphaned generated substitute file {}",
                    orphan.display()
                )
            })?;
        }
    }
    if out_dir.is_dir() {
        remove_empty_dirs_recursive(out_dir, out_dir)?;
    }

    println!(
        "[generate-wasm-substitutes] synchronized {} files ({updated_files} updated; {total_bytes} bytes across {compiled_targets} runnable targets; {short_hex} @ l{head_watermark_id}{})",
        generated_files.len(),
        if opts.seed_without_computable_docs {
            ", seed-pass"
        } else {
            ""
        }
    );

    Ok(SyncOutcome {
        mode: SyncMode::Regenerated,
        compiled_targets,
        updated_files,
    })
}

/// Runs the substitute generator over `repo_root` with `opts`.
///
/// # Errors
/// Returns an error if `--check` fails or if discovery/transpilation/file I/O fails.
pub fn run_generator(repo_root: &Path, opts: &GenerateOptions) -> Result<()> {
    #[cfg(feature = "use-substitutes")]
    if !opts.check && !opts.seed_without_computable_docs {
        ctb_wasm_substitutes::ensure_registered();
    }

    let out_dir = substitutes_output_dir(repo_root);
    let codegen_digest = codegen_fingerprint_sha256();
    let head_watermark_id = read_graph_head_watermark_node_id(repo_root)?;
    let graph_bundles_dir =
        repo_root.join(ctb_formats_dcdata::ctbnbdl::GRAPH_BUNDLES_REL_PATH);

    let _ = sync_substitutes_dir_with_nodes(
        &out_dir,
        Some(repo_root),
        head_watermark_id,
        &codegen_digest,
        opts,
        || {
            SeedGraphIndex::load_merged_nodes_from_disk_graph_dir(
                &graph_bundles_dir,
            )
        },
    )?;
    Ok(())
}

/// Parses CLI arguments and executes [`run_generator`].
///
/// # Errors
/// Returns an error on unknown CLI flags or generator failure.
pub fn run_cli() -> Result<()> {
    let mut opts = GenerateOptions::default();
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "--force" => opts.force = true,
            "--check" => opts.check = true,
            "--offline" => {}
            "--seed-without-computable-docs" => {
                opts.seed_without_computable_docs = true;
            }
            other => bail!(
                "Unknown flag '{other}'; supported: --force, --check, --offline, --seed-without-computable-docs"
            ),
        }
    }
    let repo_root = default_repo_root();
    run_generator(&repo_root, &opts)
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
    use ctb_formats_dcdata::wat::wat_to_dc_shorthands;
    use std::cell::Cell;

    fn make_raw_wasm_tokens(ret_const: u32) -> Vec<DcShorthand> {
        let wat = format!(
            "(module (memory (export \"memory\") 1) (func (export \"main\") (result i32) (i32.const {ret_const})))"
        );
        wat_to_dc_shorthands(&wat).expect("Valid test WAT")
    }

    #[crate::ctb_test]
    fn test_sync_substitutes_up_to_date_check_and_regeneration() -> Result<()> {
        let test_dir = ctb_utilities::testing::try_get_test_storage_dir()
            .context("Missing per-test storage dir")?;
        let out_dir = test_dir.join("graph-substitutes");

        let base = 8_589_934_592u128;
        let node_a = GraphNode {
            id: base + 5,
            tokens: make_raw_wasm_tokens(0),
            comment: String::new(),
            created_ns: None,
        };
        let node_b = GraphNode {
            id: base + 105,
            tokens: make_raw_wasm_tokens(1),
            comment: String::new(),
            created_ns: None,
        };

        let codegen_v1 = [0xAAu8; 32];

        // 1. Initial generation
        let loads = Cell::new(0usize);
        let out1 = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_a.id,
            &codegen_v1,
            &GenerateOptions::default(),
            || {
                loads.set(loads.get() + 1);
                Ok(vec![node_a.clone()])
            },
        )?;
        assert_eq!(loads.get(), 1);
        assert_eq!(out1.mode, SyncMode::Regenerated);
        assert_eq!(out1.compiled_targets, 1);
        assert!(out_dir.join("std_core/mod.generated.rs").is_file());
        assert!(out_dir.join("std_core/stage0_wasm.generated.rs").is_file());
        assert!(out_dir.join("umbrella/registry.generated.rs").is_file());
        assert!(out_dir.join("umbrella/domain.stamp").is_file());

        // 2. Up-to-date normal run AND `--check` do not invoke `load_nodes`!
        let noop_loads = Cell::new(0usize);
        let out_noop = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_a.id,
            &codegen_v1,
            &GenerateOptions::default(),
            || {
                noop_loads.set(noop_loads.get() + 1);
                Ok(vec![node_a.clone()])
            },
        )?;
        assert_eq!(out_noop.mode, SyncMode::UpToDate);
        let out_chk = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_a.id,
            &codegen_v1,
            &GenerateOptions {
                check: true,
                ..GenerateOptions::default()
            },
            || {
                noop_loads.set(noop_loads.get() + 1);
                Ok(Vec::new())
            },
        )?;
        assert_eq!(out_chk.mode, SyncMode::VerifiedClean);
        assert_eq!(noop_loads.get(), 0);

        // 3. Advancing watermark fails `--check` before sync and passes after sync.
        assert!(
            sync_substitutes_dir_with_nodes(
                &out_dir,
                None,
                node_b.id,
                &codegen_v1,
                &GenerateOptions {
                    check: true,
                    ..GenerateOptions::default()
                },
                || Ok(Vec::new()),
            )
            .is_err()
        );
        let out2 = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_b.id,
            &codegen_v1,
            &GenerateOptions::default(),
            || Ok(vec![node_a.clone(), node_b.clone()]),
        )?;
        assert_eq!(out2.mode, SyncMode::Regenerated);
        assert_eq!(out2.compiled_targets, 2);

        let out_chk2 = sync_substitutes_dir_with_nodes(
            &out_dir,
            None,
            node_b.id,
            &codegen_v1,
            &GenerateOptions {
                check: true,
                ..GenerateOptions::default()
            },
            || Ok(Vec::new()),
        )?;
        assert_eq!(out_chk2.mode, SyncMode::VerifiedClean);
        Ok(())
    }
}
