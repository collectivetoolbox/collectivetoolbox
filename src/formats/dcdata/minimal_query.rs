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

//! Canonical semantics-free evaluator for `Dc 1939` (`Minimal query of system
//! graph`) shared by both the WASM capability runtime and transpiled StageR
//! host-bridge tools.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::HashSet;
use std::rc::Rc;
use std::sync::Arc;

use crate::DcChar;
use crate::dc::{
    DC_BEGIN_ERROR_RECORD, DC_BEGIN_GRAPH_NODE_DEFINITION, DC_BEGIN_LIST,
    DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_END_ERROR_RECORD,
    DC_END_GRAPH_NODE_DEFINITION, DC_END_LIST, DC_END_LITERAL,
    DC_END_TYPE_DEF, DC_ESCAPE,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID, DC_IS_EQUAL_TO,
    DC_IS_INSTANCE_OF, DC_LIST_ELEMENT_SEPARATOR, DC_OPTIONAL_ABSENT,
    DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_TYPE_STRING,
};
use crate::global_graph_layout::{SYSTEM_REGION_END, SYSTEM_REGION_START};
use crate::seed_graph::SeedGraphIndex;
use crate::shorthand::DcShorthand;
use crate::stagel3::stager_host_bridge;
use crate::support::graph_ledger::SeedEntityKey;
use crate::syntax::{
    DatasetRuleResolver, DcRole, SyntaxRuleResolver,
    syntax_resolver_at_most_recent,
};

/// First immutable System-graph node ID whose `Dc 2608` (`Convert Dc string to
/// WASM`) supports pre-StageR-`Dc 2608` snapshots (`< l8589993123`) and
/// in-graph `Dc 1938` (`Resolve to pin`).
///
/// Historical snapshots predating StageR `Dc 2608` (`< l8589993123`) bootstrap
/// through this fixed frozen pin rather than unpinned `HEAD`, ensuring future
/// changes to `dc_to_wasm.sr3` or newly added `.Semantic:Relationship` verbs
/// cannot alter historical pin replay.
pub const PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID: u128 = 8_590_029_659;

fn frozen_pre_dc_2608_bootstrap_resolver()
-> Option<&'static DatasetRuleResolver> {
    static FROZEN_BOOT_RESOLVER: std::sync::OnceLock<
        Option<Arc<DatasetRuleResolver>>,
    > = std::sync::OnceLock::new();
    FROZEN_BOOT_RESOLVER
        .get_or_init(|| {
            syntax_resolver_at_most_recent(PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID)
                .ok()
        })
        .as_deref()
}

/// Encodes `msg` inside a structured `Dc 552 .. Dc 553` error record.
#[must_use]
pub fn encode_error_record_tokens(msg: &str) -> Vec<DcChar> {
    let mut out = Vec::with_capacity(msg.len().saturating_add(4));
    out.push(DC_BEGIN_ERROR_RECORD);
    for ch in msg.chars() {
        let dc = DcChar(u128::from(u32::from(ch)));
        if dc == DC_END_ERROR_RECORD || dc == DC_ESCAPE {
            out.push(DC_ESCAPE);
        }
        out.push(dc);
    }
    out.push(DC_END_ERROR_RECORD);
    out
}

/// Encodes `chars` as a typed `[string]` literal (`260 262 264 263 ... 261`).
#[must_use]
pub fn encode_dc_string_literal_tokens(chars: &[DcChar]) -> Vec<DcChar> {
    let mut out = Vec::with_capacity(chars.len().saturating_add(6));
    out.push(DC_BEGIN_LITERAL);
    out.push(DC_BEGIN_TYPE_DEF);
    out.push(DC_TYPE_STRING);
    out.push(DC_END_TYPE_DEF);
    for &ch in chars {
        if ch == DC_END_LITERAL
            || ch == DC_ESCAPE
            || ch == DC_QUOTE_FOLLOWING_DC_AS_ATOM
        {
            out.push(DC_ESCAPE);
        }
        out.push(ch);
    }
    out.push(DC_END_LITERAL);
    out
}

fn token_fills_role_in_context(
    sg: &SeedGraphIndex,
    resolver: Option<&dyn SyntaxRuleResolver>,
    tok: u128,
    role: DcRole,
) -> bool {
    resolver.is_some_and(|res| res.token_fills_role(tok, role))
        || sg.token_fills_canonical_or_equiv_role(tok, role)
}

fn resolve_relationship_verb(
    sg: &SeedGraphIndex,
    resolver: Option<&dyn SyntaxRuleResolver>,
    verb_gid: u128,
) -> Option<DcShorthand> {
    if let Some(res) = resolver
        && res.matches_script(".Semantic:Relationship", verb_gid)
    {
        return Some(DcShorthand::from_global_id(
            res.canonical_token(verb_gid),
        ));
    }
    let rel_script_id = sg
        .seed_entity_ids
        .get(&SeedEntityKey::Script(String::from(".Semantic:Relationship")))
        .copied();
    if let Some(rel_id) = rel_script_id {
        let sh_instance_of = DcShorthand::from_global_id(DC_IS_INSTANCE_OF.0);
        let eq_verb = DcShorthand::from_global_id(DC_IS_EQUAL_TO.0);
        let start = DcShorthand::from_global_id(verb_gid);
        let mut visited = HashSet::new();
        visited.insert(start);
        let mut stack = vec![start];
        let mut best: Option<u128> = None;
        while let Some(cur) = stack.pop() {
            let matches_rel = sg
                .get_direct_objects(sh_instance_of, cur)
                .contains(&DcShorthand::Long(rel_id));
            if matches_rel
                && let Ok(cid) = cur.to_global_id()
            {
                // Reason for fallback: When no equivalent relationship verb has
                // been recorded yet, the first matching candidate initializes
                // the running minimum.
                best = Some(best.map_or(cid, |prev| prev.min(cid)));
            }
            if let Some(objs) =
                sg.direct_objects_by_verb_subj.get(&(eq_verb, cur))
            {
                for &p in objs {
                    if visited.insert(p) {
                        stack.push(p);
                    }
                }
            }
            if let Some(subjs) =
                sg.direct_subjects_by_verb_obj.get(&(eq_verb, cur))
            {
                for &p in subjs {
                    if visited.insert(p) {
                        stack.push(p);
                    }
                }
            }
        }
        if let Some(canon_id) = best {
            return Some(DcShorthand::from_global_id(canon_id));
        }
    }
    // Early historical snapshots (`< PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`, e.g.
    // `l8589958834`) predate relationship Dcs queried by the frozen bootstrap
    // compiler (such as `Dc 646` context qualifiers). Fall back strictly to the
    // resolver frozen at `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`—never unpinned
    // `HEAD`—and only when `sg`'s watermark precedes that bootstrap pin, so
    // relationship verbs added in later epochs cannot leak into pinned queries.
    if sg
        .system_block_most_recent_node_id()
        .is_some_and(|wm| wm < PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID)
        && let Some(boot_res) = frozen_pre_dc_2608_bootstrap_resolver()
    {
        return boot_res
            .matches_script(".Semantic:Relationship", verb_gid)
            .then(|| {
                DcShorthand::from_global_id(boot_res.canonical_token(verb_gid))
            });
    }
    None
}

fn push_atom_dc(
    out: &mut Vec<DcChar>,
    ch: DcChar,
    sg: &SeedGraphIndex,
    resolver: Option<&dyn SyntaxRuleResolver>,
) {
    let u = ch.0;
    if token_fills_role_in_context(
        sg,
        resolver,
        u,
        DcRole::StartEncapsulationBinary,
    ) || token_fills_role_in_context(sg, resolver, u, DcRole::Escape)
        || token_fills_role_in_context(
            sg,
            resolver,
            u,
            DcRole::EvaluateValueAsAtom,
        )
        || token_fills_role_in_context(
            sg,
            resolver,
            u,
            DcRole::QuoteFollowingDcAsAtom,
        )
    {
        out.push(DC_ESCAPE);
    }
    out.push(ch);
}

fn consume_atom_dc(
    tokens: &[u128],
    pos: usize,
    sg: &SeedGraphIndex,
    resolver: Option<&dyn SyntaxRuleResolver>,
) -> Result<(u128, bool, usize)> {
    let &first = tokens
        .get(pos)
        .context("Unexpected EOF reading [atom_dc]")?;
    if token_fills_role_in_context(sg, resolver, first, DcRole::Escape) {
        let next_pos = pos.saturating_add(1);
        let &escaped = tokens
            .get(next_pos)
            .context("Dangling Dc 255 escape in [atom_dc]")?;
        return Ok((escaped, true, next_pos.saturating_add(1)));
    }
    if token_fills_role_in_context(
        sg,
        resolver,
        first,
        DcRole::QuoteFollowingDcAsAtom,
    ) {
        let next_pos = pos.saturating_add(1);
        let &second = tokens
            .get(next_pos)
            .context("Dangling Dc 2239 escape in [atom_dc]")?;
        if token_fills_role_in_context(sg, resolver, second, DcRole::Escape) {
            let p2 = pos.saturating_add(2);
            let &third = tokens
                .get(p2)
                .context("Dangling Dc 2239 255 escape in [atom_dc]")?;
            return Ok((third, true, p2.saturating_add(1)));
        }
        return Ok((second, true, next_pos.saturating_add(1)));
    }
    ensure!(
        !token_fills_role_in_context(
            sg,
            resolver,
            first,
            DcRole::StartEncapsulationBinary,
        ) && !token_fills_role_in_context(
            sg,
            resolver,
            first,
            DcRole::EvaluateValueAsAtom,
        ),
        "Unsupported non-atomic Dc l{first} in minimal [atom_dc] operand"
    );
    Ok((first, false, pos.saturating_add(1)))
}

/// Evaluates the body (`rest`, after `Dc 1939`) of a minimal System graph query
/// against `sg`, returning raw response [`DcChar`] tokens.
///
/// # Errors
/// Returns an error only on internal encoding overflow; malformed query syntax
/// is returned as a structured `Dc 552 .. Dc 553` error record.
pub fn eval_minimal_system_graph_query_tokens(
    sg: &SeedGraphIndex,
    resolver: Option<&dyn SyntaxRuleResolver>,
    rest: &[u128],
) -> Result<Vec<DcChar>> {
    // 1. Watermark query: `Dc 641 Dc 600`
    if rest.len() == 2
        && let (Some(&first), Some(&second)) = (rest.first(), rest.get(1))
        && token_fills_role_in_context(
            sg,
            resolver,
            first,
            DcRole::GlobalGraphSystemBlockMostRecentNodeId,
        )
        && token_fills_role_in_context(
            sg,
            resolver,
            second,
            DcRole::WildcardPattern,
        )
    {
        return Ok(if let Some(wm) = sg.system_block_most_recent_node_id() {
            vec![
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DcChar(wm),
            ]
        } else {
            vec![DC_OPTIONAL_ABSENT]
        });
    }

    // 2. Node definition read / reverse lookup: `Dc 617 ... Dc 618`
    if rest.len() >= 3
        && let (Some(&first), Some(&last)) = (rest.first(), rest.last())
        && token_fills_role_in_context(
            sg,
            resolver,
            first,
            DcRole::BeginGraphNodeDefinition,
        )
        && token_fills_role_in_context(
            sg,
            resolver,
            last,
            DcRole::EndGraphNodeDefinition,
        )
    {
        let body_end = rest.len().saturating_sub(1);
        let Some(&second) = rest.get(1) else {
            return Ok(encode_error_record_tokens(
                "Malformed Dc 617..Dc 618 node query",
            ));
        };
        if token_fills_role_in_context(
            sg,
            resolver,
            second,
            DcRole::WildcardPattern,
        ) {
            let Some(target_tokens) = rest.get(2..body_end) else {
                return Ok(encode_error_record_tokens(
                    "Dc 1939 reverse node lookup requires at least one token inside 617 600 ... 618",
                ));
            };
            if target_tokens.is_empty() {
                return Ok(encode_error_record_tokens(
                    "Dc 1939 reverse node lookup requires at least one token inside 617 600 ... 618",
                ));
            }
            let target_shorthands: Vec<DcShorthand> = target_tokens
                .iter()
                .map(|&u| DcShorthand::from_global_id(u))
                .collect();
            let matching_ids =
                sg.query_active_nodes_by_exact_tokens(&target_shorthands);
            let mut out =
                Vec::with_capacity(matching_ids.len().saturating_mul(2).saturating_add(2));
            out.push(DC_BEGIN_LIST);
            for (idx, &node_id) in matching_ids.iter().enumerate() {
                if idx > 0 {
                    out.push(DC_LIST_ELEMENT_SEPARATOR);
                }
                out.push(DcChar(node_id));
            }
            out.push(DC_END_LIST);
            return Ok(out);
        }

        let Ok((id_gid, _, after_id)) = consume_atom_dc(rest, 1, sg, resolver)
        else {
            return Ok(encode_error_record_tokens(
                "Invalid node ID in Dc 1939 node read",
            ));
        };
        if after_id.saturating_add(1) != body_end
            || !rest.get(after_id).is_some_and(|&tok| {
                token_fills_role_in_context(
                    sg,
                    resolver,
                    tok,
                    DcRole::WildcardPattern,
                )
            })
        {
            return Ok(encode_error_record_tokens(
                "Expected `Dc 617 <node_id> Dc 600 Dc 618` or `Dc 617 Dc 600 <tokens...> Dc 618`",
            ));
        }
        return Ok(
            if let Some(node_tokens) = sg.query_active_node_verbatim(id_gid) {
                let mut node_chars = Vec::with_capacity(node_tokens.len());
                for &sh in node_tokens {
                    let Ok(gid) = sh.to_global_id() else {
                        return Ok(encode_error_record_tokens(&format!(
                            "Invalid DcShorthand {sh} in node l{id_gid}"
                        )));
                    };
                    node_chars.push(DcChar(gid));
                }
                encode_dc_string_literal_tokens(&node_chars)
            } else {
                vec![DC_OPTIONAL_ABSENT]
            },
        );
    }

    // 3. Relationship triple query: `<rel_verb|600> <subj|600> <obj|600>`
    if rest.is_empty() {
        return Ok(encode_error_record_tokens("Empty Dc 1939 query"));
    }
    let Ok((verb_gid, verb_escaped, pos_after_verb)) =
        consume_atom_dc(rest, 0, sg, resolver)
    else {
        return Ok(encode_error_record_tokens(
            "Invalid verb operand in Dc 1939 relationship query",
        ));
    };
    let verb_filter = if !verb_escaped
        && token_fills_role_in_context(
            sg,
            resolver,
            verb_gid,
            DcRole::WildcardPattern,
        )
    {
        None
    } else if let Some(canon_sh) =
        resolve_relationship_verb(sg, resolver, verb_gid)
    {
        Some(canon_sh)
    } else {
        return Ok(encode_error_record_tokens(&format!(
            "Unsupported Dc 1939 query head {}",
            DcShorthand::from_global_id(verb_gid)
        )));
    };
    let Ok((subj_gid, subj_escaped, pos_after_subj)) =
        consume_atom_dc(rest, pos_after_verb, sg, resolver)
    else {
        return Ok(encode_error_record_tokens(
            "Invalid subject operand in Dc 1939 relationship query",
        ));
    };
    let Ok((obj_gid, obj_escaped, pos_after_obj)) =
        consume_atom_dc(rest, pos_after_subj, sg, resolver)
    else {
        return Ok(encode_error_record_tokens(
            "Invalid object operand in Dc 1939 relationship query",
        ));
    };
    if pos_after_obj != rest.len() {
        return Ok(encode_error_record_tokens(
            "Unexpected trailing tokens in Dc 1939 relationship query",
        ));
    }

    let subj_filter = if !subj_escaped
        && token_fills_role_in_context(
            sg,
            resolver,
            subj_gid,
            DcRole::WildcardPattern,
        )
    {
        None
    } else {
        Some(DcShorthand::from_global_id(subj_gid))
    };
    let obj_filter = if !obj_escaped
        && token_fills_role_in_context(
            sg,
            resolver,
            obj_gid,
            DcRole::WildcardPattern,
        )
    {
        None
    } else {
        Some(DcShorthand::from_global_id(obj_gid))
    };

    let triples = sg.query_active_relationship_triples(
        verb_filter,
        subj_filter,
        obj_filter,
    );
    let mut out =
        Vec::with_capacity(triples.len().saturating_mul(7).saturating_add(2));
    out.push(DC_BEGIN_LIST);
    for (idx, (stmt_id, v_sh, s_sh, o_sh)) in triples.into_iter().enumerate() {
        if idx > 0 {
            out.push(DC_LIST_ELEMENT_SEPARATOR);
        }
        let (Ok(v_gid), Ok(s_gid), Ok(o_gid)) = (
            v_sh.to_global_id(),
            s_sh.to_global_id(),
            o_sh.to_global_id(),
        ) else {
            return Ok(encode_error_record_tokens(
                "Invalid shorthand in matching graph statement triple",
            ));
        };
        out.push(DC_BEGIN_GRAPH_NODE_DEFINITION);
        out.push(DcChar(stmt_id));
        out.push(DcChar(v_gid));
        push_atom_dc(&mut out, DcChar(s_gid), sg, resolver);
        push_atom_dc(&mut out, DcChar(o_gid), sg, resolver);
        out.push(DC_END_GRAPH_NODE_DEFINITION);
    }
    out.push(DC_END_LIST);
    Ok(out)
}

fn encode_tokens_dctf(tokens: &[DcChar]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tokens.len().saturating_mul(4));
    for t in tokens {
        out.extend_from_slice(&crate::dctf::encode_dctf(t.0));
    }
    out
}

fn decode_dctf_u128s(bytes: &[u8]) -> Result<Vec<u128>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let tail = bytes.get(pos..).context("DcTF slice out of bounds")?;
        let (cp, used) = crate::dctf::decode_dctf_buf(tail)
            .with_context(|| format!("Invalid DcTF at byte {pos}"))?;
        out.push(cp);
        pos = pos.checked_add(used).context("DcTF offset overflow")?;
    }
    Ok(out)
}

/// Services a `Dc 1939` (or `Dc 1938`-pinned `Dc 1939`) DcTF capability request
/// against `sg`.
#[must_use]
pub fn eval_seed_graph_capability_dctf(
    sg: &SeedGraphIndex,
    req_dctf: &[u8],
) -> Vec<u8> {
    let Ok(tokens) = decode_dctf_u128s(req_dctf) else {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Malformed DcTF in host capability request",
        ));
    };
    let Some(&head) = tokens.first() else {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Empty host capability request",
        ));
    };
    let mut pinned_holder: Option<Arc<SeedGraphIndex>> = None;
    let mut query_slice: &[u128] = &tokens;
    if sg.token_fills_canonical_or_equiv_role(head, DcRole::ResolveToPin) {
        let Some(&pin_open) = tokens.get(1) else {
            return encode_tokens_dctf(&encode_error_record_tokens(
                "Missing Dc 641 pin_description in Dc 1938 request",
            ));
        };
        if !sg.token_fills_canonical_or_equiv_role(
            pin_open,
            DcRole::GlobalGraphSystemBlockMostRecentNodeId,
        ) {
            return encode_tokens_dctf(&encode_error_record_tokens(
                "Expected Dc 641 pin_description in Dc 1938 request",
            ));
        }
        let Ok((pin_id, _, next_pos)) = consume_atom_dc(&tokens, 2, sg, None)
        else {
            return encode_tokens_dctf(&encode_error_record_tokens(
                "Invalid pin node ID in Dc 1938 request",
            ));
        };
        if !(SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id) {
            return encode_tokens_dctf(&encode_error_record_tokens(
                "Dc 641 pin ID outside System block range",
            ));
        }
        if let Some(wm) = sg.system_block_most_recent_node_id()
            && pin_id > wm
        {
            return encode_tokens_dctf(&encode_error_record_tokens(
                "Dc 1938 pin exceeds active System graph snapshot",
            ));
        }
        let next_sg = if sg.is_from_asset_bundle() {
            match SeedGraphIndex::load_at_most_recent_from_asset_bundle(pin_id)
            {
                Ok(a) => a,
                Err(e) => {
                    return encode_tokens_dctf(&encode_error_record_tokens(
                        &e.to_string(),
                    ));
                }
            }
        } else {
            sg.pinned_custom_snapshot(pin_id)
        };
        pinned_holder = Some(next_sg);
        // Reason for fallback: empty slice after pin is rejected below.
        query_slice = tokens.get(next_pos..).unwrap_or(&[]);
    }
    let active_sg: &SeedGraphIndex = match pinned_holder.as_deref() {
        Some(p) => p,
        None => sg,
    };
    let Some((&q_head, q_rest)) = query_slice.split_first() else {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Empty query after Dc 1938 pin",
        ));
    };
    if !active_sg.token_fills_canonical_or_equiv_role(
        q_head,
        DcRole::MinimalSystemGraphQuery,
    ) {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Host bridge only supports Dc 1939 minimal system graph queries",
        ));
    }
    match eval_minimal_system_graph_query_tokens(active_sg, None, q_rest) {
        Ok(resp) => encode_tokens_dctf(&resp),
        Err(err) => {
            encode_tokens_dctf(&encode_error_record_tokens(&err.to_string()))
        }
    }
}

/// Runs `run` with `sg` servicing `Dc 2616` (`requestCapability`) calls from
/// transpiled StageR host-bridge routines directly on the calling thread.
///
/// Reuses `sg`'s registered `Arc` when available, or memoizes a per-thread
/// `Arc<SeedGraphIndex>` keyed by `sg.instance_id()` so repeated bundler calls
/// against a stack-owned `SeedGraphIndex` run in-thread with zero thread spawns
/// or channel context switches.
///
/// # Errors
/// Infallible wrapper returning `Ok(run())`.
pub fn with_seed_graph_capability_handler<R>(
    sg: &SeedGraphIndex,
    run: impl FnOnce() -> R,
) -> Result<R> {
    use std::cell::RefCell;

    std::thread_local! {
        static LOCAL_SG_CACHE: RefCell<Option<(u64, Arc<SeedGraphIndex>)>> =
            const { RefCell::new(None) };
    }

    let id = sg.instance_id();
    LOCAL_SG_CACHE.with(|cell| {
        if cell
            .borrow()
            .as_ref()
            .is_some_and(|(cid, _)| *cid != id)
        {
            *cell.borrow_mut() = None;
        }
    });
    let arc_sg = if let Some(upgraded) = sg.try_upgrade_arc() {
        upgraded
    } else {
        let cached = LOCAL_SG_CACHE.with(|cell| {
            cell.borrow()
                .as_ref()
                .and_then(|(cid, arc)| (*cid == id).then(|| Arc::clone(arc)))
        });
        if let Some(hit) = cached {
            hit
        } else {
            let fresh = Arc::new(sg.clone());
            SeedGraphIndex::register_arc(&fresh);
            LOCAL_SG_CACHE.with(|cell| {
                *cell.borrow_mut() = Some((id, Arc::clone(&fresh)));
            });
            fresh
        }
    };

    let cb: Rc<dyn Fn(&[u8]) -> Vec<u8>> = Rc::new(move |req: &[u8]| {
        eval_seed_graph_capability_dctf(&arc_sg, req)
    });
    Ok(stager_host_bridge::with_capability_handler(cb, run))
}

/// Decodes a `Dc 552 .. Dc 553` error record DcTF stream into a readable error
/// string (or hex/lossy fallback).
#[must_use]
pub fn format_bridge_error_dctf(err_dctf: &[u8]) -> String {
    let Ok(tokens) = decode_dctf_u128s(err_dctf) else {
        return String::from("Invalid error DcTF stream");
    };
    let mut msg = String::new();
    let mut idx = 0usize;
    let end = if tokens.last() == Some(&DC_END_ERROR_RECORD.0) {
        tokens.len().saturating_sub(1)
    } else {
        tokens.len()
    };
    if tokens.first() == Some(&DC_BEGIN_ERROR_RECORD.0) {
        idx = 1;
    }
    while let Some(&u) = tokens.get(idx) {
        if idx >= end {
            break;
        }
        if u == DC_ESCAPE.0 {
            idx = idx.saturating_add(1);
            if let Some(&esc) = tokens.get(idx)
                && idx < end
                && let Some(ch) = u32::try_from(esc).ok().and_then(char::from_u32)
            {
                msg.push(ch);
            }
        } else if let Some(ch) = u32::try_from(u).ok().and_then(char::from_u32)
        {
            msg.push(ch);
        }
        idx = idx.saturating_add(1);
    }
    if msg.is_empty() {
        String::from("StageR bundler bridge failed")
    } else {
        msg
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
        DC_BOOLEAN_TRUE, DC_IN_CONTEXT_OF, DC_IS_DETERMINISTIC, DC_WASM_NOP,
        DC_WILDCARD_PATTERN,
    };

    #[crate::ctb_test]
    fn test_pre_bootstrap_verb_fallback_is_frozen_and_blocks_post_bootstrap_verbs()
    -> Result<()> {
        let head_sg = SeedGraphIndex::shared()?;

        // 1. At HEAD, post-bootstrap `Dc 2736` (`IsDeterministic`) resolves and returns
        //    the active statement `2736 648 517` (`IsDeterministic WasmNop BooleanTrue`).
        let head_resp = eval_minimal_system_graph_query_tokens(
            head_sg,
            None,
            &[
                DC_IS_DETERMINISTIC.0,
                DC_WASM_NOP.0,
                DC_BOOLEAN_TRUE.0,
            ],
        )?;
        assert_eq!(head_resp.first(), Some(&DC_BEGIN_LIST));
        assert_eq!(head_resp.last(), Some(&DC_END_LIST));
        assert!(
            head_resp.len() >= 3,
            "Expected at least one matching IsDeterministic triple at HEAD, got {head_resp:?}"
        );

        // 2. At `PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID` (`8_590_029_659`), pre-bootstrap `Dc 646`
        //    (`InContextOf`) succeeds, while post-bootstrap `Dc 2736` (`IsDeterministic`)
        //    returns a `Dc 552..Dc 553` error record instead of leaking from HEAD!
        let boot_sg = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
            PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID,
        )?;
        let boot_ctx_resp = eval_minimal_system_graph_query_tokens(
            &boot_sg,
            None,
            &[
                DC_IN_CONTEXT_OF.0,
                DC_WILDCARD_PATTERN.0,
                DC_WILDCARD_PATTERN.0,
            ],
        )?;
        assert_eq!(boot_ctx_resp.first(), Some(&DC_BEGIN_LIST));
        let boot_post_resp = eval_minimal_system_graph_query_tokens(
            &boot_sg,
            None,
            &[
                DC_IS_DETERMINISTIC.0,
                DC_WASM_NOP.0,
                DC_BOOLEAN_TRUE.0,
            ],
        )?;
        assert_eq!(
            boot_post_resp.first(),
            Some(&DC_BEGIN_ERROR_RECORD),
            "Post-bootstrap relationship verb Dc 2736 must NOT leak into PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID queries"
        );

        // 3. At an ancient pre-`Dc 646` snapshot (`l8589958834 < PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`),
        //    pre-bootstrap `Dc 646` (`InContextOf`) still resolves via the frozen bootstrap
        //    fallback (returning an empty list `[310, 311]`), while post-bootstrap `Dc 2736`
        //    (`IsDeterministic`) is rejected!
        let ancient_sg =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                8_589_958_834,
            )?;
        let ancient_ctx_resp = eval_minimal_system_graph_query_tokens(
            &ancient_sg,
            None,
            &[
                DC_IN_CONTEXT_OF.0,
                DC_WILDCARD_PATTERN.0,
                DC_WILDCARD_PATTERN.0,
            ],
        )?;
        assert_eq!(ancient_ctx_resp, vec![DC_BEGIN_LIST, DC_END_LIST]);

        let ancient_post_resp = eval_minimal_system_graph_query_tokens(
            &ancient_sg,
            None,
            &[
                DC_IS_DETERMINISTIC.0,
                DC_WASM_NOP.0,
                DC_BOOLEAN_TRUE.0,
            ],
        )?;
        assert_eq!(
            ancient_post_resp.first(),
            Some(&DC_BEGIN_ERROR_RECORD),
            "Post-bootstrap relationship verb Dc 2736 must NOT leak into ancient pinned queries"
        );
        Ok(())
    }
}
