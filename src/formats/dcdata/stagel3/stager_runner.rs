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

//! Pure Token-Dc dependency bundler and transpiled-StageR bridge adapter for
//! StageR 3 (`.sr3`) validation, `SeedGraphIndex` linking, and lowered
//! StageL 3 VM inline `test` execution.
//!
//! Contains zero StageR 3 language implementation: all `.sr3` parsing, static
//! validation, formatting, and `StageR 3 -> StageL 3` lowering delegate
//! one-way to the transpiled in-graph `std/formats/stager` modules in
//! [`super::stager_host_bridge`], and lowered pure StageL 3 Token Dcs are
//! validated and executed by Rust's pure StageL 3 validator and VM.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::Path;
use std::sync::{Arc, OnceLock};

use ctb_utilities::format_id::FormatId;

use super::ast::{
    BinaryOp, BlockItem, Expr, Module, RoutineDecl, Span, StageLType,
    SymbolTarget, TestBlock, TestCase, TestExpected, TopDecl,
    is_enclosing_routine_token_dc,
};
use super::dc_tokens::{
    decode_filepath_dc_tokens, decode_module_from_dc_tokens,
    decode_modules_from_dc_tokens, encode_filepath_dc_tokens,
    encode_module_to_dc_tokens, strip_comment_frames,
};
use super::eval::{EvalConfig, StageLWorkspaceVm, TestSuiteReport};
use super::parser::check_routine_decl_ident;
use super::stager_host_bridge;
use super::validator::{
    ModuleInput, ValidatedWorkspace, parse_and_validate_workspace,
    validate_ordered_stagel3_modules,
};
use crate::dc::{
    DC_BEGIN_ENUM_DECL, DC_BEGIN_FORMAT_REPRESENTATION, DC_BEGIN_IDENTIFIER,
    DC_BEGIN_LIST, DC_BEGIN_LITERAL, DC_BEGIN_MODULE,
    DC_BEGIN_NAMED_STRUCT_DECL, DC_BEGIN_POSITIONAL_STRUCT_DECL,
    DC_BEGIN_ROUTINE, DC_BEGIN_ROUTINE_CALL, DC_BEGIN_ROUTINE_DECL,
    DC_BEGIN_SINGLE_LINE_COMMENT, DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE,
    DC_BEGIN_STAGER_MODULE, DC_BEGIN_TYPE_DEF, DC_BEGIN_USE_IMPORT,
    DC_BOOLEAN_FALSE, DC_BOOLEAN_TRUE, DC_DECLARE_BRAND_TYPE, DC_DECLARE_CONST,
    DC_DECLARE_PUB, DC_END_ENCAPSULATION_BINARY, DC_END_ENUM_DECL,
    DC_END_FORMAT_REPRESENTATION, DC_END_IDENTIFIER, DC_END_LIST,
    DC_END_LITERAL, DC_END_MODULE, DC_END_NAMED_STRUCT_DECL,
    DC_END_POSITIONAL_STRUCT_DECL, DC_END_ROUTINE, DC_END_ROUTINE_DECL,
    DC_END_SINGLE_LINE_COMMENT, DC_END_STAGER_MODULE, DC_END_USE_IMPORT,
    DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM, DC_NAMESPACE_DECL,
    DC_OPTIONAL_ABSENT, DC_PARAM_SLURPY, DC_QUOTE_FOLLOWING_DC_AS_ATOM,
    DC_ROUTINE_PARAM, DC_STAGEL_BUF_TYPE, DC_STAGEL_LIST_TYPE,
    DC_START_ENCAPSULATION_BINARY, DC_TYPE_NOMINAL, DC_TYPE_OPTION,
    DC_TYPE_RESULT, DC_TYPE_STRING, DC_TYPE_STRUCT, DC_TYPE_TUPLE,
    DC_USE_IMPORT_ITEM,
};
use crate::global_graph_layout::SYSTEM_REGION_START;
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

pub(super) fn push_atom_dc(out: &mut Vec<DcChar>, dc: DcChar) {
    if dc == DC_START_ENCAPSULATION_BINARY
        || dc == DC_ESCAPE
        || dc == DC_EVALUATE_VALUE_AS_ATOM
        || dc == DC_QUOTE_FOLLOWING_DC_AS_ATOM
    {
        out.push(DC_ESCAPE);
    }
    out.push(dc);
}

pub(super) fn push_identifier_tokens(
    out: &mut Vec<DcChar>,
    name: &str,
) -> Result<()> {
    ensure!(!name.is_empty(), "StageL identifier must not be empty");
    out.push(DC_BEGIN_IDENTIFIER);
    for (idx, ch) in name.chars().enumerate() {
        let dc = DcChar::from_char(ch);
        if dc == DC_ESCAPE
            || dc == DC_QUOTE_FOLLOWING_DC_AS_ATOM
            || dc == DC_END_IDENTIFIER
            || (idx == 0 && (dc.is_format() || dc == DC_BEGIN_TYPE_DEF))
        {
            out.push(DC_ESCAPE);
        }
        out.push(dc);
    }
    out.push(DC_END_IDENTIFIER);
    Ok(())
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

fn skip_test_block_frame(tokens: &[DcChar], start: usize) -> Result<usize> {
    ensure!(
        tokens.get(start) == Some(&crate::dc::DC_BEGIN_TEST_BLOCK),
        "Expected Dc 2206 BeginTestBlock at index {start}"
    );
    let mut depth = 1usize;
    let mut cur = start.checked_add(1).context("TestBlock start overflow")?;
    while depth > 0 {
        let tok = *tokens
            .get(cur)
            .with_context(|| format!("Unclosed Dc 2206..2207 test block starting at {start}"))?;
        if tok == DC_ESCAPE || tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            cur = skip_escape_at(tokens, cur)?;
            continue;
        }
        if tok == DC_BEGIN_LITERAL {
            cur = skip_escaped_frame(tokens, cur, DC_END_LITERAL)?;
            continue;
        }
        if tok == DC_BEGIN_IDENTIFIER {
            cur = skip_escaped_frame(tokens, cur, DC_END_IDENTIFIER)?;
            continue;
        }
        if tok == DC_START_ENCAPSULATION_BINARY {
            cur = skip_escaped_frame(tokens, cur, DC_END_ENCAPSULATION_BINARY)?;
            continue;
        }
        if tok == DC_BEGIN_SINGLE_LINE_COMMENT
            || tok == DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
        {
            cur = skip_escaped_frame(tokens, cur, DC_END_SINGLE_LINE_COMMENT)?;
            continue;
        }
        if tok == crate::dc::DC_BEGIN_BLOCK_COMMENT
            || tok == crate::dc::DC_BEGIN_BLOCK_COMMENT_NEW_LINE
        {
            cur = skip_escaped_frame(
                tokens,
                cur,
                crate::dc::DC_END_BLOCK_COMMENT,
            )?;
            continue;
        }
        if tok == crate::dc::DC_BEGIN_TEST_BLOCK {
            depth = depth.saturating_add(1);
        } else if tok == crate::dc::DC_END_TEST_BLOCK {
            depth = depth.saturating_sub(1);
        }
        cur = cur.checked_add(1).context("TestBlock cursor overflow")?;
    }
    Ok(cur)
}

fn skip_atom_or_opt_dc(tokens: &[DcChar], pos: usize) -> Result<(Option<DcChar>, usize)> {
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
        // `2672 310 262 275 263 [t0 (312 ti)*] 311`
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
    ensure!(
        tokens.get(pos) == Some(&DC_BEGIN_FORMAT_REPRESENTATION),
        "Expected FilePath DC_BEGIN_FORMAT_REPRESENTATION at {pos}"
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
    pub(crate) tokens: Vec<DcChar>,
}

/// Splits a multi-module Token-Dc stream (`(Dc 2192..2193 | Dc 2221..2222)+`)
/// into individual module slices.
pub(crate) fn split_token_dc_modules(tokens: &[DcChar]) -> Result<Vec<Vec<DcChar>>> {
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
    let u = dc.to_u128();
    if u >= SYSTEM_REGION_START {
        return true;
    }
    // Short / Format Dcs explicitly targeted via `dc/<shorthand>` in calls,
    // value refs, struct/enum ctors, or `use` items are captured contextually,
    // while Long System-region Dcs (`l...`) are always entity/value references.
    false
}

/// Scans `ns`, `use` imports, declared `: @dc` / `pub dc/` IDs, and all direct
/// `dc/<shorthand>` entity references inside a single `Dc 2192..2193` or
/// `Dc 2221..2222` module token slice.
pub(crate) fn scan_token_dc_module(tokens: &[DcChar]) -> Result<ScannedTokenModule> {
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
        let (segs, next_pos) = skip_filepath_frame(&stripped, pos.saturating_add(1))?;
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
        let (path, mut cur) = skip_filepath_frame(&stripped, pos.saturating_add(1))?;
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
    let end_limit = stripped.len().saturating_sub(1);
    let mut cur = pos;
    // Track top-level declaration `dc_id`s vs body `dc/<shorthand>` references.
    let mut block_depth = 0usize;
    while cur < end_limit {
        let tok = *stripped.get(cur).context("Cursor out of bounds")?;
        if tok == DC_BEGIN_LITERAL {
            cur = skip_escaped_frame(&stripped, cur, DC_END_LITERAL)?;
            continue;
        }
        if tok == DC_START_ENCAPSULATION_BINARY {
            cur = skip_escaped_frame(&stripped, cur, DC_END_ENCAPSULATION_BINARY)?;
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
                // `[OPEN, is_pub, opt_dc, ...]`
                let (dc_opt, next_p) =
                    skip_atom_or_opt_dc(&stripped, cur.saturating_add(2))?;
                if let Some(dc) = dc_opt {
                    defined_dcs.insert(dc);
                }
                if tok == DC_BEGIN_ROUTINE_DECL {
                    block_depth = block_depth.saturating_add(1);
                }
                cur = next_p;
                continue;
            }
            if tok == DC_DECLARE_BRAND_TYPE {
                // `[2223, is_pub, is_opaque, opt_dc, inner_ty, ident]`
                let (dc_opt, next_p) =
                    skip_atom_or_opt_dc(&stripped, cur.saturating_add(3))?;
                if let Some(dc) = dc_opt {
                    defined_dcs.insert(dc);
                }
                let after_ty =
                    skip_token_dc_type(&stripped, next_p, &mut referenced_dcs)?;
                let (_, after_id) = skip_ident_or_atom_dc(&stripped, after_ty)?;
                cur = after_id;
                continue;
            }
            if tok == DC_DECLARE_PUB || tok == DC_DECLARE_CONST {
                // Top-level `[2200|2199, opt_dc, ty, ident, expr]`
                let (dc_opt, next_p) =
                    skip_atom_or_opt_dc(&stripped, cur.saturating_add(1))?;
                if let Some(dc) = dc_opt {
                    defined_dcs.insert(dc);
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

        // Contextual sites where Short/Format/Long `dc/<shorthand>` targets appear:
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
                let (dc_opt, after_t) = skip_ident_or_atom_dc(&stripped, next_p)?;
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
        tokens: tokens.to_vec(),
    })
}

fn replace_outer_self_refs_in_body(
    body_tokens: &[DcChar],
    target_dc: DcChar,
) -> Result<Vec<DcChar>> {
    let resolver = default_syntax_resolver().as_ref();
    let mut out = Vec::with_capacity(body_tokens.len().saturating_add(4));
    let mut cur = 0usize;
    let mut routine_depth = 0usize;
    while let Some(&tok) = body_tokens.get(cur) {
        if tok == DC_BEGIN_SINGLE_LINE_COMMENT
            || tok == DC_BEGIN_SINGLE_LINE_COMMENT_NEW_LINE
        {
            let end =
                skip_escaped_frame(body_tokens, cur, DC_END_SINGLE_LINE_COMMENT)?;
            if let Some(sl) = body_tokens.get(cur..end) {
                out.extend_from_slice(sl);
            }
            cur = end;
            continue;
        }
        if tok == DC_BEGIN_LITERAL {
            let end = skip_escaped_frame(body_tokens, cur, DC_END_LITERAL)?;
            if let Some(sl) = body_tokens.get(cur..end) {
                out.extend_from_slice(sl);
            }
            cur = end;
            continue;
        }
        if tok == DC_START_ENCAPSULATION_BINARY {
            let end = skip_escaped_frame(
                body_tokens,
                cur,
                DC_END_ENCAPSULATION_BINARY,
            )?;
            if let Some(sl) = body_tokens.get(cur..end) {
                out.extend_from_slice(sl);
            }
            cur = end;
            continue;
        }
        if tok == DC_BEGIN_IDENTIFIER {
            let end = skip_escaped_frame(body_tokens, cur, DC_END_IDENTIFIER)?;
            if let Some(sl) = body_tokens.get(cur..end) {
                out.extend_from_slice(sl);
            }
            cur = end;
            continue;
        }
        if tok == DC_ESCAPE || tok == DC_QUOTE_FOLLOWING_DC_AS_ATOM {
            let next_cur = skip_escape_at(body_tokens, cur)?;
            if let Some(sl) = body_tokens.get(cur..next_cur) {
                out.extend_from_slice(sl);
            }
            cur = next_cur;
            continue;
        }
        if tok == DC_BEGIN_ROUTINE || tok == DC_BEGIN_ROUTINE_DECL {
            routine_depth = routine_depth.saturating_add(1);
            out.push(tok);
            cur = cur.saturating_add(1);
            continue;
        }
        if tok == DC_END_ROUTINE || tok == DC_END_ROUTINE_DECL {
            routine_depth = routine_depth.saturating_sub(1);
            out.push(tok);
            cur = cur.saturating_add(1);
            continue;
        }
        if routine_depth == 0
            && tok == DC_BEGIN_ROUTINE_CALL
            && let Some(&callee) = body_tokens.get(cur.saturating_add(1))
            && is_enclosing_routine_token_dc(resolver, callee)
        {
            out.push(DC_BEGIN_ROUTINE_CALL);
            push_atom_dc(&mut out, target_dc);
            cur = cur.saturating_add(2);
            continue;
        }
        out.push(tok);
        cur = cur.saturating_add(1);
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GraphDeclSortGroup {
    TypeDecl = 0,
    ValueDecl = 1,
    RoutineDecl = 2,
}

#[derive(Debug, Clone)]
struct ReconstructedGraphDecl {
    dc: DcChar,
    orig_is_pub: bool,
    is_stager: bool,
    sort_group: GraphDeclSortGroup,
    decl_tokens: Vec<DcChar>,
}

fn set_top_decl_pub(tokens: &[DcChar], is_pub: bool) -> Result<Vec<DcChar>> {
    let head = *tokens.first().context("Empty TopDecl tokens")?;
    let mut out = tokens.to_vec();
    if head == DC_DECLARE_CONST || head == DC_DECLARE_PUB {
        *out.get_mut(0).context("Missing TopValue head slot")? = if is_pub {
            DC_DECLARE_PUB
        } else {
            DC_DECLARE_CONST
        };
        return Ok(out);
    }
    if head == DC_DECLARE_BRAND_TYPE
        || head == DC_BEGIN_POSITIONAL_STRUCT_DECL
        || head == DC_BEGIN_NAMED_STRUCT_DECL
        || head == DC_BEGIN_ENUM_DECL
        || head == DC_BEGIN_ROUTINE_DECL
    {
        *out.get_mut(1).context("Missing TopDecl is_pub slot")? = if is_pub {
            DC_BOOLEAN_TRUE
        } else {
            DC_BOOLEAN_FALSE
        };
        return Ok(out);
    }
    bail!("Unsupported TopDecl head {head} in set_top_decl_pub")
}

fn decl_signature_uses_buf(tokens: &[DcChar]) -> Result<bool> {
    let head = *tokens.first().context("Empty TopDecl tokens")?;
    let mut dummy = Vec::new();
    if head == DC_BEGIN_POSITIONAL_STRUCT_DECL
        || head == DC_BEGIN_NAMED_STRUCT_DECL
        || head == DC_BEGIN_ENUM_DECL
        || head == DC_DECLARE_BRAND_TYPE
    {
        return Ok(tokens.contains(&DC_STAGEL_BUF_TYPE));
    }
    if head == DC_DECLARE_CONST || head == DC_DECLARE_PUB {
        let (_, ty_start) = skip_atom_or_opt_dc(tokens, 1)?;
        let ty_end = skip_token_dc_type(tokens, ty_start, &mut dummy)?;
        return Ok(tokens
            .get(ty_start..ty_end)
            .is_some_and(|s| s.contains(&DC_STAGEL_BUF_TYPE)));
    }
    if head == DC_BEGIN_ROUTINE_DECL {
        let (_, ty_start) = skip_atom_or_opt_dc(tokens, 2)?;
        let ident_start = skip_token_dc_type(tokens, ty_start, &mut dummy)?;
        if tokens
            .get(ty_start..ident_start)
            .is_some_and(|s| s.contains(&DC_STAGEL_BUF_TYPE))
        {
            return Ok(true);
        }
        let (_, mut cur) = skip_ident_or_atom_dc(tokens, ident_start)?;
        while matches!(
            tokens.get(cur),
            Some(&DC_ROUTINE_PARAM | &DC_PARAM_SLURPY)
        ) {
            let p_ty_start = cur.saturating_add(1);
            let p_ty_end = skip_token_dc_type(tokens, p_ty_start, &mut dummy)?;
            if tokens
                .get(p_ty_start..p_ty_end)
                .is_some_and(|s| s.contains(&DC_STAGEL_BUF_TYPE))
            {
                return Ok(true);
            }
            let (_, next_cur) = skip_ident_or_atom_dc(tokens, p_ty_end)?;
            cur = next_cur;
        }
        return Ok(false);
    }
    Ok(false)
}

fn collect_decl_signature_dc_refs(tokens: &[DcChar]) -> Result<Vec<DcChar>> {
    let head = *tokens.first().context("Empty TopDecl tokens")?;
    let mut refs = Vec::new();
    if head == DC_DECLARE_BRAND_TYPE {
        let (_, ty_start) = skip_atom_or_opt_dc(tokens, 3)?;
        let _ = skip_token_dc_type(tokens, ty_start, &mut refs)?;
        return Ok(refs);
    }
    if head == DC_DECLARE_CONST || head == DC_DECLARE_PUB {
        let (_, ty_start) = skip_atom_or_opt_dc(tokens, 1)?;
        let _ = skip_token_dc_type(tokens, ty_start, &mut refs)?;
        return Ok(refs);
    }
    if head == DC_BEGIN_ROUTINE_DECL {
        let (_, ty_start) = skip_atom_or_opt_dc(tokens, 2)?;
        let ident_start = skip_token_dc_type(tokens, ty_start, &mut refs)?;
        let (_, mut cur) = skip_ident_or_atom_dc(tokens, ident_start)?;
        while matches!(
            tokens.get(cur),
            Some(&DC_ROUTINE_PARAM | &DC_PARAM_SLURPY)
        ) {
            let p_ty_start = cur.saturating_add(1);
            let p_ty_end = skip_token_dc_type(tokens, p_ty_start, &mut refs)?;
            let (_, next_cur) = skip_ident_or_atom_dc(tokens, p_ty_end)?;
            cur = next_cur;
        }
        return Ok(refs);
    }
    if head == DC_BEGIN_POSITIONAL_STRUCT_DECL
        || head == DC_BEGIN_NAMED_STRUCT_DECL
        || head == DC_BEGIN_ENUM_DECL
    {
        return collect_refs_in_decl_slice(tokens);
    }
    Ok(refs)
}

const STAGEL_PRIMITIVE_FORMATS: &[FormatId] = &[
    FormatId::Boolean,
    FormatId::U8,
    FormatId::I32,
    FormatId::U32,
    FormatId::I64,
    FormatId::U64,
    FormatId::Void,
    FormatId::Never,
];

const STAGER_ONLY_PRIMITIVE_FORMATS: &[FormatId] = &[
    FormatId::I128,
    FormatId::U128,
    FormatId::Integer,
    FormatId::Rational,
    FormatId::DcMixed,
];

const STAGEL_INT_LITERAL_FORMATS: &[FormatId] = &[
    FormatId::U8,
    FormatId::U32,
    FormatId::U64,
    FormatId::I32,
    FormatId::I64,
];

const STAGER_ONLY_INT_LITERAL_FORMATS: &[FormatId] = &[
    FormatId::U128,
    FormatId::I128,
    FormatId::Integer,
];

const STAGER_ONLY_TYPE_ROLES: &[DcRole] = &[
    DcRole::TypeOption,
    DcRole::TypeResult,
    DcRole::TypeError,
    DcRole::TypeView,
    DcRole::TypeCursor,
    DcRole::TypeNominal,
    DcRole::TypeString,
    DcRole::TypeAtomDc,
];

const STAGER_ONLY_EXPR_ROLES: &[DcRole] = &[
    DcRole::BeginLiteral,
    DcRole::ErrorTagValue,
    DcRole::BeginNamedStructValue,
    DcRole::EnumVariantValue,
    DcRole::OptionNoneValue,
    DcRole::OptionSomeValue,
    DcRole::ResultOkValue,
    DcRole::ResultErrValue,
    DcRole::GetNamedFieldOp,
    DcRole::WithNamedFieldOp,
    DcRole::WrapNominalOp,
    DcRole::UnwrapNominalOp,
    DcRole::BeginMatch,
    DcRole::PropagateOp,
    DcRole::TotalConvertOp,
    DcRole::TotalAddOp,
    DcRole::TotalSubOp,
    DcRole::TotalMulOp,
    DcRole::TotalDivOp,
    DcRole::TotalModOp,
    DcRole::TotalTruncRemOp,
    DcRole::TotalNegOp,
    DcRole::TotalShlOp,
    DcRole::TotalShrOp,
    DcRole::TotalSeqGetOp,
    DcRole::TotalSeqSliceOp,
    DcRole::TotalBufSetOp,
    DcRole::OptionIsSomeOp,
    DcRole::OptionIsNoneOp,
    DcRole::ResultIsOkOp,
    DcRole::ResultIsErrOp,
    DcRole::UnwrapOrOp,
    DcRole::OptionOkOrOp,
    DcRole::ByteLenOp,
    DcRole::MakeRatOp,
    DcRole::DcFromU128Op,
    DcRole::U128FromDcOp,
    DcRole::DcsFromSOp,
    DcRole::SFromDcsOp,
    DcRole::SeqExplodeOp,
    DcRole::SeqImplodeOp,
];

struct TokenDialectScanner<'a> {
    seed_graph: &'a SeedGraphIndex,
    tokens: &'a [DcChar],
    pos: usize,
}

impl TokenDialectScanner<'_> {
    fn peek(&self) -> Option<DcChar> {
        self.tokens.get(self.pos).copied()
    }

    fn next(&mut self, ctx_msg: &str) -> Result<DcChar> {
        let tok = self.peek().with_context(|| {
            format!("Unexpected EOF scanning Token-Dc dialect ({ctx_msg})")
        })?;
        self.pos = self.pos.saturating_add(1);
        Ok(tok)
    }

    fn fills(&self, tok: DcChar, role: DcRole) -> bool {
        self.seed_graph
            .token_fills_canonical_or_equiv_role(tok.to_u128(), role)
    }

    fn peek_fills(&self, role: DcRole) -> bool {
        self.peek().is_some_and(|t| self.fills(t, role))
    }

    fn consume_if(&mut self, role: DcRole) -> bool {
        if self.peek_fills(role) {
            self.pos = self.pos.saturating_add(1);
            true
        } else {
            false
        }
    }

    fn expect_role(&mut self, role: DcRole, ctx_msg: &str) -> Result<()> {
        let tok = self.next(ctx_msg)?;
        ensure!(self.fills(tok, role), "{ctx_msg}, found {tok}");
        Ok(())
    }

    fn matches_fmt(&self, tok: DcChar, fmt: FormatId) -> Result<bool> {
        let fmt_dc = super::dc_tokens::format_dc_char_opt(fmt)?;
        Ok(self
            .seed_graph
            .tokens_are_equiv(tok.to_u128(), fmt_dc.to_u128()))
    }

    fn skip_comments(&mut self) -> Result<()> {
        while let Some(tok) = self.peek() {
            let close_role = if self.fills(tok, DcRole::BeginSingleLineComment)
                || self.fills(tok, DcRole::BeginSingleLineCommentNewLine)
            {
                Some(DcRole::EndSingleLineComment)
            } else if self.fills(tok, DcRole::BeginBlockComment)
                || self.fills(tok, DcRole::BeginBlockCommentNewLine)
            {
                Some(DcRole::EndBlockComment)
            } else {
                None
            };
            let Some(end_role) = close_role else {
                break;
            };
            self.pos = self.pos.saturating_add(1);
            let mut closed = false;
            while let Some(inner) = self.peek() {
                if self.fills(inner, DcRole::Escape)
                    || self.fills(inner, DcRole::QuoteFollowingDcAsAtom)
                {
                    self.pos = skip_escape_at(self.tokens, self.pos)?;
                    continue;
                }
                self.pos = self.pos.saturating_add(1);
                if self.fills(inner, end_role) {
                    closed = true;
                    break;
                }
            }
            ensure!(closed, "Unclosed comment frame in Token-Dc stream");
        }
        Ok(())
    }

    fn skip_bool(&mut self, ctx_msg: &str) -> Result<()> {
        let tok = self.next(ctx_msg)?;
        ensure!(
            self.fills(tok, DcRole::BooleanTrue)
                || self.fills(tok, DcRole::BooleanFalse),
            "Expected boolean Token Dc ({ctx_msg}), found {tok}"
        );
        Ok(())
    }

    fn skip_opt_atom_dc(&mut self) -> Result<()> {
        let (_, next_pos) = skip_atom_or_opt_dc(self.tokens, self.pos)?;
        self.pos = next_pos;
        Ok(())
    }

    fn skip_ident(&mut self) -> Result<()> {
        let tok = self.peek().context("Expected Dc 270 BeginIdentifier")?;
        ensure!(
            self.fills(tok, DcRole::BeginIdentifier),
            "Expected Dc 270 BeginIdentifier, found {tok}"
        );
        self.pos = skip_escaped_frame(self.tokens, self.pos, DC_END_IDENTIFIER)?;
        Ok(())
    }

    fn skip_sym_target(&mut self) -> Result<()> {
        let (_, next_pos) = skip_ident_or_atom_dc(self.tokens, self.pos)?;
        self.pos = next_pos;
        Ok(())
    }

    fn read_u64_numeral(&mut self, ctx_msg: &str) -> Result<u64> {
        self.expect_role(DcRole::BeginNumber, ctx_msg)?;
        let fmt_tok = self.next("Expected f199 Integer format in numeral")?;
        ensure!(
            self.matches_fmt(fmt_tok, FormatId::Integer)?,
            "Expected f199 Integer format in {ctx_msg}, found {fmt_tok}"
        );
        ensure!(
            !self.peek_fills(DcRole::Negative),
            "Unexpected negative sign in unsigned {ctx_msg}"
        );
        let mut val = 0u64;
        let mut digits = 0usize;
        let mut closed = false;
        while let Some(tok) = self.peek() {
            self.pos = self.pos.saturating_add(1);
            if self.fills(tok, DcRole::EndNumber) {
                closed = true;
                break;
            }
            let sid = tok
                .to_u128()
                .checked_sub(ctb_utilities::dc_char::SHORT_DC_REGION_START)
                .and_then(|d| u64::try_from(d).ok())
                .context("Invalid Base64 digit token in numeral")?;
            ensure!(
                (127..=190).contains(&sid),
                "Invalid Base64 digit Short Dc {sid} in {ctx_msg}"
            );
            let dig = sid.saturating_sub(127);
            val = val
                .checked_mul(64)
                .and_then(|v| v.checked_add(dig))
                .context("Overflow in unsigned u64 numeral")?;
            digits = digits.saturating_add(1);
        }
        ensure!(closed && digits > 0, "Malformed Dc 6..7 numeral ({ctx_msg})");
        Ok(val)
    }

    fn peek_starts_any_type(&self) -> bool {
        let Some(tok) = self.peek() else {
            return false;
        };
        tok.is_format()
            || self.fills(tok, DcRole::BeginTypeDef)
            || self.fills(tok, DcRole::StagelListType)
            || self.fills(tok, DcRole::StagelBufType)
            || self.fills(tok, DcRole::TypeTuple)
            || self.fills(tok, DcRole::TypeStruct)
            || STAGER_ONLY_TYPE_ROLES.iter().any(|&r| self.fills(tok, r))
    }

    fn skip_general_or_scan_type(&mut self) -> Result<bool> {
        let tok = self.peek().context("Expected type header token")?;
        if self.fills(tok, DcRole::BeginTypeDef) {
            let mut depth = 1usize;
            self.pos = self.pos.saturating_add(1);
            while depth > 0 {
                let t = self.next("Unclosed Dc 262..263 type definition")?;
                if self.fills(t, DcRole::Escape)
                    || self.fills(t, DcRole::QuoteFollowingDcAsAtom)
                {
                    self.pos =
                        skip_escape_at(self.tokens, self.pos.saturating_sub(1))?;
                    continue;
                }
                if self.fills(t, DcRole::BeginTypeDef) {
                    depth = depth.saturating_add(1);
                } else if self.fills(t, DcRole::EndTypeDef) {
                    depth = depth.saturating_sub(1);
                }
            }
            return Ok(false);
        }
        self.scan_type()
    }

    fn scan_type(&mut self) -> Result<bool> {
        self.skip_comments()?;
        let tok = self.next("Expected StageL/StageR type token")?;
        if STAGER_ONLY_TYPE_ROLES.iter().any(|&r| self.fills(tok, r)) {
            return Ok(true);
        }
        for &sr_fmt in STAGER_ONLY_PRIMITIVE_FORMATS {
            if self.matches_fmt(tok, sr_fmt)? {
                return Ok(true);
            }
        }
        if self.fills(tok, DcRole::BeginTypeDef) {
            if self.scan_type()? {
                return Ok(true);
            }
            self.expect_role(DcRole::EndTypeDef, "Expected Dc 263 EndTypeDef")?;
            return Ok(false);
        }
        if self.fills(tok, DcRole::StagelListType)
            || self.fills(tok, DcRole::StagelBufType)
        {
            return self.scan_type();
        }
        if self.fills(tok, DcRole::TypeStruct) {
            self.skip_sym_target()?;
            return Ok(false);
        }
        if self.fills(tok, DcRole::TypeTuple) {
            self.expect_role(
                DcRole::BeginList,
                "Expected Dc 310 BeginList after TypeTuple",
            )?;
            self.skip_comments()?;
            if self.peek_fills(DcRole::BeginNumber) {
                let _ = self.read_u64_numeral("TypeTuple length")?;
            }
            if self.skip_general_or_scan_type()? {
                return Ok(true);
            }
            let mut expect_elem = true;
            loop {
                self.skip_comments()?;
                let _ = self.peek().context("Unclosed Dc 310 TypeTuple")?;
                if self.consume_if(DcRole::EndList) {
                    break;
                }
                if self.consume_if(DcRole::ListElementSeparator) {
                    ensure!(!expect_elem, "Unexpected Dc 312 in TypeTuple");
                    expect_elem = true;
                    continue;
                }
                ensure!(expect_elem, "Missing Dc 312 in TypeTuple");
                if self.scan_type()? {
                    return Ok(true);
                }
                expect_elem = false;
            }
            return Ok(false);
        }
        for &sl_fmt in STAGEL_PRIMITIVE_FORMATS {
            if self.matches_fmt(tok, sl_fmt)? {
                return Ok(false);
            }
        }
        bail!("Unrecognized StageL/StageR type Token Dc {tok}")
    }

    fn scan_params(&mut self) -> Result<bool> {
        loop {
            self.skip_comments()?;
            if self.peek_fills(DcRole::ParamSlurpy) {
                return Ok(true);
            }
            if !self.consume_if(DcRole::RoutineParam) {
                return Ok(false);
            }
            if self.scan_type()? {
                return Ok(true);
            }
            self.skip_ident()?;
        }
    }

    fn scan_test_block(&mut self) -> Result<bool> {
        self.expect_role(DcRole::BeginTestBlock, "Expected Dc 2206")?;
        loop {
            self.skip_comments()?;
            let tok =
                self.next("Expected Dc 2208 BeginTestCase or Dc 2207 EndTestBlock")?;
            if self.fills(tok, DcRole::EndTestBlock) {
                return Ok(false);
            }
            ensure!(
                self.fills(tok, DcRole::BeginTestCase),
                "Expected Dc 2208 BeginTestCase, found {tok}"
            );
            loop {
                self.skip_comments()?;
                if self.consume_if(DcRole::TestExpectedOut) {
                    break;
                }
                if self.scan_expr()? {
                    return Ok(true);
                }
            }
            self.skip_comments()?;
            if !self.consume_if(DcRole::OptionalAbsent)
                && !self.consume_if(DcRole::FaultTrap)
                && self.scan_expr()?
            {
                return Ok(true);
            }
            self.skip_comments()?;
            self.expect_role(DcRole::EndTestCase, "Expected Dc 2210 EndTestCase")?;
        }
    }

    fn scan_anon_routine(&mut self) -> Result<bool> {
        self.expect_role(DcRole::BeginRoutine, "Expected Dc 2240 BeginRoutine")?;
        if self.scan_type()? || self.scan_params()? || self.scan_expr()? {
            return Ok(true);
        }
        self.skip_comments()?;
        self.expect_role(DcRole::EndRoutine, "Expected Dc 2241 EndRoutine")?;
        Ok(false)
    }

    fn scan_routine_decl(&mut self) -> Result<bool> {
        self.expect_role(
            DcRole::BeginRoutineDecl,
            "Expected Dc 2203 BeginRoutineDecl",
        )?;
        self.skip_bool("Dc 2203 visibility")?;
        self.skip_opt_atom_dc()?;
        if self.scan_type()? {
            return Ok(true);
        }
        self.skip_ident()?;
        if self.scan_params()? {
            return Ok(true);
        }
        loop {
            self.skip_comments()?;
            if !self.peek_fills(DcRole::BeginTestBlock) {
                break;
            }
            if self.scan_test_block()? {
                return Ok(true);
            }
        }
        if self.scan_expr()? {
            return Ok(true);
        }
        self.skip_comments()?;
        self.expect_role(
            DcRole::EndRoutineDecl,
            "Expected Dc 2204 EndRoutineDecl",
        )?;
        Ok(false)
    }

    fn scan_top_decl(&mut self) -> Result<bool> {
        self.skip_comments()?;
        let tok = self.peek().context("Expected top-level declaration Token Dc")?;
        if self.fills(tok, DcRole::DeclareBrandType)
            || self.fills(tok, DcRole::BeginNamedStructDecl)
            || self.fills(tok, DcRole::BeginEnumDecl)
        {
            return Ok(true);
        }
        if self.fills(tok, DcRole::DeclarePub)
            || self.fills(tok, DcRole::DeclareConst)
        {
            self.pos = self.pos.saturating_add(1);
            self.skip_opt_atom_dc()?;
            if self.scan_type()? {
                return Ok(true);
            }
            self.skip_ident()?;
            return self.scan_expr();
        }
        if self.fills(tok, DcRole::BeginPositionalStructDecl) {
            self.pos = self.pos.saturating_add(1);
            self.skip_bool("Dc 2217 visibility")?;
            self.skip_opt_atom_dc()?;
            self.skip_ident()?;
            loop {
                self.skip_comments()?;
                let _ = self.peek().context("Unclosed Dc 2217 struct decl")?;
                if self.consume_if(DcRole::EndPositionalStructDecl) {
                    return Ok(false);
                }
                if self.scan_type()? {
                    return Ok(true);
                }
            }
        }
        if self.fills(tok, DcRole::BeginRoutineDecl) {
            return self.scan_routine_decl();
        }
        bail!("Unexpected top-level Token Dc {tok} in TokenDialectScanner")
    }

    fn scan_expr(&mut self) -> Result<bool> {
        self.skip_comments()?;
        let tok = self.peek().context("Expected expression Token Dc")?;
        if STAGER_ONLY_EXPR_ROLES.iter().any(|&r| self.fills(tok, r)) {
            return Ok(true);
        }
        if self.fills(tok, DcRole::BooleanTrue)
            || self.fills(tok, DcRole::BooleanFalse)
            || self.fills(tok, DcRole::BreakLoop)
            || self.fills(tok, DcRole::ContinueLoop)
            || self.fills(tok, DcRole::FaultTrap)
            || self.fills(tok, DcRole::NoOp)
        {
            self.pos = self.pos.saturating_add(1);
            return Ok(false);
        }
        if self.fills(tok, DcRole::BeginNumber) {
            self.pos = self.pos.saturating_add(1);
            let fmt_tok = self.next("Expected format token after Dc 6")?;
            let _ = self.consume_if(DcRole::Negative);
            let mut closed = false;
            let mut digits = 0usize;
            while let Some(d) = self.peek() {
                self.pos = self.pos.saturating_add(1);
                if self.fills(d, DcRole::EndNumber) {
                    closed = true;
                    break;
                }
                digits = digits.saturating_add(1);
            }
            ensure!(closed && digits > 0, "Malformed Dc 6..7 number literal");
            for &sr_fmt in STAGER_ONLY_INT_LITERAL_FORMATS {
                if self.matches_fmt(fmt_tok, sr_fmt)? {
                    return Ok(true);
                }
            }
            for &sl_fmt in STAGEL_INT_LITERAL_FORMATS {
                if self.matches_fmt(fmt_tok, sl_fmt)? {
                    return Ok(false);
                }
            }
            bail!("Unrecognized integer format {fmt_tok} in Dc 6..7 literal");
        }
        if self.fills(tok, DcRole::StartEncapsulationBinary) {
            self.pos = skip_escaped_frame(
                self.tokens,
                self.pos,
                DC_END_ENCAPSULATION_BINARY,
            )?;
            return Ok(false);
        }
        if self.fills(tok, DcRole::BeginStagelList) {
            self.pos = self.pos.saturating_add(1);
            if self.scan_type()? {
                return Ok(true);
            }
            loop {
                self.skip_comments()?;
                if self.consume_if(DcRole::EndStagelList) {
                    return Ok(false);
                }
                if self.scan_expr()? {
                    return Ok(true);
                }
            }
        }
        if self.fills(tok, DcRole::BeginTuple) {
            self.pos = self.pos.saturating_add(1);
            let arity = usize::try_from(self.read_u64_numeral("TupleNew arity")?)
                .context("Tuple arity exceeds usize")?;
            let mut skipped_types = 0usize;
            while skipped_types < arity {
                self.skip_comments()?;
                if !self.peek_starts_any_type() {
                    break;
                }
                if self.skip_general_or_scan_type()? {
                    return Ok(true);
                }
                skipped_types = skipped_types.saturating_add(1);
            }
            for idx in 0..arity {
                self.skip_comments()?;
                if idx > 0 {
                    self.expect_role(
                        DcRole::ListElementSeparator,
                        "Expected Dc 312 in TupleNew",
                    )?;
                }
                if self.scan_expr()? {
                    return Ok(true);
                }
            }
            self.skip_comments()?;
            self.expect_role(DcRole::EndTuple, "Expected Dc 2216 EndTuple")?;
            return Ok(false);
        }
        if self.fills(tok, DcRole::BeginPositionalStructValue) {
            self.pos = self.pos.saturating_add(1);
            self.skip_sym_target()?;
            loop {
                self.skip_comments()?;
                let _ = self.peek().context("Unclosed Dc 2219 struct value")?;
                if self.consume_if(DcRole::EndPositionalStructValue) {
                    return Ok(false);
                }
                if self.scan_expr()? {
                    return Ok(true);
                }
            }
        }
        if self.fills(tok, DcRole::GetPositionalFieldOp) {
            self.pos = self.pos.saturating_add(1);
            if self.scan_expr()? {
                return Ok(true);
            }
            self.skip_comments()?;
            let _ = self.read_u64_numeral("Positional field index")?;
            return Ok(false);
        }
        if self.fills(tok, DcRole::WithPositionalFieldOp) {
            self.pos = self.pos.saturating_add(1);
            if self.scan_expr()? {
                return Ok(true);
            }
            self.skip_comments()?;
            let _ = self.read_u64_numeral("Positional with index")?;
            return self.scan_expr();
        }
        if self.fills(tok, DcRole::StagelBufNew) {
            self.pos = self.pos.saturating_add(1);
            if self.scan_type()? {
                return Ok(true);
            }
            return self.scan_expr();
        }
        if self.fills(tok, DcRole::TypedValueRef) {
            self.pos = self.pos.saturating_add(1);
            if !self.consume_if(DcRole::OptionalAbsent) && self.scan_type()? {
                return Ok(true);
            }
            self.skip_sym_target()?;
            return Ok(false);
        }
        if self.fills(tok, DcRole::DeclareLet) {
            self.pos = self.pos.saturating_add(1);
            if self.scan_type()? {
                return Ok(true);
            }
            self.skip_ident()?;
            self.skip_comments()?;
            if self.consume_if(DcRole::OptionalAbsent) {
                return Ok(false);
            }
            return self.scan_expr();
        }
        if self.fills(tok, DcRole::DeclareConst) {
            self.pos = self.pos.saturating_add(1);
            self.skip_opt_atom_dc()?;
            if self.scan_type()? {
                return Ok(true);
            }
            self.skip_ident()?;
            return self.scan_expr();
        }
        if self.fills(tok, DcRole::AssignSet) {
            self.pos = self.pos.saturating_add(1);
            if !self.consume_if(DcRole::OptionalAbsent) && self.scan_type()? {
                return Ok(true);
            }
            self.skip_ident()?;
            return self.scan_expr();
        }
        if self.fills(tok, DcRole::BeginRoutineDecl) {
            return self.scan_routine_decl();
        }
        if self.fills(tok, DcRole::BeginRoutine) {
            return self.scan_anon_routine();
        }
        if self.fills(tok, DcRole::BeginRoutineCall) {
            self.pos = self.pos.saturating_add(1);
            self.skip_comments()?;
            if self.peek_fills(DcRole::BeginRoutine) {
                if self.scan_anon_routine()? {
                    return Ok(true);
                }
            } else {
                self.skip_sym_target()?;
            }
            loop {
                self.skip_comments()?;
                if self.consume_if(DcRole::EndRoutineCall) {
                    return Ok(false);
                }
                if self.scan_expr()? {
                    return Ok(true);
                }
            }
        }
        if self.fills(tok, DcRole::BeginCodeBlock) {
            self.pos = self.pos.saturating_add(1);
            loop {
                self.skip_comments()?;
                let _ = self.peek().context("Unclosed Dc 2213 code block")?;
                if self.consume_if(DcRole::EndCodeBlock) {
                    return Ok(false);
                }
                if self.scan_expr()? {
                    return Ok(true);
                }
            }
        }
        if self.fills(tok, DcRole::IfConditional) {
            self.pos = self.pos.saturating_add(1);
            return Ok(
                self.scan_expr()? || self.scan_expr()? || self.scan_expr()?,
            );
        }
        if self.fills(tok, DcRole::WhileLoop) {
            self.pos = self.pos.saturating_add(1);
            return Ok(self.scan_expr()? || self.scan_expr()?);
        }
        if self.fills(tok, DcRole::ForEach) {
            self.pos = self.pos.saturating_add(1);
            if self.scan_type()? {
                return Ok(true);
            }
            self.skip_ident()?;
            return Ok(self.scan_expr()? || self.scan_expr()?);
        }
        if self.fills(tok, DcRole::ReturnRoutine) {
            self.pos = self.pos.saturating_add(1);
            self.skip_comments()?;
            if self.consume_if(DcRole::OptionalAbsent) {
                return Ok(false);
            }
            return self.scan_expr();
        }
        if self.fills(tok, DcRole::ConvertOp)
            || self.fills(tok, DcRole::BitcastOp)
        {
            self.pos = self.pos.saturating_add(1);
            return Ok(self.scan_expr()? || self.scan_type()?);
        }
        if super::dc_tokens::UNARY_OPS
            .iter()
            .any(|(_, _, r)| self.fills(tok, *r))
        {
            self.pos = self.pos.saturating_add(1);
            return self.scan_expr();
        }
        if super::dc_tokens::BINARY_OPS
            .iter()
            .any(|(_, _, r)| self.fills(tok, *r))
        {
            self.pos = self.pos.saturating_add(1);
            return Ok(self.scan_expr()? || self.scan_expr()?);
        }
        if super::dc_tokens::TERNARY_OPS
            .iter()
            .any(|(_, _, r)| self.fills(tok, *r))
        {
            self.pos = self.pos.saturating_add(1);
            return Ok(
                self.scan_expr()? || self.scan_expr()? || self.scan_expr()?,
            );
        }
        bail!("Unexpected Token Dc {tok} in StageL/StageR expression")
    }
}

/// Reports whether a comment-stripped graph Token-Dc decomposition uses any
/// StageR 3-only module, declaration, type, or expression constructs, scanning
/// Token Dcs directly against `seed_graph`'s `DcRole` and `FormatId` rules.
pub(crate) fn graph_tokens_use_stager(
    seed_graph: &SeedGraphIndex,
    stripped: &[DcChar],
) -> Result<bool> {
    let Some(&first) = stripped.first() else {
        return Ok(false);
    };
    if seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginStagerModule)
    {
        return Ok(true);
    }
    if seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginModule)
    {
        return Ok(false);
    }
    let mut scanner = TokenDialectScanner {
        seed_graph,
        tokens: stripped,
        pos: 0,
    };
    let uses_sr = if seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginRoutine)
    {
        scanner.scan_anon_routine()?
    } else {
        scanner.scan_top_decl()?
    };
    if !uses_sr {
        scanner.skip_comments()?;
        ensure!(
            scanner.pos == stripped.len(),
            "Unexpected trailing Token Dcs after pure StageL 3 item at index {}",
            scanner.pos
        );
    }
    Ok(uses_sr)
}

fn reconstruct_graph_decl_tokens(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
    override_name: Option<&str>,
    force_pub: bool,
) -> Result<Option<ReconstructedGraphDecl>> {
    let Some((_, raw_chars)) =
        seed_graph.resolve_stagel_decomposition_tokens(target_sh)?
    else {
        return Ok(None);
    };
    let target_dc = DcChar::from_u128(target_sh.to_global_id()?);
    let stripped = strip_comment_frames(&raw_chars);
    let Some(&first) = stripped.first() else {
        return Ok(None);
    };

    // Case 1: Standalone module decomposition (`Dc 2192..2193` or `Dc 2221..2222`).
    if seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginModule)
        || seed_graph.token_fills_canonical_or_equiv_role(
            first.0,
            DcRole::BeginStagerModule,
        )
    {
        let is_sr = seed_graph.token_fills_canonical_or_equiv_role(
            first.0,
            DcRole::BeginStagerModule,
        );
        // Extract the single matching top-level declaration inside the module.
        let scanned = scan_token_dc_module(&stripped)?;
        let mut pos = 1usize;
        if scanned.namespace.is_some() {
            let (_, np) = skip_filepath_frame(&stripped, pos.saturating_add(1))?;
            pos = np;
        } else {
            pos = pos.saturating_add(1);
        }
        while stripped.get(pos) == Some(&DC_BEGIN_USE_IMPORT) {
            let (_, mut cur) =
                skip_filepath_frame(&stripped, pos.saturating_add(1))?;
            while let Some(&t) = stripped.get(cur) {
                cur = cur.saturating_add(1);
                if t == DC_END_USE_IMPORT {
                    break;
                }
            }
            pos = cur;
        }
        let body_slice = stripped
            .get(pos..stripped.len().saturating_sub(1))
            .context("Module body slice bounds error")?;
        return patch_top_decl_tokens(
            seed_graph,
            body_slice,
            target_dc,
            override_name,
            force_pub,
            Some(is_sr),
        )
        .map(Some);
    }

    // Case 2: Pure anonymous routine value node (`Dc 2240..2241`).
    if seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginRoutine)
    {
        let is_stager = graph_tokens_use_stager(seed_graph, &stripped)?;
        let meta = seed_graph.resolve_stagel_routine_metadata(target_sh)?;
        let sp = super::ast::Span { line: 1, col: 1 };
        let allow_std = meta
            .home_namespace
            .as_ref()
            .and_then(|segs| segs.first())
            .is_some_and(|s| s == "std");
        let chosen_name = if let Some(ov) = override_name {
            ov.to_owned()
        } else if let Some(cand) = meta.name.as_deref()
            && check_routine_decl_ident(cand, sp, allow_std).is_ok()
        {
            cand.to_owned()
        } else {
            format!("__dc_{target_sh}")
        };
        let is_pub = force_pub || meta.is_pub;
        let mut dummy_refs = Vec::new();
        let ret_end = skip_token_dc_type(&stripped, 1, &mut dummy_refs)?;
        let ret_slice = stripped
            .get(1..ret_end)
            .context("Routine return type slice error")?;
        let rest_slice = stripped
            .get(ret_end..stripped.len().saturating_sub(1))
            .context("Routine params+body slice error")?;
        let patched_rest =
            replace_outer_self_refs_in_body(rest_slice, target_dc)?;

        let mut decl_tokens =
            Vec::with_capacity(stripped.len().saturating_add(16));
        decl_tokens.push(DC_BEGIN_ROUTINE_DECL);
        decl_tokens.push(if is_pub {
            DC_BOOLEAN_TRUE
        } else {
            DC_BOOLEAN_FALSE
        });
        push_atom_dc(&mut decl_tokens, target_dc);
        decl_tokens.extend_from_slice(ret_slice);
        push_identifier_tokens(&mut decl_tokens, &chosen_name)?;
        decl_tokens.extend_from_slice(&patched_rest);
        decl_tokens.push(DC_END_ROUTINE_DECL);

        return Ok(Some(ReconstructedGraphDecl {
            dc: target_dc,
            orig_is_pub: meta.is_pub,
            is_stager,
            sort_group: GraphDeclSortGroup::RoutineDecl,
            decl_tokens,
        }));
    }

    // Case 3: Top-level type or constant Token-Dc declaration.
    patch_top_decl_tokens(
        seed_graph,
        &stripped,
        target_dc,
        override_name,
        force_pub,
        None,
    )
    .map(Some)
}

fn patch_top_decl_tokens(
    seed_graph: &SeedGraphIndex,
    stripped: &[DcChar],
    target_dc: DcChar,
    override_name: Option<&str>,
    force_pub: bool,
    known_is_sr: Option<bool>,
) -> Result<ReconstructedGraphDecl> {
    let head = *stripped.first().context("Empty TopDecl Token-Dc slice")?;
    let mut dummy_refs = Vec::new();

    if head == DC_DECLARE_CONST || head == DC_DECLARE_PUB {
        let orig_is_pub = head == DC_DECLARE_PUB;
        let (_, ty_start) = skip_atom_or_opt_dc(stripped, 1)?;
        let ident_start =
            skip_token_dc_type(stripped, ty_start, &mut dummy_refs)?;
        let (_, expr_start) = skip_ident_or_atom_dc(stripped, ident_start)?;
        let mut out = Vec::with_capacity(stripped.len().saturating_add(8));
        out.push(if force_pub || orig_is_pub {
            DC_DECLARE_PUB
        } else {
            DC_DECLARE_CONST
        });
        push_atom_dc(&mut out, target_dc);
        out.extend_from_slice(
            stripped.get(ty_start..ident_start).context("Type slice")?,
        );
        if let Some(ov) = override_name {
            push_identifier_tokens(&mut out, ov)?;
        } else {
            out.extend_from_slice(
                stripped
                    .get(ident_start..expr_start)
                    .context("Ident slice")?,
            );
        }
        out.extend_from_slice(
            stripped.get(expr_start..).context("Value expr slice")?,
        );
        let is_stager = match known_is_sr {
            Some(v) => v,
            None => graph_tokens_use_stager(seed_graph, &out)?,
        };
        return Ok(ReconstructedGraphDecl {
            dc: target_dc,
            orig_is_pub,
            is_stager,
            sort_group: GraphDeclSortGroup::ValueDecl,
            decl_tokens: out,
        });
    }

    if head == DC_DECLARE_BRAND_TYPE {
        // `[2223, is_pub, is_opaque, opt_dc, inner_ty, ident]`
        let is_pub_tok = *stripped.get(1).context("Missing brand is_pub")?;
        let orig_is_pub = is_pub_tok == DC_BOOLEAN_TRUE;
        let is_opq_tok = *stripped.get(2).context("Missing brand is_opaque")?;
        let (_, ty_start) = skip_atom_or_opt_dc(stripped, 3)?;
        let ident_start =
            skip_token_dc_type(stripped, ty_start, &mut dummy_refs)?;
        let (_, tail_start) = skip_ident_or_atom_dc(stripped, ident_start)?;
        let mut out = Vec::with_capacity(stripped.len().saturating_add(8));
        out.push(DC_DECLARE_BRAND_TYPE);
        out.push(if force_pub {
            DC_BOOLEAN_TRUE
        } else {
            is_pub_tok
        });
        out.push(is_opq_tok);
        push_atom_dc(&mut out, target_dc);
        out.extend_from_slice(
            stripped.get(ty_start..ident_start).context("Inner ty")?,
        );
        if let Some(ov) = override_name {
            push_identifier_tokens(&mut out, ov)?;
        } else {
            out.extend_from_slice(
                stripped
                    .get(ident_start..tail_start)
                    .context("Brand ident")?,
            );
        }
        return Ok(ReconstructedGraphDecl {
            dc: target_dc,
            orig_is_pub,
            is_stager: true,
            sort_group: GraphDeclSortGroup::TypeDecl,
            decl_tokens: out,
        });
    }

    if head == DC_BEGIN_POSITIONAL_STRUCT_DECL
        || head == DC_BEGIN_NAMED_STRUCT_DECL
        || head == DC_BEGIN_ENUM_DECL
    {
        let is_pub_tok = *stripped.get(1).context("Missing type is_pub")?;
        let orig_is_pub = is_pub_tok == DC_BOOLEAN_TRUE;
        let (_, ident_start) = skip_atom_or_opt_dc(stripped, 2)?;
        let (_, rest_start) = skip_ident_or_atom_dc(stripped, ident_start)?;
        let mut out = Vec::with_capacity(stripped.len().saturating_add(8));
        out.push(head);
        out.push(if force_pub {
            DC_BOOLEAN_TRUE
        } else {
            is_pub_tok
        });
        push_atom_dc(&mut out, target_dc);
        if let Some(ov) = override_name {
            push_identifier_tokens(&mut out, ov)?;
        } else {
            out.extend_from_slice(
                stripped.get(ident_start..rest_start).context("Type ident")?,
            );
        }
        out.extend_from_slice(
            stripped.get(rest_start..).context("Type body slice")?,
        );
        let is_stager = if head != DC_BEGIN_POSITIONAL_STRUCT_DECL {
            true
        } else {
            match known_is_sr {
                Some(v) => v,
                None => graph_tokens_use_stager(seed_graph, &out)?,
            }
        };
        return Ok(ReconstructedGraphDecl {
            dc: target_dc,
            orig_is_pub,
            is_stager,
            sort_group: GraphDeclSortGroup::TypeDecl,
            decl_tokens: out,
        });
    }

    if head == DC_BEGIN_ROUTINE_DECL {
        let is_pub_tok = *stripped.get(1).context("Missing routine is_pub")?;
        let orig_is_pub = is_pub_tok == DC_BOOLEAN_TRUE;
        let (_, ty_start) = skip_atom_or_opt_dc(stripped, 2)?;
        let ident_start =
            skip_token_dc_type(stripped, ty_start, &mut dummy_refs)?;
        let (_, params_start) = skip_ident_or_atom_dc(stripped, ident_start)?;
        let mut out = Vec::with_capacity(stripped.len().saturating_add(8));
        out.push(DC_BEGIN_ROUTINE_DECL);
        out.push(if force_pub {
            DC_BOOLEAN_TRUE
        } else {
            is_pub_tok
        });
        push_atom_dc(&mut out, target_dc);
        out.extend_from_slice(
            stripped.get(ty_start..ident_start).context("Ret ty")?,
        );
        if let Some(ov) = override_name {
            push_identifier_tokens(&mut out, ov)?;
        } else {
            out.extend_from_slice(
                stripped
                    .get(ident_start..params_start)
                    .context("Routine ident")?,
            );
        }
        // Advance past formal `(Dc 2205 ty ident)*` and optional slurpy
        // `[Dc 274 Dc 2205 ty ident]` parameters, then strip any header
        // `(Dc 2206 .. Dc 2207)*` inline test blocks before copying the body
        // verbatim so `dc:2206` literals inside routine bodies are untouched.
        let mut cur = params_start;
        while stripped.get(cur) == Some(&DC_ROUTINE_PARAM) {
            let p_ty_end = skip_token_dc_type(
                stripped,
                cur.saturating_add(1),
                &mut dummy_refs,
            )?;
            let (_, next_cur) = skip_ident_or_atom_dc(stripped, p_ty_end)?;
            cur = next_cur;
        }
        if stripped.get(cur) == Some(&DC_PARAM_SLURPY) {
            ensure!(
                stripped.get(cur.saturating_add(1)) == Some(&DC_ROUTINE_PARAM),
                "Expected Dc 2205 RoutineParam after Dc 274 ParamSlurpy"
            );
            let p_ty_end = skip_token_dc_type(
                stripped,
                cur.saturating_add(2),
                &mut dummy_refs,
            )?;
            let (_, next_cur) = skip_ident_or_atom_dc(stripped, p_ty_end)?;
            cur = next_cur;
        }
        out.extend_from_slice(
            stripped
                .get(params_start..cur)
                .context("Routine params slice")?,
        );
        while stripped.get(cur) == Some(&crate::dc::DC_BEGIN_TEST_BLOCK) {
            cur = skip_test_block_frame(stripped, cur)?;
        }
        out.extend_from_slice(
            stripped
                .get(cur..)
                .context("Routine body and closing Dc 2204 slice")?,
        );
        let is_stager = match known_is_sr {
            Some(v) => v,
            None => graph_tokens_use_stager(seed_graph, &out)?,
        };
        return Ok(ReconstructedGraphDecl {
            dc: target_dc,
            orig_is_pub,
            is_stager,
            sort_group: GraphDeclSortGroup::RoutineDecl,
            decl_tokens: out,
        });
    }

    bail!("Unsupported StageL/StageR Token-Dc declaration head {head}")
}

fn wrap_module_tokens(
    is_stager: bool,
    namespace: Option<&[String]>,
    decls: &[ReconstructedGraphDecl],
) -> Result<Vec<DcChar>> {
    let mut ordered = decls.to_vec();
    ordered.sort_by_key(|d| d.sort_group);
    let mut out = Vec::new();
    out.push(if is_stager {
        DC_BEGIN_STAGER_MODULE
    } else {
        DC_BEGIN_MODULE
    });
    if let Some(segs) = namespace {
        out.push(DC_NAMESPACE_DECL);
        out.extend(encode_filepath_dc_tokens(segs)?);
    } else {
        out.push(DC_OPTIONAL_ABSENT);
    }
    for d in &ordered {
        out.extend_from_slice(&d.decl_tokens);
    }
    out.push(if is_stager {
        DC_END_STAGER_MODULE
    } else {
        DC_END_MODULE
    });
    Ok(out)
}

fn collect_refs_in_decl_slice(tokens: &[DcChar]) -> Result<Vec<DcChar>> {
    let wrapped = [
        &[DC_BEGIN_STAGER_MODULE, DC_OPTIONAL_ABSENT][..],
        tokens,
        &[DC_END_STAGER_MODULE][..],
    ]
    .concat();
    Ok(scan_token_dc_module(&wrapped)?.referenced_dcs)
}

fn tarjan_scc_order(
    node_count: usize,
    deps: &[Vec<usize>],
) -> Result<Vec<Vec<usize>>> {
    struct State {
        next_idx: usize,
        indices: Vec<Option<usize>>,
        lowlink: Vec<usize>,
        on_stack: Vec<bool>,
        stack: Vec<usize>,
        sccs: Vec<Vec<usize>>,
    }
    fn dfs(v: usize, deps: &[Vec<usize>], st: &mut State) -> Result<()> {
        let cur = st.next_idx;
        st.next_idx = st.next_idx.saturating_add(1);
        *st.indices.get_mut(v).context("Tarjan index")? = Some(cur);
        *st.lowlink.get_mut(v).context("Tarjan lowlink")? = cur;
        st.stack.push(v);
        *st.on_stack.get_mut(v).context("Tarjan on_stack")? = true;
        for &w in deps.get(v).context("Tarjan deps")? {
            if let Some(wi) = *st.indices.get(w).context("Tarjan neighbor")? {
                if *st.on_stack.get(w).context("Tarjan stack")? {
                    let low = st.lowlink.get_mut(v).context("Tarjan low")?;
                    *low = (*low).min(wi);
                }
            } else {
                dfs(w, deps, st)?;
                let w_low = *st.lowlink.get(w).context("Tarjan w_low")?;
                let low = st.lowlink.get_mut(v).context("Tarjan low")?;
                *low = (*low).min(w_low);
            }
        }
        if st.lowlink.get(v).copied() == st.indices.get(v).copied().flatten() {
            let mut comp = Vec::new();
            loop {
                let w = st.stack.pop().context("Empty Tarjan stack")?;
                *st.on_stack.get_mut(w).context("Tarjan pop")? = false;
                comp.push(w);
                if w == v {
                    break;
                }
            }
            st.sccs.push(comp);
        }
        Ok(())
    }
    let mut st = State {
        next_idx: 0,
        indices: vec![None; node_count],
        lowlink: vec![0; node_count],
        on_stack: vec![false; node_count],
        stack: Vec::with_capacity(node_count),
        sccs: Vec::new(),
    };
    for v in 0..node_count {
        if st.indices.get(v).copied().flatten().is_none() {
            dfs(v, deps, &mut st)?;
        }
    }
    Ok(st.sccs)
}

fn topo_sort_dag(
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

/// Assembled dependency + caller Token-Dc modules resolved against a
/// [`SeedGraphIndex`].
pub(crate) struct AssembledTokenWorkspace {
    /// Ordered `(is_caller, stage_rank_opt, is_stager, ns_opt, tokens)` list.
    pub(crate) ordered_modules:
        Vec<(bool, Option<u8>, bool, Option<String>, Vec<DcChar>)>,
}

/// Resolves transitive `use` namespaces and `dc/<shorthand>` Token-Dc
/// decompositions from `seed_graph` for `caller_modules` (`(stage_rank_opt, tokens)`),
/// returning topologically ordered raw Token-Dc modules (`Dc 2192..2193` and
/// `Dc 2221..2222`).
pub(crate) fn assemble_token_dc_workspace_with_seed_graph(
    caller_modules: &[(Option<u8>, Vec<DcChar>)],
    seed_graph: &SeedGraphIndex,
) -> Result<AssembledTokenWorkspace> {
    let mut scanned_callers = Vec::with_capacity(caller_modules.len());
    let mut caller_ns_set = HashSet::new();
    let mut caller_defined_dcs = HashSet::new();
    let mut allow_stager_deps = false;
    for (rank, toks) in caller_modules {
        let sc = scan_token_dc_module(toks)?;
        if sc.is_stager || *rank != Some(1) {
            allow_stager_deps = true;
        }
        if let Some(ref ns) = sc.namespace {
            caller_ns_set.insert(ns.join("/"));
        }
        caller_defined_dcs.extend(sc.defined_dcs.iter().copied());
        scanned_callers.push((*rank, sc));
    }
    if scanned_callers.iter().all(|(r, sc)| !sc.is_stager && r.is_none()) {
        // Pure StageL 3 callers (`sl3` -> `f1680`) must exclude Stage 2 `.sr3` strata.
        allow_stager_deps = false;
    }

    // 1. Discover external `use` namespaces and transitive `dc/<shorthand>` items.
    let mut raw_ns_items: Vec<(String, ReconstructedGraphDecl)> = Vec::new();
    let mut ns_segments_by_key: HashMap<String, Vec<String>> = HashMap::new();
    let mut standalone_decls: BTreeMap<u128, ReconstructedGraphDecl> =
        BTreeMap::new();
    let mut loaded_external_ns: HashSet<String> = HashSet::new();
    let mut visited_dcs: HashSet<DcChar> = HashSet::new();
    let mut ns_queue: VecDeque<(Vec<String>, String)> = VecDeque::new();
    let mut dc_queue: VecDeque<DcChar> = VecDeque::new();

    for (_, sc) in &scanned_callers {
        // Reason for fallback: anonymous modules format as '<anonymous>' in diagnostics.
        let diag_ns = sc
            .namespace
            .as_ref()
            .map(|s| s.join("/"))
            .unwrap_or_else(|| String::from("<anonymous>"));
        for u in &sc.uses {
            let u_key = u.join("/");
            if !caller_ns_set.contains(&u_key) {
                ns_queue.push_back((u.clone(), diag_ns.clone()));
            } else if !seed_graph.resolve_stagel_namespace_exports(u)?.is_empty()
            {
                // Multi-stage overlay where caller overlays an existing graph namespace.
                ns_queue.push_back((u.clone(), diag_ns.clone()));
            }
        }
        for &dc in &sc.referenced_dcs {
            if !caller_defined_dcs.contains(&dc) {
                dc_queue.push_back(dc);
            }
        }
    }

    while !ns_queue.is_empty() || !dc_queue.is_empty() {
        while let Some((ns_segs, caller_diag)) = ns_queue.pop_front() {
            let ns_key = ns_segs.join("/");
            if !loaded_external_ns.insert(ns_key.clone()) {
                continue;
            }
            let exports_map =
                seed_graph.resolve_stagel_namespace_exports(&ns_segs)?;
            if exports_map.is_empty() {
                bail!(
                    "Unresolved 'use {ns_key}:' import in module {caller_diag}"
                );
            }
            ns_segments_by_key.insert(ns_key.clone(), ns_segs.clone());
            let mut added_any = false;
            let mut skipped_stager = false;
            for (export_name, sh_list) in exports_map {
                for sh in sh_list {
                    let gid = sh.to_global_id()?;
                    let dc = DcChar::from_u128(gid);
                    if caller_defined_dcs.contains(&dc) {
                        added_any = true;
                        continue;
                    }
                    visited_dcs.insert(dc);
                    let mut decl = reconstruct_graph_decl_tokens(
                        seed_graph,
                        sh,
                        Some(&export_name),
                        true,
                    )?
                    .with_context(|| {
                        format!(
                            "Exported symbol '{export_name}' ({sh}) in '{ns_key}' has no active StageL/StageR decomposition"
                        )
                    })?;
                    decl.orig_is_pub = true;
                    if decl.is_stager && !allow_stager_deps {
                        skipped_stager = true;
                        continue;
                    }
                    for r_dc in collect_refs_in_decl_slice(&decl.decl_tokens)? {
                        if !caller_defined_dcs.contains(&r_dc)
                            && !visited_dcs.contains(&r_dc)
                        {
                            dc_queue.push_back(r_dc);
                        }
                    }
                    raw_ns_items.push((ns_key.clone(), decl));
                    added_any = true;
                }
            }
            if !added_any && skipped_stager {
                bail!(
                    "Namespace '{ns_key}' imported by {caller_diag} only exports StageR 3 items, which cannot be used by a StageL 3 caller"
                );
            }
        }

        while let Some(dc) = dc_queue.pop_front() {
            if caller_defined_dcs.contains(&dc) || !visited_dcs.insert(dc) {
                continue;
            }
            let sh = DcShorthand::from_global_id(dc.to_u128());
            if let Some(home_segs) =
                seed_graph.resolve_stagel_entity_namespace(sh)?
            {
                let ns_key = home_segs.join("/");
                if !loaded_external_ns.contains(&ns_key) {
                    ns_queue.push_back((home_segs, format!("dc/{sh}")));
                    visited_dcs.remove(&dc);
                    dc_queue.push_back(dc);
                    break;
                }
            }
            let meta = seed_graph.resolve_stagel_routine_metadata(sh)?;
            let Some(decl) =
                reconstruct_graph_decl_tokens(seed_graph, sh, None, false)?
            else {
                continue;
            };
            if decl.is_stager && !allow_stager_deps {
                bail!(
                    "StageR 3 graph item 'dc/{sh}' cannot be referenced by a StageL 3 module"
                );
            }
            for r_dc in collect_refs_in_decl_slice(&decl.decl_tokens)? {
                if !caller_defined_dcs.contains(&r_dc)
                    && !visited_dcs.contains(&r_dc)
                {
                    dc_queue.push_back(r_dc);
                }
            }
            if let Some(home_segs) = meta.home_namespace {
                let ns_key = home_segs.join("/");
                ns_segments_by_key
                    .entry(ns_key.clone())
                    .or_insert(home_segs);
                if !raw_ns_items.iter().any(|(k, d)| k == &ns_key && d.dc == dc)
                {
                    raw_ns_items.push((ns_key, decl));
                }
            } else {
                standalone_decls.insert(dc.to_u128(), decl);
            }
        }
    }

    // 1b. Fixed-point propagate `is_stager = true` across graph declarations:
    //     a StageL 3 module can never reference a StageR 3 declaration, so any
    //     graph declaration that transitively references a StageR 3 declaration
    //     (and does not carry a StageL-only `buf/T` signature) originated from `.sr3`.
    let mut decl_refs_map: HashMap<DcChar, Vec<DcChar>> = HashMap::new();
    let mut decl_sig_refs_map: HashMap<DcChar, Vec<DcChar>> = HashMap::new();
    let mut decl_buf_sig_map: HashMap<DcChar, bool> = HashMap::new();
    let mut sr_dc_set: HashSet<DcChar> = HashSet::new();
    for (_, d) in &raw_ns_items {
        decl_refs_map.insert(d.dc, collect_refs_in_decl_slice(&d.decl_tokens)?);
        decl_sig_refs_map
            .insert(d.dc, collect_decl_signature_dc_refs(&d.decl_tokens)?);
        decl_buf_sig_map
            .insert(d.dc, decl_signature_uses_buf(&d.decl_tokens)?);
        if d.is_stager {
            sr_dc_set.insert(d.dc);
        }
    }
    for d in standalone_decls.values() {
        decl_refs_map.insert(d.dc, collect_refs_in_decl_slice(&d.decl_tokens)?);
        decl_sig_refs_map
            .insert(d.dc, collect_decl_signature_dc_refs(&d.decl_tokens)?);
        decl_buf_sig_map
            .insert(d.dc, decl_signature_uses_buf(&d.decl_tokens)?);
        if d.is_stager {
            sr_dc_set.insert(d.dc);
        }
    }
    loop {
        let mut changed = false;
        for (&dc, refs) in &decl_refs_map {
            if sr_dc_set.contains(&dc)
                || decl_buf_sig_map.get(&dc).copied().unwrap_or(false) // Reason for fallback: every graph declaration dc was inserted into decl_buf_sig_map above
            {
                continue;
            }
            if refs.iter().any(|r| sr_dc_set.contains(r)) {
                if !allow_stager_deps {
                    let sh = DcShorthand::from_global_id(dc.to_u128());
                    bail!(
                        "StageR 3 graph item transitively referenced via 'dc/{sh}' cannot be used by a StageL 3 module"
                    );
                }
                sr_dc_set.insert(dc);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    for (_, d) in &mut raw_ns_items {
        if sr_dc_set.contains(&d.dc) {
            d.is_stager = true;
        }
    }
    for d in standalone_decls.values_mut() {
        if sr_dc_set.contains(&d.dc) {
            d.is_stager = true;
        }
    }

    // 2. Bucket namespace declarations + standalone `$graph_dc_*` helpers, absorb
    //    single-owner file-private helpers (Phase 1), condense synthetic SCCs with
    //    `<= 1` real namespace (Phase 2), and set `is_pub` visibility (Phase 3).
    #[derive(Clone)]
    struct SynthGraphMod {
        key: String,
        is_real_ns: bool,
        is_anchor: bool,
        is_sr: bool,
        ns_segs: Vec<String>,
        decls: Vec<ReconstructedGraphDecl>,
    }

    let mut ns_decls: BTreeMap<(String, bool), Vec<ReconstructedGraphDecl>> =
        BTreeMap::new();
    let mut any_ns_decl_seen: HashSet<String> = HashSet::new();
    for (ns_key, decl) in raw_ns_items {
        any_ns_decl_seen.insert(ns_key.clone());
        let bucket = ns_decls.entry((ns_key, decl.is_stager)).or_default();
        if !bucket.iter().any(|existing| existing.dc == decl.dc) {
            bucket.push(decl);
        }
    }

    let mut raw_synth: Vec<SynthGraphMod> = Vec::new();
    for (_, decl) in standalone_decls {
        let sh = DcShorthand::from_global_id(decl.dc.to_u128());
        let synth_ns = format!("$graph_dc_{sh}");
        let is_anchor = decl.orig_is_pub;
        let is_sr = decl.is_stager;
        raw_synth.push(SynthGraphMod {
            key: synth_ns.clone(),
            is_real_ns: false,
            is_anchor,
            is_sr,
            ns_segs: vec![synth_ns],
            decls: vec![decl],
        });
    }
    for ((ns_key, is_sr), decls) in ns_decls {
        let segs = ns_segments_by_key
            .get(&ns_key)
            .cloned()
            .context("Missing namespace segments")?;
        raw_synth.push(SynthGraphMod {
            key: ns_key,
            is_real_ns: true,
            is_anchor: true,
            is_sr,
            ns_segs: segs,
            decls,
        });
    }

    let build_synth_deps = |mods: &[SynthGraphMod]| -> Vec<Vec<usize>> {
        let mut local_dc_to_idx: HashMap<DcChar, usize> = HashMap::new();
        let mut ns_to_indices: HashMap<String, Vec<usize>> = HashMap::new();
        for (idx, m) in mods.iter().enumerate() {
            for d in &m.decls {
                local_dc_to_idx.insert(d.dc, idx);
            }
            ns_to_indices.entry(m.key.clone()).or_default().push(idx);
        }
        let mut edges = Vec::with_capacity(mods.len());
        for (idx, m) in mods.iter().enumerate() {
            let mod_local: HashSet<DcChar> =
                m.decls.iter().map(|d| d.dc).collect();
            let mut e = Vec::new();
            if let Some(strata) = ns_to_indices.get(&m.key)
                && let Some(pos) = strata.iter().position(|&s| s == idx)
                && pos > 0
                && let Some(&prev) = strata.get(pos.saturating_sub(1))
                && !e.contains(&prev)
            {
                e.push(prev);
            }
            let mut ref_q: VecDeque<DcChar> = VecDeque::new();
            for d in &m.decls {
                if let Some(rs) = decl_refs_map.get(&d.dc) {
                    ref_q.extend(rs.iter().copied());
                }
            }
            let mut seen = HashSet::new();
            while let Some(r_dc) = ref_q.pop_front() {
                if mod_local.contains(&r_dc) || !seen.insert(r_dc) {
                    continue;
                }
                if let Some(sig_rs) = decl_sig_refs_map.get(&r_dc) {
                    ref_q.extend(sig_rs.iter().copied());
                }
                if let Some(&dep_idx) = local_dc_to_idx.get(&r_dc)
                    && dep_idx != idx
                    && !e.contains(&dep_idx)
                {
                    e.push(dep_idx);
                }
            }
            edges.push(e);
        }
        edges
    };

    // Phase 1: Absorb non-`pub` `$graph_dc_*` helpers not reached directly from
    // `caller_modules` into their sole owning anchor module of matching dialect.
    let phase1_deps = build_synth_deps(&raw_synth);
    let mut raw_dc_to_idx: HashMap<DcChar, usize> = HashMap::new();
    for (idx, m) in raw_synth.iter().enumerate() {
        for d in &m.decls {
            raw_dc_to_idx.insert(d.dc, idx);
        }
    }
    let mut reached_by_caller = vec![false; raw_synth.len()];
    {
        let mut dc_q: VecDeque<DcChar> = VecDeque::new();
        for (_, sc) in &scanned_callers {
            dc_q.extend(sc.referenced_dcs.iter().copied());
        }
        let mut seen_dc = HashSet::new();
        let mut helper_q: VecDeque<usize> = VecDeque::new();
        while let Some(dc) = dc_q.pop_front() {
            if caller_defined_dcs.contains(&dc) || !seen_dc.insert(dc) {
                continue;
            }
            if let Some(sig_rs) = decl_sig_refs_map.get(&dc) {
                dc_q.extend(sig_rs.iter().copied());
            }
            if let Some(&h_idx) = raw_dc_to_idx.get(&dc)
                && let Some(hm) = raw_synth.get(h_idx)
                && !hm.is_anchor
                && let Some(flag) = reached_by_caller.get_mut(h_idx)
                && !*flag
            {
                *flag = true;
                helper_q.push_back(h_idx);
            }
        }
        while let Some(h_idx) = helper_q.pop_front() {
            if let Some(neighbors) = phase1_deps.get(h_idx) {
                for &n_idx in neighbors {
                    if let Some(nm) = raw_synth.get(n_idx)
                        && !nm.is_anchor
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
        if !raw_synth.get(a_idx).is_some_and(|m| m.is_anchor) {
            continue;
        }
        let mut helper_q: VecDeque<usize> = VecDeque::new();
        if let Some(neighbors) = phase1_deps.get(a_idx) {
            for &n_idx in neighbors {
                if raw_synth.get(n_idx).is_some_and(|m| !m.is_anchor)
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
                    if raw_synth.get(n_idx).is_some_and(|m| !m.is_anchor)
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
        let Some(hm) = raw_synth.get(h_idx) else {
            continue;
        };
        if hm.is_anchor
            || reached_by_caller.get(h_idx).copied().unwrap_or(false) // Reason for fallback: h_idx is bounded by raw_synth.len()
        {
            continue;
        }
        if let Some(owners) = anchor_owners.get(h_idx)
            && owners.len() == 1
            && let Some(&sole_a) = owners.iter().next()
            && let Some(am) = raw_synth.get(sole_a)
            && am.is_sr == hm.is_sr
            && let Some(slot) = absorbed_into.get_mut(h_idx)
        {
            *slot = Some(sole_a);
        }
    }

    let mut phase1_slots: Vec<Option<SynthGraphMod>> =
        raw_synth.into_iter().map(Some).collect();
    for h_idx in 0..phase1_slots.len() {
        let Some(Some(a_idx)) = absorbed_into.get(h_idx).copied() else {
            continue;
        };
        let Some(hm) = phase1_slots.get_mut(h_idx).and_then(Option::take) else {
            continue;
        };
        let Some(am) = phase1_slots.get_mut(a_idx).and_then(Option::as_mut)
        else {
            continue;
        };
        for d in hm.decls {
            if !am.decls.iter().any(|ex| ex.dc == d.dc) {
                am.decls.push(d);
            }
        }
    }
    let post_absorb: Vec<SynthGraphMod> =
        phase1_slots.into_iter().flatten().collect();

    // Phase 2: Condense any remaining synthetic SCCs (`<= 1` real namespace per SCC).
    let post_deps = build_synth_deps(&post_absorb);
    let sccs = tarjan_scc_order(post_absorb.len(), &post_deps)?;
    let mut scc_slots: Vec<Option<SynthGraphMod>> =
        post_absorb.into_iter().map(Some).collect();
    let mut merged_synth: Vec<SynthGraphMod> = Vec::with_capacity(sccs.len());
    for mut comp in sccs {
        comp.sort_unstable();
        if comp.len() == 1 {
            let only_idx = *comp.first().context("Empty Tarjan component")?;
            let m = scc_slots
                .get_mut(only_idx)
                .and_then(Option::take)
                .context("Missing synthetic module slot")?;
            merged_synth.push(m);
            continue;
        }
        let mut entries = Vec::with_capacity(comp.len());
        let mut real_ns_keys: HashSet<String> = HashSet::new();
        for idx in comp {
            let entry = scc_slots
                .get_mut(idx)
                .and_then(Option::take)
                .context("Missing synthetic SCC slot")?;
            if entry.is_real_ns {
                real_ns_keys.insert(entry.key.clone());
            }
            entries.push(entry);
        }
        if real_ns_keys.len() > 1 {
            merged_synth.extend(entries);
            continue;
        }
        let chosen_pos = entries
            .iter()
            .position(|e| e.is_real_ns)
            .or_else(|| entries.iter().position(|e| e.is_anchor))
            .unwrap_or(0); // Reason for fallback: all-helper SCCs deterministically adopt their first `$graph_dc_*` namespace
        let chosen = entries.get(chosen_pos).context("Chosen SCC index")?;
        let chosen_key = chosen.key.clone();
        let chosen_is_real = chosen.is_real_ns;
        let chosen_is_anchor = chosen.is_anchor;
        let chosen_segs = chosen.ns_segs.clone();
        let merged_is_sr = entries.iter().any(|e| e.is_sr);
        let mut merged_decls = Vec::new();
        for entry in entries {
            for d in entry.decls {
                if !merged_decls.iter().any(|ex: &ReconstructedGraphDecl| ex.dc == d.dc) {
                    merged_decls.push(d);
                }
            }
        }
        merged_synth.push(SynthGraphMod {
            key: chosen_key,
            is_real_ns: chosen_is_real,
            is_anchor: chosen_is_anchor,
            is_sr: merged_is_sr,
            ns_segs: chosen_segs,
            decls: merged_decls,
        });
    }

    // Phase 3: Compute externally referenced Dcs across `merged_synth` + `scanned_callers`
    // and set `is_pub = true` only on originally `pub` items or externally referenced
    // helpers whose signature does not expose linear `buf/T`.
    let mut externally_referenced_dcs: HashSet<DcChar> = HashSet::new();
    for m in &merged_synth {
        let mod_local: HashSet<DcChar> = m.decls.iter().map(|d| d.dc).collect();
        let mut q: VecDeque<DcChar> = VecDeque::new();
        for d in &m.decls {
            if let Some(rs) = decl_refs_map.get(&d.dc) {
                q.extend(rs.iter().copied());
            }
        }
        let mut seen = HashSet::new();
        while let Some(dc) = q.pop_front() {
            if mod_local.contains(&dc) || !seen.insert(dc) {
                continue;
            }
            externally_referenced_dcs.insert(dc);
            if let Some(sig_rs) = decl_sig_refs_map.get(&dc) {
                q.extend(sig_rs.iter().copied());
            }
        }
    }
    for (_, sc) in &scanned_callers {
        let mut q: VecDeque<DcChar> = sc.referenced_dcs.iter().copied().collect();
        let mut seen = HashSet::new();
        while let Some(dc) = q.pop_front() {
            if sc.defined_dcs.contains(&dc) || !seen.insert(dc) {
                continue;
            }
            externally_referenced_dcs.insert(dc);
            if let Some(sig_rs) = decl_sig_refs_map.get(&dc) {
                q.extend(sig_rs.iter().copied());
            }
        }
    }

    let mut ordered_dep_mods: Vec<(
        bool,
        Option<u8>,
        bool,
        Option<String>,
        Vec<DcChar>,
    )> = Vec::with_capacity(merged_synth.len());
    for mut m in merged_synth {
        for d in &mut m.decls {
            let buf_sig =
                decl_buf_sig_map.get(&d.dc).copied().unwrap_or(false); // Reason for fallback: every reconstructed graph declaration dc was inserted into decl_buf_sig_map
            let want_pub = d.orig_is_pub
                || (externally_referenced_dcs.contains(&d.dc) && !buf_sig);
            d.decl_tokens = set_top_decl_pub(&d.decl_tokens, want_pub)?;
        }
        let toks = wrap_module_tokens(m.is_sr, Some(&m.ns_segs), &m.decls)?;
        let rank = Some(if m.is_sr { 2 } else { 1 });
        ordered_dep_mods.push((false, rank, m.is_sr, Some(m.key), toks));
    }

    // 3. Topologically sort all dependency + caller modules cleanly as a DAG.
    let mut all_nodes: Vec<(
        bool,
        Option<u8>,
        bool,
        Option<String>,
        ScannedTokenModule,
    )> = Vec::with_capacity(
        ordered_dep_mods.len().saturating_add(scanned_callers.len()),
    );
    for (is_c, rank, is_sr, ns_opt, toks) in ordered_dep_mods {
        let sc = scan_token_dc_module(&toks)?;
        all_nodes.push((is_c, rank, is_sr, ns_opt, sc));
    }
    for (rank, sc) in scanned_callers {
        let is_sr = sc.is_stager;
        let ns_opt = sc.namespace.as_ref().map(|s| s.join("/"));
        all_nodes.push((true, rank, is_sr, ns_opt, sc));
    }

    let mut all_dc_owner: HashMap<DcChar, usize> = HashMap::new();
    let mut all_ns_strata: HashMap<String, Vec<usize>> = HashMap::new();
    for (idx, (_, _, _, ns_opt, sc)) in all_nodes.iter().enumerate() {
        for &dc in &sc.defined_dcs {
            all_dc_owner.insert(dc, idx);
        }
        if let Some(ns_k) = ns_opt {
            all_ns_strata.entry(ns_k.clone()).or_default().push(idx);
        }
    }
    for strata in all_ns_strata.values_mut() {
        strata.sort_by_key(|&i| {
            if let Some((is_caller, rank, is_sr, _, _)) = all_nodes.get(i) {
                // Reason for fallback: unranked caller modules sort after staged graph modules (255), while unranked graph modules sort in Stage 1 (1).
                let r = rank.unwrap_or(if *is_caller { 255 } else { 1 });
                (r, u8::from(*is_sr), u8::from(*is_caller), i)
            } else {
                (255, 1, 1, i)
            }
        });
    }

    let mut labels = Vec::with_capacity(all_nodes.len());
    let mut all_deps = Vec::with_capacity(all_nodes.len());
    for (idx, (is_caller, caller_rank, is_sr, ns_opt, sc)) in
        all_nodes.iter().enumerate()
    {
        // Reason for fallback: anonymous modules use synthetic label in cycle errors.
        labels.push(
            ns_opt
                .clone()
                .unwrap_or_else(|| format!("<anon_{idx}>")),
        );
        let mut d = Vec::new();
        if let Some(ns_k) = ns_opt
            && let Some(strata) = all_ns_strata.get(ns_k)
            && let Some(pos) = strata.iter().position(|&s| s == idx)
            && pos > 0
            && let Some(&prev) = strata.get(pos.saturating_sub(1))
        {
            d.push(prev);
        }
        for u in &sc.uses {
            let u_key = u.join("/");
            let Some(cand) = all_ns_strata.get(&u_key) else {
                bail!("Unresolved 'use {u_key}:' import");
            };
            let self_pos = if ns_opt.as_deref() == Some(u_key.as_str()) {
                cand.iter().position(|&s| s == idx)
            } else {
                None
            };
            let has_sl3 = cand
                .iter()
                .any(|&ci| all_nodes.get(ci).is_some_and(|n| !n.2));
            let mut vis = Vec::new();
            for (pos, &dep_i) in cand.iter().enumerate() {
                if let Some(sp) = self_pos
                    && pos >= sp
                {
                    continue;
                }
                let dep_node = all_nodes.get(dep_i).context("Dep node index")?;
                if let (Some(dr), Some(cr)) = (dep_node.1, *caller_rank)
                    && dr > cr
                {
                    continue;
                }
                if !*is_sr && has_sl3 && dep_node.2 {
                    continue;
                }
                vis.push(dep_i);
            }
            if *is_caller && vis.is_empty() {
                if self_pos.is_some() {
                    bail!("Module '{u_key}' cannot import itself");
                }
                // Reason for fallback: anonymous modules format as '<anonymous>' in diagnostics.
                let caller_lbl = ns_opt.as_deref().unwrap_or("<anonymous>");
                bail!(
                    "Module '{caller_lbl}' cannot import higher-stage namespace '{u_key}'"
                );
            }
            for dep_i in vis {
                if dep_i != idx && !d.contains(&dep_i) {
                    d.push(dep_i);
                }
            }
        }
        let mut ref_q: VecDeque<DcChar> =
            sc.referenced_dcs.iter().copied().collect();
        let mut seen_r = HashSet::new();
        while let Some(r_dc) = ref_q.pop_front() {
            if sc.defined_dcs.contains(&r_dc) || !seen_r.insert(r_dc) {
                continue;
            }
            if let Some(sig_rs) = decl_sig_refs_map.get(&r_dc) {
                ref_q.extend(sig_rs.iter().copied());
            }
            if let Some(&owner_i) = all_dc_owner.get(&r_dc)
                && owner_i != idx
                && !d.contains(&owner_i)
            {
                d.push(owner_i);
            }
        }
        let _ = &any_ns_decl_seen;
        all_deps.push(d);
    }

    let order = topo_sort_dag(&labels, &all_deps)?;
    let mut ordered_modules = Vec::with_capacity(order.len());
    for i in order {
        let (is_c, rank, is_sr, ns_opt, sc) =
            all_nodes.get(i).context("Ordered node index")?;
        ordered_modules.push((*is_c, *rank, *is_sr, ns_opt.clone(), sc.tokens.clone()));
    }
    Ok(AssembledTokenWorkspace { ordered_modules })
}

/// Inspects a standalone StageL/StageR decomposition on `target_sh` in
/// `seed_graph`, returning its [`StandaloneGraphRoutineKind`] when it declares
/// an unambiguous public 1-parameter `(l/u8 -> l/u8)` or `(dcs -> dcs)` routine.
pub(crate) fn inspect_standalone_graph_routine(
    seed_graph: &SeedGraphIndex,
    target_sh: DcShorthand,
) -> Result<Option<StandaloneGraphRoutineKind>> {
    let Ok(target_gid) = target_sh.to_global_id() else {
        return Ok(None);
    };
    let target_dc = DcChar::from_u128(target_gid);
    let Some((_, chars)) =
        seed_graph.resolve_stagel_decomposition_tokens(target_sh)?
    else {
        return Ok(None);
    };
    let stripped = strip_comment_frames(&chars);
    let Some(&first) = stripped.first() else {
        return Ok(None);
    };

    let u8_fmt = DcChar::from_u128(
        FormatId::U8.dc_id().context("Missing FormatId::U8")?,
    );
    let is_bytes_ty = |slice: &[DcChar]| slice == [DC_STAGEL_LIST_TYPE, u8_fmt];
    let is_dcs_ty = |slice: &[DcChar]| slice == [DC_TYPE_STRING];

    // Case 1: Pure `Dc 2240..2241` routine value node.
    if seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginRoutine)
    {
        let meta = seed_graph.resolve_stagel_routine_metadata(target_sh)?;
        if !meta.is_pub {
            return Ok(None);
        }
        let mut dummy = Vec::new();
        let ret_end = skip_token_dc_type(&stripped, 1, &mut dummy)?;
        let ret_slice =
            stripped.get(1..ret_end).context("Return type slice bounds")?;
        if stripped.get(ret_end) != Some(&DC_ROUTINE_PARAM) {
            return Ok(None);
        }
        let p_ty_start = ret_end.saturating_add(1);
        let p_ty_end = skip_token_dc_type(&stripped, p_ty_start, &mut dummy)?;
        let p_slice = stripped
            .get(p_ty_start..p_ty_end)
            .context("Parameter type slice bounds")?;
        let (_, after_p_ident) = skip_ident_or_atom_dc(&stripped, p_ty_end)?;
        if matches!(
            stripped.get(after_p_ident),
            Some(&DC_ROUTINE_PARAM | &DC_PARAM_SLURPY)
        ) {
            return Ok(None);
        }
        let uses_sr = graph_tokens_use_stager(seed_graph, &stripped)?;
        return Ok(if is_bytes_ty(p_slice) && is_bytes_ty(ret_slice) {
            Some(if uses_sr {
                StandaloneGraphRoutineKind::StageRBytes
            } else {
                StandaloneGraphRoutineKind::StageLBytes
            })
        } else if is_dcs_ty(p_slice) && is_dcs_ty(ret_slice) {
            Some(if uses_sr {
                StandaloneGraphRoutineKind::StageRDcs
            } else {
                StandaloneGraphRoutineKind::StageLDcs
            })
        } else {
            None
        });
    }

    // Case 2: Module or `RoutineDecl` (`Dc 2203..2204`).
    let is_mod_sr = seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginStagerModule);
    let is_mod_sl = seed_graph
        .token_fills_canonical_or_equiv_role(first.0, DcRole::BeginModule);
    let decl_slice: &[DcChar] = if is_mod_sr || is_mod_sl {
        let mut pos = 1usize;
        if stripped.get(pos) == Some(&DC_NAMESPACE_DECL) {
            let (_, np) = skip_filepath_frame(&stripped, pos.saturating_add(1))?;
            pos = np;
        } else {
            pos = pos.saturating_add(1);
        }
        while stripped.get(pos) == Some(&DC_BEGIN_USE_IMPORT) {
            let (_, mut cur) =
                skip_filepath_frame(&stripped, pos.saturating_add(1))?;
            while let Some(&t) = stripped.get(cur) {
                cur = cur.saturating_add(1);
                if t == DC_END_USE_IMPORT {
                    break;
                }
            }
            pos = cur;
        }
        stripped
            .get(pos..stripped.len().saturating_sub(1))
            .context("Module body slice bounds")?
    } else {
        &stripped
    };

    if decl_slice.first() != Some(&DC_BEGIN_ROUTINE_DECL)
        || decl_slice.last() != Some(&DC_END_ROUTINE_DECL)
    {
        return Ok(None);
    }
    if decl_slice.get(1) != Some(&DC_BOOLEAN_TRUE) {
        return Ok(None);
    }
    let (dc_opt, ret_start) = skip_atom_or_opt_dc(decl_slice, 2)?;
    if dc_opt.is_some_and(|d| d != target_dc) {
        return Ok(None);
    }
    let mut dummy = Vec::new();
    let ret_end = skip_token_dc_type(decl_slice, ret_start, &mut dummy)?;
    let ret_slice = decl_slice
        .get(ret_start..ret_end)
        .context("Decl return type slice bounds")?;
    let (_, params_start) = skip_ident_or_atom_dc(decl_slice, ret_end)?;
    if decl_slice.get(params_start) != Some(&DC_ROUTINE_PARAM) {
        return Ok(None);
    }
    let p_ty_start = params_start.saturating_add(1);
    let p_ty_end = skip_token_dc_type(decl_slice, p_ty_start, &mut dummy)?;
    let p_slice = decl_slice
        .get(p_ty_start..p_ty_end)
        .context("Decl param type slice bounds")?;
    let (_, after_p_ident) = skip_ident_or_atom_dc(decl_slice, p_ty_end)?;
    if matches!(
        decl_slice.get(after_p_ident),
        Some(&DC_ROUTINE_PARAM | &DC_PARAM_SLURPY)
    ) {
        return Ok(None);
    }
    let uses_sr = if is_mod_sr {
        true
    } else {
        graph_tokens_use_stager(seed_graph, decl_slice)?
    };
    Ok(if is_bytes_ty(p_slice) && is_bytes_ty(ret_slice) {
        Some(if uses_sr {
            StandaloneGraphRoutineKind::StageRBytes
        } else {
            StandaloneGraphRoutineKind::StageLBytes
        })
    } else if is_dcs_ty(p_slice) && is_dcs_ty(ret_slice) {
        Some(if uses_sr {
            StandaloneGraphRoutineKind::StageRDcs
        } else {
            StandaloneGraphRoutineKind::StageLDcs
        })
    } else {
        None
    })
}

/// Parses a `.sl3` (`is_sr = false`) or `.sr3` (`is_sr = true`) module into
/// Token Dcs via `stager_host_bridge` (handling `use`-imported verb names in
/// `.sl3` in a single pass).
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

/// Validates a StageR 3 or mixed `.sl3`+`.sr3` workspace against `seed_graph`
/// and returns the assembled Token-Dc workspace.
pub(crate) fn validate_and_assemble_stager_with_seed_graph(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
    seed_graph: &SeedGraphIndex,
) -> Result<AssembledTokenWorkspace> {
    ensure!(!inputs.is_empty(), "Workspace inputs cannot be empty");
    let mut caller_toks = Vec::with_capacity(inputs.len());
    let mut caller_forbid_by_idx = Vec::with_capacity(inputs.len());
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
        caller_forbid_by_idx.push(forbid);
        caller_toks.push((rank, toks));
    }
    let assembled =
        assemble_token_dc_workspace_with_seed_graph(&caller_toks, seed_graph)?;
    validate_assembled_token_workspace(&assembled, &caller_forbid_by_idx)?;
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

    // Merge missing Stage 1 stdlib modules with `ordered_modules` in topological
    // dependency order so `std/rat` and `std/dcs` always follow `std/bigint` and
    // `std/math` even when the latter come from `SeedGraphIndex`.
    let mut nodes: Vec<(bool, bool, Option<String>, ScannedTokenModule)> =
        Vec::with_capacity(stdlib.modules.len().saturating_add(caller_scanned.len()));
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
    let mut pure_modules = if any_stager {
        let mut combined_dctf = Vec::new();
        for i in order {
            let (is_caller, is_sr, _, sc) =
                nodes.get(i).context("Ordered lower node")?;
            combined_dctf
                .extend_from_slice(&encode_tokens_to_dctf(&sc.tokens));
            mod_flags.push((*is_caller, *is_sr));
        }
        let lowered_dctf =
            stager_host_bridge::lower_stager3_dctf_to_stagel3(&combined_dctf);
        let lowered_toks = decode_dctf_to_tokens(&lowered_dctf)?;
        decode_modules_from_dc_tokens(&lowered_toks).context(
            "Failed to decode pure StageL 3 modules after StageR lowering",
        )?
    } else {
        let mut mods = Vec::with_capacity(order.len());
        for i in order {
            let (is_caller, is_sr, _, sc) =
                nodes.get(i).context("Ordered lower node")?;
            mods.push(
                decode_module_from_dc_tokens(&sc.tokens).context(
                    "Failed to decode pure StageL 3 module from Token Dcs",
                )?,
            );
            mod_flags.push((*is_caller, *is_sr));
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
/// lowered helper calls (such as `conv rat: int:1` -> `ratFromBigInt`) into
/// synthetic 0-parameter StageL 3 test routines so StageL 3's pure-literal
/// `test` invariant holds after lowering while still executing every case.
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
    let vm = StageLWorkspaceVm::from_validated_workspace(&validated_ws, config)?;
    vm.run_all_tests(&validated_ws)
}

fn order_standalone_workspace_modules(
    inputs: &[ModuleInput<'_>],
    default_is_stager: bool,
) -> Result<Vec<(bool, Option<String>, Vec<DcChar>)>> {
    validate_stager_or_mixed_workspace(inputs, default_is_stager)?;

    let stdlib = cached_stage1_stdlib()?;
    let mut nodes: Vec<(
        bool,
        Option<u8>,
        bool,
        Option<String>,
        ScannedTokenModule,
    )> = Vec::new();
    let mut caller_ns_set = HashSet::new();
    let mut caller_scanned = Vec::with_capacity(inputs.len());
    for inp in inputs {
        let is_sr = is_stager_path(inp.source_path, default_is_stager);
        let rank = stage_rank_for_path(inp.source_path);
        let toks = parse_source_to_dc_tokens_via_bridge(inp.source, is_sr)?;
        let sc = scan_token_dc_module(&toks)?;
        if let Some(ref ns) = sc.namespace {
            caller_ns_set.insert(ns.join("/"));
        }
        caller_scanned.push((rank, is_sr, sc));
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
/// dependency modules from `seed_graph` ahead of raw `entry_tokens`.
pub(crate) fn bundle_raw_token_dc_dependencies(
    entry_tokens: &[DcChar],
    seed_graph: &SeedGraphIndex,
) -> Result<Vec<DcChar>> {
    let Ok(slices) = split_token_dc_modules(entry_tokens) else {
        return Ok(entry_tokens.to_vec());
    };
    let caller_mods: Vec<(Option<u8>, Vec<DcChar>)> =
        slices.into_iter().map(|s| (None, s)).collect();
    let assembled =
        assemble_token_dc_workspace_with_seed_graph(&caller_mods, seed_graph)?;
    let mut out = Vec::new();
    for (_, _, _, _, toks) in assembled.ordered_modules {
        out.extend(toks);
    }
    Ok(out)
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
    let mut forbid_flags = Vec::with_capacity(slices.len());
    for sl in slices {
        let sc = scan_token_dc_module(&sl)?;
        forbid_flags.push(sc.is_stager);
        caller_mods.push((None, sl));
    }
    let assembled =
        assemble_token_dc_workspace_with_seed_graph(&caller_mods, seed_graph)?;
    validate_assembled_token_workspace(&assembled, &forbid_flags)?;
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
