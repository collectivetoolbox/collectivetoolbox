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

//! Multi-stratum graph module SCC condensation, item ownership resolution, and transitive Dc helper assembly.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

fn claim_graph_item_owner(
    item: &mut TopDecl,
    target_dc: DcChar,
    ns_key: &str,
    force_claim: bool,
) -> Option<GraphDcOwner> {
    let matches_dc =
        |dc_id: Option<DcChar>| force_claim || dc_id == Some(target_dc);
    let (original_name, kind) = match item {
        TopDecl::Routine(r) if matches_dc(r.dc_id) => {
            r.is_pub = true;
            r.pub_dc_syntax = false;
            r.dc_id = Some(target_dc);
            let sig = sig_for_routine_decl(r);
            (r.name.clone(), GraphOwnerKind::Routine { sig })
        }
        TopDecl::Value(v) if matches_dc(v.dc_id) => {
            v.is_pub = true;
            v.pub_dc_syntax = false;
            v.dc_id = Some(target_dc);
            (
                v.name.clone(),
                GraphOwnerKind::Value {
                    ty: v.ty.clone(),
                    stagel_internal: v.stagel_internal,
                },
            )
        }
        TopDecl::Struct(s) if matches_dc(s.dc_id) => {
            s.is_pub = true;
            s.pub_dc_syntax = false;
            s.dc_id = Some(target_dc);
            (
                s.name.clone(),
                GraphOwnerKind::Struct {
                    fields: s.fields.clone(),
                    stagel_internal: s.stagel_internal,
                },
            )
        }
        TopDecl::Routine(_)
        | TopDecl::Value(_)
        | TopDecl::Struct(_)
        | TopDecl::Comment(_) => return None,
    };
    Some(GraphDcOwner {
        namespace_key: ns_key.to_owned(),
        original_name,
        kind,
    })
}

struct AssembledGraphModules {
    all_modules: Vec<Module>,
    all_forbid_flags: Vec<bool>,
    all_input_indices: Vec<usize>,
    module_extra_dc_imports: Vec<HashMap<DcChar, ImportedSymbol>>,
    order: Vec<usize>,
}

fn tarjan_sccs(
    node_count: usize,
    deps: &[Vec<usize>],
) -> Result<Vec<Vec<usize>>> {
    struct TarjanState {
        next_idx: usize,
        indices: Vec<Option<usize>>,
        lowlink: Vec<usize>,
        on_stack: Vec<bool>,
        stack: Vec<usize>,
        sccs: Vec<Vec<usize>>,
    }

    fn strongconnect(
        v: usize,
        deps: &[Vec<usize>],
        st: &mut TarjanState,
    ) -> Result<()> {
        let cur_idx = st.next_idx;
        st.next_idx = st.next_idx.saturating_add(1);
        *st.indices.get_mut(v).context("Invalid Tarjan index slot")? =
            Some(cur_idx);
        *st.lowlink
            .get_mut(v)
            .context("Invalid Tarjan lowlink slot")? = cur_idx;
        st.stack.push(v);
        *st.on_stack
            .get_mut(v)
            .context("Invalid Tarjan on_stack slot")? = true;

        let v_deps = deps.get(v).context("Missing Tarjan dependency list")?;
        for &w in v_deps {
            let w_idx =
                *st.indices.get(w).context("Invalid Tarjan neighbor")?;
            if let Some(wi) = w_idx {
                if *st
                    .on_stack
                    .get(w)
                    .context("Invalid Tarjan neighbor stack")?
                {
                    let v_low = st
                        .lowlink
                        .get_mut(v)
                        .context("Invalid Tarjan lowlink")?;
                    *v_low = (*v_low).min(wi);
                }
            } else {
                strongconnect(w, deps, st)?;
                let w_low = *st
                    .lowlink
                    .get(w)
                    .context("Invalid Tarjan child lowlink")?;
                let v_low =
                    st.lowlink.get_mut(v).context("Invalid Tarjan lowlink")?;
                *v_low = (*v_low).min(w_low);
            }
        }

        let is_root =
            st.lowlink.get(v).copied() == st.indices.get(v).copied().flatten();
        if is_root {
            let mut comp = Vec::new();
            loop {
                let w =
                    st.stack.pop().context("Unexpected empty Tarjan stack")?;
                *st.on_stack.get_mut(w).context("Invalid Tarjan pop slot")? =
                    false;
                comp.push(w);
                if w == v {
                    break;
                }
            }
            st.sccs.push(comp);
        }
        Ok(())
    }

    let mut st = TarjanState {
        next_idx: 0,
        indices: vec![None; node_count],
        lowlink: vec![0; node_count],
        on_stack: vec![false; node_count],
        stack: Vec::with_capacity(node_count),
        sccs: Vec::new(),
    };
    for v in 0..node_count {
        if st.indices.get(v).copied().flatten().is_none() {
            strongconnect(v, deps, &mut st)?;
        }
    }
    Ok(st.sccs)
}

fn order_merged_module_items(
    items: impl IntoIterator<Item = TopDecl>,
) -> Vec<TopDecl> {
    let mut type_items = Vec::new();
    let mut val_items = Vec::new();
    let mut rout_items = Vec::new();
    let mut other_items = Vec::new();
    for item in items {
        match item {
            TopDecl::Struct(_) => type_items.push(item),
            TopDecl::Value(_) => val_items.push(item),
            TopDecl::Routine(_) => rout_items.push(item),
            TopDecl::Comment(_) => other_items.push(item),
        }
    }
    let mut all_items = Vec::with_capacity(
        type_items
            .len()
            .saturating_add(val_items.len())
            .saturating_add(rout_items.len())
            .saturating_add(other_items.len()),
    );
    all_items.append(&mut type_items);
    all_items.append(&mut val_items);
    all_items.append(&mut rout_items);
    all_items.append(&mut other_items);
    all_items
}

fn compute_synth_module_deps(
    modules: &[(String, bool, bool, Module)],
    dc_owners: &HashMap<DcChar, GraphDcOwner>,
    local_dc_to_idx: &HashMap<DcChar, usize>,
) -> Vec<Vec<usize>> {
    let mut ns_to_indices: HashMap<String, Vec<usize>> =
        HashMap::with_capacity(modules.len());
    for (idx, (k, _, _, _)) in modules.iter().enumerate() {
        ns_to_indices.entry(k.clone()).or_default().push(idx);
    }
    let mut synth_deps: Vec<Vec<usize>> = Vec::with_capacity(modules.len());
    for (idx, (self_k, _, _, m)) in modules.iter().enumerate() {
        let mut mod_local_dcs = HashSet::new();
        collect_locally_defined_dcs(m, &mut mod_local_dcs);
        let mut d = Vec::new();
        if let Some(strata) = ns_to_indices.get(self_k)
            && let Some(pos) = strata.iter().position(|&s| s == idx)
            && pos > 0
            && let Some(&prev_idx) = strata.get(pos.saturating_sub(1))
            && !d.contains(&prev_idx)
        {
            d.push(prev_idx);
        }
        for u in &m.uses {
            let u_key = u.path.join("/");
            if let Some(cand_indices) = ns_to_indices.get(&u_key) {
                for &dep_idx in cand_indices {
                    if dep_idx == idx {
                        continue;
                    }
                    if u_key == *self_k
                        && let Some(self_pos) =
                            cand_indices.iter().position(|&s| s == idx)
                        && let Some(dep_pos) =
                            cand_indices.iter().position(|&s| s == dep_idx)
                        && dep_pos >= self_pos
                    {
                        continue;
                    }
                    if !d.contains(&dep_idx) {
                        d.push(dep_idx);
                    }
                }
            }
        }
        let mut refs = Vec::new();
        collect_dc_refs_in_module(m, &mut refs);
        let mut ref_queue: VecDeque<DcChar> = refs.into_iter().collect();
        let mut visited = HashSet::new();
        while let Some(dc) = ref_queue.pop_front() {
            if mod_local_dcs.contains(&dc) || !visited.insert(dc) {
                continue;
            }
            if let Some(owner) = dc_owners.get(&dc) {
                let mut sig_refs = Vec::new();
                collect_dc_refs_in_owner_kind(&owner.kind, &mut sig_refs);
                for s_dc in sig_refs {
                    ref_queue.push_back(s_dc);
                }
                if let Some(&dep_idx) = local_dc_to_idx.get(&dc) {
                    if dep_idx != idx && !d.contains(&dep_idx) {
                        d.push(dep_idx);
                    }
                } else if let Some(cand_indices) =
                    ns_to_indices.get(&owner.namespace_key)
                {
                    for &dep_idx in cand_indices {
                        if dep_idx != idx && !d.contains(&dep_idx) {
                            d.push(dep_idx);
                        }
                    }
                }
            } else if let Some(&dep_idx) = local_dc_to_idx.get(&dc)
                && dep_idx != idx
                && !d.contains(&dep_idx)
            {
                d.push(dep_idx);
            }
        }
        synth_deps.push(d);
    }
    synth_deps
}

#[allow(
    clippy::too_many_lines,
    reason = "Absorbs single-owner file-private graph helpers, condenses synthetic SCCs, and restores module-private visibility"
)]
fn coalesce_synthetic_sccs(
    synth_helper_modules: BTreeMap<String, (Module, bool)>,
    synth_ns_modules: BTreeMap<String, Vec<Module>>,
    orig_private_dcs: &HashSet<DcChar>,
    caller_modules: &[CallerSpec],
    dc_owners: &mut HashMap<DcChar, GraphDcOwner>,
) -> Result<Vec<Module>> {
    let ns_total: usize = synth_ns_modules.values().map(Vec::len).sum();
    let total = synth_helper_modules.len().saturating_add(ns_total);
    if total == 0 {
        return Ok(Vec::new());
    }

    let mut raw_synth: Vec<(String, bool, bool, Module)> =
        Vec::with_capacity(total);
    for (k, (m, is_pub_anchor)) in synth_helper_modules {
        raw_synth.push((k, false, is_pub_anchor, m));
    }
    for (k, mods) in synth_ns_modules {
        for m in mods {
            raw_synth.push((k.clone(), true, true, m));
        }
    }

    let mut raw_local_dc_to_idx: HashMap<DcChar, usize> = HashMap::new();
    for (idx, (_, _, _, m)) in raw_synth.iter().enumerate() {
        let mut dcs = HashSet::new();
        collect_locally_defined_dcs(m, &mut dcs);
        for dc in dcs {
            raw_local_dc_to_idx.insert(dc, idx);
        }
    }

    let phase1_deps =
        compute_synth_module_deps(&raw_synth, dc_owners, &raw_local_dc_to_idx);
    let mut ns_to_indices: HashMap<String, Vec<usize>> =
        HashMap::with_capacity(raw_synth.len());
    for (idx, (k, _, _, _)) in raw_synth.iter().enumerate() {
        ns_to_indices.entry(k.clone()).or_default().push(idx);
    }

    let mut reached_by_caller = vec![false; raw_synth.len()];
    {
        let mut caller_refs = Vec::new();
        let mut caller_local_dcs = HashSet::new();
        for cs in caller_modules {
            collect_locally_defined_dcs(&cs.module, &mut caller_local_dcs);
            collect_dc_refs_in_module(&cs.module, &mut caller_refs);
        }
        let mut dc_q: VecDeque<DcChar> = caller_refs.into_iter().collect();
        let mut seen_dc = HashSet::new();
        let mut helper_q: VecDeque<usize> = VecDeque::new();
        while let Some(dc) = dc_q.pop_front() {
            if caller_local_dcs.contains(&dc) || !seen_dc.insert(dc) {
                continue;
            }
            if let Some(owner) = dc_owners.get(&dc) {
                let mut sig_refs = Vec::new();
                collect_dc_refs_in_owner_kind(&owner.kind, &mut sig_refs);
                for s_dc in sig_refs {
                    dc_q.push_back(s_dc);
                }
                if let Some(&h_idx) = raw_local_dc_to_idx.get(&dc)
                    && let Some((_, _, is_anchor, _)) = raw_synth.get(h_idx)
                    && !*is_anchor
                    && let Some(flag) = reached_by_caller.get_mut(h_idx)
                    && !*flag
                {
                    *flag = true;
                    helper_q.push_back(h_idx);
                } else if let Some(cand_indices) =
                    ns_to_indices.get(&owner.namespace_key)
                {
                    for &h_idx in cand_indices {
                        if let Some((_, _, is_anchor, _)) = raw_synth.get(h_idx)
                            && !*is_anchor
                            && let Some(flag) = reached_by_caller.get_mut(h_idx)
                            && !*flag
                        {
                            *flag = true;
                            helper_q.push_back(h_idx);
                        }
                    }
                }
            }
        }
        while let Some(h_idx) = helper_q.pop_front() {
            if let Some(neighbors) = phase1_deps.get(h_idx) {
                for &n_idx in neighbors {
                    if let Some((_, _, is_anchor, _)) = raw_synth.get(n_idx)
                        && !*is_anchor
                        && let Some(flag) = reached_by_caller.get_mut(n_idx)
                        && !*flag
                    {
                        *flag = true;
                        helper_q.push_back(n_idx);
                    }
                }
            }
        }
    }

    let mut anchor_owners: Vec<HashSet<usize>> =
        vec![HashSet::new(); raw_synth.len()];
    for a_idx in 0..raw_synth.len() {
        let Some((_, _, true, _)) = raw_synth.get(a_idx) else {
            continue;
        };
        let mut helper_q: VecDeque<usize> = VecDeque::new();
        if let Some(neighbors) = phase1_deps.get(a_idx) {
            for &n_idx in neighbors {
                if let Some((_, _, false, _)) = raw_synth.get(n_idx)
                    && let Some(owners) = anchor_owners.get_mut(n_idx)
                    && owners.insert(a_idx)
                {
                    helper_q.push_back(n_idx);
                }
            }
        }
        while let Some(h_idx) = helper_q.pop_front() {
            if let Some(neighbors) = phase1_deps.get(h_idx) {
                for &n_idx in neighbors {
                    if let Some((_, _, false, _)) = raw_synth.get(n_idx)
                        && let Some(owners) = anchor_owners.get_mut(n_idx)
                        && owners.insert(a_idx)
                    {
                        helper_q.push_back(n_idx);
                    }
                }
            }
        }
    }

    let mut absorbed_into: Vec<Option<usize>> = vec![None; raw_synth.len()];
    for h_idx in 0..raw_synth.len() {
        let Some((_, _, false, _)) = raw_synth.get(h_idx) else {
            continue;
        };
        let by_caller = reached_by_caller.get(h_idx).copied().unwrap_or(false); // Reason for fallback: h_idx is bounded by raw_synth.len() == reached_by_caller.len()
        if by_caller {
            continue;
        }
        if let Some(owners) = anchor_owners.get(h_idx)
            && owners.len() == 1
            && let Some(&sole_anchor) = owners.iter().next()
            && let Some(slot) = absorbed_into.get_mut(h_idx)
        {
            *slot = Some(sole_anchor);
        }
    }

    let mut phase1_slots: Vec<Option<(String, bool, bool, Module)>> =
        raw_synth.into_iter().map(Some).collect();
    for h_idx in 0..phase1_slots.len() {
        let Some(Some(a_idx)) = absorbed_into.get(h_idx).copied() else {
            continue;
        };
        let Some((_, _, _, helper_mod)) =
            phase1_slots.get_mut(h_idx).and_then(Option::take)
        else {
            continue;
        };
        let Some((anchor_key, _, _, anchor_mod)) =
            phase1_slots.get_mut(a_idx).and_then(Option::as_mut)
        else {
            continue;
        };
        let anchor_key_cloned = anchor_key.clone();
        let mut helper_dcs = HashSet::new();
        collect_locally_defined_dcs(&helper_mod, &mut helper_dcs);
        for dc in helper_dcs {
            if let Some(owner) = dc_owners.get_mut(&dc) {
                owner.namespace_key.clone_from(&anchor_key_cloned);
            }
        }
        for u in helper_mod.uses {
            if u.path.join("/") != anchor_key_cloned {
                anchor_mod.uses.push(u);
            }
        }
        let combined = std::mem::take(&mut anchor_mod.items)
            .into_iter()
            .chain(helper_mod.items);
        anchor_mod.items = order_merged_module_items(combined);
    }

    let post_absorb: Vec<(String, bool, bool, Module)> =
        phase1_slots.into_iter().flatten().collect();

    let mut post_dc_to_idx: HashMap<DcChar, usize> = HashMap::new();
    for (idx, (_, _, _, m)) in post_absorb.iter().enumerate() {
        let mut dcs = HashSet::new();
        collect_locally_defined_dcs(m, &mut dcs);
        for dc in dcs {
            post_dc_to_idx.insert(dc, idx);
        }
    }
    let synth_deps =
        compute_synth_module_deps(&post_absorb, dc_owners, &post_dc_to_idx);
    let sccs = tarjan_sccs(post_absorb.len(), &synth_deps)?;
    let mut slots: Vec<Option<(String, bool, bool, Module)>> =
        post_absorb.into_iter().map(Some).collect();
    let mut merged = Vec::with_capacity(sccs.len());

    for mut comp in sccs {
        comp.sort_unstable();
        if comp.len() == 1 {
            let only_idx = *comp.first().context("Empty Tarjan component")?;
            let (_, _, _, m) = slots
                .get_mut(only_idx)
                .and_then(Option::take)
                .context("Missing synthetic module slot")?;
            merged.push(m);
            continue;
        }

        let mut entries = Vec::with_capacity(comp.len());
        let mut real_ns_keys: HashSet<String> = HashSet::new();
        for idx in comp {
            let entry = slots
                .get_mut(idx)
                .and_then(Option::take)
                .context("Missing synthetic SCC module slot")?;
            if entry.1 {
                real_ns_keys.insert(entry.0.clone());
            }
            entries.push(entry);
        }

        if real_ns_keys.len() > 1 {
            for (_, _, _, m) in entries {
                merged.push(m);
            }
            continue;
        }

        let chosen_pos = entries
            .iter()
            .position(|(_, is_real, _, _)| *is_real)
            .or_else(|| {
                entries.iter().position(|(_, _, is_anchor, _)| *is_anchor)
            })
            .unwrap_or(0); // Reason for fallback: all-helper SCCs deterministically adopt their first `$graph_dc_*` namespace
        let chosen_entry = entries
            .get(chosen_pos)
            .context("Invalid chosen SCC entry")?;
        let chosen_key = chosen_entry.0.clone();
        let chosen_ns = chosen_entry.3.namespace.clone();

        let mut merged_uses = Vec::new();
        let mut raw_items = Vec::new();
        for (_, _, _, m) in entries {
            for u in m.uses {
                if u.path.join("/") != chosen_key {
                    merged_uses.push(u);
                }
            }
            raw_items.extend(m.items);
        }
        let all_items = order_merged_module_items(raw_items);
        let merged_mod = Module {
            leading_comments: Vec::new(),
            namespace: chosen_ns,
            uses: merged_uses,
            items: all_items,
        };
        let mut merged_dcs = HashSet::new();
        collect_locally_defined_dcs(&merged_mod, &mut merged_dcs);
        for dc in merged_dcs {
            if let Some(owner) = dc_owners.get_mut(&dc) {
                owner.namespace_key.clone_from(&chosen_key);
            }
        }
        merged.push(merged_mod);
    }

    let mut externally_referenced_dcs: HashSet<DcChar> = HashSet::new();
    for m in merged
        .iter()
        .chain(caller_modules.iter().map(|cs| &cs.module))
    {
        let mut mod_local_dcs = HashSet::new();
        collect_locally_defined_dcs(m, &mut mod_local_dcs);
        let mut refs = Vec::new();
        collect_dc_refs_in_module(m, &mut refs);
        let mut q: VecDeque<DcChar> = refs.into_iter().collect();
        let mut seen = HashSet::new();
        while let Some(dc) = q.pop_front() {
            if mod_local_dcs.contains(&dc) || !seen.insert(dc) {
                continue;
            }
            externally_referenced_dcs.insert(dc);
            if let Some(owner) = dc_owners.get(&dc) {
                let mut sig_refs = Vec::new();
                collect_dc_refs_in_owner_kind(&owner.kind, &mut sig_refs);
                for s_dc in sig_refs {
                    q.push_back(s_dc);
                }
            }
        }
    }

    for m in &mut merged {
        for item in &mut m.items {
            let Some(dc) = top_decl_dc_id(item) else {
                continue;
            };
            if (orig_private_dcs.contains(&dc)
                && !externally_referenced_dcs.contains(&dc))
                || top_decl_syntactically_contains_buf(item)
            {
                set_top_decl_is_pub(item, false);
                if let Some(owner) = dc_owners.get_mut(&dc)
                    && let GraphOwnerKind::Routine { sig } = &mut owner.kind
                {
                    sig.is_pub = false;
                }
            }
        }
    }

    Ok(merged)
}

struct SynthLoadState<'a> {
    seed_graph: &'a SeedGraphIndex,
    dc_owners: &'a mut HashMap<DcChar, GraphDcOwner>,
    next_synth_decl_line: &'a mut usize,
    caller_ns_strata: &'a HashMap<String, Vec<(Option<u8>, bool)>>,
    synth_ns_modules: &'a mut BTreeMap<String, Vec<Module>>,
    ctx_ns_map: &'a mut HashMap<u128, String>,
    local_dcs: &'a mut HashSet<DcChar>,
}

fn ensure_external_namespace_loaded(
    state: &mut SynthLoadState<'_>,
    ns_segs: &[String],
    caller_label: &str,
    mut dc_worklist: Option<&mut VecDeque<DcChar>>,
) -> Result<()> {
    let ns_key = ns_segs.join("/");
    if state.caller_ns_strata.contains_key(&ns_key)
        || state.synth_ns_modules.contains_key(&ns_key)
    {
        return Ok(());
    }
    let (ext_mods, _) = reconstruct_external_namespace_modules_with_line(
        state.seed_graph,
        ns_segs,
        caller_label,
        state.dc_owners,
        state.next_synth_decl_line,
    )?;
    for ctx_id in state.seed_graph.find_stagel_filepath_context_ids(ns_segs)? {
        state.ctx_ns_map.insert(ctx_id, ns_key.clone());
    }
    for ext_mod in &ext_mods {
        collect_locally_defined_dcs(ext_mod, state.local_dcs);
        if let Some(ref mut q) = dc_worklist {
            let mut ext_refs = Vec::new();
            collect_dc_refs_in_module(ext_mod, &mut ext_refs);
            for r_dc in ext_refs {
                q.push_back(r_dc);
            }
        }
    }
    state.synth_ns_modules.insert(ns_key, ext_mods);
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Assembles reconstructed graph namespaces, transitive Dc helpers, SCC condensation, and topological ordering"
)]
fn assemble_topo_sorted_modules_with_seed_graph(
    caller_modules: Vec<CallerSpec>,
    seed_graph: &SeedGraphIndex,
) -> Result<AssembledGraphModules> {
    let mut dc_owners: HashMap<DcChar, GraphDcOwner> = HashMap::new();
    let mut caller_ns_strata: HashMap<String, Vec<(Option<u8>, bool)>> =
        HashMap::new();
    let mut local_dcs: HashSet<DcChar> = HashSet::new();

    for cs in &caller_modules {
        if let Some(segs) = &cs.module.namespace {
            let key = segs.join("/");
            let strata = caller_ns_strata.entry(key.clone()).or_default();
            for &(prev_rank, prev_ordered) in strata.iter() {
                if !(cs.ordered_stream && prev_ordered) {
                    ensure!(
                        matches!(
                            (prev_rank, cs.stage_rank),
                            (Some(pr), Some(cr)) if pr != cr
                        ),
                        "Duplicate namespace declaration '{key}'"
                    );
                }
            }
            strata.push((cs.stage_rank, cs.ordered_stream));
        }
        collect_locally_defined_dcs(&cs.module, &mut local_dcs);
    }

    // 1. Reconstruct any external `use <ns>:` namespaces from `seed_graph`.
    let mut next_synth_decl_line: usize = 100_000;
    let mut synth_ns_modules: BTreeMap<String, Vec<Module>> = BTreeMap::new();
    let mut ctx_ns_map: HashMap<u128, String> = HashMap::new();
    let mut load_state = SynthLoadState {
        seed_graph,
        dc_owners: &mut dc_owners,
        next_synth_decl_line: &mut next_synth_decl_line,
        caller_ns_strata: &caller_ns_strata,
        synth_ns_modules: &mut synth_ns_modules,
        ctx_ns_map: &mut ctx_ns_map,
        local_dcs: &mut local_dcs,
    };
    for cs in &caller_modules {
        let caller_label = match &cs.module.namespace {
            Some(s) => s.join("/"),
            None => String::from("<anonymous>"),
        };
        for u in &cs.module.uses {
            ensure_external_namespace_loaded(
                &mut load_state,
                &u.path,
                &caller_label,
                None,
            )?;
        }
    }

    // 2. Transitively resolve all `SymbolTarget::Dc` / `ImportTarget::Dc` helpers from `seed_graph`.
    let mut dc_worklist: VecDeque<DcChar> = VecDeque::new();
    for m in load_state
        .synth_ns_modules
        .values()
        .flatten()
        .chain(caller_modules.iter().map(|cs| &cs.module))
    {
        let mut initial_refs = Vec::new();
        collect_dc_refs_in_module(m, &mut initial_refs);
        for dc in initial_refs {
            dc_worklist.push_back(dc);
        }
    }

    let mut synth_helper_modules: BTreeMap<String, (Module, bool)> =
        BTreeMap::new();
    let mut orig_private_dcs: HashSet<DcChar> = HashSet::new();
    let mut checked_missing_dcs: HashSet<DcChar> = HashSet::new();

    while let Some(dc) = dc_worklist.pop_front() {
        if load_state.local_dcs.contains(&dc)
            || load_state.dc_owners.contains_key(&dc)
            || checked_missing_dcs.contains(&dc)
        {
            continue;
        }
        let sh = DcShorthand::from_global_id(dc.to_u128());
        let opt_ctx = seed_graph.resolve_stagel_entity_context_id(sh)?;
        let decl_line = *load_state.next_synth_decl_line;
        *load_state.next_synth_decl_line =
            load_state.next_synth_decl_line.saturating_add(1);
        let Some(decoded) = decode_graph_stagel_entry_at_line_with_names(
            seed_graph, sh, decl_line, false,
        )?
        else {
            checked_missing_dcs.insert(dc);
            continue;
        };
        let entry = match decoded {
            DecodedGraphEntry::StageROnly => {
                bail!(
                    "StageR 3 symbol 'dc/{sh}' cannot be referenced inside a StageL 3 module"
                );
            }
            DecodedGraphEntry::StageL(e) => e,
        };

        if let (Some((ctx_id, _)), EitherDeclOrModule::Decl(raw_decl)) =
            (opt_ctx, &entry)
        {
            // Reason for fallback: unimported context nodes group under synthetic `$graph_ctx_l<ctx_id>` module.
            let cand_ns_key = load_state
                .ctx_ns_map
                .get(&ctx_id)
                .cloned()
                .unwrap_or_else(|| format!("$graph_ctx_l{ctx_id}"));
            if !load_state.caller_ns_strata.contains_key(&cand_ns_key) {
                let raw_decl = raw_decl.clone();
                let raw_was_pub = top_decl_is_pub(&raw_decl);
                if !raw_was_pub {
                    orig_private_dcs.insert(dc);
                }
                let (prepared_decl, orig_name, kind) =
                    prepare_graph_top_decl(raw_decl, None, dc)?;
                load_state.dc_owners.insert(
                    dc,
                    GraphDcOwner {
                        namespace_key: cand_ns_key.clone(),
                        original_name: orig_name,
                        kind,
                    },
                );
                load_state.local_dcs.insert(dc);
                let mut nested_refs = Vec::new();
                collect_dc_refs_in_top_decl_sig(&prepared_decl, &mut nested_refs);
                match &prepared_decl {
                    TopDecl::Value(v) => {
                        collect_dc_refs_in_expr(&v.value, &mut nested_refs);
                    }
                    TopDecl::Routine(r) => {
                        collect_dc_refs_in_expr(&r.body, &mut nested_refs);
                    }
                    TopDecl::Struct(_) | TopDecl::Comment(_) => {}
                }
                for nested_dc in nested_refs {
                    dc_worklist.push_back(nested_dc);
                }
                let mods_slot = load_state
                    .synth_ns_modules
                    .entry(cand_ns_key.clone())
                    .or_default();
                if let Some(first_mod) = mods_slot.first_mut() {
                    let combined = std::mem::take(&mut first_mod.items)
                        .into_iter()
                        .chain(std::iter::once(prepared_decl));
                    first_mod.items = order_merged_module_items(combined);
                } else {
                    mods_slot.push(Module {
                        leading_comments: Vec::new(),
                        namespace: Some(
                            cand_ns_key
                                .split('/')
                                .map(str::to_owned)
                                .collect(),
                        ),
                        uses: Vec::new(),
                        items: vec![prepared_decl],
                    });
                }
                continue;
            }
        }

        let synth_ns_seg = format!("$graph_dc_{sh}");
        let (synth_mod, key, is_pub_anchor) = match entry {
            EitherDeclOrModule::Decl(raw_decl) => {
                let raw_was_pub = top_decl_is_pub(&raw_decl);
                if !raw_was_pub {
                    orig_private_dcs.insert(dc);
                }
                let (prepared_decl, orig_name, kind) =
                    prepare_graph_top_decl(raw_decl, None, dc)?;
                load_state.dc_owners.insert(
                    dc,
                    GraphDcOwner {
                        namespace_key: synth_ns_seg.clone(),
                        original_name: orig_name,
                        kind,
                    },
                );
                (
                    Module {
                        leading_comments: Vec::new(),
                        namespace: Some(vec![synth_ns_seg.clone()]),
                        uses: Vec::new(),
                        items: vec![prepared_decl],
                    },
                    synth_ns_seg,
                    raw_was_pub,
                )
            }
            EitherDeclOrModule::Module(mut m) => {
                let ns_key = if let Some(existing_ns) = &m.namespace {
                    let joined = existing_ns.join("/");
                    if caller_ns_strata.contains_key(&joined)
                        || load_state.synth_ns_modules.contains_key(&joined)
                        || synth_helper_modules.contains_key(&joined)
                    {
                        m.namespace = Some(vec![synth_ns_seg.clone()]);
                        synth_ns_seg.clone()
                    } else {
                        joined
                    }
                } else {
                    m.namespace = Some(vec![synth_ns_seg.clone()]);
                    synth_ns_seg.clone()
                };
                let mut matched = false;
                let mut any_pub = false;
                for item in &mut m.items {
                    if top_decl_is_pub(item) {
                        any_pub = true;
                    } else if let Some(item_dc) = top_decl_dc_id(item) {
                        orig_private_dcs.insert(item_dc);
                    }
                    if let TopDecl::Routine(r) = item {
                        r.tests.clear();
                    }
                    if let Some(owner) =
                        claim_graph_item_owner(item, dc, &ns_key, false)
                    {
                        load_state.dc_owners.insert(dc, owner);
                        matched = true;
                    }
                }
                if !matched {
                    for item in &mut m.items {
                        if let Some(owner) =
                            claim_graph_item_owner(item, dc, &ns_key, true)
                        {
                            load_state.dc_owners.insert(dc, owner);
                            matched = true;
                            break;
                        }
                    }
                }
                ensure!(
                    matched,
                    "StageL Token-Dc module on {sh} contains no declaration"
                );
                for u in &m.uses {
                    ensure_external_namespace_loaded(
                        &mut load_state,
                        &u.path,
                        &ns_key,
                        Some(&mut dc_worklist),
                    )?;
                }
                (m, ns_key, any_pub)
            }
        };

        collect_locally_defined_dcs(&synth_mod, load_state.local_dcs);
        let mut nested_refs = Vec::new();
        collect_dc_refs_in_module(&synth_mod, &mut nested_refs);
        for nested_dc in nested_refs {
            dc_worklist.push_back(nested_dc);
        }
        synth_helper_modules.insert(key, (synth_mod, is_pub_anchor));
    }

    // 3. Absorb file-private helpers into their unique owning synthetic anchors and
    // coalesce any remaining Strongly Connected Components among synthetic graph modules.
    let merged_synth = coalesce_synthetic_sccs(
        synth_helper_modules,
        synth_ns_modules,
        &orig_private_dcs,
        &caller_modules,
        &mut dc_owners,
    )?;
    let total_cap = merged_synth.len().saturating_add(caller_modules.len());
    let mut all_modules: Vec<Module> = Vec::with_capacity(total_cap);
    let mut all_forbid_flags: Vec<bool> = Vec::with_capacity(total_cap);
    let mut all_stage_ranks: Vec<Option<u8>> = Vec::with_capacity(total_cap);
    let mut all_input_indices: Vec<usize> = Vec::with_capacity(total_cap);
    for m in merged_synth {
        all_modules.push(m);
        all_forbid_flags.push(false);
        all_stage_ranks.push(None);
        all_input_indices.push(0);
    }
    for cs in caller_modules {
        all_modules.push(cs.module);
        all_forbid_flags.push(cs.forbid_stagel_internal);
        all_stage_ranks.push(cs.stage_rank);
        all_input_indices.push(cs.input_index);
    }

    let mut ns_to_indices: HashMap<String, Vec<usize>> = HashMap::new();
    let mut labels: Vec<String> = Vec::with_capacity(all_modules.len());
    for (idx, m) in all_modules.iter().enumerate() {
        if let Some(segs) = &m.namespace {
            let key = segs.join("/");
            ns_to_indices.entry(key.clone()).or_default().push(idx);
            labels.push(key);
        } else {
            labels.push(format!("<anonymous#{idx}>"));
        }
    }
    for strata in ns_to_indices.values_mut() {
        strata.sort_by_key(|&i| {
            // Reason for fallback: unranked modules order after explicit staged layers.
            let r =
                all_stage_ranks.get(i).copied().flatten().unwrap_or(u8::MAX);
            (r, i)
        });
    }

    let mut local_dc_to_mod_idx: HashMap<DcChar, usize> = HashMap::new();
    let mut local_dc_sig_refs: HashMap<DcChar, Vec<DcChar>> = HashMap::new();
    for (m_idx, m) in all_modules.iter().enumerate() {
        for item in &m.items {
            if let Some(dc) = top_decl_dc_id(item) {
                local_dc_to_mod_idx.insert(dc, m_idx);
                let mut sig_refs = Vec::new();
                collect_dc_refs_in_top_decl_sig(item, &mut sig_refs);
                local_dc_sig_refs.insert(dc, sig_refs);
            }
        }
    }

    let mut deps: Vec<Vec<usize>> = Vec::with_capacity(all_modules.len());
    let mut module_extra_dc_imports: Vec<HashMap<DcChar, ImportedSymbol>> =
        Vec::with_capacity(all_modules.len());

    for (idx, m) in all_modules.iter().enumerate() {
        let self_ns = m.namespace.as_ref().map(|s| s.join("/"));
        let mut mod_local_dcs = HashSet::new();
        collect_locally_defined_dcs(m, &mut mod_local_dcs);

        let mut d = Vec::new();
        if let Some(ref key) = self_ns
            && let Some(strata) = ns_to_indices.get(key)
            && let Some(pos) = strata.iter().position(|&s| s == idx)
            && pos > 0
            && let Some(&prev_idx) = strata.get(pos.saturating_sub(1))
            && !d.contains(&prev_idx)
        {
            d.push(prev_idx);
        }

        for u in &m.uses {
            let target_key = u.path.join("/");
            let Some(cand_strata) = ns_to_indices.get(&target_key) else {
                let caller_lbl =
                    labels.get(idx).context("Missing caller module label")?;
                bail!(
                    "Unresolved 'use {target_key}:' import in module {caller_lbl}"
                );
            };
            let is_same_ns = self_ns.as_deref() == Some(target_key.as_str());
            let self_stratum_pos = if is_same_ns {
                cand_strata.iter().position(|&s| s == idx)
            } else {
                None
            };
            let caller_rank = *all_stage_ranks
                .get(idx)
                .context("Missing caller module stage rank")?;
            let mut visible_deps = Vec::new();
            for (pos, &dep_idx) in cand_strata.iter().enumerate() {
                if let Some(self_pos) = self_stratum_pos
                    && pos >= self_pos
                {
                    continue;
                }
                let dep_rank = *all_stage_ranks
                    .get(dep_idx)
                    .context("Missing dependency module stage rank")?;
                if let (Some(dr), Some(cr)) = (dep_rank, caller_rank)
                    && dr > cr
                {
                    continue;
                }
                visible_deps.push(dep_idx);
            }
            ensure!(
                !visible_deps.is_empty(),
                "Module '{target_key}' cannot import itself"
            );
            for dep_idx in visible_deps {
                if dep_idx != idx && !d.contains(&dep_idx) {
                    d.push(dep_idx);
                }
            }
        }

        let mut refs = Vec::new();
        collect_dc_refs_in_module(m, &mut refs);
        let mut ref_queue: VecDeque<DcChar> = refs.into_iter().collect();
        let mut visited_extra = HashSet::new();
        let mut extra_dc_map = HashMap::new();
        while let Some(dc) = ref_queue.pop_front() {
            if mod_local_dcs.contains(&dc) || !visited_extra.insert(dc) {
                continue;
            }
            if let Some(owner) = dc_owners.get(&dc) {
                let mut sig_refs = Vec::new();
                collect_dc_refs_in_owner_kind(&owner.kind, &mut sig_refs);
                for s_dc in sig_refs {
                    ref_queue.push_back(s_dc);
                }
                if let Some(&dep_idx) = local_dc_to_mod_idx.get(&dc) {
                    if dep_idx != idx && !d.contains(&dep_idx) {
                        d.push(dep_idx);
                    }
                } else if let Some(cand_indices) =
                    ns_to_indices.get(&owner.namespace_key)
                {
                    for &dep_idx in cand_indices {
                        if dep_idx != idx && !d.contains(&dep_idx) {
                            d.push(dep_idx);
                        }
                    }
                }
                extra_dc_map.insert(dc, owner.to_imported_symbol(dc));
            } else if let Some(&dep_idx) = local_dc_to_mod_idx.get(&dc) {
                if let Some(sig_refs) = local_dc_sig_refs.get(&dc) {
                    for &s_dc in sig_refs {
                        ref_queue.push_back(s_dc);
                    }
                }
                if dep_idx != idx && !d.contains(&dep_idx) {
                    d.push(dep_idx);
                }
            }
        }
        deps.push(d);
        module_extra_dc_imports.push(extra_dc_map);
    }

    let order = topo_sort_all_modules(&labels, &deps)?;
    Ok(AssembledGraphModules {
        all_modules,
        all_forbid_flags,
        all_input_indices,
        module_extra_dc_imports,
        order,
    })
}

pub(super) fn link_parsed_modules_with_seed_graph_and_flags(
    caller_modules: Vec<CallerSpec>,
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    let assembled = assemble_topo_sorted_modules_with_seed_graph(
        caller_modules,
        seed_graph,
    )?;
    let mut ns_exports: HashMap<String, NamespaceExports> = HashMap::new();
    let mut validated_by_dc: HashMap<DcChar, ImportedSymbol> = HashMap::new();
    let mut validated_modules = Vec::with_capacity(assembled.all_modules.len());

    for idx in assembled.order {
        let m = assembled
            .all_modules
            .get(idx)
            .context("Invalid topological module index")?;
        let extra_dc = assembled
            .module_extra_dc_imports
            .get(idx)
            .context("Invalid module extra dc_imports index")?;
        let mut mod_local_dcs = HashSet::new();
        collect_locally_defined_dcs(m, &mut mod_local_dcs);
        let mut refs = Vec::new();
        collect_dc_refs_in_module(m, &mut refs);
        let mut merged_extra_dc = extra_dc.clone();
        for dc in refs {
            if !mod_local_dcs.contains(&dc)
                && !merged_extra_dc.contains_key(&dc)
                && let Some(sym) = validated_by_dc.get(&dc)
            {
                merged_extra_dc.insert(dc, sym.clone());
            }
        }
        let forbid_stagel_internal = assembled
            .all_forbid_flags
            .get(idx)
            .copied()
            .context("Invalid module forbid_stagel_internal index")?;
        let mut vm = validate_module_with_registry_and_dc_imports_and_options(
            m,
            &ns_exports,
            &merged_extra_dc,
            forbid_stagel_internal,
        )?;
        vm.input_index = assembled
            .all_input_indices
            .get(idx)
            .copied()
            .context("Invalid module input_index")?;
        // Reason for fallback: anonymous caller modules still contribute transitive struct definitions to `ns_exports` without colliding with `use` paths.
        let export_key = vm
            .namespace_key
            .clone()
            .unwrap_or_else(|| format!("$anon_caller_{idx}"));
        if let Some(existing) = ns_exports.get_mut(&export_key) {
            existing.merge_overlay(vm.exports.clone(), &export_key)?;
        } else {
            ns_exports.insert(export_key, vm.exports.clone());
        }
        for (&dc, sym) in &vm.exports.by_dc {
            validated_by_dc.insert(dc, sym.clone());
        }
        validated_modules.push(vm);
    }

    Ok(ValidatedWorkspace {
        modules: validated_modules,
    })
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
    use crate::support::graph_ledger::single_valued_property_set;
    use crate::support::stagel_dc_alloc::{
        DiscoveredStagelFile, ImplStage, reconcile_stagel_and_csv_in_memory,
    };
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    fn make_mem_file(
        stage: ImplStage,
        psr4_rel: &str,
        src: &str,
    ) -> DiscoveredStagelFile {
        DiscoveredStagelFile {
            stage,
            disk_path: PathBuf::from(psr4_rel),
            repo_rel_path: format!(
                "src/formats/dcdata/data-src/{}/{psr4_rel}",
                stage.dir_name()
            ),
            psr4_rel_path: psr4_rel.to_owned(),
            raw_bytes: src.as_bytes().to_vec(),
            source: src.to_owned(),
        }
    }

    fn extract_assigned_dc_shorthand(
        source: &str,
        decl_prefix: &str,
    ) -> Result<String> {
        let lines: Vec<&str> = source.lines().collect();
        for pair in lines.windows(2) {
            if pair[1].trim_start().starts_with(decl_prefix) {
                let dc = pair[0]
                    .trim()
                    .strip_prefix(": @dc ")
                    .with_context(|| {
                        format!(
                            "Missing ': @dc ' comment above '{decl_prefix}' (saw '{}')",
                            pair[0]
                        )
                    })?;
                return Ok(dc.to_owned());
            }
        }
        bail!("Declaration '{decl_prefix}' not found in reconciled source")
    }


    #[crate::ctb_test]
    fn test_stage2_overlays_surrogate_dcs_and_range_errors() -> Result<()> {
        let handle = std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(move || -> Result<()> {
                use crate::stagel3::eval::{RoutineOutcome, StageLWorkspaceVm};
                use super::super::workspace_api::tests::Stager3VmCompiler;
                let sg = SeedGraphIndex::shared()?;
                let compiler = Stager3VmCompiler::new(&sg)?;

                let clean_mix_src = r#"ns app/stage2_mix.
use std/math: canAdd wrapAdd bitAnd rotl min max signum abs gcd lcm ::.
use std/dcs: dcFromU128 u128FromDc classifyDc dcKind dcIsUnicode dcUnicode dcShort dcFormat dcLong formatId dcFromInt dcFromUnicode dcFromShort dcFromFormat formatIdFromShorthand formatIdShorthand parseDcShorthand formatDcShorthand dcsSingleton dcsFromList dcsToList encodeDcsDctf decodeDcsDctf ::.

v/u32/errCode error/e
    match /e
        case divisionByZero: u32:0.
        case numberOutsideDcRange: u32:1.
        case numberOutsideShortDcRange: u32:2.
        case numberOutsideFormatRange: u32:3.
        case numberOutsideUnicodeRange: u32:4.
        else u32:0.

pub v/b/verifyAll
    test
        in.
        out true.
    immu b/okMath
        and canAdd u64:1 u64:2 }
            and eq wrapAdd u32:4294967295 u32:1 } u32:0 }
                and eq bitAnd i128:15 i128:6 } i128:6 }
                    and eq rotl u64:1 u32:4 } u64:16 }
                        and eq min i32:-5 i32:3 } i32:-5 }
                            and eq max u128:4 u128:9 } u128:9 }
                                and eq signum i64:-7 } i64:-1 }
                                    and eq gcd int:-12 int:18 } int:6 }
                                        and eq lcm int:-12 int:18 } int:36 }
                                            eq abs i32:-42 } result/i32:ok i32:42.

    immu dc/surr1 dcFromU128 u128:55296.
    immu dc/surr2 dc:ud800.
    immu dc/surrParsed unwrapOr parseDcShorthand "ud800" } dc:u0.
    immu dcs/surrS dcsFromS "@ud800@".
    immu dcs/seq dcsFromList l/dc: /surr1 dc:256 dc:f657 }.
    immu l/u8/enc encodeDcsDctf /seq.
    immu b/okSurrDctf
        match decodeDcsDctf /enc
            case ok dcs/dec: eq /dec /seq.
            case err error/ignoredErr: false.
    immu b/okKind
        match classifyDc /surr2
            case unicode u32/cp: eq /cp u32:55296.
            else false.
    immu b/okFmt
        match formatIdFromShorthand "f657"
            case ok formatId/fid: and eq formatIdShorthand /fid } "f657" } eq dcFromFormat /fid } dc:f657.
            case err error/ignoredErr: false.
    immu b/okOpts
        and eq dcUnicode /surr1 } option/u32:some u32:55296 } }
            and eq dcShort dc:256 } option/u32:some u32:256 } }
                and isSome dcFormat dc:f657 } }
                    and eq dcLong dc:l8589934592 } option/u128:some u128:8589934592 } }
                        dcIsUnicode /surr1.

    immu b/okErr1
        match dcFromInt int:-1
            case err error/e: eq errCode /e } u32:1.
            else false.
    immu b/okErr2
        match dcFromShort u32:1114112
            case err error/e: eq errCode /e } u32:2.
            else false.
    immu b/okErr3
        match formatIdFromShorthand "f1114112"
            case err error/e: eq errCode /e } u32:3.
            else false.
    immu b/okErr4
        match dcFromUnicode u32:1114112
            case err error/e: eq errCode /e } u32:4.
            else false.

    and /okMath
        and eq /surr1 /surr2 }
            and eq /surrParsed /surr1 }
                and eq /surrS dcsSingleton /surr1 } }
                    and eq u128FromDc /surr1 } u128:55296 }
                        and eq len dcsToList /seq } } u64:3 }
                            and eq formatDcShorthand /surr1 } "ud800" }
                                and /okSurrDctf
                                    and /okKind
                                        and /okFmt
                                            and /okOpts
                                                and /okErr1
                                                    and /okErr2
                                                        and /okErr3
                                                            /okErr4.
"#;
                let sr3_rep =
                    eval_sr3_inline_tests_with_seed_graph(clean_mix_src, &sg)?;
                assert_eq!(sr3_rep.ensure_all_passed()?, 1);

                let sr3_tokens =
                    sr3_to_dc_tokens_with_seed_graph(clean_mix_src, &sg)?;
                let bundled_sr3 =
                    bundle_dc_module_dependencies(&sr3_tokens, &sg)?;
                let lowered_sl3 = compiler.compile_tokens(&bundled_sr3)?;
                let sl3_ws =
                    validate_dc_tokens_with_seed_graph(&lowered_sl3, &sg)?;
                let sl3_vm = StageLWorkspaceVm::from_validated_workspace(
                    &sl3_ws,
                    crate::stagel3::eval::EvalConfig::default(),
                )?;
                let sl3_rep = sl3_vm.run_all_tests(&sl3_ws)?;
                assert_eq!(sl3_rep.ensure_all_passed()?, 1);

                let pure_sl3_src = concat!(
                    "ns app/pure_sl3.\n",
                    "use std/u128: u128New ::.\n",
                    "use std/dctf: dcNew ::.\n",
                    "use std/math: canAdd ::.\n",
                    "use std/dcs: dcFromU128 ::.\n",
                    "pub v/b/ok } and canAdd u64:1 u64:2 } eq dcFromU128 u128New u64:55296 u64:0 } } dcNew u64:55296 u64:0.\n",
                );
                let pure_tokens =
                    sl3_to_dc_tokens_with_seed_graph(pure_sl3_src, &sg)?;
                let pure_bundled =
                    bundle_dc_module_dependencies(&pure_tokens, &sg)?;
                let pure_mods = decode_modules_from_dc_tokens(&pure_bundled)?;
                assert!(
                    !pure_mods.is_empty()
                        && !pure_bundled
                            .contains(&crate::dc::DC_BEGIN_STAGER_MODULE),
                    "Pure StageL 3 bundle must not pull StageR 3 strata"
                );

                assert!(
                    parse_and_validate_workspace_with_seed_graph(
                        &[ModuleInput {
                            source_path: Some("stage_1_impls/app/s1_bad_ovl.sl3"),
                            source: "ns app/s1_bad_ovl.\nuse std/math: gcd ::.\npub v/u32/f :: gcd u32:4 u32:6.\n",
                        }],
                        &sg,
                    )
                    .is_err(),
                    "Stage 1 must not import Stage 2 std/math::gcd"
                );
                assert!(
                    parse_and_validate_workspace_with_seed_graph(
                        &[
                            ModuleInput {
                                source_path: Some("stage_1_impls/app/dupns.sl3"),
                                source: "ns app/dupns.\npub v/u32/a :: u32:1.\n",
                            },
                            ModuleInput {
                                source_path: Some("stage_1_impls/app/dupns.sl3"),
                                source: "ns app/dupns.\npub v/u32/b :: u32:2.\n",
                            },
                        ],
                        &sg,
                    )
                    .is_err(),
                    "Duplicate same-stage namespace must be rejected"
                );

                for (label, s1_col, s2_col) in [
                    (
                        "pub type",
                        "ns app/colmod.\npub struct item: u32.\n",
                        "ns app/colmod.\npub type u32/item.\n",
                    ),
                    (
                        "pub const",
                        "ns app/colmod.\npub u32/K u32:1.\n",
                        "ns app/colmod.\npub u32/K u32:2.\n",
                    ),
                    (
                        "same-param routine",
                        "ns app/colmod.\npub v/u32/op u32/x :: /x.\n",
                        "ns app/colmod.\npub v/u32/op u32/x :: /x.\n",
                    ),
                    (
                        "differing-arity routine",
                        "ns app/colmod.\npub v/u32/op u32/x :: /x.\n",
                        "ns app/colmod.\npub v/u32/op u32/x u32/y :: /x.\n",
                    ),
                ] {
                    assert!(
                        parse_and_validate_workspace_with_seed_graph(
                            &[
                                ModuleInput {
                                    source_path: Some("stage_1_impls/app/colmod.sl3"),
                                    source: s1_col,
                                },
                                ModuleInput {
                                    source_path: Some("stage_2_impls/app/colmod.sr3"),
                                    source: s2_col,
                                },
                            ],
                            &sg,
                        )
                        .is_err(),
                        "[{label}] Host validator must reject cross-stratum pub collision"
                    );
                    let mut raw_col = crate::stagel3::dc_tokens::sl3_to_dc_tokens(s1_col)?;
                    raw_col.extend(crate::stagel3::dc_tokens::sr3_to_dc_tokens(s2_col)?);
                    assert!(
                        matches!(
                            compiler.run_raw(&raw_col)?,
                            RoutineOutcome::Trapped(_)
                        ),
                        "[{label}] Self-hosted stager3ToStagel3 must trap on cross-stratum pub collision"
                    );
                }

                Ok(())
            })
            .context("Failed to spawn stage2 overlay test thread")?;
        handle.join().map_err(|_| {
            anyhow::anyhow!("stage2 overlay test thread panicked")
        })?
    }
}
