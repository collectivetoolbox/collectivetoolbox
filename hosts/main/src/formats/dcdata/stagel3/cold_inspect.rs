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

//! Cold-bootstrap pure-Rust fallback for `graph_tokens_use_stager` and
//! `inspect_standalone_graph_routine` used during Pass 1 of
//! `generate-wasm-substitutes` on a fresh clone before `built/graph-substitutes`
//! exists (`!HAS_GENERATED_SUBSTITUTES`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{HashSet, VecDeque};

use super::stager_runner::StandaloneGraphRoutineKind;
use crate::dc::{
    DC_BEGIN_BLOCK_COMMENT, DC_BEGIN_BLOCK_COMMENT_NEW_LINE,
    DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_IDENTIFIER, DC_BEGIN_LIST,
    DC_BEGIN_LITERAL, DC_BEGIN_NAMED_STRUCT_VALUE, DC_BEGIN_NUMBER,
    DC_BEGIN_POSITIONAL_STRUCT_VALUE, DC_BEGIN_ROUTINE, DC_BEGIN_ROUTINE_CALL,
    DC_BEGIN_ROUTINE_DECL, DC_BEGIN_SINGLE_LINE_COMMENT,
    DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE, DC_BEGIN_TYPE_DEF,
    DC_BEGIN_USE_IMPORT, DC_BOOLEAN_TRUE, DC_EM3_MODULE_PATH,
    DC_ENCLOSING_ROUTINE, DC_END_BLOCK_COMMENT, DC_END_ENCAPSULATION_BINARY,
    DC_END_FORMAT_REPRESENTATION, DC_END_IDENTIFIER, DC_END_LIST,
    DC_END_LITERAL, DC_END_ROUTINE_DECL, DC_END_SINGLE_LINE_COMMENT,
    DC_END_TYPE_DEF, DC_END_USE_IMPORT, DC_ENUM_VARIANT_VALUE, DC_ESCAPE,
    DC_NAMESPACE_DECL, DC_OPTIONAL_ABSENT, DC_PARAM_SLURPY,
    DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_ROUTINE_PARAM, DC_SELF_REFERENCE,
    DC_STAGEL_BUF_TYPE, DC_STAGEL_LIST_TYPE, DC_START_ENCAPSULATION_BINARY,
    DC_TYPE_NOMINAL, DC_TYPE_OPTION, DC_TYPE_RESULT, DC_TYPE_STRING,
    DC_TYPE_STRUCT, DC_TYPE_TUPLE, DC_TYPED_VALUE_REF, DC_USE_IMPORT_ITEM,
};
use crate::seed_graph::SeedGraphIndex;
use crate::syntax::DcRole;
use crate::{DcChar, DcShorthand, FormatId};

fn is_comment_open(tok: DcChar) -> Option<DcChar> {
    if tok == DC_BEGIN_SINGLE_LINE_COMMENT
        || tok == DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
    {
        Some(DC_END_SINGLE_LINE_COMMENT)
    } else if tok == DC_BEGIN_BLOCK_COMMENT
        || tok == DC_BEGIN_BLOCK_COMMENT_NEW_LINE
    {
        Some(DC_END_BLOCK_COMMENT)
    } else {
        None
    }
}

fn skip_escape(tokens: &[DcChar], pos: usize, limit: usize) -> usize {
    let Some(&tok) = tokens.get(pos) else {
        return limit;
    };
    let step = if tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM
        && tokens.get(pos.saturating_add(1)) == Some(&DC_ESCAPE)
    {
        3usize
    } else {
        2usize
    };
    pos.saturating_add(step).min(limit)
}

fn skip_all_comments(tokens: &[DcChar], mut pos: usize) -> usize {
    let n = tokens.len();
    while let Some(&tok) = tokens.get(pos) {
        let Some(close) = is_comment_open(tok) else {
            break;
        };
        pos = pos.saturating_add(1);
        let mut closed = false;
        while let Some(&inner) = tokens.get(pos) {
            if inner == DC_ESCAPE || inner == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
                pos = skip_escape(tokens, pos, n);
            } else {
                pos = pos.saturating_add(1);
                if inner == close {
                    closed = true;
                    break;
                }
            }
        }
        if !closed {
            return pos;
        }
    }
    pos
}

fn strip_leading_comments(tokens: &[DcChar]) -> &[DcChar] {
    let p = skip_all_comments(tokens, 0);
    // Reason for fallback: p >= tokens.len() means the entire slice was comments.
    tokens.get(p..).unwrap_or(&[])
}

fn skip_unescaped_until(
    tokens: &[DcChar],
    pos: usize,
    close: DcChar,
) -> usize {
    let n = tokens.len();
    let mut i = pos.saturating_add(1);
    while let Some(&t) = tokens.get(i) {
        if t == DC_ESCAPE || t == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            i = skip_escape(tokens, i, n);
            continue;
        }
        i = i.saturating_add(1);
        if t == close {
            return i;
        }
    }
    i
}

fn skip_balanced_frame(
    tokens: &[DcChar],
    pos: usize,
    open: DcChar,
    close: DcChar,
) -> usize {
    if open == DC_BEGIN_LITERAL || open == DC_BEGIN_IDENTIFIER {
        return skip_unescaped_until(tokens, pos, close);
    }
    let n = tokens.len();
    let mut i = pos.saturating_add(1);
    let mut depth = 1usize;
    while i < n && depth > 0 {
        let Some(&t) = tokens.get(i) else {
            break;
        };
        if t == DC_ESCAPE || t == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            i = skip_escape(tokens, i, n);
        } else if t == open {
            depth = depth.saturating_add(1);
            i = i.saturating_add(1);
        } else if t == close {
            depth = depth.saturating_sub(1);
            i = i.saturating_add(1);
        } else if t == DC_START_ENCAPSULATION_BINARY {
            i = i.saturating_add(1);
            while let Some(&b) = tokens.get(i) {
                i = i.saturating_add(1);
                if b == DC_END_ENCAPSULATION_BINARY {
                    break;
                }
            }
        } else if is_comment_open(t).is_some() {
            i = skip_all_comments(tokens, i);
        } else if t == DC_BEGIN_LITERAL {
            i = skip_unescaped_until(tokens, i, DC_END_LITERAL);
        } else if t == DC_BEGIN_IDENTIFIER {
            i = skip_unescaped_until(tokens, i, DC_END_IDENTIFIER);
        } else {
            i = i.saturating_add(1);
        }
    }
    i
}

fn read_tok_atom(tokens: &[DcChar], pos: usize) -> Option<(u128, usize)> {
    let &tok = tokens.get(pos)?;
    if tok == DC_ESCAPE {
        let &v = tokens.get(pos.saturating_add(1))?;
        return Some((v.to_u128(), pos.saturating_add(2)));
    }
    if tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
        let &nx = tokens.get(pos.saturating_add(1))?;
        if nx == DC_ESCAPE {
            let &v = tokens.get(pos.saturating_add(2))?;
            return Some((v.to_u128(), pos.saturating_add(3)));
        }
        return Some((nx.to_u128(), pos.saturating_add(2)));
    }
    Some((tok.to_u128(), pos.saturating_add(1)))
}

fn read_tok_opt_atom(tokens: &[DcChar], pos: usize) -> Option<(Option<u128>, usize)> {
    if tokens.get(pos) == Some(&DC_OPTIONAL_ABSENT) {
        return Some((None, pos.saturating_add(1)));
    }
    read_tok_atom(tokens, pos).map(|(v, nx)| (Some(v), nx))
}

fn skip_ident_or_atom(tokens: &[DcChar], pos: usize) -> Option<usize> {
    let p = skip_all_comments(tokens, pos);
    let &tok = tokens.get(p)?;
    if tok == DC_BEGIN_IDENTIFIER {
        Some(skip_unescaped_until(tokens, p, DC_END_IDENTIFIER))
    } else {
        read_tok_atom(tokens, p).map(|(_, nx)| nx)
    }
}

fn skip_type(tokens: &[DcChar], pos: usize) -> usize {
    let n = tokens.len();
    let mut i = pos;
    let mut need = 1usize;
    while i < n && need > 0 {
        i = skip_all_comments(tokens, i);
        let Some(&t) = tokens.get(i) else {
            break;
        };
        if t == DC_STAGEL_LIST_TYPE
            || t == DC_STAGEL_BUF_TYPE
            || t == DC_TYPE_OPTION
            || t == DC_TYPE_RESULT
        {
            i = i.saturating_add(1);
        } else if t == DC_BEGIN_TYPE_DEF {
            i = skip_balanced_frame(tokens, i, DC_BEGIN_TYPE_DEF, DC_END_TYPE_DEF);
            need = need.saturating_sub(1);
        } else if t == DC_TYPE_TUPLE {
            i = skip_balanced_frame(
                tokens,
                i.saturating_add(1),
                DC_BEGIN_LIST,
                DC_END_LIST,
            );
            need = need.saturating_sub(1);
        } else if t == DC_TYPE_STRUCT || t == DC_TYPE_NOMINAL {
            i = i.saturating_add(1);
            if let Some(nx) = skip_ident_or_atom(tokens, i) {
                i = nx;
            }
            need = need.saturating_sub(1);
        } else {
            i = i.saturating_add(1);
            need = need.saturating_sub(1);
        }
    }
    i
}

fn is_stager_short_id(sid: u32) -> bool {
    (2221..=2236).contains(&sid)
        || (2547..=2558).contains(&sid)
        || (2567..=2573).contains(&sid)
        || (2609..=2615).contains(&sid)
        || matches!(sid, 264 | 274 | 2238)
}

fn is_stager_format_dc(tok: DcChar, prev_was_dc6: bool) -> bool {
    Some(tok) == FormatId::U128.dc_char()
        || Some(tok) == FormatId::I128.dc_char()
        || Some(tok) == FormatId::Rational.dc_char()
        || Some(tok) == FormatId::DcMixed.dc_char()
        || (!prev_was_dc6 && Some(tok) == FormatId::Integer.dc_char())
}

fn range_has_buf_type(tokens: &[DcChar], start: usize, end: usize) -> bool {
    let mut i = start;
    let lim = end.min(tokens.len());
    while i < lim {
        let Some(&t) = tokens.get(i) else {
            break;
        };
        if t == DC_ESCAPE || t == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            i = skip_escape(tokens, i, lim);
        } else if t == DC_STAGEL_BUF_TYPE {
            return true;
        } else {
            i = i.saturating_add(1);
        }
    }
    false
}

fn tokens_have_direct_stager_construct(
    seed_graph: &SeedGraphIndex,
    tokens: &[DcChar],
) -> bool {
    let st = strip_leading_comments(tokens);
    if let Some(&first) = st.first()
        && seed_graph
            .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginStagerModule)
    {
        return true;
    }
    let n = tokens.len();
    let mut i = 0usize;
    let mut prev_was_dc6 = false;
    while i < n {
        let Some(&t) = tokens.get(i) else {
            break;
        };
        if t == DC_ESCAPE {
            i = i.saturating_add(2).min(n);
            prev_was_dc6 = false;
            continue;
        }
        if t == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            return true;
        }
        if is_comment_open(t).is_some() {
            i = skip_all_comments(tokens, i);
            prev_was_dc6 = false;
            continue;
        }
        if t == DC_START_ENCAPSULATION_BINARY {
            i = i.saturating_add(1);
            while let Some(&b) = tokens.get(i) {
                i = i.saturating_add(1);
                if b == DC_END_ENCAPSULATION_BINARY {
                    break;
                }
            }
            prev_was_dc6 = false;
            continue;
        }
        if t == DC_BEGIN_IDENTIFIER {
            i = skip_unescaped_until(tokens, i, DC_END_IDENTIFIER);
            prev_was_dc6 = false;
            continue;
        }
        if t == DC_BEGIN_LITERAL {
            i = skip_unescaped_until(tokens, i, DC_END_LITERAL);
            prev_was_dc6 = false;
            continue;
        }
        if t == DC_BEGIN_ROUTINE_DECL {
            let mut p = i.saturating_add(2);
            if let Some((_, nx)) = read_tok_opt_atom(tokens, p) {
                p = nx;
            }
            let ret_end = skip_type(tokens, p);
            if range_has_buf_type(tokens, p, ret_end) {
                return true;
            }
            // Reason for fallback: `tokens_have_direct_stager_construct` scans arbitrary raw
            // graph node token slices that may end right after `ret_end`; retaining `ret_end`
            // terminates the parameter scan cleanly at EOF.
            p = skip_ident_or_atom(tokens, ret_end).unwrap_or(ret_end);
            while p < n {
                p = skip_all_comments(tokens, p);
                let Some(&pt) = tokens.get(p) else {
                    break;
                };
                if pt == DC_PARAM_SLURPY {
                    return true;
                }
                if pt != DC_ROUTINE_PARAM {
                    break;
                }
                let p_ty_start = p.saturating_add(1);
                let p_ty_end = skip_type(tokens, p_ty_start);
                if range_has_buf_type(tokens, p_ty_start, p_ty_end) {
                    return true;
                }
                // Reason for fallback: Raw/truncated token slices ending right after a parameter
                // type lack a trailing identifier; retaining `p_ty_end` exits the loop cleanly.
                p = skip_ident_or_atom(tokens, p_ty_end).unwrap_or(p_ty_end);
            }
        }
        match DcShorthand::from_global_id(t.to_u128()) {
            DcShorthand::Short(sid) => {
                if is_stager_short_id(sid) {
                    return true;
                }
                prev_was_dc6 = t == DC_BEGIN_NUMBER;
            }
            DcShorthand::Format(_) => {
                if is_stager_format_dc(t, prev_was_dc6) {
                    return true;
                }
                prev_was_dc6 = false;
            }
            _ => {
                prev_was_dc6 = false;
            }
        }
        i = i.saturating_add(1);
    }
    false
}

fn scan_dc_refs_in_range(tokens: &[DcChar], start: usize, end: usize) -> Vec<u128> {
    let mut refs = Vec::new();
    let lim = end.min(tokens.len());
    let mut i = start;
    while i < lim {
        let Some(&t) = tokens.get(i) else {
            break;
        };
        if t == DC_ESCAPE || t == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            i = skip_escape(tokens, i, lim);
        } else if is_comment_open(t).is_some() {
            i = skip_all_comments(tokens, i).min(lim);
        } else if t == DC_START_ENCAPSULATION_BINARY {
            i = i.saturating_add(1);
            while i < lim {
                let b = tokens.get(i).copied();
                i = i.saturating_add(1);
                if b == Some(DC_END_ENCAPSULATION_BINARY) {
                    break;
                }
            }
        } else if t == DC_BEGIN_IDENTIFIER {
            i = skip_unescaped_until(tokens, i, DC_END_IDENTIFIER).min(lim);
        } else if t == DC_BEGIN_LITERAL {
            i = skip_unescaped_until(tokens, i, DC_END_LITERAL).min(lim);
        } else if t == DC_BEGIN_ROUTINE_CALL {
            i = skip_all_comments(tokens, i.saturating_add(1)).min(lim);
            if let Some(&hd) = tokens.get(i) {
                if hd == DC_BEGIN_ROUTINE {
                    i = i.saturating_add(1);
                } else if hd != DC_BEGIN_IDENTIFIER
                    && let Some((gid, nx)) = read_tok_atom(tokens, i)
                {
                    if gid != DC_ENCLOSING_ROUTINE.to_u128()
                        && gid != DC_SELF_REFERENCE.to_u128()
                    {
                        refs.push(gid);
                    }
                    i = nx.min(lim);
                }
            }
        } else if t == DC_TYPE_STRUCT
            || t == DC_TYPE_NOMINAL
            || t == DC_BEGIN_POSITIONAL_STRUCT_VALUE
            || t == DC_BEGIN_NAMED_STRUCT_VALUE
            || t == DC_ENUM_VARIANT_VALUE
            || t == DC_USE_IMPORT_ITEM
        {
            i = i.saturating_add(1);
            if i < lim
                && tokens.get(i) != Some(&DC_BEGIN_IDENTIFIER)
                && let Some((gid, nx)) = read_tok_atom(tokens, i)
            {
                refs.push(gid);
                i = nx.min(lim);
            }
        } else if t == DC_TYPED_VALUE_REF {
            i = i.saturating_add(1);
            if i < lim {
                if tokens.get(i) == Some(&DC_OPTIONAL_ABSENT) {
                    i = i.saturating_add(1);
                } else {
                    let ty_end = skip_type(tokens, i).min(lim);
                    refs.extend(scan_dc_refs_in_range(tokens, i, ty_end));
                    i = ty_end;
                }
                if i < lim
                    && tokens.get(i) != Some(&DC_BEGIN_IDENTIFIER)
                    && let Some((gid, nx)) = read_tok_atom(tokens, i)
                {
                    refs.push(gid);
                    i = nx.min(lim);
                }
            }
        } else {
            i = i.saturating_add(1);
        }
    }
    refs
}

/// Pure-Rust `SeedGraphIndex` equivalent of `bundler_entry.sr3::graphTokensUseStager`
/// used only when `!HAS_GENERATED_SUBSTITUTES`.
pub(crate) fn cold_graph_tokens_use_stager(
    seed_graph: &SeedGraphIndex,
    tokens: &[DcChar],
) -> Result<bool> {
    if tokens_have_direct_stager_construct(seed_graph, tokens) {
        return Ok(true);
    }
    let mut seen: HashSet<u128> = HashSet::new();
    let mut queue: VecDeque<u128> = VecDeque::new();
    for r0 in scan_dc_refs_in_range(tokens, 0, tokens.len()) {
        if seen.insert(r0) {
            queue.push_back(r0);
        }
    }
    while let Some(ref_gid) = queue.pop_front() {
        let ref_sh = DcShorthand::from_global_id(ref_gid);
        if let Some((_, dep_toks)) =
            seed_graph.resolve_stagel_decomposition_tokens(ref_sh)?
        {
            if tokens_have_direct_stager_construct(seed_graph, &dep_toks) {
                return Ok(true);
            }
            for sub_ref in scan_dc_refs_in_range(&dep_toks, 0, dep_toks.len()) {
                if seen.insert(sub_ref) {
                    queue.push_back(sub_ref);
                }
            }
        }
    }
    Ok(false)
}

fn slice_is_bytes_type(tokens: &[DcChar], start: usize, end: usize) -> bool {
    end.saturating_sub(start) == 2
        && tokens.get(start) == Some(&DC_STAGEL_LIST_TYPE)
        && tokens.get(start.saturating_add(1)).copied()
            == FormatId::U8.dc_char()
}

fn slice_is_dcs_type(tokens: &[DcChar], start: usize, end: usize) -> bool {
    end.saturating_sub(start) == 1 && tokens.get(start) == Some(&DC_TYPE_STRING)
}

fn classify_sig(
    tokens: &[DcChar],
    r0: usize,
    r1: usize,
    p0: usize,
    p1: usize,
    uses_sr: bool,
) -> Option<StandaloneGraphRoutineKind> {
    if slice_is_bytes_type(tokens, r0, r1) && slice_is_bytes_type(tokens, p0, p1)
    {
        return Some(if uses_sr {
            StandaloneGraphRoutineKind::StageRBytes
        } else {
            StandaloneGraphRoutineKind::StageLBytes
        });
    }
    if slice_is_dcs_type(tokens, r0, r1) && slice_is_dcs_type(tokens, p0, p1) {
        return Some(if uses_sr {
            StandaloneGraphRoutineKind::StageRDcs
        } else {
            StandaloneGraphRoutineKind::StageLDcs
        });
    }
    None
}

fn skip_module_path_at(tokens: &[DcChar], pos: usize) -> Option<usize> {
    let p = skip_all_comments(tokens, pos);
    let &tok = tokens.get(p)?;
    if tok == DC_EM3_MODULE_PATH {
        let lp = skip_all_comments(tokens, p.saturating_add(1));
        if tokens.get(lp) != Some(&DC_BEGIN_LIST) {
            return None;
        }
        return Some(skip_balanced_frame(tokens, lp, DC_BEGIN_LIST, DC_END_LIST));
    }
    if tok == DC_BEGIN_FORMAT_REPRESENTATION {
        return Some(skip_balanced_frame(
            tokens,
            p,
            DC_BEGIN_FORMAT_REPRESENTATION,
            DC_END_FORMAT_REPRESENTATION,
        ));
    }
    None
}

fn is_routine_2240_public(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
) -> Result<bool> {
    if seed_graph.is_stagel_internal_item(target_sh) {
        return Ok(false);
    }
    match target_sh {
        DcShorthand::Short(_) | DcShorthand::Format(_) => return Ok(true),
        _ => {}
    }
    if let Some((_, true)) =
        seed_graph.resolve_stagel_entity_context_id(target_sh)?
    {
        return Ok(true);
    }
    if let DcShorthand::Long(id) = target_sh
        && let Some(node) = seed_graph.get_active_node(id)
    {
        let mut raw_chars = Vec::with_capacity(node.tokens.len());
        for t in &node.tokens {
            if let Ok(g) = t.to_global_id() {
                raw_chars.push(DcChar::from_u128(g));
            }
        }
        let st = strip_leading_comments(&raw_chars);
        if st.first() == Some(&DC_BEGIN_ROUTINE) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Pure-Rust `SeedGraphIndex` equivalent of `bundler_entry.sr3::inspectStandaloneGraphRoutine`
/// used only when `!HAS_GENERATED_SUBSTITUTES`.
pub(crate) fn cold_inspect_standalone_graph_routine(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
) -> Result<Option<StandaloneGraphRoutineKind>> {
    let Ok(target_gid) = target_sh.to_global_id() else {
        return Ok(None);
    };
    let Some((_, decomp)) =
        seed_graph.resolve_stagel_decomposition_tokens(target_sh)?
    else {
        return Ok(None);
    };
    let stripped = strip_leading_comments(&decomp);
    let Some(&first) = stripped.first() else {
        return Ok(None);
    };

    if seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginRoutine)
    {
        if !is_routine_2240_public(seed_graph, target_sh)? {
            return Ok(None);
        }
        let ret_end = skip_type(stripped, 1);
        let p_pos = skip_all_comments(stripped, ret_end);
        if stripped.get(p_pos) != Some(&DC_ROUTINE_PARAM) {
            return Ok(None);
        }
        let p_ty_start = p_pos.saturating_add(1);
        let p_ty_end = skip_type(stripped, p_ty_start);
        let Some(after_pid) = skip_ident_or_atom(stripped, p_ty_end) else {
            return Ok(None);
        };
        let after_p = skip_all_comments(stripped, after_pid);
        if let Some(&nx) = stripped.get(after_p)
            && (nx == DC_ROUTINE_PARAM || nx == DC_PARAM_SLURPY)
        {
            return Ok(None);
        }
        let uses_sr = cold_graph_tokens_use_stager(seed_graph, stripped)?;
        return Ok(classify_sig(
            stripped, 1, ret_end, p_ty_start, p_ty_end, uses_sr,
        ));
    }

    let is_mod_sr = seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginStagerModule);
    let is_mod_sl = !is_mod_sr
        && seed_graph
            .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginModule);

    let decl_slice: &[DcChar] = if is_mod_sr || is_mod_sl {
        let mut pos = skip_all_comments(stripped, 1);
        if stripped.get(pos) == Some(&DC_NAMESPACE_DECL) {
            let Some(nx) = skip_module_path_at(stripped, pos.saturating_add(1))
            else {
                return Ok(None);
            };
            pos = nx;
        } else {
            pos = pos.saturating_add(1);
        }
        while pos < stripped.len() {
            pos = skip_all_comments(stripped, pos);
            if stripped.get(pos) != Some(&DC_BEGIN_USE_IMPORT) {
                break;
            }
            pos = skip_balanced_frame(
                stripped,
                pos,
                DC_BEGIN_USE_IMPORT,
                DC_END_USE_IMPORT,
            );
        }
        pos = skip_all_comments(stripped, pos);
        let end_pos = stripped.len().saturating_sub(1);
        if pos >= end_pos {
            return Ok(None);
        }
        let Some(s) = stripped.get(pos..end_pos) else {
            return Ok(None);
        };
        s
    } else {
        stripped
    };

    let dn = decl_slice.len();
    if dn < 6
        || decl_slice.first() != Some(&DC_BEGIN_ROUTINE_DECL)
        || decl_slice.get(dn.saturating_sub(1)) != Some(&DC_END_ROUTINE_DECL)
        || decl_slice.get(1) != Some(&DC_BOOLEAN_TRUE)
    {
        return Ok(None);
    }
    let Some((own_dc_opt, ret_start)) = read_tok_opt_atom(decl_slice, 2) else {
        return Ok(None);
    };
    if let Some(own_dc) = own_dc_opt
        && own_dc != target_gid
    {
        return Ok(None);
    }
    let ret_end = skip_type(decl_slice, ret_start);
    let Some(after_name) = skip_ident_or_atom(decl_slice, ret_end) else {
        return Ok(None);
    };
    let p_start = skip_all_comments(decl_slice, after_name);
    if decl_slice.get(p_start) != Some(&DC_ROUTINE_PARAM) {
        return Ok(None);
    }
    let p_ty_start = p_start.saturating_add(1);
    let p_ty_end = skip_type(decl_slice, p_ty_start);
    let Some(after_pid) = skip_ident_or_atom(decl_slice, p_ty_end) else {
        return Ok(None);
    };
    let after_p = skip_all_comments(decl_slice, after_pid);
    if let Some(&nx) = decl_slice.get(after_p)
        && (nx == DC_ROUTINE_PARAM || nx == DC_PARAM_SLURPY)
    {
        return Ok(None);
    }
    let uses_sr = if is_mod_sr {
        true
    } else {
        cold_graph_tokens_use_stager(seed_graph, decl_slice)?
    };
    Ok(classify_sig(
        decl_slice, ret_start, ret_end, p_ty_start, p_ty_end, uses_sr,
    ))
}
