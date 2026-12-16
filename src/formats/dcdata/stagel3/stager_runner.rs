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

//! Transpiled-StageR host-bridge adapter for StageR 3 (`.sr3`) workspace
//! validation, in-graph `bundler.sr3` `SeedGraphIndex` linking, and lowered
//! StageL 3 VM inline `test` execution.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use super::ast::{
    BinaryOp, BlockItem, Expr, Module, RoutineDecl, Span, StageLType,
    SymbolTarget, TestBlock, TestCase, TestExpected, TopDecl,
    is_enclosing_routine_token_dc,
};
use super::dc_tokens::{
    decode_filepath_dc_tokens, decode_module_from_dc_tokens,
    decode_modules_from_dc_tokens, encode_module_to_dc_tokens,
    strip_comment_frames,
};
use super::eval::{EvalConfig, StageLWorkspaceVm, TestSuiteReport};
use super::stager_host_bridge;
use super::validator::{
    ModuleInput, ValidatedWorkspace, parse_and_validate_workspace,
    validate_ordered_stagel3_modules,
};
use crate::dc::{
    DC_BEGIN_ENUM_DECL, DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_IDENTIFIER,
    DC_BEGIN_LIST, DC_BEGIN_LITERAL, DC_BEGIN_NAMED_STRUCT_DECL,
    DC_BEGIN_POSITIONAL_STRUCT_DECL, DC_BEGIN_ROUTINE, DC_BEGIN_ROUTINE_CALL,
    DC_BEGIN_ROUTINE_DECL, DC_BEGIN_SINGLE_LINE_COMMENT,
    DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE, DC_BEGIN_USE_IMPORT,
    DC_DECLARE_BRAND_TYPE, DC_DECLARE_CONST, DC_DECLARE_PUB,
    DC_EM3_MODULE_PATH, DC_END_ENCAPSULATION_BINARY,
    DC_END_FORMAT_REPRESENTATION, DC_END_IDENTIFIER, DC_END_LIST,
    DC_END_LITERAL, DC_END_ROUTINE_DECL, DC_END_SINGLE_LINE_COMMENT,
    DC_END_USE_IMPORT, DC_ESCAPE, DC_NAMESPACE_DECL, DC_OPTIONAL_ABSENT,
    DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_STAGEL_BUF_TYPE, DC_STAGEL_LIST_TYPE,
    DC_START_ENCAPSULATION_BINARY, DC_TYPE_NOMINAL, DC_TYPE_OPTION,
    DC_TYPE_RESULT, DC_TYPE_STRUCT, DC_TYPE_TUPLE, DC_USE_IMPORT_ITEM,
};
use crate::global_graph_layout::SYSTEM_REGION_START;
use crate::minimal_query::{
    format_bridge_error_dctf, with_seed_graph_capability_handler,
};
use crate::seed_graph::SeedGraphIndex;
use crate::syntax::{DcRole, SyntaxRuleResolver, default_syntax_resolver};
use crate::{DcChar, DcShorthand};

const STAGE1_STDLIB_REL_PATHS: &[&str] = &[
    "stage_1_impls/std/assert.sl3",
    "stage_1_impls/std/bytes.sl3",
    "stage_1_impls/std/u128.sl3",
    "stage_1_impls/std/i128.sl3",
    "stage_1_impls/std/bigint.sl3",
    "stage_1_impls/std/rat.sl3",
    "stage_1_impls/std/math.sl3",
    "stage_1_impls/std/dc_val.sl3",
    "stage_1_impls/std/dc.generated.sl3",
    "stage_1_impls/std/format.generated.sl3",
    "stage_1_impls/std/dctf.sl3",
    "stage_1_impls/std/dcs.sl3",
    "stage_1_impls/std/dcmst.sl3",
];

/// Classification of a standalone public 1-parameter StageL/StageR graph
/// routine used when discovering precompilable WASM substitutes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StandaloneGraphRoutineKind {
    /// Pure StageL 3 `l/u8 -> l/u8` routine.
    StageLBytes,
    /// StageR 3 `l/u8 -> l/u8` routine.
    StageRBytes,
    /// Pure StageL 3 `dcs -> dcs` routine.
    StageLDcs,
    /// StageR 3 `dcs -> dcs` routine.
    StageRDcs,
}

#[derive(Debug, Clone)]
struct CachedStage1Stdlib {
    modules: Vec<(String, Vec<DcChar>, Vec<u8>)>,
}

fn cached_stage1_stdlib() -> Result<&'static CachedStage1Stdlib> {
    static CACHE: OnceLock<CachedStage1Stdlib> = OnceLock::new();
    if let Some(c) = CACHE.get() {
        return Ok(c);
    }
    let data_src = Path::new(env!("CARGO_MANIFEST_DIR")).join("data-src");
    let mut loaded = Vec::with_capacity(STAGE1_STDLIB_REL_PATHS.len());
    for &rel in STAGE1_STDLIB_REL_PATHS {
        let full = data_src.join(rel);
        let src = std::fs::read_to_string(&full).with_context(|| {
            format!("Failed to read Stage 1 stdlib file {}", full.display())
        })?;
        loaded.push((rel, src));
    }
    let inputs: Vec<ModuleInput<'_>> = loaded
        .iter()
        .map(|(rel, src)| ModuleInput {
            source_path: Some(rel),
            source: src.as_str(),
        })
        .collect();
    let ws = parse_and_validate_workspace(&inputs)?;
    let mut modules = Vec::with_capacity(ws.modules.len());
    for vm in &ws.modules {
        let mut clean_mod = vm.module.clone();
        for item in &mut clean_mod.items {
            if let TopDecl::Routine(r) = item {
                r.tests.clear();
            }
        }
        let Some(ns_key) = vm.namespace_key.clone() else {
            continue;
        };
        let toks = encode_module_to_dc_tokens(&clean_mod)?;
        let dctf = encode_tokens_to_dctf(&toks);
        modules.push((ns_key, toks, dctf));
    }
    let built = CachedStage1Stdlib { modules };
    let _ = CACHE.set(built);
    CACHE
        .get()
        .context("Failed to initialize Stage 1 stdlib cache")
}

pub(crate) fn encode_tokens_to_dctf(tokens: &[DcChar]) -> Vec<u8> {
    let mut out = Vec::with_capacity(tokens.len().saturating_mul(4));
    for t in tokens {
        out.extend_from_slice(&crate::dctf::encode_dctf(t.0));
    }
    out
}

pub(crate) fn decode_dctf_to_tokens(bytes: &[u8]) -> Result<Vec<DcChar>> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let tail = bytes.get(pos..).context("DcTF slice out of bounds")?;
        let (cp, used) = crate::dctf::decode_dctf_buf(tail)
            .with_context(|| format!("Invalid DcTF at byte {pos}"))?;
        out.push(DcChar(cp));
        pos = pos.checked_add(used).context("DcTF offset overflow")?;
    }
    Ok(out)
}

/// Returns `true` when `source_path` denotes a StageR 3 module (`.sr3`/`.sri3`),
/// falling back to `default_is_stager` when `source_path` is `None` or lacks a
/// StageL/StageR extension.
#[must_use]
pub(crate) fn is_stager_path(
    source_path: Option<&str>,
    default_is_stager: bool,
) -> bool {
    let Some(p) = source_path else {
        return default_is_stager;
    };
    let norm = p.replace('\\', "/");
    if norm.ends_with(".sr3") || norm.ends_with(".sri3") {
        true
    } else if norm.ends_with(".sl3") || norm.ends_with(".sli3") {
        false
    } else {
        default_is_stager
    }
}

/// Returns explicit bootstrap stage rank (`1` = `stage_1_impls`,
/// `2` = `stage_2_impls`, `3` = `impls`) when `source_path` is inside a stage
/// directory.
#[must_use]
pub(crate) fn stage_rank_for_path(source_path: Option<&str>) -> Option<u8> {
    let p = source_path?;
    for seg in p.replace('\\', "/").split('/') {
        match seg {
            "stage_1_impls" => return Some(1),
            "stage_2_impls" => return Some(2),
            "impls" => return Some(3),
            _ => {}
        }
    }
    None
}

/// Validates a StageR 3 or mixed `.sl3` + `.sr3` workspace via the transpiled
/// in-graph `std/formats/stager` static validator.
pub fn validate_stager_or_mixed_workspace(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
) -> Result<()> {
    let raw_inputs: Vec<(bool, Arc<[u8]>, Arc<[u8]>)> = inputs
        .iter()
        .map(|inp| match inp.source_path {
            Some(p) => (
                true,
                Arc::from(p.as_bytes()),
                Arc::from(inp.source.as_bytes()),
            ),
            None => (
                false,
                Arc::from(&b""[..]),
                Arc::from(inp.source.as_bytes()),
            ),
        })
        .collect();
    let (ok, err_utf8) =
        stager_host_bridge::validate_workspace(&raw_inputs, default_is_stager);
    if !ok {
        bail!("{}", String::from_utf8_lossy(&err_utf8));
    }
    Ok(())
}

/// Validates a single standalone `.sr3` module via the transpiled StageR
/// validator.
pub fn validate_sr3_source(source: &str) -> Result<()> {
    validate_stager_or_mixed_workspace(
        &[ModuleInput {
            source_path: None,
            source,
        }],
        true,
    )
}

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
        if block_depth == 0 {
            if tok == DC_BEGIN_ROUTINE_DECL
                || tok == DC_BEGIN_POSITIONAL_STRUCT_DECL
                || tok == DC_BEGIN_NAMED_STRUCT_DECL
                || tok == DC_BEGIN_ENUM_DECL
            {
                let (dc_opt, next_p) =
                    skip_atom_or_opt_dc(&stripped, cur.saturating_add(2))?;
                if let Some(dc) = dc_opt {
                    defined_dcs.insert(dc);
                } else {
                    has_unassigned_decl = true;
                    if tok != DC_BEGIN_ROUTINE_DECL {
                        has_unassigned_type_decl = true;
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
                let (dc_opt, after_t) =
                    skip_ident_or_atom_dc(&stripped, next_p)?;
                if let Some(dc) = dc_opt
                    && !is_enclosing_routine_token_dc(resolver, dc)
                {
                    referenced_dcs.push(dc);
                }
                cur = after_t;
                continue;
            }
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
        && !super::is_stager_host_bridge_forbidden()
    {
        return super::cold_inspect::cold_graph_tokens_use_stager(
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
        && !super::is_stager_host_bridge_forbidden()
    {
        return super::cold_inspect::cold_inspect_standalone_graph_routine(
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

fn order_caller_modules_locally(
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

fn assemble_via_in_graph_bundler(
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

fn parse_source_to_dc_tokens_via_bridge(
    source: &str,
    is_sr: bool,
) -> Result<Vec<DcChar>> {
    let (ok, payload) = stager_host_bridge::parse_source_to_module_dc_tokens(
        source.as_bytes(),
        is_sr,
    );
    if !ok {
        bail!("{}", String::from_utf8_lossy(&payload));
    }
    decode_dctf_to_tokens(&payload)
}

type ScannedSourceCacheMap =
    HashMap<(bool, String), Arc<ScannedTokenModule>>;

fn scanned_source_cache() -> &'static std::sync::Mutex<ScannedSourceCacheMap> {
    static CACHE: OnceLock<std::sync::Mutex<ScannedSourceCacheMap>> =
        OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

pub(crate) fn parse_and_scan_source_cached(
    source: &str,
    is_sr: bool,
) -> Result<Arc<ScannedTokenModule>> {
    let key = (
        is_sr,
        crate::graph_ledger::sha256_bytes_hex(source.as_bytes()),
    );
    if let Ok(guard) = scanned_source_cache().lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok(Arc::clone(hit));
    }
    let toks = parse_source_to_dc_tokens_via_bridge(source, is_sr)?;
    let scanned = Arc::new(scan_token_dc_module(&toks)?);
    if let Ok(mut guard) = scanned_source_cache().lock() {
        if guard.len() >= 512 {
            guard.clear();
        }
        guard.insert(key, Arc::clone(&scanned));
    }
    Ok(scanned)
}

fn parse_and_scan_inputs_parallel(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
) -> Result<Vec<(Option<u8>, bool, ScannedTokenModule)>> {
    let results = crate::stagel_dc_alloc::parallel_map_slice(
        inputs,
        |inp| -> Result<(Option<u8>, bool, ScannedTokenModule)> {
            let is_sr = is_stager_path(inp.source_path, default_is_stager);
            let rank = stage_rank_for_path(inp.source_path);
            let sc = parse_and_scan_source_cached(inp.source, is_sr)?;
            Ok((rank, is_sr, (*sc).clone()))
        },
    )?;
    let mut out = Vec::with_capacity(results.len());
    for res in results {
        out.push(res?);
    }
    Ok(out)
}

/// Validates a StageR 3 or mixed `.sl3`+`.sr3` workspace against `seed_graph`
/// via the single in-graph `bundler.sr3` and returns the assembled workspace.
pub(crate) fn validate_and_assemble_stager_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
    seed_graph: &SeedGraphIndex,
) -> Result<AssembledTokenWorkspace> {
    ensure!(!inputs.is_empty(), "Workspace inputs cannot be empty");
    let mut caller_toks = Vec::with_capacity(inputs.len());
    let mut seen_caller_ns: HashMap<String, Vec<(Option<u8>, bool)>> =
        HashMap::new();
    for inp in inputs {
        let is_sr = is_stager_path(inp.source_path, default_is_stager);
        let rank = stage_rank_for_path(inp.source_path);
        if let Some(sp) = inp.source_path
            && is_sr
            && rank == Some(1)
        {
            bail!(
                "Stage 1 ('stage_1_impls/') only allows StageL 3 (.sl3/.sli3) modules, not StageR 3 ('{sp}')"
            );
        }
        let toks = parse_source_to_dc_tokens_via_bridge(inp.source, is_sr)?;
        let sc = scan_token_dc_module(&toks)?;
        if let Some(ref ns_segs) = sc.namespace {
            let ns_key = ns_segs.join("/");
            if let Some(sp) = inp.source_path {
                super::validator::verify_psr4_path(sp, &ns_key)?;
            }
            let strata = seen_caller_ns.entry(ns_key.clone()).or_default();
            for &(prev_rank, prev_sr) in strata.iter() {
                let can_overlay = match (prev_rank, rank) {
                    (Some(pr), Some(cr)) => pr != cr,
                    _ => prev_sr != is_sr,
                };
                ensure!(
                    can_overlay,
                    "Duplicate namespace declaration '{ns_key}'"
                );
            }
            strata.push((rank, is_sr));
        }
        let forbid = is_sr
            || inp
                .source_path
                .is_some_and(super::validator::is_stage2_or_sr3_path);
        caller_toks.push((rank, forbid, toks));
    }
    let (assembled, ordered_forbids) =
        assemble_via_in_graph_bundler(&caller_toks, seed_graph)?;
    validate_assembled_token_workspace(&assembled, &ordered_forbids)?;
    Ok(assembled)
}

/// Validates an [`AssembledTokenWorkspace`] via
/// [`stager_host_bridge::validate_ordered_modules`].
pub(crate) fn validate_assembled_token_workspace(
    assembled: &AssembledTokenWorkspace,
    caller_forbid_flags: &[bool],
) -> Result<()> {
    let mut raw_ordered: Vec<(bool, Arc<[u8]>, Arc<[u8]>)> =
        Vec::with_capacity(assembled.ordered_modules.len());
    let mut caller_seen = 0usize;
    for (is_caller, _, is_sr, _, toks) in &assembled.ordered_modules {
        let forbid = if *is_caller {
            let f = caller_forbid_flags
                .get(caller_seen)
                .copied()
                // Reason for fallback: caller module defaults to `is_sr` when caller_forbid_flags is shorter.
                .unwrap_or(*is_sr);
            caller_seen = caller_seen.saturating_add(1);
            f
        } else {
            *is_sr
        };
        let sc = scan_token_dc_module(toks)?;
        let mod_dctf: Arc<[u8]> = Arc::from(encode_tokens_to_dctf(toks));
        let refs_dctf: Arc<[u8]> =
            Arc::from(encode_tokens_to_dctf(&sc.referenced_dcs));
        raw_ordered.push((forbid, mod_dctf, refs_dctf));
    }
    let (val_ok, err_utf8) =
        stager_host_bridge::validate_ordered_modules(&raw_ordered);
    if !val_ok {
        bail!("{}", String::from_utf8_lossy(&err_utf8));
    }
    Ok(())
}

/// Lowers an ordered `(is_caller, ns_opt, tokens)` list of StageL/StageR
/// Token-Dc modules (automatically prepending Stage 1 stdlib `.sl3` modules not
/// already present) through `stager3ToStagel3`, and validates the lowered pure
/// StageL 3 modules (clearing inline tests on non-caller modules).
pub(crate) fn lower_ordered_modules_to_stagel3(
    ordered_modules: &[(bool, Option<String>, Vec<DcChar>)],
) -> Result<ValidatedWorkspace> {
    let stdlib = cached_stage1_stdlib()?;
    let mut caller_scanned: Vec<(bool, Option<String>, ScannedTokenModule)> =
        Vec::with_capacity(ordered_modules.len());
    let mut present_ns: HashSet<String> = HashSet::new();
    for (is_caller, ns_opt, toks) in ordered_modules {
        let sc = scan_token_dc_module(toks)?;
        let resolved_ns = ns_opt
            .clone()
            .or_else(|| sc.namespace.as_ref().map(|s| s.join("/")));
        if let Some(ref k) = resolved_ns {
            present_ns.insert(k.clone());
        }
        caller_scanned.push((*is_caller, resolved_ns, sc));
    }

    let mut nodes: Vec<(bool, bool, Option<String>, ScannedTokenModule)> =
        Vec::with_capacity(
            stdlib.modules.len().saturating_add(caller_scanned.len()),
        );
    for (ns_key, toks, _) in &stdlib.modules {
        if !present_ns.contains(ns_key) {
            let sc = scan_token_dc_module(toks)?;
            nodes.push((false, false, Some(ns_key.clone()), sc));
        }
    }
    for (is_caller, ns_opt, sc) in caller_scanned {
        let is_sr = sc.is_stager;
        nodes.push((is_caller, is_sr, ns_opt, sc));
    }

    let mut dc_owner: HashMap<DcChar, usize> = HashMap::new();
    let mut ns_strata: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, (_, _, ns_opt, sc)) in nodes.iter().enumerate() {
        for &dc in &sc.defined_dcs {
            dc_owner.insert(dc, idx);
        }
        if let Some(ns_k) = ns_opt {
            ns_strata.entry(ns_k.clone()).or_default().push(idx);
        }
    }
    for strata in ns_strata.values_mut() {
        strata.sort_by_key(|&i| {
            if let Some((is_c, is_sr, _, _)) = nodes.get(i) {
                (u8::from(*is_sr), u8::from(*is_c), i)
            } else {
                (1, 1, i)
            }
        });
    }

    let mut labels = Vec::with_capacity(nodes.len());
    let mut deps = Vec::with_capacity(nodes.len());
    for (idx, (_, is_sr, ns_opt, sc)) in nodes.iter().enumerate() {
        // Reason for fallback: anonymous modules use synthetic label in cycle errors.
        labels.push(
            ns_opt
                .clone()
                .unwrap_or_else(|| format!("<anon_lower_{idx}>")),
        );
        let mut d = Vec::new();
        if let Some(ns_k) = ns_opt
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
                    .any(|&ci| nodes.get(ci).is_some_and(|n| !n.1));
                for (pos, &dep_i) in cand.iter().enumerate() {
                    if let Some(sp) = self_pos
                        && pos >= sp
                    {
                        continue;
                    }
                    let dep_node = nodes.get(dep_i).context("Lower dep node")?;
                    if !*is_sr && has_sl3 && dep_node.1 {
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
    let any_stager = order
        .iter()
        .any(|&i| nodes.get(i).is_some_and(|(_, is_sr, _, _)| *is_sr));
    let mut mod_flags = Vec::with_capacity(order.len());
    for &i in &order {
        let (is_caller, is_sr, _, _) =
            nodes.get(i).context("Ordered lower node")?;
        mod_flags.push((*is_caller, *is_sr));
    }

    let mut pure_modules = if any_stager {
        let mut needs_sr = vec![false; nodes.len()];
        for &i in &order {
            let is_sr = nodes.get(i).is_some_and(|(_, sr, _, _)| *sr);
            let dep_sr = deps
                .get(i)
                .is_some_and(|ds| ds.iter().any(|&d| needs_sr.get(d).copied() == Some(true)));
            if let Some(slot) = needs_sr.get_mut(i) {
                *slot = is_sr || dep_sr;
            }
        }

        let mut pure_sl_indices: Vec<usize> = Vec::new();
        for &i in &order {
            if needs_sr.get(i).copied() != Some(true) {
                pure_sl_indices.push(i);
            }
        }

        let mut decoded_by_node: Vec<Option<Module>> = vec![None; nodes.len()];
        if !pure_sl_indices.is_empty() {
            let pure_decoded = crate::stagel_dc_alloc::parallel_map_slice(
                &pure_sl_indices,
                |&node_idx| -> Result<(usize, Module)> {
                    let (_, _, _, sc) =
                        nodes.get(node_idx).context("Pure StageL node")?;
                    let m = decode_module_from_dc_tokens(&sc.tokens).context(
                        "Failed to decode pure StageL 3 module from Token Dcs",
                    )?;
                    Ok((node_idx, m))
                },
            )?;
            for item in pure_decoded {
                let (node_idx, m) = item?;
                if let Some(slot) = decoded_by_node.get_mut(node_idx) {
                    *slot = Some(m);
                }
            }
        }

        // Partition `needs_sr` nodes into weakly connected components so every
        // overloaded `.sr3` exporter and all of its callers share identical `/mIdx`
        // inside `stager3ToStagel3`, while independent components lower in parallel
        // without parsing unrelated pure `.sl3` modules (e.g. `stager3_to_stagel3.sl3`).
        let mut parent: Vec<usize> = (0..nodes.len()).collect();
        let find_root = |parent: &mut [usize], mut x: usize| -> usize {
            while let Some(&p) = parent.get(x) {
                if p == x {
                    break;
                }
                if let Some(&gp) = parent.get(p)
                    && let Some(slot) = parent.get_mut(x)
                {
                    *slot = gp;
                }
                x = p;
            }
            x
        };
        let union_nodes = |parent: &mut [usize], a: usize, b: usize| {
            let ra = find_root(parent, a);
            let rb = find_root(parent, b);
            if ra != rb
                && let Some(slot) = parent.get_mut(rb)
            {
                *slot = ra;
            }
        };

        for &i in &order {
            if needs_sr.get(i).copied() != Some(true) {
                continue;
            }
            if let Some(ds) = deps.get(i) {
                for &d in ds {
                    if needs_sr.get(d).copied() == Some(true) {
                        union_nodes(&mut parent, i, d);
                    }
                }
            }
        }
        for strata in ns_strata.values() {
            let mut first_sr: Option<usize> = None;
            for &s_idx in strata {
                if needs_sr.get(s_idx).copied() == Some(true) {
                    if let Some(f) = first_sr {
                        union_nodes(&mut parent, f, s_idx);
                    } else {
                        first_sr = Some(s_idx);
                    }
                }
            }
        }

        let mut comp_map: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut comp_roots_ordered: Vec<usize> = Vec::new();
        for &i in &order {
            if needs_sr.get(i).copied() == Some(true) {
                let r = find_root(&mut parent, i);
                if !comp_map.contains_key(&r) {
                    comp_roots_ordered.push(r);
                }
                comp_map.entry(r).or_default().push(i);
            }
        }

        // Precompute Stage 1 stdlib carrier-type pure `.sl3` node indices
        // (excluding generated constant tables `std/dc`, `std/format`, and `stager3_to_stagel3`
        // unless explicitly depended upon via `use` / `dc/`).
        let stdlib_ns_set: HashSet<&str> = stdlib
            .modules
            .iter()
            .map(|(k, _, _)| k.as_str())
            .filter(|&k| k != "std/dc" && k != "std/format")
            .collect();
        let mut base_stdlib_nodes: HashSet<usize> = HashSet::new();
        for (idx, (_, is_sr, ns_opt, _)) in nodes.iter().enumerate() {
            if !*is_sr
                && ns_opt
                    .as_deref()
                    .is_some_and(|k| stdlib_ns_set.contains(k))
            {
                base_stdlib_nodes.insert(idx);
            }
        }

        let mut component_jobs: Vec<(Vec<usize>, HashSet<usize>)> =
            Vec::with_capacity(comp_roots_ordered.len());
        for root in comp_roots_ordered {
            let Some(targets) = comp_map.remove(&root) else {
                continue;
            };
            let target_set: HashSet<usize> = targets.iter().copied().collect();
            let mut closure: HashSet<usize> = base_stdlib_nodes.clone();
            let mut stack: Vec<usize> = targets;
            while let Some(cur) = stack.pop() {
                if closure.insert(cur)
                    && let Some(ds) = deps.get(cur)
                {
                    for &d in ds {
                        if !closure.contains(&d) {
                            stack.push(d);
                        }
                    }
                }
            }
            let mut seq = Vec::with_capacity(closure.len());
            for &ord_idx in &order {
                if closure.contains(&ord_idx) {
                    seq.push(ord_idx);
                }
            }
            component_jobs.push((seq, target_set));
        }

        let lowered_batches = crate::stagel_dc_alloc::parallel_map_slice(
            &component_jobs,
            |(seq, target_set)| -> Result<Vec<(usize, Module)>> {
                let mut combined_dctf = Vec::new();
                for &node_idx in seq {
                    let (_, _, _, sc) =
                        nodes.get(node_idx).context("Component lower node")?;
                    combined_dctf
                        .extend_from_slice(&encode_tokens_to_dctf(&sc.tokens));
                }
                let lowered_dctf =
                    stager_host_bridge::lower_stager3_dctf_to_stagel3(
                        &combined_dctf,
                    )?;
                let lowered_toks = decode_dctf_to_tokens(&lowered_dctf)?;
                let mods = decode_modules_from_dc_tokens(&lowered_toks).context(
                    "Failed to decode pure StageL 3 modules after StageR lowering",
                )?;
                ensure!(
                    mods.len() == seq.len(),
                    "Lowered component module count ({}) did not match input count ({})",
                    mods.len(),
                    seq.len()
                );
                let mut kept = Vec::with_capacity(target_set.len());
                for (&node_idx, m) in seq.iter().zip(mods.into_iter()) {
                    if target_set.contains(&node_idx) {
                        kept.push((node_idx, m));
                    }
                }
                Ok(kept)
            },
        )?;

        for batch_res in lowered_batches {
            for (node_idx, m) in batch_res? {
                if let Some(slot) = decoded_by_node.get_mut(node_idx) {
                    *slot = Some(m);
                }
            }
        }

        let mut assembled_mods = Vec::with_capacity(order.len());
        for &i in &order {
            let m = decoded_by_node
                .get_mut(i)
                .and_then(Option::take)
                .context("Missing lowered module in parallel assembly")?;
            assembled_mods.push(m);
        }
        assembled_mods
    } else {
        let pure_decoded = crate::stagel_dc_alloc::parallel_map_slice(
            &order,
            |&node_idx| -> Result<Module> {
                let (_, _, _, sc) =
                    nodes.get(node_idx).context("Ordered lower node")?;
                decode_module_from_dc_tokens(&sc.tokens).context(
                    "Failed to decode pure StageL 3 module from Token Dcs",
                )
            },
        )?;
        let mut mods = Vec::with_capacity(pure_decoded.len());
        for res in pure_decoded {
            mods.push(res?);
        }
        mods
    };
    ensure!(
        pure_modules.len() == mod_flags.len(),
        "Lowered module count ({}) did not match input module count ({})",
        pure_modules.len(),
        mod_flags.len()
    );
    for (m, &(is_caller, orig_is_sr)) in
        pure_modules.iter_mut().zip(mod_flags.iter())
    {
        if !is_caller {
            for item in &mut m.items {
                if let TopDecl::Routine(r) = item {
                    r.tests.clear();
                }
            }
        } else if orig_is_sr {
            lift_lowered_call_tests_in_module(m);
        }
    }
    validate_ordered_stagel3_modules(&pure_modules)
}

fn expr_contains_lowered_call_or_block(expr: &Expr) -> bool {
    match expr {
        Expr::Call { .. }
        | Expr::InlineCall { .. }
        | Expr::AnonRoutine(_)
        | Expr::Block { .. } => true,
        Expr::List { elements, .. } | Expr::TupleNew { elements, .. } => {
            elements.iter().any(expr_contains_lowered_call_or_block)
        }
        Expr::StructNew { fields, .. } => {
            fields.iter().any(expr_contains_lowered_call_or_block)
        }
        Expr::Field { base, .. }
        | Expr::Unary { operand: base, .. }
        | Expr::Conv { expr: base, .. }
        | Expr::Bitcast { expr: base, .. } => {
            expr_contains_lowered_call_or_block(base)
        }
        Expr::With { base, value, .. }
        | Expr::Binary {
            left: base,
            right: value,
            ..
        } => {
            expr_contains_lowered_call_or_block(base)
                || expr_contains_lowered_call_or_block(value)
        }
        Expr::If {
            cond,
            then_branch,
            else_branch,
            ..
        }
        | Expr::Ternary {
            first: cond,
            second: then_branch,
            third: else_branch,
            ..
        } => {
            expr_contains_lowered_call_or_block(cond)
                || expr_contains_lowered_call_or_block(then_branch)
                || expr_contains_lowered_call_or_block(else_branch)
        }
        _ => false,
    }
}

/// Lifts lowered StageR `test` cases whose `in`/`out` expressions contain
/// lowered helper calls into synthetic 0-parameter StageL 3 test routines.
fn lift_lowered_call_tests_in_module(module: &mut Module) {
    let mut synth_routines: Vec<TopDecl> = Vec::new();
    let mut synth_seq: usize = 0;
    for item in &mut module.items {
        let TopDecl::Routine(r) = item else {
            continue;
        };
        if r.tests.is_empty() {
            continue;
        }
        let callee_target = match r.dc_id {
            Some(dc) => SymbolTarget::Dc(dc),
            None => SymbolTarget::Ident(r.name.clone()),
        };
        let ret_ty = r.return_type.clone();
        let orig_name = r.name.clone();
        let mut kept_blocks = Vec::with_capacity(r.tests.len());
        for tb in std::mem::take(&mut r.tests) {
            let mut plain_cases = Vec::with_capacity(tb.cases.len());
            for tc in tb.cases {
                let has_call = tc
                    .inputs
                    .iter()
                    .any(expr_contains_lowered_call_or_block)
                    || matches!(
                        &tc.expected,
                        TestExpected::Expr(e)
                            if expr_contains_lowered_call_or_block(e)
                    );
                if !has_call {
                    plain_cases.push(tc);
                    continue;
                }
                synth_seq = synth_seq.saturating_add(1);
                let base_line = 1_000_000usize.saturating_add(synth_seq);
                let sp_decl = Span {
                    line: base_line,
                    col: 1,
                };
                let sp_call = Span {
                    line: base_line,
                    col: 2,
                };
                let sp_cmp = Span {
                    line: base_line,
                    col: 3,
                };
                let sp_out = Span {
                    line: base_line,
                    col: 4,
                };
                let call_expr = Expr::Call {
                    target: callee_target.clone(),
                    args: tc.inputs,
                    span: sp_call,
                };
                let (synth_ret_ty, synth_body, synth_expected) =
                    match tc.expected {
                        TestExpected::Void(_) => (
                            StageLType::B,
                            Expr::Block {
                                stmts: vec![
                                    BlockItem::Expr(call_expr),
                                    BlockItem::Expr(Expr::Bool {
                                        value: true,
                                        span: sp_cmp,
                                    }),
                                ],
                                span: sp_decl,
                            },
                            TestExpected::Expr(Expr::Bool {
                                value: true,
                                span: sp_out,
                            }),
                        ),
                        TestExpected::Fault(fsp) => (
                            ret_ty.clone(),
                            call_expr,
                            TestExpected::Fault(fsp),
                        ),
                        TestExpected::Expr(exp) if ret_ty == StageLType::Void => {
                            (
                                StageLType::B,
                                Expr::Block {
                                    stmts: vec![
                                        BlockItem::Expr(call_expr),
                                        BlockItem::Expr(exp),
                                        BlockItem::Expr(Expr::Bool {
                                            value: true,
                                            span: sp_cmp,
                                        }),
                                    ],
                                    span: sp_decl,
                                },
                                TestExpected::Expr(Expr::Bool {
                                    value: true,
                                    span: sp_out,
                                }),
                            )
                        }
                        TestExpected::Expr(exp) => (
                            StageLType::B,
                            Expr::Binary {
                                op: BinaryOp::Eq,
                                left: Box::new(call_expr),
                                right: Box::new(exp),
                                span: sp_cmp,
                            },
                            TestExpected::Expr(Expr::Bool {
                                value: true,
                                span: sp_out,
                            }),
                        ),
                    };
                synth_routines.push(TopDecl::Routine(RoutineDecl {
                    comments_before: Vec::new(),
                    is_pub: false,
                    pub_dc_syntax: false,
                    dc_id: None,
                    return_type: synth_ret_ty,
                    name: format!("__sr_test_{orig_name}_{synth_seq}"),
                    params: Vec::new(),
                    inline_body: false,
                    tests: vec![TestBlock {
                        label: tb.label.clone(),
                        cases: vec![TestCase {
                            inputs: Vec::new(),
                            expected: synth_expected,
                            span: sp_decl,
                        }],
                        span: sp_decl,
                    }],
                    body: synth_body,
                    span: sp_decl,
                }));
            }
            if !plain_cases.is_empty() {
                kept_blocks.push(TestBlock {
                    label: tb.label,
                    cases: plain_cases,
                    span: tb.span,
                });
            }
        }
        r.tests = kept_blocks;
    }
    module.items.extend(synth_routines);
}

/// Lowers an ordered `(is_caller, ns_opt, tokens)` list of StageL/StageR
/// Token-Dc modules through `stager3ToStagel3`, validates the lowered pure
/// StageL 3 modules, and executes all inline `test` blocks on caller modules.
pub(crate) fn lower_and_run_inline_tests(
    ordered_modules: &[(bool, Option<String>, Vec<DcChar>)],
    config: EvalConfig,
) -> Result<TestSuiteReport> {
    let validated_ws = lower_ordered_modules_to_stagel3(ordered_modules)?;
    StageLWorkspaceVm::run_all_tests_parallel(&validated_ws, config)
}

fn order_standalone_workspace_modules(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
) -> Result<Vec<(bool, Option<String>, Vec<DcChar>)>> {
    order_standalone_workspace_modules_with_options(
        inputs,
        default_is_stager,
        false,
    )
}

fn order_standalone_workspace_modules_with_options(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
    skip_bridge_validate: bool,
) -> Result<Vec<(bool, Option<String>, Vec<DcChar>)>> {
    if !skip_bridge_validate {
        validate_stager_or_mixed_workspace(inputs, default_is_stager)?;
    }

    let stdlib = cached_stage1_stdlib()?;
    let mut nodes: Vec<(
        bool,
        Option<u8>,
        bool,
        Option<String>,
        ScannedTokenModule,
    )> = Vec::new();
    let mut caller_ns_set = HashSet::new();
    let caller_scanned =
        parse_and_scan_inputs_parallel(inputs, default_is_stager)?;
    for (_, _, sc) in &caller_scanned {
        if let Some(ref ns) = sc.namespace {
            caller_ns_set.insert(ns.join("/"));
        }
    }

    for (ns_key, toks, _) in &stdlib.modules {
        if !caller_ns_set.contains(ns_key) {
            let sc = scan_token_dc_module(toks)?;
            nodes.push((false, Some(1), false, Some(ns_key.clone()), sc));
        }
    }
    for (rank, is_sr, sc) in caller_scanned {
        let ns_opt = sc.namespace.as_ref().map(|s| s.join("/"));
        nodes.push((true, rank, is_sr, ns_opt, sc));
    }

    let mut ns_strata: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, (_, _, _, ns_opt, _)) in nodes.iter().enumerate() {
        if let Some(ns_k) = ns_opt {
            ns_strata.entry(ns_k.clone()).or_default().push(idx);
        }
    }
    for strata in ns_strata.values_mut() {
        strata.sort_by_key(|&i| {
            if let Some((is_c, rank, is_sr, _, _)) = nodes.get(i) {
                // Reason for fallback: unranked caller modules sort after Stage 1 stdlib modules (255).
                let r = rank.unwrap_or(if *is_c { 255 } else { 1 });
                (r, u8::from(*is_sr), i)
            } else {
                (255, 1, i)
            }
        });
    }

    let mut labels = Vec::with_capacity(nodes.len());
    let mut deps = Vec::with_capacity(nodes.len());
    for (idx, (_, caller_rank, is_sr, ns_opt, sc)) in nodes.iter().enumerate() {
        // Reason for fallback: anonymous caller modules use synthetic label.
        labels.push(
            ns_opt
                .clone()
                .unwrap_or_else(|| format!("<anon_{idx}>")),
        );
        let mut d = Vec::new();
        if let Some(ns_k) = ns_opt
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
                    .any(|&ci| nodes.get(ci).is_some_and(|n| !n.2));
                for (pos, &dep_i) in cand.iter().enumerate() {
                    if let Some(sp) = self_pos
                        && pos >= sp
                    {
                        continue;
                    }
                    let dep_node = nodes.get(dep_i).context("Dep node index")?;
                    if let (Some(dr), Some(cr)) = (dep_node.1, *caller_rank)
                        && dr > cr
                    {
                        continue;
                    }
                    if !*is_sr && has_sl3 && dep_node.2 {
                        continue;
                    }
                    if dep_i != idx && !d.contains(&dep_i) {
                        d.push(dep_i);
                    }
                }
            }
        }
        deps.push(d);
    }
    let order = topo_sort_dag(&labels, &deps)?;
    let mut ordered: Vec<(bool, Option<String>, Vec<DcChar>)> =
        Vec::with_capacity(order.len());
    for i in order {
        let (is_c, _, _, ns_opt, sc) =
            nodes.get(i).context("Ordered node index")?;
        ordered.push((*is_c, ns_opt.clone(), sc.tokens.clone()));
    }
    Ok(ordered)
}

/// Validates, orders, and lowers a StageR 3 or mixed `.sl3`+`.sr3` workspace
/// into a pure StageL 3 [`ValidatedWorkspace`].
pub fn validate_and_lower_stager_or_mixed_workspace(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
) -> Result<ValidatedWorkspace> {
    let ordered = order_standalone_workspace_modules(inputs, default_is_stager)?;
    lower_ordered_modules_to_stagel3(&ordered)
}

/// Orders, lowers to StageL 3, and executes inline `test` blocks across a
/// workspace whose StageR 3 / mixed static rules have already been validated.
pub(crate) fn run_prevalidated_stager_or_mixed_workspace_inline_tests(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
    config: EvalConfig,
) -> Result<TestSuiteReport> {
    let ordered = order_standalone_workspace_modules_with_options(
        inputs,
        default_is_stager,
        true,
    )?;
    lower_and_run_inline_tests(&ordered, config)
}

/// Validates, orders, lowers to StageL 3, and executes inline `test` blocks
/// across a standalone or multi-module StageR 3 / mixed `.sl3`+`.sr3` workspace
/// (without external `SeedGraphIndex` imports).
pub fn run_stager_or_mixed_workspace_inline_tests(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
    config: EvalConfig,
) -> Result<TestSuiteReport> {
    let ordered = order_standalone_workspace_modules(inputs, default_is_stager)?;
    lower_and_run_inline_tests(&ordered, config)
}

/// Prepends topologically sorted transitive `use` / `dc/<shorthand>` Token-Dc
/// dependency modules from `seed_graph` ahead of raw `entry_tokens` via the
/// single in-graph `bundler.sr3`.
pub(crate) fn bundle_raw_token_dc_dependencies(
    entry_tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
    allow_stager: bool,
) -> Result<Vec<DcChar>> {
    let entry_dctf = encode_tokens_to_dctf(entry_tokens);
    let (ok, bundled_dctf, err_dctf) =
        with_seed_graph_capability_handler(seed_graph, move || {
            stager_host_bridge::bundle_dc_module_deps(&entry_dctf, allow_stager)
        })?;
    if !ok {
        bail!("{}", format_bridge_error_dctf(&err_dctf));
    }
    decode_dctf_to_tokens(&bundled_dctf)
}

/// Validates a multi-module Token-Dc stream containing one or more StageR 3
/// (`Dc 2221..2222`) modules against `seed_graph` and returns the lowered pure
/// StageL 3 [`ValidatedWorkspace`].
pub(crate) fn validate_and_lower_token_dc_stream_with_seed_graph(
    tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    let slices = split_token_dc_modules(tokens)?;
    let mut caller_mods = Vec::with_capacity(slices.len());
    for sl in slices {
        let sc = scan_token_dc_module(&sl)?;
        caller_mods.push((None, sc.is_stager, sl));
    }
    let (assembled, ordered_forbids) =
        assemble_via_in_graph_bundler(&caller_mods, seed_graph)?;
    validate_assembled_token_workspace(&assembled, &ordered_forbids)?;
    let ordered: Vec<(bool, Option<String>, Vec<DcChar>)> = assembled
        .ordered_modules
        .into_iter()
        .map(|(is_c, _, _, ns_opt, toks)| (is_c, ns_opt, toks))
        .collect();
    lower_ordered_modules_to_stagel3(&ordered)
}

/// Validates, links against `seed_graph`, and lowers a StageR 3 / mixed
/// `.sl3`+`.sr3` workspace into a pure StageL 3 [`ValidatedWorkspace`].
pub fn validate_and_lower_stager_workspace_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
    seed_graph: &SeedGraphIndex,
) -> Result<ValidatedWorkspace> {
    let assembled = validate_and_assemble_stager_with_seed_graph(
        inputs,
        default_is_stager,
        seed_graph,
    )?;
    let ordered: Vec<(bool, Option<String>, Vec<DcChar>)> = assembled
        .ordered_modules
        .into_iter()
        .map(|(is_c, _, _, ns_opt, toks)| (is_c, ns_opt, toks))
        .collect();
    lower_ordered_modules_to_stagel3(&ordered)
}

/// Validates, links against `seed_graph`, lowers to StageL 3, and executes
/// inline `test` blocks across a StageR 3 / mixed `.sl3`+`.sr3` workspace.
pub fn run_stager_or_mixed_workspace_inline_tests_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
    seed_graph: &SeedGraphIndex,
    config: EvalConfig,
) -> Result<TestSuiteReport> {
    let assembled = validate_and_assemble_stager_with_seed_graph(
        inputs,
        default_is_stager,
        seed_graph,
    )?;
    let ordered: Vec<(bool, Option<String>, Vec<DcChar>)> = assembled
        .ordered_modules
        .into_iter()
        .map(|(is_c, _, _, ns_opt, toks)| (is_c, ns_opt, toks))
        .collect();
    lower_and_run_inline_tests(&ordered, config)
}
