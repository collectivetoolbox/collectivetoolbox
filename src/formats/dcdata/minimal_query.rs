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

//! Semantics-free raw System-block graph query handler
//! (`DirectRawQueryOfSystemBlockOfGlobalGraph`, `Dc 1961`) and host-bridge
//! dispatcher delegating `Dc 1939` (`Minimal query of system graph`) to
//! in-graph StageR 3 `std/formats/dcdata/minimal_query`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::rc::Rc;
use std::sync::Arc;

use crate::DcChar;
use crate::dc::{
    DC_BEGIN_ERROR_RECORD, DC_BEGIN_GRAPH_NODE_DEFINITION, DC_BEGIN_LIST,
    DC_BEGIN_LITERAL, DC_BEGIN_NUMBER, DC_BEGIN_PIN_DESCRIPTION,
    DC_BEGIN_TYPE_DEF, DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH,
    DC_END_ERROR_RECORD, DC_END_GRAPH_NODE_DEFINITION, DC_END_LIST,
    DC_END_LITERAL, DC_END_NUMBER, DC_END_PIN_DESCRIPTION, DC_END_TYPE_DEF,
    DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM,
    DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
    DC_LIST_ELEMENT_SEPARATOR, DC_MINIMAL_SYSTEM_GRAPH_QUERY,
    DC_MOST_RECENT_GLOBAL_GRAPH_NODE_ID, DC_OPTIONAL_ABSENT,
    DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_RESOLVE_TO_PIN, DC_TYPE_ATOM_DC,
    DC_TYPE_STRING, DC_WILDCARD_PATTERN,
};
use crate::global_graph_layout::{SYSTEM_REGION_END, SYSTEM_REGION_START};
use crate::seed_graph::SeedGraphIndex;
use crate::shorthand::DcShorthand;
use crate::stagel3::stager_host_bridge;
use crate::syntax::DcRole;

/// Maximum number of raw posting records returned in a single page.
const MAX_RAW_POSTING_PAGE_LIMIT: usize = 4096;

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

fn consume_raw_atom_dc(tokens: &[u128], pos: usize) -> Result<(u128, usize)> {
    let &first = tokens
        .get(pos)
        .context("Unexpected EOF reading raw [atom_dc]")?;
    if first == DC_ESCAPE.0 {
        let next_pos = pos.saturating_add(1);
        let &escaped = tokens
            .get(next_pos)
            .context("Dangling Dc 255 escape in raw [atom_dc]")?;
        return Ok((escaped, next_pos.saturating_add(1)));
    }
    ensure!(
        first != DC_EVALUATE_VALUE_AS_ATOM.0,
        "Unsupported non-atomic Dc l{first} in raw [atom_dc]"
    );
    Ok((first, pos.saturating_add(1)))
}

fn consume_pin_atom_dc(tokens: &[u128], pos: usize) -> Result<(u128, usize)> {
    if tokens.get(pos) == Some(&DC_QUOTE_FOLLOWING_DC_AS_ATOM.0) {
        let next_pos = pos.saturating_add(1);
        let &quoted = tokens
            .get(next_pos)
            .context("Dangling Dc 2239 atom quote in pin [atom_dc]")?;
        if quoted == DC_ESCAPE.0 {
            let esc_pos = next_pos.saturating_add(1);
            let &escaped = tokens.get(esc_pos).context(
                "Dangling Dc 255 escape after Dc 2239 in pin [atom_dc]",
            )?;
            return Ok((escaped, esc_pos.saturating_add(1)));
        }
        return Ok((quoted, next_pos.saturating_add(1)));
    }
    consume_raw_atom_dc(tokens, pos)
}

fn pin_predates_dc_1965(sg: &SeedGraphIndex, pin_id: u128) -> bool {
    sg.query_raw_nodes_containing_all_tokens_at(
        &[DcShorthand::Short(1965)],
        None,
        1,
        Some(pin_id),
    )
    .is_empty()
}

fn consume_raw_dc_1938_pin_description(
    sg: &SeedGraphIndex,
    tokens: &[u128],
    pos: usize,
) -> std::result::Result<(u128, usize), &'static str> {
    let Some(&pin_open) = tokens.get(pos) else {
        return Err("Missing [pin_description] in Dc 1938 request");
    };
    if pin_open == DC_BEGIN_PIN_DESCRIPTION.0
        || sg.token_fills_canonical_or_equiv_role(
            pin_open,
            DcRole::BeginPinDescription,
        )
    {
        let mut cur = pos.saturating_add(1);
        let mut sys_pin: Option<u128> = None;
        let mut glob_pin: Option<u128> = None;
        while let Some(&tok) = tokens.get(cur) {
            if tok == DC_END_PIN_DESCRIPTION.0
                || sg.token_fills_canonical_or_equiv_role(
                    tok,
                    DcRole::EndPinDescription,
                )
            {
                if let (Some(s), Some(g)) = (sys_pin, glob_pin)
                    && s > g
                {
                    return Err(
                        "System-block pin exceeds global-graph pin in Dc 1965..Dc 1966 pin_description",
                    );
                }
                let Some(eff_pin) = sys_pin.or(glob_pin) else {
                    return Err(
                        "Empty Dc 1965..Dc 1966 pin_description in Dc 1938 request",
                    );
                };
                return Ok((eff_pin, cur.saturating_add(1)));
            }
            if tok == DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID.0
                || sg.token_fills_canonical_or_equiv_role(
                    tok,
                    DcRole::GlobalGraphSystemBlockMostRecentNodeId,
                )
            {
                if sys_pin.is_some() {
                    return Err(
                        "Duplicate Dc 641 clause in Dc 1965..Dc 1966 pin_description",
                    );
                }
                let Ok((pin_id, next_cur)) =
                    consume_pin_atom_dc(tokens, cur.saturating_add(1))
                else {
                    return Err(
                        "Invalid Dc 641 node ID in Dc 1965..Dc 1966 pin_description",
                    );
                };
                if !(SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id)
                {
                    return Err("Dc 641 pin ID outside System block range");
                }
                if let Some(wm) = sg.system_block_most_recent_node_id()
                    && pin_id > wm
                {
                    return Err(
                        "Dc 1938 pin exceeds active System graph snapshot",
                    );
                }
                sys_pin = Some(pin_id);
                cur = next_cur;
                continue;
            }
            if tok == DC_MOST_RECENT_GLOBAL_GRAPH_NODE_ID.0
                || sg.token_fills_canonical_or_equiv_role(
                    tok,
                    DcRole::MostRecentGlobalGraphNodeId,
                )
            {
                if glob_pin.is_some() {
                    return Err(
                        "Duplicate Dc 1967 clause in Dc 1965..Dc 1966 pin_description",
                    );
                }
                let Ok((pin_id, next_cur)) =
                    consume_pin_atom_dc(tokens, cur.saturating_add(1))
                else {
                    return Err(
                        "Invalid Dc 1967 node ID in Dc 1965..Dc 1966 pin_description",
                    );
                };
                if pin_id < SYSTEM_REGION_START {
                    return Err("Dc 1967 pin ID precedes global graph region");
                }
                if pin_id > SYSTEM_REGION_END {
                    return Err(
                        "Dc 1967 global-graph pin targets blocks above System block not available in current snapshot",
                    );
                }
                if let Some(wm) = sg.system_block_most_recent_node_id()
                    && pin_id > wm
                {
                    return Err(
                        "Dc 1938 pin exceeds active System graph snapshot",
                    );
                }
                glob_pin = Some(pin_id);
                cur = next_cur;
                continue;
            }
            return Err(
                "Unrecognized pin clause in Dc 1965..Dc 1966 pin_description",
            );
        }
        return Err(
            "Unclosed Dc 1965..Dc 1966 pin_description in Dc 1938 request",
        );
    }

    if pin_open == DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID.0
        || sg.token_fills_canonical_or_equiv_role(
            pin_open,
            DcRole::GlobalGraphSystemBlockMostRecentNodeId,
        )
    {
        let Ok((pin_id, next_pos)) =
            consume_pin_atom_dc(tokens, pos.saturating_add(1))
        else {
            return Err("Invalid pin node ID in Dc 1938 request");
        };
        if !(SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&pin_id) {
            return Err("Dc 641 pin ID outside System block range");
        }
        if let Some(wm) = sg.system_block_most_recent_node_id()
            && pin_id > wm
        {
            return Err("Dc 1938 pin exceeds active System graph snapshot");
        }
        if !pin_predates_dc_1965(sg, pin_id) {
            return Err(
                "Expected Dc 1965..Dc 1966 pin_description in Dc 1938 request",
            );
        }
        return Ok((pin_id, next_pos));
    }

    Err("Expected Dc 1965..Dc 1966 pin_description in Dc 1938 request")
}

fn consume_raw_dc_page_limit(
    tokens: &[u128],
    pos: usize,
) -> Result<(usize, usize)> {
    const BASE64_ZERO_GID: u128 = 1_114_239;
    const BASE64_MAX_GID: u128 = 1_114_302;

    ensure!(
        tokens.get(pos) == Some(&DC_BEGIN_NUMBER.0),
        "Expected Dc 6 opening [number] in raw posting query"
    );
    let fmt_pos = pos.saturating_add(1);
    let &fmt_tok = tokens
        .get(fmt_pos)
        .context("Truncated [number] format token in raw posting query")?;
    ensure!(
        matches!(DcShorthand::from_global_id(fmt_tok), DcShorthand::Format(_)),
        "Expected Format Dc after Dc 6 in raw posting query"
    );
    let max_limit_u128 = u128::try_from(MAX_RAW_POSTING_PAGE_LIMIT)
        .context("MAX_RAW_POSTING_PAGE_LIMIT fits in u128")?;
    let mut cur = pos.saturating_add(2);
    let mut val: u128 = 0;
    let mut saw_digit = false;
    while let Some(&tok) = tokens.get(cur) {
        if tok == DC_END_NUMBER.0 {
            ensure!(saw_digit, "Empty base64 numeral in raw posting query");
            // Clamp in u128 before converting to usize so limits >= 2^32
            // behave identically on 32-bit (i586, powerpc) and 64-bit hosts.
            let clamped = val.min(max_limit_u128);
            let val_usize = usize::try_from(clamped)
                .context("Clamped raw posting limit overflows usize")?;
            return Ok((val_usize, cur.saturating_add(1)));
        }
        ensure!(
            (BASE64_ZERO_GID..=BASE64_MAX_GID).contains(&tok),
            "Invalid base64 digit Dc in raw posting query"
        );
        let digit = tok.saturating_sub(BASE64_ZERO_GID);
        val = val
            .checked_shl(6)
            .and_then(|v| v.checked_add(digit))
            .context("Raw posting limit overflow")?;
        saw_digit = true;
        cur = cur.saturating_add(1);
    }
    bail!("Unclosed Dc 6..Dc 7 [number] in raw posting query")
}

/// Evaluates the body (`rest`, after `Dc 1961`
/// `"Direct raw query of System block of global graph"`) against `sg`
/// (bounded by optional `max_pin`) with zero active/inactive folding,
/// zero `Dc 638` expansion, and zero relationship-verb interpretation.
///
/// # Errors
/// Returns an error only on internal encoding overflow; malformed query syntax
/// is returned as a structured `Dc 552 .. Dc 553` error record.
pub fn eval_direct_raw_system_graph_query_tokens(
    sg: &SeedGraphIndex,
    max_pin: Option<u128>,
    rest: &[u128],
) -> Result<Vec<DcChar>> {
    // 1. Raw watermark query: `Dc 641 Dc 600`
    if rest
        == [
            DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID.0,
            DC_WILDCARD_PATTERN.0,
        ]
    {
        return Ok(if let Some(wm) = sg.raw_watermark_at(max_pin) {
            vec![
                DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID,
                DcChar(wm),
            ]
        } else {
            vec![DC_OPTIONAL_ABSENT]
        });
    }

    // 2. Raw node verbatim read / exact-token reverse lookup: `Dc 617 ... Dc 618`
    if rest.len() >= 3
        && rest.first() == Some(&DC_BEGIN_GRAPH_NODE_DEFINITION.0)
        && rest.last() == Some(&DC_END_GRAPH_NODE_DEFINITION.0)
    {
        let body_end = rest.len().saturating_sub(1);
        let Some(&second) = rest.get(1) else {
            return Ok(encode_error_record_tokens(
                "Malformed Dc 617..Dc 618 raw node query",
            ));
        };
        if second == DC_WILDCARD_PATTERN.0 {
            let Some(target_tokens) = rest.get(2..body_end) else {
                return Ok(encode_error_record_tokens(
                    "Raw reverse node lookup requires >= 1 token inside 617 600 ... 618",
                ));
            };
            if target_tokens.is_empty() {
                return Ok(encode_error_record_tokens(
                    "Raw reverse node lookup requires >= 1 token inside 617 600 ... 618",
                ));
            }
            let target_shorthands: Vec<DcShorthand> = target_tokens
                .iter()
                .map(|&u| DcShorthand::from_global_id(u))
                .collect();
            let matching_ids = sg.query_raw_nodes_by_exact_tokens_at(
                &target_shorthands,
                max_pin,
            );
            let mut out = Vec::with_capacity(
                matching_ids.len().saturating_mul(2).saturating_add(2),
            );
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

        let Ok((id_gid, after_id)) = consume_raw_atom_dc(rest, 1) else {
            return Ok(encode_error_record_tokens(
                "Invalid node ID in raw node read",
            ));
        };
        if after_id.saturating_add(1) != body_end
            || rest.get(after_id) != Some(&DC_WILDCARD_PATTERN.0)
        {
            return Ok(encode_error_record_tokens(
                "Expected `Dc 617 <node_id> Dc 600 Dc 618` or `Dc 617 Dc 600 <tokens...> Dc 618`",
            ));
        }
        return Ok(
            if let Some(node_tokens) =
                sg.query_raw_node_verbatim_at(id_gid, max_pin)
            {
                let mut node_chars = Vec::with_capacity(node_tokens.len());
                for &sh in node_tokens {
                    let Ok(gid) = sh.to_global_id() else {
                        return Ok(encode_error_record_tokens(&format!(
                            "Invalid DcShorthand {sh} in raw node l{id_gid}"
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

    // 3. Cursor-paginated raw token-occurrence posting query:
    //    `(<atom:after_id> | 316) [number: limit] 310 640 [<atom:req_1> (312 <atom:req_i>)*]? 311`
    if rest.is_empty() {
        return Ok(encode_error_record_tokens("Empty raw System graph query"));
    }
    let (after_id, pos_after_cursor) =
        if rest.first() == Some(&DC_OPTIONAL_ABSENT.0) {
            (None, 1usize)
        } else {
            match consume_raw_atom_dc(rest, 0) {
                Ok((aid, nx)) => (Some(aid), nx),
                Err(_) => {
                    return Ok(encode_error_record_tokens(
                        "Invalid after-ID cursor in raw posting query",
                    ));
                }
            }
        };
    let Ok((limit, pos_after_limit)) =
        consume_raw_dc_page_limit(rest, pos_after_cursor)
    else {
        return Ok(encode_error_record_tokens(
            "Invalid [number] page limit in raw posting query",
        ));
    };
    if rest.get(pos_after_limit) != Some(&DC_BEGIN_LIST.0)
        || rest.get(pos_after_limit.saturating_add(1))
            != Some(&DC_TYPE_ATOM_DC.0)
        || rest.last() != Some(&DC_END_LIST.0)
    {
        return Ok(encode_error_record_tokens(
            "Expected `310 640 ... 311` required-token list in raw posting query",
        ));
    }
    let list_end = rest.len().saturating_sub(1);
    let mut cur = pos_after_limit.saturating_add(2);
    if cur > list_end {
        return Ok(encode_error_record_tokens(
            "Truncated required-token list in raw posting query",
        ));
    }
    let mut required_shorthands: Vec<DcShorthand> = Vec::new();
    while cur < list_end {
        let Ok((req_gid, next_cur)) = consume_raw_atom_dc(rest, cur) else {
            return Ok(encode_error_record_tokens(
                "Invalid required token atom in raw posting query",
            ));
        };
        if next_cur > list_end {
            return Ok(encode_error_record_tokens(
                "Malformed required token atom in raw posting query",
            ));
        }
        required_shorthands.push(DcShorthand::from_global_id(req_gid));
        cur = next_cur;
        if cur < list_end {
            if rest.get(cur) != Some(&DC_LIST_ELEMENT_SEPARATOR.0) {
                return Ok(encode_error_record_tokens(
                    "Expected Dc 312 between required tokens in raw posting query",
                ));
            }
            cur = cur.saturating_add(1);
            if cur >= list_end {
                return Ok(encode_error_record_tokens(
                    "Trailing Dc 312 in raw posting query",
                ));
            }
        }
    }

    let matches = sg.query_raw_nodes_containing_all_tokens_at(
        &required_shorthands,
        after_id,
        limit,
        max_pin,
    );
    let mut out =
        Vec::with_capacity(matches.len().saturating_mul(12).saturating_add(2));
    out.push(DC_BEGIN_LIST);
    for (idx, (node_id, node_tokens)) in matches.into_iter().enumerate() {
        if idx > 0 {
            out.push(DC_LIST_ELEMENT_SEPARATOR);
        }
        let mut node_chars = Vec::with_capacity(node_tokens.len());
        for &sh in node_tokens {
            let Ok(gid) = sh.to_global_id() else {
                return Ok(encode_error_record_tokens(&format!(
                    "Invalid DcShorthand {sh} in raw node l{node_id}"
                )));
            };
            node_chars.push(DcChar(gid));
        }
        out.push(DC_BEGIN_GRAPH_NODE_DEFINITION);
        out.push(DcChar(node_id));
        out.extend(encode_dc_string_literal_tokens(&node_chars));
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

/// Evaluates a raw `DirectRawQueryOfSystemBlockOfGlobalGraph` (with optional
/// leading `Dc 1938 Dc 641 <pin>`) against `sg` (upgrading to
/// `SeedGraphIndex::shared_with_history()` when `sg.is_from_asset_bundle()` and
/// `pin < head_wm`).
fn eval_raw_only_capability_dctf(
    sg: &SeedGraphIndex,
    req_dctf: &[u8],
) -> Vec<u8> {
    let Ok(tokens) = decode_dctf_u128s(req_dctf) else {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Malformed DcTF in raw host capability request",
        ));
    };
    let Some(&head) = tokens.first() else {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Empty raw host capability request",
        ));
    };
    let mut max_pin: Option<u128> = None;
    let mut query_slice: &[u128] = &tokens;
    if head == DC_RESOLVE_TO_PIN.0
        || sg.token_fills_canonical_or_equiv_role(head, DcRole::ResolveToPin)
    {
        let (pin_id, next_pos) =
            match consume_raw_dc_1938_pin_description(sg, &tokens, 1) {
                Ok(parsed) => parsed,
                Err(msg) => {
                    return encode_tokens_dctf(&encode_error_record_tokens(msg));
                }
            };
        max_pin = Some(pin_id);
        // Reason for fallback: empty slice after pin is rejected below.
        query_slice = tokens.get(next_pos..).unwrap_or(&[]);
    }
    let Some((&q_head, q_rest)) = query_slice.split_first() else {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Empty raw query after Dc 1938 pin",
        ));
    };
    if q_head != DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH.0
        && !sg.token_fills_canonical_or_equiv_role(
            q_head,
            DcRole::DirectRawQueryOfSystemBlockOfGlobalGraph,
        )
    {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Expected DirectRawQueryOfSystemBlockOfGlobalGraph capability verb",
        ));
    }
    let target_sg: &SeedGraphIndex = if sg.is_from_asset_bundle()
        && let Some(pin_id) = max_pin
        && sg
            .system_block_most_recent_node_id()
            .is_some_and(|wm| pin_id < wm)
    {
        let hist = match SeedGraphIndex::shared_with_history() {
            Ok(h) => h.as_ref(),
            Err(err) => {
                return encode_tokens_dctf(&encode_error_record_tokens(
                    &err.to_string(),
                ));
            }
        };
        if let Err(err) = hist.verify_complete_history_up_to(pin_id) {
            return encode_tokens_dctf(&encode_error_record_tokens(
                &err.to_string(),
            ));
        }
        hist
    } else {
        sg
    };
    const MAX_RAW_DC_1961_CACHE_ENTRIES: usize =
        if cfg!(target_pointer_width = "32") {
            4096
        } else {
            65_536
        };
    const MAX_RAW_DC_1961_REQ_TOKENS: usize = 512;
    const MAX_RAW_DC_1961_RESP_BYTES: usize = 2 * 1024 * 1024;
    type RawDc1961Key = (u64, Option<u128>, Vec<u128>);
    static RAW_DC_1961_DCTF_CACHE: std::sync::OnceLock<
        std::sync::RwLock<std::collections::HashMap<RawDc1961Key, Arc<[u8]>>>,
    > = std::sync::OnceLock::new();

    let cache_key = (q_rest.len() <= MAX_RAW_DC_1961_REQ_TOKENS)
        .then(|| (target_sg.instance_id(), max_pin, q_rest.to_vec()));
    if let Some(ref key) = cache_key {
        let cache = RAW_DC_1961_DCTF_CACHE.get_or_init(|| {
            std::sync::RwLock::new(std::collections::HashMap::new())
        });
        if let Ok(guard) = cache.read()
            && let Some(hit) = guard.get(key)
        {
            return hit.to_vec();
        }
    }
    let encoded =
        match eval_direct_raw_system_graph_query_tokens(target_sg, max_pin, q_rest)
        {
            Ok(resp) => encode_tokens_dctf(&resp),
            Err(err) => {
                encode_tokens_dctf(&encode_error_record_tokens(&err.to_string()))
            }
        };
    if let Some(key) = cache_key
        && encoded.len() <= MAX_RAW_DC_1961_RESP_BYTES
    {
        let cache = RAW_DC_1961_DCTF_CACHE.get_or_init(|| {
            std::sync::RwLock::new(std::collections::HashMap::new())
        });
        if let Ok(mut guard) = cache.write() {
            if guard.len() >= MAX_RAW_DC_1961_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(key, Arc::from(encoded.as_slice()));
        }
    }
    encoded
}

/// Services a `DirectRawQueryOfSystemBlockOfGlobalGraph` (`Dc 1961`) or
/// `Dc 1939` (`Minimal query of system graph`, optionally wrapped in `Dc 1938`
/// `Dc 641 <pin>`) DcTF capability request against `sg`.
///
/// All `Dc 1939` semantic folding, verb classification, `Dc 638` + `Dc 643`
/// range expansion, and historical compatibility floors execute in-graph via
/// transpiled `std/formats/dcdata/minimal_query`.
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
    let mut explicit_pin: Option<u128> = None;
    let mut query_slice: &[u128] = &tokens;
    if head == DC_RESOLVE_TO_PIN.0
        || sg.token_fills_canonical_or_equiv_role(head, DcRole::ResolveToPin)
    {
        let (pin_id, next_pos) =
            match consume_raw_dc_1938_pin_description(sg, &tokens, 1) {
                Ok(parsed) => parsed,
                Err(msg) => {
                    return encode_tokens_dctf(&encode_error_record_tokens(msg));
                }
            };
        explicit_pin = Some(pin_id);
        // Reason for fallback: empty slice after pin is rejected below.
        query_slice = tokens.get(next_pos..).unwrap_or(&[]);
    }
    let Some(&q_head) = query_slice.first() else {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Empty query after Dc 1938 pin",
        ));
    };
    if q_head == DC_DIRECT_RAW_QUERY_OF_SYSTEM_BLOCK_OF_GLOBAL_GRAPH.0
        || sg.token_fills_canonical_or_equiv_role(
            q_head,
            DcRole::DirectRawQueryOfSystemBlockOfGlobalGraph,
        )
    {
        return eval_raw_only_capability_dctf(sg, req_dctf);
    }
    if q_head != DC_MINIMAL_SYSTEM_GRAPH_QUERY.0
        && !sg.token_fills_canonical_or_equiv_role(
            q_head,
            DcRole::MinimalSystemGraphQuery,
        )
    {
        return encode_tokens_dctf(&encode_error_record_tokens(
            "Host bridge only supports Dc 1939 or Dc 1961 system graph queries",
        ));
    }

    // Determine outer backing raw graph and effective caller pin: when `sg` is
    // an already-pinned asset-bundle snapshot (`sg_wm < shared_wm`), pass
    // `Dc 1938 Dc 641 <eff_pin>` into `minimal_query.sr3` backed by `shared` so
    // in-graph historical floors can read `shared_with_history` while user
    // queries remain monotonically pinned to `eff_pin <= sg_wm`.
    let (outer_arc, eff_req_dctf): (Option<Arc<SeedGraphIndex>>, Vec<u8>) =
        if (sg.is_from_asset_bundle() || sg.is_pure_bundled_system_snapshot())
            && let Ok(shared) = SeedGraphIndex::shared()
        {
            let eff_pin = explicit_pin.or_else(|| {
                let sg_wm = sg.system_block_most_recent_node_id()?;
                let head_wm = shared.system_block_most_recent_node_id()?;
                (sg_wm < head_wm).then_some(sg_wm)
            });
            let forwarded = if let Some(pin_id) = eff_pin
                && explicit_pin.is_none()
            {
                let mut prefixed =
                    Vec::with_capacity(query_slice.len().saturating_add(5));
                prefixed.push(DC_RESOLVE_TO_PIN);
                prefixed.push(DC_BEGIN_PIN_DESCRIPTION);
                prefixed.push(DC_GLOBAL_GRAPH_SYSTEM_BLOCK_MOST_RECENT_NODE_ID);
                prefixed.push(DcChar(pin_id));
                prefixed.push(DC_END_PIN_DESCRIPTION);
                for &u in query_slice {
                    prefixed.push(DcChar(u));
                }
                encode_tokens_dctf(&prefixed)
            } else {
                req_dctf.to_vec()
            };
            (Some(Arc::clone(shared)), forwarded)
        } else {
            (None, req_dctf.to_vec())
        };

    let raw_sg_arc = if let Some(shared_arc) = outer_arc {
        shared_arc
    } else if let Some(upgraded) = sg.try_upgrade_arc() {
        upgraded
    } else {
        Arc::new(sg.clone())
    };

    const MAX_DC_1939_BRIDGE_CACHE_ENTRIES: usize = 131_072;
    const MAX_DC_1939_CACHE_REQ_BYTES: usize = 65_536;
    const MAX_DC_1939_CACHE_RESP_BYTES: usize = 262_144;
    static DC_1939_BRIDGE_CACHE: std::sync::OnceLock<
        std::sync::RwLock<std::collections::HashMap<(u64, Vec<u8>), Arc<[u8]>>>,
    > = std::sync::OnceLock::new();

    let cache_sg_id = raw_sg_arc.instance_id();
    let can_cache_req = eff_req_dctf.len() <= MAX_DC_1939_CACHE_REQ_BYTES;
    if can_cache_req {
        let cache = DC_1939_BRIDGE_CACHE.get_or_init(|| {
            std::sync::RwLock::new(std::collections::HashMap::new())
        });
        if let Ok(guard) = cache.read()
            && let Some(hit) = guard.get(&(cache_sg_id, eff_req_dctf.clone()))
        {
            return hit.to_vec();
        }
    }

    let req_for_eval = eff_req_dctf.clone();
    let raw_cb: Rc<dyn Fn(&[u8]) -> Vec<u8>> = Rc::new(move |raw_req: &[u8]| {
        eval_raw_only_capability_dctf(&raw_sg_arc, raw_req)
    });
    let resp_res = stager_host_bridge::with_capability_handler(raw_cb, move || {
        stager_host_bridge::eval_minimal_system_graph_query_dctf(&req_for_eval)
    });
    let resp_arc = match resp_res {
        Ok(r) => r,
        Err(err) => {
            return encode_tokens_dctf(&encode_error_record_tokens(&format!(
                "{err:#}"
            )));
        }
    };
    if can_cache_req && resp_arc.len() <= MAX_DC_1939_CACHE_RESP_BYTES {
        let cache = DC_1939_BRIDGE_CACHE.get_or_init(|| {
            std::sync::RwLock::new(std::collections::HashMap::new())
        });
        if let Ok(mut guard) = cache.write() {
            if guard.len() >= MAX_DC_1939_BRIDGE_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert((cache_sg_id, eff_req_dctf), Arc::clone(&resp_arc));
        }
    }
    resp_arc.to_vec()
}

/// Runs `run` with `sg` servicing `Dc 2616` (`requestCapability`) calls from
/// transpiled StageR host-bridge routines directly on the calling thread.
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

    fn eval_dc_1939_via_capability(
        sg: &SeedGraphIndex,
        query_body: &[DcChar],
    ) -> Result<Vec<DcChar>> {
        let mut req = Vec::with_capacity(query_body.len() + 1);
        req.push(DC_MINIMAL_SYSTEM_GRAPH_QUERY);
        req.extend_from_slice(query_body);
        let resp_dctf =
            eval_seed_graph_capability_dctf(sg, &encode_tokens_dctf(&req));
        Ok(decode_dctf_u128s(&resp_dctf)?
            .into_iter()
            .map(DcChar)
            .collect())
    }

    #[crate::ctb_test]
    fn test_in_graph_pre_bootstrap_verb_floor_blocks_post_bootstrap_verbs()
    -> Result<()> {
        let head_sg = SeedGraphIndex::shared()?;

        let head_resp = eval_dc_1939_via_capability(
            head_sg,
            &[DC_IS_DETERMINISTIC, DC_WASM_NOP, DC_BOOLEAN_TRUE],
        )?;
        assert_eq!(head_resp.first(), Some(&DC_BEGIN_LIST));
        assert_eq!(head_resp.last(), Some(&DC_END_LIST));
        assert!(
            head_resp.len() >= 3,
            "Expected at least one matching IsDeterministic triple at HEAD, got {head_resp:?}"
        );

        let boot_sg = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
            8_590_029_659,
        )?;
        let boot_ctx_resp = eval_dc_1939_via_capability(
            &boot_sg,
            &[DC_IN_CONTEXT_OF, DC_WILDCARD_PATTERN, DC_WILDCARD_PATTERN],
        )?;
        assert_eq!(boot_ctx_resp.first(), Some(&DC_BEGIN_LIST));
        let boot_post_resp = eval_dc_1939_via_capability(
            &boot_sg,
            &[DC_IS_DETERMINISTIC, DC_WASM_NOP, DC_BOOLEAN_TRUE],
        )?;
        assert_eq!(
            boot_post_resp.first(),
            Some(&DC_BEGIN_ERROR_RECORD),
            "Post-bootstrap relationship verb Dc 2736 must NOT leak into l8590029659 queries"
        );

        let ancient_sg =
            SeedGraphIndex::load_at_most_recent_from_asset_bundle(
                8_589_958_931,
            )?;
        let ancient_ctx_resp = eval_dc_1939_via_capability(
            &ancient_sg,
            &[DC_IN_CONTEXT_OF, DC_WILDCARD_PATTERN, DC_WILDCARD_PATTERN],
        )?;
        assert_eq!(ancient_ctx_resp, vec![DC_BEGIN_LIST, DC_END_LIST]);

        let ancient_post_resp = eval_dc_1939_via_capability(
            &ancient_sg,
            &[DC_IS_DETERMINISTIC, DC_WASM_NOP, DC_BOOLEAN_TRUE],
        )?;
        assert_eq!(
            ancient_post_resp.first(),
            Some(&DC_BEGIN_ERROR_RECORD),
            "Post-bootstrap relationship verb Dc 2736 must NOT leak into ancient pinned queries"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_in_graph_active_folding_for_each_ranges_and_dynamic_verbs()
    -> Result<()> {
        use crate::DcShorthand;
        use crate::dc::{
            DC_CANONICAL_NAME, DC_CHARACTER_SCRIPT,
            DC_DISTRIBUTE_STATEMENT_OVER_EACH, DC_ENCLOSING_DOCUMENT, DC_HAS_A,
            DC_HAS_VALUE, DC_IS_EQUAL_TO, DC_IS_INSTANCE_OF,
            DC_LIST_ELEMENT_SEPARATOR, DC_OPTIONAL_ABSENT, DC_PREFERRED,
            DC_RETRACTS, DC_SUPERSEDES, DC_THIS_ELEMENT, DC_TYPE_ATOM_DC,
            DC_VALUE_RANGE,
        };
        use crate::support::graph_ledger::LedgerNode;
        use ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START;

        let sh = |dc: DcChar| DcShorthand::from_global_id(dc.0);
        let mk = |offset: u128, tokens: Vec<DcShorthand>| LedgerNode {
            id: SYSTEM_REGION_START + offset,
            tokens,
            comment: String::new(),
            created_ns: Some(1),
        };
        let str_tokens = |s: &str| -> Vec<DcShorthand> {
            s.chars()
                .map(|ch| DcShorthand::Unicode(u32::from(ch)))
                .collect()
        };

        // 0..=3: `.Semantic:Relationship` script entity + dynamic `l<custom_verb>` + `Dc 585` alias verb
        let rel_script_id = SYSTEM_REGION_START;
        let rel_name_val_id = SYSTEM_REGION_START + 1;
        let rel_has_a_id = SYSTEM_REGION_START + 2;
        let rel_has_val_id = SYSTEM_REGION_START + 3;
        let custom_verb_id = SYSTEM_REGION_START + 4;
        let custom_verb_inst_id = SYSTEM_REGION_START + 5;
        let alias_verb_id = SYSTEM_REGION_START + 6;
        let alias_eq_id = SYSTEM_REGION_START + 7;
        let dyn_stmt_id = SYSTEM_REGION_START + 8;

        // 9..=13: Multi-step `Dc 591` chain: n9 -> n10 (via n11) -> n12 (via n13)
        let n9 = SYSTEM_REGION_START + 9;
        let n10 = SYSTEM_REGION_START + 10;
        let n11_sup = SYSTEM_REGION_START + 11;
        let n12 = SYSTEM_REGION_START + 12;
        let n13_sup = SYSTEM_REGION_START + 13;

        // 14..=16: Retracted retraction: n14 retracted by n15, n15 retracted by n16 => n14 active!
        let n14 = SYSTEM_REGION_START + 14;
        let n15_ret = SYSTEM_REGION_START + 15;
        let n16_unret = SYSTEM_REGION_START + 16;

        // 17..=20: Cascading `Dc 610` & `Dc 570` inactivation when `Dc 584` (`n17`) is retracted (`n20`)
        let n17_ha = SYSTEM_REGION_START + 17;
        let n18_hv = SYSTEM_REGION_START + 18;
        let n19_pref = SYSTEM_REGION_START + 19;
        let n20_ret_ha = SYSTEM_REGION_START + 20;

        // 21..=22: `Dc 638` with `Dc 643` range `u65..=u67` + singleton `u90`
        let cat_id = SYSTEM_REGION_START + 21;
        let fe_id = SYSTEM_REGION_START + 22;

        let nodes = vec![
            mk(
                0,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    sh(DC_CHARACTER_SCRIPT),
                ],
            ),
            mk(1, str_tokens(".Semantic:Relationship")),
            mk(
                2,
                vec![
                    sh(DC_HAS_A),
                    DcShorthand::Long(rel_script_id),
                    sh(DC_CANONICAL_NAME),
                ],
            ),
            mk(
                3,
                vec![
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(rel_has_a_id),
                    DcShorthand::Long(rel_name_val_id),
                ],
            ),
            mk(
                4,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Short(588),
                ],
            ),
            mk(
                5,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    DcShorthand::Long(custom_verb_id),
                    DcShorthand::Long(rel_script_id),
                ],
            ),
            mk(
                6,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Short(588),
                ],
            ),
            mk(
                7,
                vec![
                    sh(DC_IS_EQUAL_TO),
                    DcShorthand::Long(alias_verb_id),
                    DcShorthand::Long(custom_verb_id),
                ],
            ),
            mk(
                8,
                vec![
                    DcShorthand::Long(custom_verb_id),
                    DcShorthand::Unicode(65),
                    DcShorthand::Unicode(66),
                ],
            ),
            mk(9, vec![DcShorthand::Unicode(88)]),
            mk(10, vec![DcShorthand::Unicode(88)]),
            mk(
                11,
                vec![
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(n10),
                    DcShorthand::Long(n9),
                ],
            ),
            mk(12, vec![DcShorthand::Unicode(88)]),
            mk(
                13,
                vec![
                    sh(DC_SUPERSEDES),
                    DcShorthand::Long(n12),
                    DcShorthand::Long(n10),
                ],
            ),
            mk(
                14,
                vec![
                    sh(DC_IS_EQUAL_TO),
                    DcShorthand::Unicode(77),
                    DcShorthand::Unicode(78),
                ],
            ),
            mk(
                15,
                vec![
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(n14),
                ],
            ),
            mk(
                16,
                vec![
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(n15_ret),
                ],
            ),
            mk(
                17,
                vec![
                    sh(DC_HAS_A),
                    DcShorthand::Unicode(81),
                    sh(DC_CANONICAL_NAME),
                ],
            ),
            mk(
                18,
                vec![
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(n17_ha),
                    DcShorthand::Long(rel_name_val_id),
                ],
            ),
            mk(
                19,
                vec![
                    sh(DC_HAS_A),
                    DcShorthand::Long(n17_ha),
                    sh(DC_PREFERRED),
                ],
            ),
            mk(
                20,
                vec![
                    sh(DC_RETRACTS),
                    sh(DC_ENCLOSING_DOCUMENT),
                    DcShorthand::Long(n17_ha),
                ],
            ),
            mk(
                21,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_ENCLOSING_DOCUMENT),
                    sh(DC_CHARACTER_SCRIPT),
                ],
            ),
            mk(
                22,
                vec![
                    sh(DC_DISTRIBUTE_STATEMENT_OVER_EACH),
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_THIS_ELEMENT),
                    DcShorthand::Long(cat_id),
                    sh(DC_BEGIN_LIST),
                    sh(DC_TYPE_ATOM_DC),
                    sh(DC_VALUE_RANGE),
                    sh(DC_TYPE_ATOM_DC),
                    DcShorthand::Unicode(65),
                    DcShorthand::Unicode(67),
                    sh(DC_LIST_ELEMENT_SEPARATOR),
                    DcShorthand::Unicode(90),
                    sh(DC_END_LIST),
                ],
            ),
            mk(
                23,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_IS_EQUAL_TO),
                    DcShorthand::Long(rel_script_id),
                ],
            ),
            mk(
                24,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_HAS_A),
                    DcShorthand::Long(rel_script_id),
                ],
            ),
            mk(
                25,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_HAS_VALUE),
                    DcShorthand::Long(rel_script_id),
                ],
            ),
            mk(
                26,
                vec![
                    sh(DC_IS_INSTANCE_OF),
                    sh(DC_IS_INSTANCE_OF),
                    DcShorthand::Long(rel_script_id),
                ],
            ),
        ];
        let _ = rel_has_val_id;
        let _ = custom_verb_inst_id;
        let _ = alias_eq_id;
        let _ = n11_sup;
        let _ = n13_sup;
        let _ = n16_unret;
        let _ = n18_hv;
        let _ = n19_pref;
        let _ = n20_ret_ha;

        let sg = SeedGraphIndex::from_nodes(nodes);

        // 1. Multi-step Dc 591 chain: n9 & n10 inactive, only n12 active
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[
                    DC_BEGIN_GRAPH_NODE_DEFINITION,
                    DcChar(n9),
                    DC_WILDCARD_PATTERN,
                    DC_END_GRAPH_NODE_DEFINITION,
                ],
            )?,
            vec![DC_OPTIONAL_ABSENT]
        );
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[
                    DC_BEGIN_GRAPH_NODE_DEFINITION,
                    DcChar(n10),
                    DC_WILDCARD_PATTERN,
                    DC_END_GRAPH_NODE_DEFINITION,
                ],
            )?,
            vec![DC_OPTIONAL_ABSENT]
        );
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[
                    DC_BEGIN_GRAPH_NODE_DEFINITION,
                    DC_WILDCARD_PATTERN,
                    DcChar(88),
                    DC_END_GRAPH_NODE_DEFINITION,
                ],
            )?,
            vec![DC_BEGIN_LIST, DcChar(n12), DC_END_LIST]
        );

        // 2. Retracted retraction: n14 (`585 u77 u78`) is active!
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[DC_IS_EQUAL_TO, DcChar(77), DC_WILDCARD_PATTERN],
            )?,
            vec![
                DC_BEGIN_LIST,
                DC_BEGIN_GRAPH_NODE_DEFINITION,
                DcChar(n14),
                DC_IS_EQUAL_TO,
                DcChar(77),
                DcChar(78),
                DC_END_GRAPH_NODE_DEFINITION,
                DC_END_LIST,
            ]
        );

        // 3. Cascading Dc 610 & Dc 570 inactivation on retracted Dc 584 (`n17_ha`)
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[DC_HAS_VALUE, DcChar(n17_ha), DC_WILDCARD_PATTERN],
            )?,
            vec![DC_BEGIN_LIST, DC_END_LIST]
        );
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[DC_HAS_A, DcChar(n17_ha), DC_PREFERRED],
            )?,
            vec![DC_BEGIN_LIST, DC_END_LIST]
        );

        // 4. Dc 638 + Dc 643 range expansion (`u65..=u67` + `u90`)
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[DC_IS_INSTANCE_OF, DcChar(66), DC_WILDCARD_PATTERN],
            )?,
            vec![
                DC_BEGIN_LIST,
                DC_BEGIN_GRAPH_NODE_DEFINITION,
                DcChar(fe_id),
                DC_IS_INSTANCE_OF,
                DcChar(66),
                DcChar(cat_id),
                DC_END_GRAPH_NODE_DEFINITION,
                DC_END_LIST,
            ]
        );
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[DC_IS_INSTANCE_OF, DcChar(68), DcChar(cat_id)],
            )?,
            vec![DC_BEGIN_LIST, DC_END_LIST]
        );
        let expanded_cat = eval_dc_1939_via_capability(
            &sg,
            &[DC_IS_INSTANCE_OF, DC_WILDCARD_PATTERN, DcChar(cat_id)],
        )?;
        assert!(expanded_cat.contains(&DcChar(65)));
        assert!(expanded_cat.contains(&DcChar(66)));
        assert!(expanded_cat.contains(&DcChar(67)));
        assert!(expanded_cat.contains(&DcChar(90)));

        // 5. Dynamic System-block `.Semantic:Relationship` verb queried via `Dc 585` alias
        assert_eq!(
            eval_dc_1939_via_capability(
                &sg,
                &[DcChar(alias_verb_id), DC_WILDCARD_PATTERN, DC_WILDCARD_PATTERN],
            )?,
            vec![
                DC_BEGIN_LIST,
                DC_BEGIN_GRAPH_NODE_DEFINITION,
                DcChar(dyn_stmt_id),
                DcChar(custom_verb_id),
                DcChar(65),
                DcChar(66),
                DC_END_GRAPH_NODE_DEFINITION,
                DC_END_LIST,
            ]
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_unicode_17_general_categories_across_full_codespace_and_historical_pin()
    -> Result<()> {
        use crate::DcShorthand;
        use crate::dc::{
            DC_CHARACTER_GENERAL_CATEGORY, DC_IN_CONTEXT_OF, DC_IS_INSTANCE_OF,
            DC_PROGRAMMATIC_IDENTIFIER, DC_THIS_ELEMENT,
        };
        use std::collections::{BTreeMap, HashMap};

        let sh = |dc: DcChar| DcShorthand::from_global_id(dc.0);
        let head_sg = SeedGraphIndex::shared()?;

        // Map `l<cat_id>` -> 2-letter General Category code at HEAD.
        let mut head_cat_code_by_id: HashMap<u128, String> = HashMap::new();
        for node in head_sg.nodes() {
            if head_sg.is_node_active(node.id)
                && node.tokens
                    == [
                        sh(DC_IS_INSTANCE_OF),
                        sh(crate::dc::DC_ENCLOSING_DOCUMENT),
                        sh(DC_CHARACTER_GENERAL_CATEGORY),
                    ]
            {
                let code = head_sg
                    .get_single_property_string(
                        DcShorthand::Long(node.id),
                        sh(DC_PROGRAMMATIC_IDENTIFIER),
                    )
                    .expect("GeneralCategory entity programmatic identifier");
                head_cat_code_by_id.insert(node.id, code.to_owned());
            }
        }
        assert_eq!(head_cat_code_by_id.len(), 30);

        // Locate the `Unicode-17.0.0` (`f7` `DC_UNICODE`) version entity at HEAD.
        let u17_id = head_sg
            .nodes()
            .iter()
            .find(|n| {
                head_sg.is_node_active(n.id)
                    && n.tokens
                        == [
                            sh(DC_IS_INSTANCE_OF),
                            sh(crate::dc::DC_ENCLOSING_DOCUMENT),
                            sh(DC_UNICODE),
                        ]
                    && head_sg.get_single_property_string(
                        DcShorthand::Long(n.id),
                        sh(DC_PROGRAMMATIC_IDENTIFIER),
                    ) == Some("Unicode-17.0.0")
            })
            .map(|n| n.id)
            .expect("Active Unicode-17.0.0 entity must exist at HEAD");

        // Query `(Dc 646 InContextOf, *, l<u17_id>)` via in-graph `Dc 1939` to discover all 30 `Dc 638` statements.
        let ctx_resp = eval_dc_1939_via_capability(
            head_sg,
            &[DC_IN_CONTEXT_OF, DC_WILDCARD_PATTERN, DcChar(u17_id)],
        )?;
        assert_eq!(ctx_resp.first(), Some(&DC_BEGIN_LIST));
        assert_eq!(ctx_resp.last(), Some(&DC_END_LIST));

        let mut fe_ids = Vec::new();
        let mut idx = 1usize;
        while idx + 5 < ctx_resp.len() {
            if ctx_resp[idx] == DC_BEGIN_GRAPH_NODE_DEFINITION {
                let subj_fe = ctx_resp[idx + 3].0;
                let obj_u17 = ctx_resp[idx + 4].0;
                assert_eq!(obj_u17, u17_id);
                fe_ids.push(subj_fe);
                idx += 6;
                if ctx_resp.get(idx) == Some(&DC_LIST_ELEMENT_SEPARATOR) {
                    idx += 1;
                }
            } else {
                break;
            }
        }
        assert_eq!(fe_ids.len(), 30);

        // Exhaustively expand all 30 `Dc 638` + `Dc 643` nodes across `0..=0x10FFFF` (`1,114,112` code points)
        // and verify 100% agreement with `ctb_formats_unicode::general_category_code(cp)`.
        let mut assigned_cat: Vec<Option<&str>> = vec![None; 1_114_112];
        let mut sample_cp_by_cat: BTreeMap<String, u32> = BTreeMap::new();
        for fe_id in fe_ids {
            let fe_node = head_sg.get_node(fe_id).expect("Dc 638 node");
            let (verb, subj, obj, _list_ty, spans) =
                crate::graph_ledger::parse_for_each_statement_spans(
                    &fe_node.tokens,
                )
                .expect("Valid Dc 638 General Category node");
            assert_eq!(verb, sh(DC_IS_INSTANCE_OF));
            assert_eq!(subj, sh(DC_THIS_ELEMENT));
            let DcShorthand::Long(cat_id) = obj else {
                panic!("Expected Long GeneralCategory entity, got {obj}");
            };
            let code_str = head_cat_code_by_id
                .get(&cat_id)
                .expect("Known GeneralCategory ID")
                .as_str();
            for span in spans {
                let (s_cp, e_cp) = match span {
                    crate::ctbnbdl::ForEachTargetSpan::Single(
                        DcShorthand::Unicode(c),
                    ) => (c, c),
                    crate::ctbnbdl::ForEachTargetSpan::InclusiveRange {
                        start: DcShorthand::Unicode(s),
                        end: DcShorthand::Unicode(e),
                    } => (s, e),
                    other => panic!("Unexpected non-Unicode General Category span: {other:?}"),
                };
                sample_cp_by_cat
                    .entry(code_str.to_owned())
                    .or_insert(s_cp);
                for cp in s_cp..=e_cp {
                    let slot = &mut assigned_cat[usize::try_from(cp).unwrap()];
                    assert!(
                        slot.is_none(),
                        "Duplicate General Category assignment on U+{cp:04X}"
                    );
                    *slot = Some(code_str);
                }
            }
        }
        for (cp_idx, slot) in assigned_cat.iter().enumerate() {
            let cp = u32::try_from(cp_idx).unwrap();
            let graph_code = slot.unwrap_or_else(|| {
                panic!("Missing General Category in graph for U+{cp:04X}")
            });
            let expected_code = ctb_formats_unicode::general_category_code(cp);
            assert_eq!(
                graph_code, expected_code,
                "Unicode 17.0.0 General Category mismatch on U+{cp:04X}"
            );
        }
        assert_eq!(sample_cp_by_cat.len(), 30);

        // End-to-end `Dc 1939` `(586, u<cp>, 600)` point-query verification across all 30 General Categories
        // plus edge code points at both `HEAD` and pre-UCD historical pin `l8590029659`.
        let boot_sg = SeedGraphIndex::load_at_most_recent_from_asset_bundle(
            8_590_029_659,
        )?;
        let mut boot_cat_code_by_id: HashMap<u128, String> = HashMap::new();
        for node in boot_sg.nodes() {
            if boot_sg.is_node_active(node.id)
                && node.tokens
                    == [
                        sh(DC_IS_INSTANCE_OF),
                        sh(crate::dc::DC_ENCLOSING_DOCUMENT),
                        sh(DC_CHARACTER_GENERAL_CATEGORY),
                    ]
                && let Some(code) = boot_sg.get_single_property_string(
                    DcShorthand::Long(node.id),
                    sh(DC_PROGRAMMATIC_IDENTIFIER),
                )
            {
                boot_cat_code_by_id.insert(node.id, code.to_owned());
            }
        }

        let mut probe_cps: Vec<u32> = sample_cp_by_cat.values().copied().collect();
        probe_cps.extend([
            0x0000, 0x0041, 0x007F, 0x0378, 0x200D, 0xD800, 0xE000, 0xFFFD,
            0x1_F600, 0x10_FFFD, 0x10_FFFF,
        ]);
        probe_cps.sort_unstable();
        probe_cps.dedup();

        for cp in probe_cps {
            let expected_code = ctb_formats_unicode::general_category_code(cp);

            let head_triples = eval_dc_1939_via_capability(
                head_sg,
                &[
                    DC_IS_INSTANCE_OF,
                    DcChar(u128::from(cp)),
                    DC_WILDCARD_PATTERN,
                ],
            )?;
            let found_head = head_triples.windows(6).any(|w| {
                w[0] == DC_BEGIN_GRAPH_NODE_DEFINITION
                    && w[2] == DC_IS_INSTANCE_OF
                    && w[3] == DcChar(u128::from(cp))
                    && w[5] == DC_END_GRAPH_NODE_DEFINITION
                    && head_cat_code_by_id
                        .get(&w[4].0)
                        .is_some_and(|c| c == expected_code)
            });
            assert!(
                found_head,
                "HEAD Dc 1939 missing General Category {expected_code} for U+{cp:04X}: {head_triples:?}"
            );

            let boot_has_cat =
                boot_cat_code_by_id.values().any(|c| c == expected_code);
            let boot_triples = eval_dc_1939_via_capability(
                &boot_sg,
                &[
                    DC_IS_INSTANCE_OF,
                    DcChar(u128::from(cp)),
                    DC_WILDCARD_PATTERN,
                ],
            )?;
            for tok in &boot_triples {
                assert!(
                    !(SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&tok.0)
                        || tok.0 <= 8_590_029_659,
                    "Historical pin l8590029659 leaked post-pin System node ID l{}",
                    tok.0
                );
            }
            let found_boot = boot_triples.windows(6).any(|w| {
                w[0] == DC_BEGIN_GRAPH_NODE_DEFINITION
                    && w[2] == DC_IS_INSTANCE_OF
                    && w[3] == DcChar(u128::from(cp))
                    && w[5] == DC_END_GRAPH_NODE_DEFINITION
                    && boot_cat_code_by_id
                        .get(&w[4].0)
                        .is_some_and(|c| c == expected_code)
            });
            assert_eq!(
                found_boot, boot_has_cat,
                "Historical pre-UCD pin l8590029659 mismatch for {expected_code} (boot_has_cat={boot_has_cat}) on U+{cp:04X}: {boot_triples:?}"
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_raw_query_wide_u128_node_id_and_limit_clamp() -> Result<()> {
        let wide_node_id: u128 = (1u128 << 80) | 0x42;
        let sentinel = DcShorthand::Unicode(0x0041);
        let sg = SeedGraphIndex::from_nodes(vec![crate::graph_ledger::LedgerNode {
            id: wide_node_id,
            tokens: vec![sentinel],
            created_ns: None,
            comment: String::new(),
        }]);

        // 1. Direct read of node ID > u64::MAX
        let read_resp = eval_direct_raw_system_graph_query_tokens(
            &sg,
            None,
            &[
                DC_BEGIN_GRAPH_NODE_DEFINITION.0,
                wide_node_id,
                DC_WILDCARD_PATTERN.0,
                DC_END_GRAPH_NODE_DEFINITION.0,
            ],
        )?;
        assert_eq!(
            read_resp,
            encode_dc_string_literal_tokens(&[DcChar(u128::from(0x0041u32))])
        );

        // 2. Reverse lookup returning node ID > u64::MAX
        let rev_resp = eval_direct_raw_system_graph_query_tokens(
            &sg,
            None,
            &[
                DC_BEGIN_GRAPH_NODE_DEFINITION.0,
                DC_WILDCARD_PATTERN.0,
                u128::from(0x0041u32),
                DC_END_GRAPH_NODE_DEFINITION.0,
            ],
        )?;
        assert_eq!(
            rev_resp,
            vec![DC_BEGIN_LIST, DcChar(wide_node_id), DC_END_LIST]
        );

        // 3. Cursor-paginated posting query with limit = u64::MAX (clamped in u128 to 4096)
        let mut lim_req = vec![
            DC_OPTIONAL_ABSENT.0,
            DC_BEGIN_NUMBER.0,
            DcShorthand::Format(199).to_global_id()?,
        ];
        // 11 base64 digits of 63 = (1 << 66) - 1 > u64::MAX
        for _ in 0..11 {
            lim_req.push(1_114_302);
        }
        lim_req.extend_from_slice(&[
            DC_END_NUMBER.0,
            DC_BEGIN_LIST.0,
            DC_TYPE_ATOM_DC.0,
            u128::from(0x0041u32),
            DC_END_LIST.0,
        ]);
        let page_resp = eval_direct_raw_system_graph_query_tokens(
            &sg, None, &lim_req,
        )?;
        assert_eq!(page_resp.first(), Some(&DC_BEGIN_LIST));
        assert!(page_resp.contains(&DcChar(wide_node_id)));
        assert_eq!(page_resp.last(), Some(&DC_END_LIST));
        Ok(())
    }
}
