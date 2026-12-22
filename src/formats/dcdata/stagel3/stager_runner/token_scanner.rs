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

//! Token-Dc module header/import/symbol scanner, DAG topological sorter, and in-graph bundler bridge.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;
use crate::dc::{DC_BEGIN_KV_PAIR, DC_END_KV_PAIR, DC_LIST_ELEMENT_SEPARATOR};
use crate::stagel3::{cold_inspect, is_stager_host_bridge_forbidden};

fn skip_escape_at(tokens: &[DcChar], pos: usize) -> Result<usize> {
    let tok = *tokens.get(pos).context("Unexpected EOF at escape token")?;
    if tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
        let nx = *tokens
            .get(pos.checked_add(1).context("Escape index overflow")?)
            .context("Trailing Dc 2239 atom quote")?;
        if nx == DC_ESCAPE {
            ensure!(
                tokens
                    .get(pos.checked_add(2).context("Escape index overflow")?)
                    .is_some(),
                "Trailing Dc 2239 Dc 255 escape at index {pos}"
            );
            return pos.checked_add(3).context("Escape skip overflow");
        }
        return pos.checked_add(2).context("Escape skip overflow");
    }
    ensure!(
        tokens
            .get(pos.checked_add(1).context("Escape index overflow")?)
            .is_some(),
        "Trailing Dc 255 escape at index {pos}"
    );
    pos.checked_add(2).context("Escape skip overflow")
}

fn skip_escaped_frame(
    tokens: &[DcChar],
    start: usize,
    close_dc: DcChar,
) -> Result<usize> {
    let mut i = start.checked_add(1).context("Frame start overflow")?;
    while let Some(&tok) = tokens.get(i) {
        if tok == DC_ESCAPE || tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            i = skip_escape_at(tokens, i)?;
            continue;
        }
        i = i.checked_add(1).context("Frame cursor overflow")?;
        if tok == close_dc {
            return Ok(i);
        }
    }
    bail!("Unclosed Token-Dc frame starting at index {start}")
}

fn skip_atom_or_opt_dc(
    tokens: &[DcChar],
    pos: usize,
) -> Result<(Option<DcChar>, usize)> {
    let tok = *tokens.get(pos).context("Unexpected EOF reading atom Dc")?;
    if tok == DC_OPTIONAL_ABSENT {
        return Ok((None, pos.checked_add(1).context("Index overflow")?));
    }
    if tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
        let nx = *tokens
            .get(pos.checked_add(1).context("Index overflow")?)
            .context("Trailing Dc 2239 atom quote")?;
        if nx == DC_ESCAPE {
            let val = *tokens
                .get(pos.checked_add(2).context("Index overflow")?)
                .context("Trailing Dc 2239 Dc 255 escape")?;
            return Ok((
                Some(val),
                pos.checked_add(3).context("Index overflow")?,
            ));
        }
        return Ok((
            Some(nx),
            pos.checked_add(2).context("Index overflow")?,
        ));
    }
    if tok == DC_ESCAPE {
        let val = *tokens
            .get(pos.checked_add(1).context("Index overflow")?)
            .context("Trailing Dc 255 escape")?;
        return Ok((
            Some(val),
            pos.checked_add(2).context("Index overflow")?,
        ));
    }
    Ok((Some(tok), pos.checked_add(1).context("Index overflow")?))
}

fn skip_ident_or_atom_dc(
    tokens: &[DcChar],
    pos: usize,
) -> Result<(Option<DcChar>, usize)> {
    let tok = *tokens
        .get(pos)
        .context("Unexpected EOF reading identifier or Dc target")?;
    if tok == DC_BEGIN_IDENTIFIER {
        let end = skip_escaped_frame(tokens, pos, DC_END_IDENTIFIER)?;
        Ok((None, end))
    } else {
        skip_atom_or_opt_dc(tokens, pos)
    }
}

fn skip_token_dc_type(
    tokens: &[DcChar],
    pos: usize,
    dc_refs_out: &mut Vec<DcChar>,
) -> Result<usize> {
    let tok = *tokens.get(pos).context("Unexpected EOF in Token-Dc type")?;
    let next = pos.checked_add(1).context("Type cursor overflow")?;
    if tok == DC_STAGEL_LIST_TYPE
        || tok == DC_STAGEL_BUF_TYPE
        || tok == DC_TYPE_OPTION
        || tok == DC_TYPE_RESULT
    {
        return skip_token_dc_type(tokens, next, dc_refs_out);
    }
    if tok == DC_TYPE_STRUCT || tok == DC_TYPE_NOMINAL {
        let (dc_opt, end) = skip_ident_or_atom_dc(tokens, next)?;
        if let Some(dc) = dc_opt {
            dc_refs_out.push(dc);
        }
        return Ok(end);
    }
    if tok == DC_TYPE_TUPLE {
        let mut cur = pos.checked_add(5).context("Tuple type header overflow")?;
        let mut first = true;
        while let Some(&t) = tokens.get(cur) {
            if t == DC_END_LIST {
                return cur.checked_add(1).context("Tuple end overflow");
            }
            if !first {
                cur = cur.checked_add(1).context("Tuple separator overflow")?;
            }
            first = false;
            cur = skip_token_dc_type(tokens, cur, dc_refs_out)?;
        }
        bail!("Unclosed tuple type in Token-Dc stream");
    }
    Ok(next)
}

fn skip_filepath_frame(
    tokens: &[DcChar],
    pos: usize,
) -> Result<(Vec<String>, usize)> {
    if tokens.get(pos) == Some(&DC_EM3_MODULE_PATH) {
        let list_pos =
            pos.checked_add(1).context("Module path list pos overflow")?;
        ensure!(
            tokens.get(list_pos) == Some(&DC_BEGIN_LIST),
            "Expected DC_BEGIN_LIST after DC_EM3_MODULE_PATH at {list_pos}"
        );
        let mut depth = 0usize;
        let mut cur = list_pos;
        while let Some(&tok) = tokens.get(cur) {
            if tok == DC_BEGIN_LITERAL {
                cur = skip_escaped_frame(tokens, cur, DC_END_LITERAL)?;
                continue;
            }
            if tok == DC_BEGIN_LIST {
                depth = depth.saturating_add(1);
            } else if tok == DC_END_LIST {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    let end = cur
                        .checked_add(1)
                        .context("Module path end overflow")?;
                    let slice = tokens
                        .get(pos..end)
                        .context("Module path slice bounds error")?;
                    let segs = decode_filepath_dc_tokens(slice)?;
                    return Ok((segs, end));
                }
            }
            cur = cur.checked_add(1).context("Module path cursor overflow")?;
        }
        bail!("Unclosed EM3 Module Path list frame at {pos}");
    }

    ensure!(
        tokens.get(pos) == Some(&DC_BEGIN_FORMAT_REPRESENTATION),
        "Expected DC_EM3_MODULE_PATH (or legacy FilePath DC_BEGIN_FORMAT_REPRESENTATION) at {pos}"
    );
    let mut depth = 0usize;
    let mut cur = pos;
    while let Some(&tok) = tokens.get(cur) {
        if tok == DC_BEGIN_LITERAL {
            cur = skip_escaped_frame(tokens, cur, DC_END_LITERAL)?;
            continue;
        }
        if tok == DC_BEGIN_FORMAT_REPRESENTATION {
            depth = depth.saturating_add(1);
        } else if tok == DC_END_FORMAT_REPRESENTATION {
            depth = depth.saturating_sub(1);
            if depth == 0 {
                let end = cur.checked_add(1).context("FilePath end overflow")?;
                let slice = tokens
                    .get(pos..end)
                    .context("FilePath slice bounds error")?;
                let segs = decode_filepath_dc_tokens(slice)?;
                return Ok((segs, end));
            }
        }
        cur = cur.checked_add(1).context("FilePath cursor overflow")?;
    }
    bail!("Unclosed FilePath frame at {pos}")
}

/// Extracted header and direct `DcChar` symbol references from a single
/// `Dc 2192..2193` or `Dc 2221..2222` Token-Dc module.
#[derive(Debug, Clone)]
pub(crate) struct ScannedTokenModule {
    pub(crate) is_stager: bool,
    pub(crate) namespace: Option<Vec<String>>,
    pub(crate) uses: Vec<Vec<String>>,
    pub(crate) defined_dcs: HashSet<DcChar>,
    pub(crate) referenced_dcs: Vec<DcChar>,
    pub(crate) has_unassigned_type_decl: bool,
    pub(crate) has_unassigned_decl: bool,
    pub(crate) tokens: Vec<DcChar>,
}

/// Splits a multi-module Token-Dc stream (`(Dc 2192..2193 | Dc 2221..2222)+`)
/// into individual module slices.
pub(crate) fn split_token_dc_modules(
    tokens: &[DcChar],
) -> Result<Vec<Vec<DcChar>>> {
    let resolver = default_syntax_resolver().as_ref();
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < tokens.len() {
        while let Some(&tok) = tokens.get(pos) {
            if tok == DC_BEGIN_SINGLE_LINE_COMMENT
                || tok == DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
            {
                pos = skip_escaped_frame(tokens, pos, DC_END_SINGLE_LINE_COMMENT)?;
            } else {
                break;
            }
        }
        let Some(&open_tok) = tokens.get(pos) else {
            break;
        };
        let is_sl = resolver.token_fills_role(open_tok.0, DcRole::BeginModule);
        let is_sr =
            resolver.token_fills_role(open_tok.0, DcRole::BeginStagerModule);
        ensure!(
            is_sl || is_sr,
            "Expected StageL (Dc 2192) or StageR (Dc 2221) module opener at token {pos}, found {open_tok}"
        );
        let close_role = if is_sr {
            DcRole::EndStagerModule
        } else {
            DcRole::EndModule
        };
        let mod_start = pos;
        pos = pos.checked_add(1).context("Module start overflow")?;
        let mut found_end = None;
        while let Some(&tok) = tokens.get(pos) {
            if tok == DC_BEGIN_SINGLE_LINE_COMMENT
                || tok == DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
            {
                pos = skip_escaped_frame(tokens, pos, DC_END_SINGLE_LINE_COMMENT)?;
                continue;
            }
            if tok == DC_BEGIN_LITERAL {
                pos = skip_escaped_frame(tokens, pos, DC_END_LITERAL)?;
                continue;
            }
            if tok == DC_BEGIN_IDENTIFIER {
                pos = skip_escaped_frame(tokens, pos, DC_END_IDENTIFIER)?;
                continue;
            }
            if tok == DC_START_ENCAPSULATION_BINARY {
                pos = skip_escaped_frame(tokens, pos, DC_END_ENCAPSULATION_BINARY)?;
                continue;
            }
            if tok == DC_ESCAPE || tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
                pos = skip_escape_at(tokens, pos)?;
                continue;
            }
            if resolver.token_fills_role(tok.0, close_role) {
                let end = pos.checked_add(1).context("Module end overflow")?;
                found_end = Some(end);
                pos = end;
                break;
            }
            pos = pos.checked_add(1).context("Module scan overflow")?;
        }
        let mod_end =
            found_end.context("Unclosed StageL/StageR Token-Dc module")?;
        let slice = tokens
            .get(mod_start..mod_end)
            .context("Module slice out of bounds")?;
        out.push(slice.to_vec());
    }
    ensure!(!out.is_empty(), "Empty Token-Dc module stream");
    Ok(out)
}

fn is_direct_symbol_dc_candidate(dc: DcChar) -> bool {
    let resolver = default_syntax_resolver().as_ref();
    if is_enclosing_routine_token_dc(resolver, dc) {
        return false;
    }
    dc.to_u128() >= SYSTEM_REGION_START
}

/// Scans `ns`, `use` imports, declared `: @dc` / `pub dc/` IDs, and direct
/// `dc/<shorthand>` entity references inside a single `Dc 2192..2193` or
/// `Dc 2221..2222` module token slice.
pub(crate) fn scan_token_dc_module(
    tokens: &[DcChar],
) -> Result<ScannedTokenModule> {
    let stripped = strip_comment_frames(tokens);
    let resolver = default_syntax_resolver().as_ref();
    let first = *stripped.first().context("Empty Token-Dc module")?;
    let is_stager =
        resolver.token_fills_role(first.0, DcRole::BeginStagerModule);
    ensure!(
        is_stager || resolver.token_fills_role(first.0, DcRole::BeginModule),
        "Expected module opener Dc 2192 or Dc 2221, found {first}"
    );

    let mut pos = 1usize;
    let namespace = if stripped.get(pos) == Some(&DC_NAMESPACE_DECL) {
        let (segs, next_pos) =
            skip_filepath_frame(&stripped, pos.saturating_add(1))?;
        pos = next_pos;
        Some(segs)
    } else if stripped.get(pos) == Some(&DC_OPTIONAL_ABSENT) {
        pos = pos.saturating_add(1);
        None
    } else {
        bail!("Invalid module namespace slot in Token-Dc stream");
    };

    let mut uses = Vec::new();
    let mut referenced_dcs = Vec::new();
    while stripped.get(pos) == Some(&DC_BEGIN_USE_IMPORT) {
        let (path, mut cur) =
            skip_filepath_frame(&stripped, pos.saturating_add(1))?;
        uses.push(path);
        while let Some(&t) = stripped.get(cur) {
            if t == DC_END_USE_IMPORT {
                cur = cur.saturating_add(1);
                break;
            }
            ensure!(
                t == DC_USE_IMPORT_ITEM,
                "Expected DC_USE_IMPORT_ITEM in use import"
            );
            let (target_dc, after_target) =
                skip_ident_or_atom_dc(&stripped, cur.saturating_add(1))?;
            if let Some(dc) = target_dc {
                referenced_dcs.push(dc);
            }
            let (_, after_alias) =
                skip_ident_or_atom_dc(&stripped, after_target)?;
            cur = after_alias;
        }
        pos = cur;
    }

    let mut defined_dcs = HashSet::new();
    let mut has_unassigned_type_decl = false;
    let mut has_unassigned_decl = false;
    let end_limit = stripped.len().saturating_sub(1);
    let mut cur = pos;
    let mut block_depth = 0usize;
    let mut in_dc_named_struct = false;
    let mut in_dc_enum = false;
    while cur < end_limit {
        let tok = *stripped.get(cur).context("Cursor out of bounds")?;
        if tok == DC_BEGIN_LITERAL {
            cur = skip_escaped_frame(&stripped, cur, DC_END_LITERAL)?;
            continue;
        }
        if tok == DC_START_ENCAPSULATION_BINARY {
            cur = skip_escaped_frame(
                &stripped,
                cur,
                DC_END_ENCAPSULATION_BINARY,
            )?;
            continue;
        }
        if tok == DC_BEGIN_IDENTIFIER {
            cur = skip_escaped_frame(&stripped, cur, DC_END_IDENTIFIER)?;
            continue;
        }
        if tok == crate::dc::DC_STAGE_L_INTERNAL_ITEM {
            cur = cur.saturating_add(1);
            continue;
        }
        if block_depth == 0 {
            if tok == crate::dc::DC_END_NAMED_STRUCT_DECL {
                in_dc_named_struct = false;
                cur = cur.saturating_add(1);
                continue;
            }
            if tok == crate::dc::DC_END_ENUM_DECL {
                in_dc_enum = false;
                cur = cur.saturating_add(1);
                continue;
            }
            if tok == crate::dc::DC_ENUM_VARIANT_DECL {
                let pay_pos = cur.saturating_add(1);
                let after_ty =
                    if stripped.get(pay_pos) == Some(&DC_OPTIONAL_ABSENT) {
                        pay_pos.saturating_add(1)
                    } else {
                        skip_token_dc_type(
                            &stripped,
                            pay_pos,
                            &mut referenced_dcs,
                        )?
                    };
                if stripped.get(after_ty) == Some(&DC_BEGIN_IDENTIFIER) {
                    if in_dc_enum {
                        has_unassigned_decl = true;
                        has_unassigned_type_decl = true;
                    }
                    cur = skip_escaped_frame(
                        &stripped,
                        after_ty,
                        DC_END_IDENTIFIER,
                    )?;
                } else if stripped.get(after_ty) == Some(&DC_BEGIN_KV_PAIR) {
                    let (v_dc_opt, after_v) = skip_atom_or_opt_dc(
                        &stripped,
                        after_ty.saturating_add(1),
                    )?;
                    if let Some(vdc) = v_dc_opt {
                        defined_dcs.insert(vdc);
                    }
                    ensure!(
                        stripped.get(after_v)
                            == Some(&DC_LIST_ELEMENT_SEPARATOR),
                        "Expected Dc 312 in Dc 514 enum variant pair"
                    );
                    let after_id = skip_escaped_frame(
                        &stripped,
                        after_v.saturating_add(1),
                        DC_END_IDENTIFIER,
                    )?;
                    ensure!(
                        stripped.get(after_id) == Some(&DC_END_KV_PAIR),
                        "Expected Dc 515 closing Dc 514 enum variant pair"
                    );
                    cur = after_id.saturating_add(1);
                } else {
                    let (v_dc_opt, after_v) =
                        skip_atom_or_opt_dc(&stripped, after_ty)?;
                    if let Some(vdc) = v_dc_opt {
                        defined_dcs.insert(vdc);
                    }
                    cur = after_v;
                }
                continue;
            }
            if tok == crate::dc::DC_NAMED_STRUCT_FIELD_DECL {
                let after_ty = skip_token_dc_type(
                    &stripped,
                    cur.saturating_add(1),
                    &mut referenced_dcs,
                )?;
                if stripped.get(after_ty) == Some(&DC_BEGIN_IDENTIFIER) {
                    if in_dc_named_struct {
                        has_unassigned_decl = true;
                        has_unassigned_type_decl = true;
                    }
                    cur = skip_escaped_frame(
                        &stripped,
                        after_ty,
                        DC_END_IDENTIFIER,
                    )?;
                } else if stripped.get(after_ty) == Some(&DC_BEGIN_KV_PAIR) {
                    let (f_dc_opt, after_f) = skip_atom_or_opt_dc(
                        &stripped,
                        after_ty.saturating_add(1),
                    )?;
                    if let Some(fdc) = f_dc_opt {
                        defined_dcs.insert(fdc);
                    }
                    ensure!(
                        stripped.get(after_f)
                            == Some(&DC_LIST_ELEMENT_SEPARATOR),
                        "Expected Dc 312 in Dc 514 named struct field pair"
                    );
                    let after_id = skip_escaped_frame(
                        &stripped,
                        after_f.saturating_add(1),
                        DC_END_IDENTIFIER,
                    )?;
                    ensure!(
                        stripped.get(after_id) == Some(&DC_END_KV_PAIR),
                        "Expected Dc 515 closing Dc 514 named struct field pair"
                    );
                    cur = after_id.saturating_add(1);
                } else {
                    let (f_dc_opt, after_f) =
                        skip_atom_or_opt_dc(&stripped, after_ty)?;
                    if let Some(fdc) = f_dc_opt {
                        defined_dcs.insert(fdc);
                    }
                    cur = after_f;
                }
                continue;
            }
            if tok == DC_BEGIN_ROUTINE_DECL
                || tok == DC_BEGIN_POSITIONAL_STRUCT_DECL
                || tok == DC_BEGIN_NAMED_STRUCT_DECL
                || tok == DC_BEGIN_ENUM_DECL
            {
                let (dc_opt, next_p) =
                    skip_atom_or_opt_dc(&stripped, cur.saturating_add(2))?;
                if let Some(dc) = dc_opt {
                    defined_dcs.insert(dc);
                    if tok == DC_BEGIN_NAMED_STRUCT_DECL {
                        in_dc_named_struct = true;
                    } else if tok == DC_BEGIN_ENUM_DECL {
                        in_dc_enum = true;
                    }
                } else {
                    has_unassigned_decl = true;
                    if tok != DC_BEGIN_ROUTINE_DECL {
                        has_unassigned_type_decl = true;
                    }
                    if tok == DC_BEGIN_NAMED_STRUCT_DECL {
                        in_dc_named_struct = false;
                    } else if tok == DC_BEGIN_ENUM_DECL {
                        in_dc_enum = false;
                    }
                }
                if tok == DC_BEGIN_ROUTINE_DECL {
                    block_depth = block_depth.saturating_add(1);
                }
                cur = next_p;
                continue;
            }
            if tok == DC_DECLARE_BRAND_TYPE {
                let (dc_opt, next_p) =
                    skip_atom_or_opt_dc(&stripped, cur.saturating_add(3))?;
                if let Some(dc) = dc_opt {
                    defined_dcs.insert(dc);
                } else {
                    has_unassigned_decl = true;
                    has_unassigned_type_decl = true;
                }
                let after_ty =
                    skip_token_dc_type(&stripped, next_p, &mut referenced_dcs)?;
                let (_, after_id) = skip_ident_or_atom_dc(&stripped, after_ty)?;
                cur = after_id;
                continue;
            }
            if tok == DC_DECLARE_PUB || tok == DC_DECLARE_CONST {
                let (dc_opt, next_p) =
                    skip_atom_or_opt_dc(&stripped, cur.saturating_add(1))?;
                if let Some(dc) = dc_opt {
                    defined_dcs.insert(dc);
                } else {
                    has_unassigned_decl = true;
                }
                let after_ty =
                    skip_token_dc_type(&stripped, next_p, &mut referenced_dcs)?;
                let (_, after_id) = skip_ident_or_atom_dc(&stripped, after_ty)?;
                cur = after_id;
                continue;
            }
        } else if tok == DC_BEGIN_ROUTINE_DECL {
            block_depth = block_depth.saturating_add(1);
        } else if tok == DC_END_ROUTINE_DECL {
            block_depth = block_depth.saturating_sub(1);
        }

        if tok == DC_TYPE_STRUCT || tok == DC_TYPE_NOMINAL {
            let (dc_opt, next_p) =
                skip_ident_or_atom_dc(&stripped, cur.saturating_add(1))?;
            if let Some(dc) = dc_opt {
                referenced_dcs.push(dc);
            }
            cur = next_p;
            continue;
        }
        if tok == DC_BEGIN_ROUTINE_CALL
            || tok == crate::dc::DC_TYPED_VALUE_REF
            || tok == crate::dc::DC_BEGIN_POSITIONAL_STRUCT_VALUE
            || tok == crate::dc::DC_BEGIN_NAMED_STRUCT_VALUE
            || tok == crate::dc::DC_ENUM_VARIANT_VALUE
        {
            let mut next_p = cur.saturating_add(1);
            if tok == crate::dc::DC_TYPED_VALUE_REF {
                if stripped.get(next_p) == Some(&DC_OPTIONAL_ABSENT) {
                    next_p = next_p.saturating_add(1);
                } else {
                    next_p = skip_token_dc_type(
                        &stripped,
                        next_p,
                        &mut referenced_dcs,
                    )?;
                }
            }
            if stripped.get(next_p) != Some(&DC_BEGIN_ROUTINE) {
                let (dc_opt, mut after_t) =
                    skip_ident_or_atom_dc(&stripped, next_p)?;
                if let Some(dc) = dc_opt
                    && !is_enclosing_routine_token_dc(resolver, dc)
                {
                    referenced_dcs.push(dc);
                }
                if tok == crate::dc::DC_ENUM_VARIANT_VALUE {
                    let (v_dc_opt, after_v) =
                        skip_ident_or_atom_dc(&stripped, after_t)?;
                    if let Some(vdc) = v_dc_opt {
                        referenced_dcs.push(vdc);
                    }
                    after_t = after_v;
                }
                cur = after_t;
                continue;
            }
        }
        if tok == crate::dc::DC_ERROR_TAG_VALUE
            || tok == crate::dc::DC_MATCH_CASE_ARM
        {
            let (tag_dc_opt, after_tag) =
                skip_ident_or_atom_dc(&stripped, cur.saturating_add(1))?;
            if let Some(tdc) = tag_dc_opt
                && is_direct_symbol_dc_candidate(tdc)
            {
                referenced_dcs.push(tdc);
            }
            cur = after_tag;
            continue;
        }
        if tok == crate::dc::DC_NAMED_STRUCT_FIELD_INIT {
            let (f_dc_opt, after_f) =
                skip_ident_or_atom_dc(&stripped, cur.saturating_add(1))?;
            if let Some(fdc) = f_dc_opt {
                referenced_dcs.push(fdc);
            }
            cur = after_f;
            continue;
        }
        if tok == DC_ESCAPE || tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            let (_, after_esc) = skip_atom_or_opt_dc(&stripped, cur)?;
            cur = after_esc;
            continue;
        }
        if is_direct_symbol_dc_candidate(tok) {
            referenced_dcs.push(tok);
        }
        cur = cur.saturating_add(1);
    }

    Ok(ScannedTokenModule {
        is_stager,
        namespace,
        uses,
        defined_dcs,
        referenced_dcs,
        has_unassigned_type_decl,
        has_unassigned_decl,
        tokens: tokens.to_vec(),
    })
}

pub(crate) fn topo_sort_dag(
    labels: &[String],
    deps: &[Vec<usize>],
) -> Result<Vec<usize>> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Mark {
        Unvisited,
        Visiting,
        Visited,
    }
    fn visit(
        n: usize,
        labels: &[String],
        deps: &[Vec<usize>],
        marks: &mut [Mark],
        stack: &mut Vec<usize>,
        out: &mut Vec<usize>,
    ) -> Result<()> {
        match *marks.get(n).context("Topo index")? {
            Mark::Visited => return Ok(()),
            Mark::Visiting => {
                let mut names: Vec<String> = stack
                    .iter()
                    .filter_map(|&i| labels.get(i).cloned())
                    .collect();
                if let Some(l) = labels.get(n) {
                    names.push(l.clone());
                }
                bail!(
                    "Cyclic StageL/StageR dependency cycle detected: {}",
                    names.join(" -> ")
                );
            }
            Mark::Unvisited => {}
        }
        *marks.get_mut(n).context("Topo mark")? = Mark::Visiting;
        stack.push(n);
        for &d in deps.get(n).context("Topo deps")? {
            visit(d, labels, deps, marks, stack, out)?;
        }
        stack.pop();
        *marks.get_mut(n).context("Topo mark")? = Mark::Visited;
        out.push(n);
        Ok(())
    }
    let mut marks = vec![Mark::Unvisited; labels.len()];
    let mut stack = Vec::new();
    let mut out = Vec::with_capacity(labels.len());
    for i in 0..labels.len() {
        if marks.get(i) == Some(&Mark::Unvisited) {
            visit(i, labels, deps, &mut marks, &mut stack, &mut out)?;
        }
    }
    Ok(out)
}

/// Checks via in-graph `bundler_entry.sr3` whether `tokens` directly or
/// transitively uses StageR-only constructs in `seed_graph`.
pub(crate) fn graph_tokens_use_stager(
    seed_graph: &SeedGraphIndex,
    tokens: &[DcChar],
) -> Result<bool> {
    if !stager_host_bridge::HAS_GENERATED_SUBSTITUTES
        && !is_stager_host_bridge_forbidden()
    {
        return cold_inspect::cold_graph_tokens_use_stager(
            seed_graph, tokens,
        );
    }
    let dctf = encode_tokens_to_dctf(tokens);
    let (ok, uses_sr, err_dctf) =
        with_seed_graph_capability_handler(seed_graph, move || {
            stager_host_bridge::graph_tokens_use_stager(&dctf)
        })?;
    ensure!(ok, "{}", format_bridge_error_dctf(&err_dctf));
    Ok(uses_sr)
}

/// Inspects `target_sh` in `seed_graph` via in-graph `bundler_entry.sr3`.
pub(crate) fn inspect_standalone_graph_routine(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
) -> Result<Option<StandaloneGraphRoutineKind>> {
    if !stager_host_bridge::HAS_GENERATED_SUBSTITUTES
        && !is_stager_host_bridge_forbidden()
    {
        return cold_inspect::cold_inspect_standalone_graph_routine(
            seed_graph, target_sh,
        );
    }
    let Ok(gid) = target_sh.to_global_id() else {
        return Ok(None);
    };
    let dctf = crate::dctf::encode_dctf(gid).to_vec();
    let (ok, kind_tag, err_dctf) =
        with_seed_graph_capability_handler(seed_graph, move || {
            stager_host_bridge::inspect_graph_routine(&dctf)
        })?;
    ensure!(ok, "{}", format_bridge_error_dctf(&err_dctf));
    Ok(match kind_tag {
        1 => Some(StandaloneGraphRoutineKind::StageLBytes),
        2 => Some(StandaloneGraphRoutineKind::StageRBytes),
        3 => Some(StandaloneGraphRoutineKind::StageLDcs),
        4 => Some(StandaloneGraphRoutineKind::StageRDcs),
        _ => None,
    })
}

/// Assembled dependency + caller Token-Dc modules resolved against a
/// [`SeedGraphIndex`] via in-graph `std/formats/dcstring/bundler`.
pub(crate) struct AssembledTokenWorkspace {
    /// Ordered `(is_caller, stage_rank_opt, is_stager, ns_opt, tokens)` list.
    pub(crate) ordered_modules:
        Vec<(bool, Option<u8>, bool, Option<String>, Vec<DcChar>)>,
}

pub(super) fn order_caller_modules_locally(
    caller_modules: &[(Option<u8>, bool, Vec<DcChar>)],
) -> Result<Vec<(Option<u8>, bool, ScannedTokenModule)>> {
    if caller_modules.len() <= 1 {
        let mut single = Vec::with_capacity(caller_modules.len());
        for (rank, forbid, toks) in caller_modules {
            single.push((*rank, *forbid, scan_token_dc_module(toks)?));
        }
        return Ok(single);
    }
    let mut scanned = Vec::with_capacity(caller_modules.len());
    let mut dc_owner: HashMap<DcChar, usize> = HashMap::new();
    let mut ns_strata: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, (rank, forbid, toks)) in caller_modules.iter().enumerate() {
        let sc = scan_token_dc_module(toks)?;
        for &dc in &sc.defined_dcs {
            dc_owner.insert(dc, idx);
        }
        if let Some(ref ns) = sc.namespace {
            ns_strata.entry(ns.join("/")).or_default().push(idx);
        }
        scanned.push((*rank, *forbid, sc));
    }
    for strata in ns_strata.values_mut() {
        strata.sort_by_key(|&i| {
            if let Some((rank, _, sc)) = scanned.get(i) {
                // Reason for fallback: unranked caller strata sort after explicitly ranked bootstrap strata.
                let r = rank.unwrap_or(255);
                (r, u8::from(sc.is_stager), i)
            } else {
                (255, 1, i)
            }
        });
    }
    let mut labels = Vec::with_capacity(scanned.len());
    let mut deps = Vec::with_capacity(scanned.len());
    for (idx, (caller_rank, _, sc)) in scanned.iter().enumerate() {
        let ns_opt = sc.namespace.as_ref().map(|s| s.join("/"));
        // Reason for fallback: anonymous caller modules use synthetic label in cycle errors.
        labels.push(
            ns_opt
                .clone()
                .unwrap_or_else(|| format!("<caller_{idx}>")),
        );
        let mut d = Vec::new();
        if let Some(ref ns_k) = ns_opt
            && let Some(strata) = ns_strata.get(ns_k)
            && let Some(pos) = strata.iter().position(|&s| s == idx)
            && pos > 0
            && let Some(&prev) = strata.get(pos.saturating_sub(1))
        {
            d.push(prev);
        }
        for u in &sc.uses {
            let u_key = u.join("/");
            if let Some(cand) = ns_strata.get(&u_key) {
                let self_pos = if ns_opt.as_deref() == Some(u_key.as_str()) {
                    cand.iter().position(|&s| s == idx)
                } else {
                    None
                };
                let has_sl3 = cand
                    .iter()
                    .any(|&ci| scanned.get(ci).is_some_and(|n| !n.2.is_stager));
                for (pos, &dep_i) in cand.iter().enumerate() {
                    if let Some(sp) = self_pos
                        && pos >= sp
                    {
                        continue;
                    }
                    let dep_node =
                        scanned.get(dep_i).context("Caller dep index")?;
                    if let (Some(dr), Some(cr)) = (dep_node.0, *caller_rank)
                        && dr > cr
                    {
                        continue;
                    }
                    if !sc.is_stager && has_sl3 && dep_node.2.is_stager {
                        continue;
                    }
                    if dep_i != idx && !d.contains(&dep_i) {
                        d.push(dep_i);
                    }
                }
            }
        }
        for &r_dc in &sc.referenced_dcs {
            if let Some(&owner_i) = dc_owner.get(&r_dc)
                && owner_i != idx
                && !d.contains(&owner_i)
            {
                d.push(owner_i);
            }
        }
        deps.push(d);
    }
    let order = topo_sort_dag(&labels, &deps)?;
    let mut out = Vec::with_capacity(order.len());
    for i in order {
        let item = scanned.get(i).context("Ordered caller index")?.clone();
        out.push(item);
    }
    Ok(out)
}

pub(super) fn assemble_via_in_graph_bundler(
    caller_modules: &[(Option<u8>, bool, Vec<DcChar>)],
    seed_graph: &SeedGraphIndex,
) -> Result<(AssembledTokenWorkspace, Vec<bool>)> {
    let ordered_callers = order_caller_modules_locally(caller_modules)?;
    let allow_stager = ordered_callers.iter().any(|(_, _, sc)| sc.is_stager);
    let mut caller_stream = Vec::new();
    let mut ordered_forbids = Vec::with_capacity(ordered_callers.len());
    let mut ordered_ranks = Vec::with_capacity(ordered_callers.len());
    for (rank, forbid, sc) in &ordered_callers {
        caller_stream.extend_from_slice(&sc.tokens);
        ordered_forbids.push(*forbid);
        ordered_ranks.push(*rank);
    }
    let caller_dctf = encode_tokens_to_dctf(&caller_stream);
    let (ok, bundled_dctf, err_dctf) =
        with_seed_graph_capability_handler(seed_graph, move || {
            stager_host_bridge::bundle_dc_module_deps(&caller_dctf, allow_stager)
        })?;
    if !ok {
        bail!("{}", format_bridge_error_dctf(&err_dctf));
    }
    let bundled_toks = decode_dctf_to_tokens(&bundled_dctf)?;
    let all_slices = split_token_dc_modules(&bundled_toks)?;
    ensure!(
        all_slices.len() >= ordered_callers.len(),
        "Bundler returned fewer modules ({}) than caller stream ({})",
        all_slices.len(),
        ordered_callers.len()
    );
    let dep_count = all_slices.len().saturating_sub(ordered_callers.len());
    let mut ordered_modules = Vec::with_capacity(all_slices.len());
    for (idx, sl) in all_slices.into_iter().enumerate() {
        let sc = scan_token_dc_module(&sl)?;
        let ns_opt = sc.namespace.as_ref().map(|s| s.join("/"));
        let is_caller = idx >= dep_count;
        let rank = if is_caller {
            ordered_ranks
                .get(idx.saturating_sub(dep_count))
                .copied()
                .flatten()
        } else {
            None
        };
        ordered_modules.push((is_caller, rank, sc.is_stager, ns_opt, sl));
    }
    Ok((AssembledTokenWorkspace { ordered_modules }, ordered_forbids))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum SourceDialect {
    StageL3,
    StageR3,
}

#[must_use]
pub(crate) fn dialect_for_path(
    source_path: Option<&str>,
    default_is_stager: bool,
) -> SourceDialect {
    if is_stager_path(source_path, default_is_stager) {
        SourceDialect::StageR3
    } else {
        SourceDialect::StageL3
    }
}

pub(super) fn parse_dialect_source_to_dc_tokens_via_bridge(
    source: &str,
    dialect: SourceDialect,
) -> Result<Vec<DcChar>> {
    let (ok, payload) = match dialect {
        SourceDialect::StageL3 => {
            stager_host_bridge::parse_source_to_module_dc_tokens(
                source.as_bytes(),
                false,
            )
        }
        SourceDialect::StageR3 => {
            stager_host_bridge::parse_source_to_module_dc_tokens(
                source.as_bytes(),
                true,
            )
        }
    };
    if !ok {
        bail!("{}", String::from_utf8_lossy(&payload));
    }
    decode_dctf_to_tokens(&payload)
}

type ScannedSourceCacheMap =
    HashMap<(SourceDialect, String), Arc<ScannedTokenModule>>;

fn scanned_source_cache() -> &'static std::sync::Mutex<ScannedSourceCacheMap> {
    static CACHE: OnceLock<std::sync::Mutex<ScannedSourceCacheMap>> =
        OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

pub(crate) fn parse_and_scan_source_cached_with_dialect(
    source: &str,
    dialect: SourceDialect,
) -> Result<Arc<ScannedTokenModule>> {
    let key = (
        dialect,
        crate::graph_ledger::sha256_bytes_hex(source.as_bytes()),
    );
    if let Ok(guard) = scanned_source_cache().lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok(Arc::clone(hit));
    }
    let toks = parse_dialect_source_to_dc_tokens_via_bridge(source, dialect)?;
    let scanned = Arc::new(scan_token_dc_module(&toks)?);
    if let Ok(mut guard) = scanned_source_cache().lock() {
        if guard.len() >= 512 {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&scanned));
    }
    Ok(scanned)
}

pub(super) fn parse_and_scan_inputs_parallel(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
) -> Result<Vec<(Option<u8>, bool, ScannedTokenModule)>> {
    let results = crate::stagel_dc_alloc::parallel_map_slice(
        inputs,
        |inp| -> Result<(Option<u8>, bool, ScannedTokenModule)> {
            let dialect = dialect_for_path(inp.source_path, default_is_stager);
            let is_sr = dialect != SourceDialect::StageL3;
            let rank = stage_rank_for_path(inp.source_path);
            let sc = parse_and_scan_source_cached_with_dialect(
                inp.source, dialect,
            )?;
            Ok((rank, is_sr, (*sc).clone()))
        },
    )?;
    let mut out = Vec::with_capacity(results.len());
    for res in results {
        out.push(res?);
    }
    Ok(out)
}
