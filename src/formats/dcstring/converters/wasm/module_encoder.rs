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

//! Routine header layout extraction, binary WebAssembly module encoding, and Dc-WASM document assembly.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

#[derive(Debug, Clone, Copy)]
struct RoutineHeaderToken {
    token: DcChar,
    optional: bool,
}

#[derive(Debug, Clone)]
struct RoutineHeaderLayout {
    prefix_tokens: Vec<RoutineHeaderToken>,
    post_sig_tokens: Vec<RoutineHeaderToken>,
    custom_routine_rule: bool,
}

impl RoutineHeaderLayout {
    fn token_starts_routine(
        &self,
        tok: DcChar,
        resolver: &dyn SyntaxRuleResolver,
    ) -> bool {
        for hdr in &self.prefix_tokens {
            if tok == hdr.token
                || resolver.is_equivalent_to(tok.to_u128(), hdr.token.to_u128())
            {
                return true;
            }
            if !hdr.optional {
                return false;
            }
        }
        resolver.token_fills_role(tok.to_u128(), DcRole::BeginLiteral)
    }
}

fn extract_header_token_element(
    el: &SyntaxElement,
) -> Option<RoutineHeaderToken> {
    let outer_optional = match el.quantifier {
        Quantifier::ExactOne => false,
        Quantifier::Optional => true,
        _ => return None,
    };
    match &el.term {
        SyntaxTerm::CharRef(target) => Some(RoutineHeaderToken {
            token: DcChar::from_u128(target.to_u128()),
            optional: outer_optional,
        }),
        SyntaxTerm::Group(SyntaxPattern::Sequence(inner))
            if inner.len() == 1 =>
        {
            let first = inner.first()?;
            let mut tok = extract_header_token_element(first)?;
            tok.optional = tok.optional || outer_optional;
            Some(tok)
        }
        _ => None,
    }
}

fn extract_pattern_routine_header_tokens(
    pattern: &SyntaxPattern,
    construct_name: &str,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<(Vec<RoutineHeaderToken>, Vec<RoutineHeaderToken>)> {
    if let SyntaxPattern::Alternation(branches) = pattern {
        let mut last_err = None;
        for branch in branches {
            match extract_pattern_routine_header_tokens(
                branch,
                construct_name,
                resolver,
            ) {
                Ok(tokens) => return Ok(tokens),
                Err(err) => last_err = Some(err),
            }
        }
        if let Some(err) = last_err {
            return Err(err);
        }
        bail!(
            "Active graph grammar for '{construct_name}' alternation is empty"
        );
    }
    let SyntaxPattern::Sequence(elements) = pattern else {
        bail!(
            "Active graph grammar for '{construct_name}' must be a sequence pattern"
        );
    };
    if elements.len() == 1
        && let Some(SyntaxElement {
            term: SyntaxTerm::Group(inner),
            quantifier: Quantifier::ExactOne,
        }) = elements.first()
    {
        return extract_pattern_routine_header_tokens(
            inner,
            construct_name,
            resolver,
        );
    }
    let last_el = elements.last().with_context(|| {
        format!("Active graph grammar for '{construct_name}' is empty")
    })?;
    let is_end_literal = matches!(
        last_el,
        SyntaxElement {
            term: SyntaxTerm::CharRef(target),
            quantifier: Quantifier::ExactOne,
        } if resolver.token_fills_role(target.to_u128(), DcRole::EndLiteral)
    );
    ensure!(
        is_end_literal,
        "Active graph grammar for '{construct_name}' must end with Dc 261 (End literal value)"
    );

    let mut header_start_idx = None;
    for idx in 0..elements.len() {
        if let (Some(e0), Some(e1), Some(e2), Some(e3)) = (
            elements.get(idx),
            elements.get(idx.saturating_add(1)),
            elements.get(idx.saturating_add(2)),
            elements.get(idx.saturating_add(3)),
        ) && matches!(
            e0,
            SyntaxElement {
                term: SyntaxTerm::CharRef(t0),
                quantifier: Quantifier::ExactOne,
            } if resolver.token_fills_role(t0.to_u128(), DcRole::BeginLiteral)
        ) && matches!(
            e1,
            SyntaxElement {
                term: SyntaxTerm::CharRef(t1),
                quantifier: Quantifier::ExactOne,
            } if resolver.token_fills_role(t1.to_u128(), DcRole::BeginTypeDef)
        ) && matches!(
            e2,
            SyntaxElement {
                term: SyntaxTerm::RuleRef { target: t2 },
                quantifier: Quantifier::ExactOne,
            } if resolver.token_fills_role(t2.to_u128(), DcRole::TypeRoutine)
        ) && matches!(
            e3,
            SyntaxElement {
                term: SyntaxTerm::CharRef(t3),
                quantifier: Quantifier::ExactOne,
            } if resolver.token_fills_role(t3.to_u128(), DcRole::EndTypeDef)
        ) {
            header_start_idx = Some(idx);
            break;
        }
    }
    let lit_idx = header_start_idx.with_context(|| {
        format!(
            "Active graph grammar for '{construct_name}' is missing canonical Dc 260..Dc 262 [280:] Dc 263 routine signature header"
        )
    })?;

    let mut prefix_tokens = Vec::new();
    if let Some(prefix_slice) = elements.get(..lit_idx) {
        for el in prefix_slice {
            let hdr_tok = extract_header_token_element(el).with_context(|| {
                format!(
                    "Unsupported non-fixed prefix element in active graph grammar for '{construct_name}'"
                )
            })?;
            prefix_tokens.push(hdr_tok);
        }
    }

    let mut post_sig_tokens = Vec::new();
    let after_sig_idx = lit_idx.saturating_add(4);
    let end_idx = elements.len().saturating_sub(1);
    if let Some(after_sig_slice) = elements.get(after_sig_idx..end_idx) {
        for el in after_sig_slice {
            if let Some(hdr_tok) = extract_header_token_element(el) {
                post_sig_tokens.push(hdr_tok);
            } else {
                break;
            }
        }
    }

    Ok((prefix_tokens, post_sig_tokens))
}

fn extract_routine_header_layout(
    resolver: &dyn SyntaxRuleResolver,
) -> Result<RoutineHeaderLayout> {
    let routine_pattern = resolver.resolve_named_type("Routine").context(
        "Active syntax resolver does not define named construct 'Routine'",
    )?;
    let wasm_routine_pattern = resolver
        .resolve_named_type("wasm_routine")
        .context("Active syntax resolver does not define named construct 'wasm_routine'")?;
    let (routine_prefix, routine_post_sig) =
        extract_pattern_routine_header_tokens(
            routine_pattern,
            "Routine",
            resolver,
        )?;
    let (wasm_prefix, wasm_post_sig) = extract_pattern_routine_header_tokens(
        wasm_routine_pattern,
        "wasm_routine",
        resolver,
    )?;
    let prefix_tokens = if !wasm_prefix.is_empty() {
        wasm_prefix
    } else {
        routine_prefix
    };
    let post_sig_tokens = if !wasm_post_sig.is_empty() {
        wasm_post_sig
    } else {
        routine_post_sig
    };
    let custom_routine_rule =
        !prefix_tokens.is_empty() || !post_sig_tokens.is_empty();
    Ok(RoutineHeaderLayout {
        prefix_tokens,
        post_sig_tokens,
        custom_routine_rule,
    })
}

fn skip_wasm_routine_from_cursor(
    cursor: &mut TokenCursor<'_>,
    layout: &RoutineHeaderLayout,
) -> Result<(usize, usize)> {
    let start_pos = cursor.pos;
    for hdr in &layout.prefix_tokens {
        if hdr.optional {
            if let Some(peek) = cursor.peek()
                && (peek == hdr.token
                    || cursor
                        .resolver
                        .is_equivalent_to(peek.to_u128(), hdr.token.to_u128()))
            {
                let _ = cursor.next()?;
            }
        } else {
            let actual = cursor.next()?;
            ensure!(
                actual == hdr.token
                    || cursor.resolver.is_equivalent_to(
                        actual.to_u128(),
                        hdr.token.to_u128(),
                    ),
                "Expected leading routine header token {} required by active graph grammar, found {actual}",
                hdr.token
            );
        }
    }
    let lit_open = cursor.next()?;
    ensure!(
        cursor.token_fills_role(lit_open, DcRole::BeginLiteral),
        "Expected Dc 260 (Begin literal value) starting wasm_routine, found {lit_open}"
    );
    let mut depth = 1usize;
    while depth > 0 {
        let tok = cursor.next()?;
        if cursor.token_fills_role(tok, DcRole::Escape) {
            let _ = cursor.next()?;
            continue;
        }
        if cursor.token_fills_role(tok, DcRole::BeginLiteral) {
            depth = depth.saturating_add(1);
        } else if cursor.token_fills_role(tok, DcRole::EndLiteral) {
            depth = depth.saturating_sub(1);
        }
    }
    Ok((start_pos, cursor.pos))
}

fn parse_wasm_routine_from_cursor(
    cursor: &mut TokenCursor<'_>,
    name: String,
    external_sig: Option<WasmFuncSignature>,
    syms: &WasmSymbolTable,
) -> Result<WasmRoutineDef> {
    let routine_start = cursor.pos;
    let layout = extract_routine_header_layout(cursor.resolver)?;
    for hdr in &layout.prefix_tokens {
        if hdr.optional {
            if let Some(peek) = cursor.peek()
                && (peek == hdr.token
                    || cursor
                        .resolver
                        .is_equivalent_to(peek.to_u128(), hdr.token.to_u128()))
            {
                let _ = cursor.next()?;
            }
        } else {
            let actual = cursor.next()?;
            ensure!(
                actual == hdr.token
                    || cursor.resolver.is_equivalent_to(
                        actual.to_u128(),
                        hdr.token.to_u128(),
                    ),
                "Expected leading routine header token {} required by active graph grammar, found {actual}",
                hdr.token
            );
        }
    }

    let lit_open = cursor.next()?;
    ensure!(
        cursor.token_fills_role(lit_open, DcRole::BeginLiteral),
        "Expected Dc 260 (Begin literal value) starting wasm_routine, found {lit_open}"
    );
    let type_open = cursor.next()?;
    ensure!(
        cursor.token_fills_role(type_open, DcRole::BeginTypeDef),
        "Expected Dc 262 (Begin type definition) in wasm_routine header, found {type_open}"
    );
    let routine_tok = cursor.next()?;
    ensure!(
        cursor.token_fills_role(routine_tok, DcRole::TypeRoutine),
        "Expected Dc 280 (Built-in type identifier: Routine) in wasm_routine header, found {routine_tok}"
    );
    let inline_sig = cursor.read_routine_signature_after_280()?;

    for hdr in &layout.post_sig_tokens {
        if hdr.optional {
            if let Some(peek) = cursor.peek()
                && (peek == hdr.token
                    || cursor
                        .resolver
                        .is_equivalent_to(peek.to_u128(), hdr.token.to_u128()))
            {
                let _ = cursor.next()?;
            }
        } else {
            let actual = cursor.next()?;
            ensure!(
                actual == hdr.token
                    || cursor.resolver.is_equivalent_to(
                        actual.to_u128(),
                        hdr.token.to_u128(),
                    ),
                "Expected post-signature routine header token {} required by active graph grammar, found {actual}",
                hdr.token
            );
        }
    }
    let body_start_pos = cursor.pos;

    let signature = match (external_sig, inline_sig) {
        (Some(ext), Some(inl)) => {
            ensure!(
                ext == inl,
                "Mismatched routine signature between identifier key ({ext:?}) and routine literal ({inl:?}) for '{name}'"
            );
            ext
        }
        (Some(ext), None) => ext,
        (None, Some(inl)) => inl,
        (None, None) => WasmFuncSignature {
            params: Vec::new(),
            results: Vec::new(),
        },
    };

    let locals = if let Some(peek) = cursor.peek()
        && cursor.token_fills_role(peek, DcRole::BeginList)
    {
        cursor.read_type_list()?
    } else {
        Vec::new()
    };

    let mut body_bytes = Vec::new();
    let _closer = assemble_instruction_sequence(
        cursor,
        |cur, ch| cur.token_fills_role(ch, DcRole::EndLiteral),
        false,
        true,
        syms,
        &mut body_bytes,
    )?;
    body_bytes.push(0x0B); // End of function body

    let routine_end = cursor.pos;
    let routine_slice = cursor
        .tokens
        .get(routine_start..routine_end)
        .context("Invalid routine slice bounds in Dc-WASM stream")?;
    if layout.custom_routine_rule
        || body_start_pos.saturating_add(1) < routine_end
    {
        ensure!(
            tokens_match_named_construct_with_resolver(
                routine_slice,
                "Routine",
                cursor.resolver,
            )?,
            "Dc-WASM routine for '{name}' does not match active graph grammar rule 'Routine'"
        );
    }

    Ok(WasmRoutineDef {
        name,
        signature,
        locals,
        body_bytes,
    })
}

fn push_section(
    section_id: u8,
    payload: &[u8],
    out: &mut Vec<u8>,
) -> Result<()> {
    out.push(section_id);
    let len = u32::try_from(payload.len())
        .context("WASM section payload exceeds u32 max length")?;
    push_uleb128_u32(len, out);
    out.extend_from_slice(payload);
    Ok(())
}

fn push_name(name: &str, out: &mut Vec<u8>) -> Result<()> {
    let len = u32::try_from(name.len())
        .context("WASM export name exceeds u32 max length")?;
    push_uleb128_u32(len, out);
    out.extend_from_slice(name.as_bytes());
    Ok(())
}

fn encode_wasm_module(
    routines: &[WasmRoutineDef],
    globals: &[WasmGlobalDef],
    data_segments: &[WasmDataDef],
) -> Result<Vec<u8>> {
    ensure!(
        !routines.is_empty()
            || !globals.is_empty()
            || !data_segments.is_empty(),
        "WASM program must contain at least one routine, global, or data segment"
    );

    let mut out = Vec::with_capacity(128);
    out.extend_from_slice(&WASM_MAGIC_AND_VERSION);

    // Deduplicate function signatures for the Type section
    let mut unique_sigs: Vec<WasmFuncSignature> = Vec::new();
    let mut func_type_indices: Vec<u32> = Vec::with_capacity(routines.len());
    for r in routines {
        let idx = if let Some(pos) =
            unique_sigs.iter().position(|s| s == &r.signature)
        {
            u32::try_from(pos)?
        } else {
            let next_idx = u32::try_from(unique_sigs.len())?;
            unique_sigs.push(r.signature.clone());
            next_idx
        };
        func_type_indices.push(idx);
    }

    // 1. Type Section
    if !unique_sigs.is_empty() {
        let mut sec = Vec::new();
        push_uleb128_u32(u32::try_from(unique_sigs.len())?, &mut sec);
        for sig in &unique_sigs {
            sec.push(0x60);
            push_uleb128_u32(u32::try_from(sig.params.len())?, &mut sec);
            sec.extend_from_slice(&sig.params);
            push_uleb128_u32(u32::try_from(sig.results.len())?, &mut sec);
            sec.extend_from_slice(&sig.results);
        }
        push_section(WASM_SECTION_TYPE, &sec, &mut out)?;
    }

    // 3. Function Section
    if !func_type_indices.is_empty() {
        let mut sec = Vec::new();
        push_uleb128_u32(u32::try_from(func_type_indices.len())?, &mut sec);
        for &t_idx in &func_type_indices {
            push_uleb128_u32(t_idx, &mut sec);
        }
        push_section(WASM_SECTION_FUNCTION, &sec, &mut out)?;
    }

    // 5. Memory Section (1 default linear memory sized to cover active data segments, min 1 page = 64 KiB)
    {
        let mut max_data_end = 0usize;
        for seg in data_segments {
            let off = usize::try_from(seg.offset)
                .context("Data segment offset overflow")?;
            let end = off
                .checked_add(seg.bytes.len())
                .context("Data segment end overflow")?;
            max_data_end = max_data_end.max(end);
        }
        let initial_pages = u32::try_from(max_data_end.div_ceil(65_536).max(1))
            .context("WASM initial linear memory page count overflow")?;
        let mut sec = Vec::with_capacity(6);
        sec.push(0x01);
        sec.push(0x00);
        push_uleb128_u32(initial_pages, &mut sec);
        push_section(WASM_SECTION_MEMORY, &sec, &mut out)?;
    }

    // 6. Global Section
    if !globals.is_empty() {
        let mut sec = Vec::new();
        push_uleb128_u32(u32::try_from(globals.len())?, &mut sec);
        for g in globals {
            sec.push(g.valtype);
            sec.push(u8::from(g.mutable));
            if g.valtype == WASM_VALTYPE_I64 {
                sec.push(0x42); // i64.const
                push_sleb128_i64(g.init_val, &mut sec);
            } else {
                sec.push(0x41); // i32.const
                let v32 = i32::try_from(g.init_val).map_err(|_| {
                    anyhow!(
                        "Global '{}' initializer {} out of i32 range",
                        g.name,
                        g.init_val
                    )
                })?;
                push_sleb128_i32(v32, &mut sec);
            }
            sec.push(0x0B); // end
        }
        push_section(WASM_SECTION_GLOBAL, &sec, &mut out)?;
    }

    // 7. Export Section (export "memory" + all routines + all globals)
    {
        let mut sec = Vec::new();
        let total_exports = 1usize
            .saturating_add(routines.len())
            .saturating_add(globals.len());
        push_uleb128_u32(u32::try_from(total_exports)?, &mut sec);

        // Export linear memory 0 as "memory"
        push_name("memory", &mut sec)?;
        sec.push(0x02);
        push_uleb128_u32(0, &mut sec);

        for (func_idx, r) in routines.iter().enumerate() {
            push_name(&r.name, &mut sec)?;
            sec.push(0x00);
            push_uleb128_u32(u32::try_from(func_idx)?, &mut sec);
        }

        for (glob_idx, g) in globals.iter().enumerate() {
            push_name(&g.name, &mut sec)?;
            sec.push(0x03);
            push_uleb128_u32(u32::try_from(glob_idx)?, &mut sec);
        }

        push_section(WASM_SECTION_EXPORT, &sec, &mut out)?;
    }

    // 12. DataCount Section (if data segments exist)
    if !data_segments.is_empty() {
        let mut sec = Vec::new();
        push_uleb128_u32(u32::try_from(data_segments.len())?, &mut sec);
        push_section(WASM_SECTION_DATA_COUNT, &sec, &mut out)?;
    }

    // 10. Code Section
    if !routines.is_empty() {
        let mut sec = Vec::new();
        push_uleb128_u32(u32::try_from(routines.len())?, &mut sec);
        for r in routines {
            let mut func_body = Vec::new();
            // Run-length encode adjacent identical local types
            let mut local_runs: Vec<(u32, u8)> = Vec::new();
            for &vt in &r.locals {
                if let Some(last) = local_runs.last_mut()
                    && last.1 == vt
                {
                    last.0 = last.0.saturating_add(1);
                } else {
                    local_runs.push((1, vt));
                }
            }
            push_uleb128_u32(u32::try_from(local_runs.len())?, &mut func_body);
            for (count, vt) in local_runs {
                push_uleb128_u32(count, &mut func_body);
                func_body.push(vt);
            }
            func_body.extend_from_slice(&r.body_bytes);

            push_uleb128_u32(u32::try_from(func_body.len())?, &mut sec);
            sec.extend_from_slice(&func_body);
        }
        push_section(WASM_SECTION_CODE, &sec, &mut out)?;
    }

    // 11. Data Section
    if !data_segments.is_empty() {
        let mut sec = Vec::new();
        push_uleb128_u32(u32::try_from(data_segments.len())?, &mut sec);
        for seg in data_segments {
            sec.push(0x00); // active segment in memory 0
            sec.push(0x41); // i32.const offset
            let off_i32 = i32::try_from(seg.offset).map_err(|_| {
                anyhow!("Data segment offset {} out of i32 range", seg.offset)
            })?;
            push_sleb128_i32(off_i32, &mut sec);
            sec.push(0x0B); // end
            push_uleb128_u32(u32::try_from(seg.bytes.len())?, &mut sec);
            sec.extend_from_slice(&seg.bytes);
        }
        push_section(WASM_SECTION_DATA, &sec, &mut out)?;
    }

    Ok(out)
}

/// Assembles a raw sequence of Dc-WASM instructions (`[wasm_instr]*`)
/// into WebAssembly instruction bytes (without a module header or trailing function `0x0B`).
///
/// # Errors
/// Returns an error if any instruction or immediate operand is malformed.
pub fn assemble_wasm_instructions(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    let dc_str = doc.to_dc_string_with_policy_and_resolver(
        &DcProjectionPolicy::strict(),
        resolver,
    )?;
    let mut tokens: Vec<DcChar> = dc_str.chars().collect();
    // Append sentinel `WASM end` (`Dc 658`) to terminate top-level sequence
    let end_dc = DcChar::from_u128(
        DC_WASM_START
            .to_u128()
            .saturating_add(u128::from(WASM_OPCODE_END)),
    );
    tokens.push(end_dc);

    let mut cursor = TokenCursor::new(&tokens, resolver);
    let empty_syms = WasmSymbolTable::default();
    let mut out = Vec::new();
    let _ = assemble_instruction_sequence(
        &mut cursor,
        |cur, ch| {
            cur.pos.saturating_add(1) == cur.tokens.len()
                && decode_wasm_opcode(ch, cur.resolver)
                    == Some((None, WASM_OPCODE_END))
        },
        false,
        false,
        &empty_syms,
        &mut out,
    )?;
    ensure!(
        cursor.is_eof(),
        "Unconsumed trailing tokens in WASM instruction sequence"
    );
    Ok(out)
}

/// Converts a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or a standalone `wasm_routine`) into a standard binary `.wasm` module using the default
/// system graph syntax resolver.
///
/// # Errors
/// Returns an error if the document fails strict syntax validation or contains invalid
/// WebAssembly instructions, types, or immediate arguments.
pub fn dcmstring_to_wasm(doc: &DcMstr) -> Result<Vec<u8>> {
    let resolver = default_syntax_resolver();
    dcmstring_to_wasm_with_resolver(doc, resolver.as_ref())
}

/// Converts a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or a standalone `wasm_routine`) into a standard binary `.wasm` module using the supplied
/// [`SyntaxRuleResolver`].
///
/// # Errors
/// Returns an error if the document fails strict syntax validation or contains invalid
/// WebAssembly instructions, types, or immediate arguments.
pub fn dcmstring_to_wasm_with_resolver(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    let dc_str = doc.to_dc_string_with_policy_and_resolver(
        &DcProjectionPolicy::strict(),
        resolver,
    )?;
    dcstring_to_wasm_with_resolver(&dc_str, resolver)
}

fn validate_lowered_wasm_document_tokens(
    tokens: &[DcChar],
    routine_layout: &RoutineHeaderLayout,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<()> {
    use ctb_storage_minimal::global_graph_layout::{
        SYSTEM_REGION_END, SYSTEM_REGION_START,
        unsupported_graph_block_description,
    };

    #[derive(Clone, Copy)]
    enum WasmTokenValidationClass {
        SingleLineComment,
        BlockComment,
        BinaryEncap,
        Allowed,
        Disallowed,
    }

    let mut class_memo: std::collections::HashMap<u128, WasmTokenValidationClass> =
        std::collections::HashMap::with_capacity(128);
    let mut idx = 0usize;
    while let Some(&tok) = tokens.get(idx) {
        let gid = tok.to_u128();
        if let Some(block_desc) = unsupported_graph_block_description(gid) {
            bail!(
                "Unsupported graph block reference {tok} ({block_desc}) in WASM-lowered document"
            );
        }
        let class = if let Some(&cached) = class_memo.get(&gid) {
            cached
        } else {
            let computed = if resolver
                .token_fills_role(gid, DcRole::BeginSingleLineComment)
                || resolver.token_fills_role(
                    gid,
                    DcRole::BeginSingleLineCommentNewLine,
                )
            {
                WasmTokenValidationClass::SingleLineComment
            } else if resolver.token_fills_role(gid, DcRole::BeginBlockComment)
                || resolver
                    .token_fills_role(gid, DcRole::BeginBlockCommentNewLine)
            {
                WasmTokenValidationClass::BlockComment
            } else if resolver
                .token_fills_role(gid, DcRole::StartEncapsulationBinary)
            {
                WasmTokenValidationClass::BinaryEncap
            } else if gid <= 0x10_FFFF
                || (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&gid)
                || resolver
                    .token_fills_role(gid, DcRole::AllowedWasmDocumentToken)
                || routine_layout
                    .prefix_tokens
                    .iter()
                    .chain(routine_layout.post_sig_tokens.iter())
                    .any(|hdr| {
                        hdr.token == tok
                            || resolver
                                .is_equivalent_to(gid, hdr.token.to_u128())
                    })
            {
                WasmTokenValidationClass::Allowed
            } else {
                WasmTokenValidationClass::Disallowed
            };
            class_memo.insert(gid, computed);
            computed
        };

        match class {
            WasmTokenValidationClass::SingleLineComment => {
                let mut closed = false;
                idx = idx.saturating_add(1);
                while let Some(&inner) = tokens.get(idx) {
                    let inner_gid = inner.to_u128();
                    if let Some(block_desc) =
                        unsupported_graph_block_description(inner_gid)
                    {
                        bail!(
                            "Unsupported graph block reference {inner} ({block_desc}) inside comment in WASM-lowered document"
                        );
                    }
                    if resolver.token_fills_role(inner_gid, DcRole::Escape) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    idx = idx.saturating_add(1);
                    if resolver.token_fills_role(
                        inner_gid,
                        DcRole::EndSingleLineComment,
                    ) {
                        closed = true;
                        break;
                    }
                }
                ensure!(closed, "Unclosed single-line comment in Dc-WASM document");
            }
            WasmTokenValidationClass::BlockComment => {
                let mut depth = 1usize;
                idx = idx.saturating_add(1);
                while depth > 0 {
                    let Some(&inner) = tokens.get(idx) else {
                        break;
                    };
                    let inner_gid = inner.to_u128();
                    if let Some(block_desc) =
                        unsupported_graph_block_description(inner_gid)
                    {
                        bail!(
                            "Unsupported graph block reference {inner} ({block_desc}) inside comment in WASM-lowered document"
                        );
                    }
                    if resolver.token_fills_role(inner_gid, DcRole::Escape) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    idx = idx.saturating_add(1);
                    if resolver
                        .token_fills_role(inner_gid, DcRole::BeginBlockComment)
                        || resolver.token_fills_role(
                            inner_gid,
                            DcRole::BeginBlockCommentNewLine,
                        )
                    {
                        depth = depth.saturating_add(1);
                    } else if resolver
                        .token_fills_role(inner_gid, DcRole::EndBlockComment)
                    {
                        depth = depth.saturating_sub(1);
                    }
                }
                ensure!(depth == 0, "Unclosed block comment in Dc-WASM document");
            }
            WasmTokenValidationClass::BinaryEncap => {
                let mut depth = 1usize;
                idx = idx.saturating_add(1);
                while depth > 0 {
                    let Some(&inner) = tokens.get(idx) else {
                        break;
                    };
                    let inner_gid = inner.to_u128();
                    if let Some(block_desc) =
                        unsupported_graph_block_description(inner_gid)
                    {
                        bail!(
                            "Unsupported graph block reference {inner} ({block_desc}) inside binary encapsulation in WASM-lowered document"
                        );
                    }
                    if resolver.token_fills_role(inner_gid, DcRole::Escape) {
                        idx = idx.saturating_add(2);
                        continue;
                    }
                    idx = idx.saturating_add(1);
                    if resolver.token_fills_role(
                        inner_gid,
                        DcRole::StartEncapsulationBinary,
                    ) {
                        depth = depth.saturating_add(1);
                    } else if resolver.token_fills_role(
                        inner_gid,
                        DcRole::EndEncapsulationBinary,
                    ) {
                        depth = depth.saturating_sub(1);
                    }
                }
                ensure!(depth == 0, "Unclosed binary encapsulation in Dc-WASM document");
            }
            WasmTokenValidationClass::Allowed => {
                idx = idx.saturating_add(1);
            }
            WasmTokenValidationClass::Disallowed => {
                bail!(
                    "Disallowed or non-deterministic Document Character {tok} in WASM-lowered document (only @deterministic() WASM/format Dcs and allow-listed WASM structural/capability Dcs are permitted)"
                );
            }
        }
    }
    Ok(())
}

/// Converts a [`DcStr`] containing a Dc-WASM program or `wasm_routine` into a standard
/// binary `.wasm` module using the default system graph syntax resolver.
///
/// # Errors
/// Returns an error if the document fails strict syntax validation or contains invalid
/// WebAssembly instructions, types, or immediate arguments.
pub fn dcstring_to_wasm(doc: &DcStr) -> Result<Vec<u8>> {
    let resolver = default_syntax_resolver();
    dcstring_to_wasm_with_resolver(doc, resolver.as_ref())
}

/// Converts a [`DcStr`] containing a Dc-WASM program or `wasm_routine` into a standard
/// binary `.wasm` module using the supplied [`SyntaxRuleResolver`].
///
/// # Errors
/// Returns an error if the document fails strict syntax validation or contains invalid
/// WebAssembly instructions, types, or immediate arguments.
pub fn dcstring_to_wasm_with_resolver(
    doc: &DcStr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    let raw_tokens: Vec<DcChar> = doc.chars().collect();
    let first_raw = raw_tokens
        .first()
        .copied()
        .context("Empty Dc-WASM document")?;

    let (pinned_resolver, body_raw_tokens) = if resolver.token_fills_role(
        first_raw.to_u128(),
        DcRole::BeginPinDescription,
    ) {
        let end_offset = raw_tokens
            .iter()
            .skip(1)
            .position(|ch| {
                resolver.token_fills_role(
                    ch.to_u128(),
                    DcRole::EndPinDescription,
                )
            })
            .context("Unclosed Dc 1965..Dc 1966 pin_description in Dc-WASM document")?;
        let pin_end_idx = end_offset.saturating_add(2);
        let pin_slice = raw_tokens
            .get(..pin_end_idx)
            .context("Dc 1965..Dc 1966 pin_description slice out of bounds")?;
        let pin_id =
            crate::navigator::extract_pin_node_id_from_pin_description(
                pin_slice, resolver, None,
            )?;
        let pinned =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(pin_id)?;
        // Reason for fallback: an exhausted slice after the pin header yields an empty slice that fails validation below.
        let rest = raw_tokens.get(pin_end_idx..).unwrap_or(&[]);
        (Some(pinned), rest)
    } else if resolver.token_fills_role(
        first_raw.to_u128(),
        DcRole::GlobalGraphSystemBlockMostRecentNodeId,
    ) {
        let first_pin_tok = raw_tokens.get(1).copied().context(
            "Missing System-block node ID operand after Dc 641 in Dc-WASM document",
        )?;
        ensure!(
            !resolver.token_fills_role(first_pin_tok.to_u128(), DcRole::Escape),
            "Escaped operand after Dc 641 is not a valid System-block snapshot pin in Dc-WASM document"
        );
        let (pin_dc, pin_end_idx) = if resolver.token_fills_role(
            first_pin_tok.to_u128(),
            DcRole::QuoteFollowingDcAsAtom,
        ) {
            let quoted_pin = raw_tokens.get(2).copied().context(
                "Dangling Dc 2239 in Dc 641 pin_description in Dc-WASM document",
            )?;
            (quoted_pin, 3usize)
        } else {
            (first_pin_tok, 2usize)
        };
        let pinned =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                pin_dc.to_u128(),
            )?;
        // Reason for fallback: an exhausted slice after the pin header yields an empty slice that fails validation below.
        let rest = raw_tokens.get(pin_end_idx..).unwrap_or(&[]);
        (Some(pinned), rest)
    } else {
        (None, raw_tokens.as_slice())
    };
    let active_resolver: &dyn SyntaxRuleResolver =
        if let Some(pinned) = &pinned_resolver {
            pinned.as_ref()
        } else {
            resolver
        };

    let mut raw_shorthands = Vec::with_capacity(body_raw_tokens.len());
    for &ch in body_raw_tokens {
        let sh = ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
            ch.to_u128(),
        );
        raw_shorthands.push(sh);
    }
    let mut expanded_mstr = DcMstring::new();
    expand_graph_wasm_shorthands(
        &raw_shorthands,
        active_resolver,
        &mut expanded_mstr,
    )?;
    let expanded_doc = expanded_mstr.to_dc_string_with_policy_and_resolver(
        &DcProjectionPolicy::strict(),
        active_resolver,
    )?;

    let routine_layout = extract_routine_header_layout(active_resolver)?;
    let tokens: Vec<DcChar> = expanded_doc.chars().collect();
    validate_lowered_wasm_document_tokens(
        &tokens,
        &routine_layout,
        active_resolver,
    )?;
    let unwrapped_tokens =
        if let (Some(&first_tok), Some(&second_tok), Some(&last_tok)) =
            (tokens.first(), tokens.get(1), tokens.last())
            && active_resolver
                .token_fills_role(first_tok.to_u128(), DcRole::BeginWasmProgram)
            && routine_layout.token_starts_routine(second_tok, active_resolver)
            && active_resolver
                .token_fills_role(last_tok.to_u128(), DcRole::EndWasmProgram)
            && let Some(inner) = tokens.get(1..tokens.len().saturating_sub(1))
        {
            inner
        } else {
            tokens.as_slice()
        };
    let mut cursor = TokenCursor::new(unwrapped_tokens, active_resolver);

    let first = cursor.peek().context("Empty Dc-WASM document")?;

    // Case 1: Standalone `wasm_routine` literal (`Dc 260`..`Dc 261`)
    if routine_layout.token_starts_routine(first, active_resolver) {
        let mut syms = WasmSymbolTable::default();
        syms.func_by_name.insert("main".to_owned(), 0);
        let routine = parse_wasm_routine_from_cursor(
            &mut cursor,
            "main".to_owned(),
            None,
            &syms,
        )?;
        ensure!(
            cursor.is_eof(),
            "Trailing tokens after standalone wasm_routine literal"
        );
        return encode_wasm_module(&[routine], &[], &[]);
    }

    // Validate top-level `Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"` document.
    // For multi-thousand-token compiler-emitted WASM modules (`> 2048` tokens),
    // `validate_lowered_wasm_document_tokens` + `TokenCursor` two-pass structural
    // and instruction assembly below already validate every token, block, and
    // operand without incurring quadratic PEG backtracking in `DcDocumentNavigator`.
    if tokens.len() <= 2048 {
        let mut nav = DcDocumentNavigator::from_dc_str(&expanded_doc);
        nav.validate_document_with_resolver(
            &DcProjectionPolicy::strict(),
            active_resolver,
        )?;
    }

    let prog_open = cursor.next()?;
    ensure!(
        cursor.token_fills_role(prog_open, DcRole::BeginWasmProgram),
        "Expected Dc 1927 (Begin WASM program) or wasm_routine literal, found {prog_open}"
    );

    let body_first = cursor.peek().context(
        "Unexpected end of stream after Dc 1927 (Begin WASM program)",
    )?;

    let mut routines = Vec::new();
    let mut globals = Vec::new();
    let mut data_segments = Vec::new();

    if cursor.token_fills_role(body_first, DcRole::BeginKvMap) {
        let _ = cursor.next()?;
        if let Some(len_peek) = cursor.peek()
            && cursor.token_fills_role(len_peek, DcRole::BeginNumber)
        {
            let _ = cursor.read_number()?;
        }
        // Consume keyType and valType headers of `Dc 559`
        for _ in 0..2 {
            let hdr_tok = cursor.next()?;
            if cursor.token_fills_role(hdr_tok, DcRole::BeginTypeDef) {
                let mut depth = 1usize;
                while depth > 0 {
                    let t = cursor.next()?;
                    if cursor.token_fills_role(t, DcRole::BeginTypeDef) {
                        depth = depth.saturating_add(1);
                    } else if cursor.token_fills_role(t, DcRole::EndTypeDef) {
                        depth = depth.saturating_sub(1);
                    }
                }
            }
        }

        // Pass 1: Scan `Dc 559` entries to populate globals, data segments, and the complete
        // module-wide `WasmSymbolTable` (enabling forward and recursive symbolic calls).
        let mut syms = WasmSymbolTable::default();
        let mut pending_routines: Vec<(
            String,
            Option<WasmFuncSignature>,
            usize,
            usize,
        )> = Vec::new();
        let mut next_data_offset = DC_WASM_MAILBOX_HEADER_LEN;
        while let Some(pair_peek) = cursor.peek() {
            if cursor.token_fills_role(pair_peek, DcRole::EndKvMap) {
                let _ = cursor.next()?;
                break;
            }
            let pair_open = cursor.next()?;
            ensure!(
                cursor.token_fills_role(pair_open, DcRole::BeginKvPair),
                "Expected Dc 514 (Key-value pair) inside WASM program map, found {pair_open}"
            );
            let (name, key_type) = cursor.read_identifier_with_type()?;
            let sep = cursor.next()?;
            ensure!(
                cursor.token_fills_role(sep, DcRole::ListElementSeparator),
                "Expected Dc 312 (List element separator) after WASM member key '{name}', found {sep}"
            );

            let val_peek = cursor
                .peek()
                .context("Missing value in WASM program key-value pair")?;
            if routine_layout.token_starts_routine(val_peek, active_resolver) {
                let ext_sig = match key_type {
                    ParsedKeyType::Routine(sig) => Some(sig),
                    ParsedKeyType::None => None,
                    ParsedKeyType::ValueType(_) => bail!(
                        "WASM routine member '{name}' has a non-Routine key type"
                    ),
                };
                let (r_start, r_end) = skip_wasm_routine_from_cursor(
                    &mut cursor,
                    &routine_layout,
                )?;
                let func_idx = u32::try_from(pending_routines.len())
                    .context("WASM routine count exceeds u32")?;
                ensure!(
                    syms.func_by_name.insert(name.clone(), func_idx).is_none(),
                    "Duplicate WASM routine member symbol '{name}'"
                );
                pending_routines.push((name, ext_sig, r_start, r_end));
            } else if cursor.token_fills_role(val_peek, DcRole::BeginNumber) {
                let num = cursor.read_number()?;
                let init_val = i64::try_from(&num).map_err(|_| {
                    anyhow!(
                        "WASM global '{name}' initializer {num} out of i64 range"
                    )
                })?;
                let valtype = match key_type {
                    ParsedKeyType::ValueType(vt) => vt,
                    ParsedKeyType::None => {
                        if i32::try_from(init_val).is_ok() {
                            WASM_VALTYPE_I32
                        } else {
                            WASM_VALTYPE_I64
                        }
                    }
                    ParsedKeyType::Routine(_) => bail!(
                        "WASM numeric global '{name}' cannot have a Routine key type"
                    ),
                };
                let glob_idx = u32::try_from(globals.len())
                    .context("WASM global count exceeds u32")?;
                ensure!(
                    syms.global_by_name
                        .insert(name.clone(), glob_idx)
                        .is_none(),
                    "Duplicate WASM global/data member symbol '{name}'"
                );
                globals.push(WasmGlobalDef {
                    name,
                    valtype,
                    mutable: true,
                    init_val,
                });
            } else if cursor
                .token_fills_role(val_peek, DcRole::StartEncapsulationBinary)
            {
                let bytes = cursor.read_encapsulated_data()?;
                let seg_len = u32::try_from(bytes.len())
                    .context("WASM data segment exceeds u32 length")?;
                let offset = next_data_offset;
                next_data_offset = next_data_offset
                    .checked_add(seg_len)
                    .context("WASM data segment offset overflow")?;
                data_segments.push(WasmDataDef { offset, bytes });
                // Also export an immutable i32 global with the segment's base offset under `name`
                let offset_i64 = i64::from(offset);
                let glob_idx = u32::try_from(globals.len())
                    .context("WASM global count exceeds u32")?;
                ensure!(
                    syms.global_by_name
                        .insert(name.clone(), glob_idx)
                        .is_none(),
                    "Duplicate WASM global/data member symbol '{name}'"
                );
                globals.push(WasmGlobalDef {
                    name,
                    valtype: WASM_VALTYPE_I32,
                    mutable: false,
                    init_val: offset_i64,
                });
            } else {
                bail!(
                    "Unsupported WASM member value starting with {val_peek} for key '{name}'; expected wasm_routine, number, or data"
                );
            }

            let pair_close = cursor.next()?;
            ensure!(
                cursor.token_fills_role(pair_close, DcRole::EndKvPair),
                "Expected Dc 515 (End key-value pair) after WASM member '{pair_close}'"
            );
        }

        let prog_close = cursor.next()?;
        ensure!(
            cursor.token_fills_role(prog_close, DcRole::EndWasmProgram),
            "Expected Dc 1928 (End WASM program), found {prog_close}"
        );

        // Pass 2: Assemble all routine bodies with complete function and global symbol tables.
        routines.reserve(pending_routines.len());
        for (name, ext_sig, r_start, r_end) in pending_routines {
            let r_slice = unwrapped_tokens
                .get(r_start..r_end)
                .context("Invalid deferred routine slice bounds")?;
            let mut r_cursor = TokenCursor::new(r_slice, active_resolver);
            let routine = parse_wasm_routine_from_cursor(
                &mut r_cursor,
                name,
                ext_sig,
                &syms,
            )?;
            ensure!(
                r_cursor.is_eof(),
                "Unconsumed tokens inside deferred WASM routine"
            );
            routines.push(routine);
        }
    } else {
        // Direct sequence of instructions inside `Dc 1927`..`Dc 1928`
        let mut syms = WasmSymbolTable::default();
        syms.func_by_name.insert("main".to_owned(), 0);
        let mut body_bytes = Vec::new();
        let _prog_close = assemble_instruction_sequence(
            &mut cursor,
            |cur, ch| cur.token_fills_role(ch, DcRole::EndWasmProgram),
            false,
            true,
            &syms,
            &mut body_bytes,
        )?;
        body_bytes.push(0x0B);
        routines.push(WasmRoutineDef {
            name: "main".to_owned(),
            signature: WasmFuncSignature {
                params: Vec::new(),
                results: Vec::new(),
            },
            locals: Vec::new(),
            body_bytes,
        });
    }

    ensure!(
        cursor.is_eof(),
        "Trailing tokens after Dc 1928 (End WASM program)"
    );

    encode_wasm_module(&routines, &globals, &data_segments)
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
    fn test_assemble_and_execute_wasm_program_in_tinywasm() -> Result<()> {
        let i32_dc = i32_type_dc();

        // Build a key-value WASM program (Dc 1927..1928) with:
        // 1. Routine `sum(p1: i32, p2: i32) -> i32`:
        //      local.get 0
        //      local.get 1
        //      i32.add
        // 2. Routine `accumulate_to_mem(n: i32) -> i32` (with 1 local `acc: i32`):
        //      loop $L (void):
        //        local.get 0 (n)
        //        local.get 1 (acc)
        //        i32.add
        //        local.set 1 (acc)
        //        local.get 0 (n)
        //        i32.const 1
        //        i32.sub
        //        local.tee 0 (n)
        //        br_if 0 ($L)
        //      end
        //      i32.const 0 (addr)
        //      local.get 1 (acc)
        //      i32.store memidx=0 align=2 offset=0
        //      i32.const 0 (addr)
        //      i32.load memidx=0 align=2 offset=0
        let mut prog = DcMstring::new();
        prog.push_char(DcChar::from_short(1927)); // Begin WASM program
        prog.push_char(DcChar::from_short(559)); // Begin key-value array (ordered)
        prog.push_char(DcChar::from_short(275)); // keyType = *
        prog.push_char(DcChar::from_short(275)); // valType = *

        // --- Pair 1: `sum` ---
        prog.push_char(DcChar::from_short(514)); // Begin key-value pair
        prog.push_char(DcChar::from_short(270)); // Begin identifier
        prog.push_char(DcChar::from_short(262)); // Begin type definition
        prog.push_char(DcChar::from_short(280)); // Routine
        prog.push_char(i32_dc); // returnType = i32
        prog.push_char(DcChar::from_short(310)); // Begin list (params)
        prog.push_char(DcChar::from_short(275));
        prog.push_char(DcChar::from_short(270));
        prog.push_char(i32_dc);
        prog.push_str("p1");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        prog.push_char(DcChar::from_short(270));
        prog.push_char(i32_dc);
        prog.push_str("p2");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(311)); // End list
        prog.push_char(DcChar::from_short(263)); // End type definition
        prog.push_str("sum");
        prog.push_char(DcChar::from_short(271)); // End identifier
        prog.push_char(DcChar::from_short(312)); // Separator
        // Routine body for `sum`
        prog.push_char(DcChar::from_short(260)); // Begin literal value
        prog.push_char(DcChar::from_short(262));
        prog.push_char(DcChar::from_short(280));
        prog.push_char(DcChar::from_short(263));
        prog.push_char(DcChar::from_short(679)); // local.get 0
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(679)); // local.get 1
        u32::encode_dc_mixed(&1, &mut prog)?;
        prog.push_char(DcChar::from_short(753)); // i32.add
        prog.push_char(DcChar::from_short(261)); // End literal value
        prog.push_char(DcChar::from_short(515)); // End key-value pair

        // --- Pair 2: `accumulate_to_mem` ---
        prog.push_char(DcChar::from_short(514)); // Begin key-value pair
        prog.push_char(DcChar::from_short(270)); // Begin identifier
        prog.push_char(DcChar::from_short(262));
        prog.push_char(DcChar::from_short(280));
        prog.push_char(i32_dc); // returnType = i32
        prog.push_char(DcChar::from_short(310)); // params: [i32/n]
        prog.push_char(DcChar::from_short(275));
        prog.push_char(DcChar::from_short(270));
        prog.push_char(i32_dc);
        prog.push_str("n");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(311));
        prog.push_char(DcChar::from_short(263));
        prog.push_str("accumulate_to_mem");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        // Routine body for `accumulate_to_mem`
        prog.push_char(DcChar::from_short(260));
        prog.push_char(DcChar::from_short(262));
        prog.push_char(DcChar::from_short(280));
        prog.push_char(DcChar::from_short(263));
        // Locals: [i32] (local index 1)
        prog.push_char(DcChar::from_short(310));
        prog.push_char(DcChar::from_short(275));
        prog.push_char(i32_dc);
        prog.push_char(DcChar::from_short(311));
        // loop (void)
        prog.push_char(DcChar::from_short(650)); // WASM loop
        prog.push_char(DcChar::from_short(316)); // Optional value absent (void)
        prog.push_char(DcChar::from_short(679)); // local.get 0
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(679)); // local.get 1
        u32::encode_dc_mixed(&1, &mut prog)?;
        prog.push_char(DcChar::from_short(753)); // i32.add
        prog.push_char(DcChar::from_short(680)); // local.set 1
        u32::encode_dc_mixed(&1, &mut prog)?;
        prog.push_char(DcChar::from_short(679)); // local.get 0
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(712)); // i32.const 1
        i32::encode_dc_mixed(&1, &mut prog)?;
        prog.push_char(DcChar::from_short(754)); // i32.sub
        prog.push_char(DcChar::from_short(681)); // local.tee 0
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(660)); // br_if 0
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(658)); // WASM end (loop)
        // Store result at linear memory address 0 and load it back
        prog.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(679)); // local.get 1
        u32::encode_dc_mixed(&1, &mut prog)?;
        prog.push_char(DcChar::from_short(701)); // i32.store (memidx=0, align=2, offset=0)
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(687)); // i32.load (memidx=0, align=2, offset=0)
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(261)); // End literal value
        prog.push_char(DcChar::from_short(515)); // End key-value pair

        prog.push_char(DcChar::from_short(560)); // End key-value array
        prog.push_char(DcChar::from_short(1928)); // End WASM program

        let wasm_bytes = dcmstring_to_wasm(&prog)?;

        // Parse and execute in TinyWasm
        let module = Module::parse_bytes(&wasm_bytes)
            .map_err(|e| anyhow!("tinywasm parse failed: {e:?}"))?;
        let mut store = Store::default();
        let instance = module
            .instantiate(&mut store, None)
            .map_err(|e| anyhow!("tinywasm instantiate failed: {e:?}"))?;

        let sum_fn = instance
            .exported_func::<(i32, i32), i32>(&store, "sum")
            .map_err(|e| anyhow!("exported_func sum failed: {e:?}"))?;
        let sum_res = sum_fn
            .call(&mut store, (19, 23))
            .map_err(|e| anyhow!("call sum failed: {e:?}"))?;
        assert_eq!(sum_res, 42);

        let acc_fn = instance
            .exported_func::<i32, i32>(&store, "accumulate_to_mem")
            .map_err(|e| {
                anyhow!("exported_func accumulate_to_mem failed: {e:?}")
            })?;
        // 10 + 9 + ... + 1 = 55
        let acc_res = acc_fn
            .call(&mut store, 10)
            .map_err(|e| anyhow!("call accumulate_to_mem failed: {e:?}"))?;
        assert_eq!(acc_res, 55);

        let mem = instance
            .exported_memory(&mut store, "memory")
            .map_err(|e| anyhow!("exported_memory failed: {e:?}"))?;
        let stored_bytes = mem
            .load(0, 4)
            .map_err(|e| anyhow!("memory load failed: {e:?}"))?;
        assert_eq!(stored_bytes, &55i32.to_le_bytes());

        Ok(())
    }

    #[crate::ctb_test]
    fn test_standalone_wasm_routine_if_else_globals_and_data_segments_in_tinywasm()
    -> Result<()> {
        let i32_dc = i32_type_dc();

        // 1. Standalone `wasm_routine`: `abs_val(x: i32) -> i32` using `if (result i32) .. else .. end`
        let mut routine_doc = DcMstring::new();
        routine_doc.push_char(DcChar::from_short(260)); // Begin literal value
        routine_doc.push_char(DcChar::from_short(262)); // Begin type definition
        routine_doc.push_char(DcChar::from_short(280)); // Routine
        routine_doc.push_char(i32_dc); // returnType = i32
        routine_doc.push_char(DcChar::from_short(310)); // params: [i32/x]
        routine_doc.push_char(DcChar::from_short(275));
        routine_doc.push_char(DcChar::from_short(270));
        routine_doc.push_char(i32_dc);
        routine_doc.push_str("x");
        routine_doc.push_char(DcChar::from_short(271));
        routine_doc.push_char(DcChar::from_short(311));
        routine_doc.push_char(DcChar::from_short(263)); // End type definition

        // x < 0:
        routine_doc.push_char(DcChar::from_short(679)); // local.get 0
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(723)); // i32.lt_s
        routine_doc.push_char(DcChar::from_short(651)); // WASM if
        routine_doc.push_char(i32_dc); // blocktype = i32
        // then: 0 - x
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(679)); // local.get 0
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(754)); // i32.sub
        routine_doc.push_char(DcChar::from_short(652)); // WASM else
        // else: x
        routine_doc.push_char(DcChar::from_short(679)); // local.get 0
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(658)); // WASM end (if)
        routine_doc.push_char(DcChar::from_short(261)); // End literal value

        let wasm_bytes = dcmstring_to_wasm(&routine_doc)?;
        let module = Module::parse_bytes(&wasm_bytes)
            .map_err(|e| anyhow!("tinywasm parse failed: {e:?}"))?;
        let mut store = Store::default();
        let instance = module
            .instantiate(&mut store, None)
            .map_err(|e| anyhow!("tinywasm instantiate failed: {e:?}"))?;
        let main_fn = instance
            .exported_func::<i32, i32>(&store, "main")
            .map_err(|e| anyhow!("exported_func main failed: {e:?}"))?;
        assert_eq!(main_fn.call(&mut store, -42).unwrap(), 42);
        assert_eq!(main_fn.call(&mut store, 17).unwrap(), 17);

        // 2. Program with a global (`base_offset = 100`) and a routine using `global.get 0` + negative `i32.const -25`
        let mut prog = DcMstring::new();
        prog.push_char(DcChar::from_short(1927)); // Begin WASM program
        prog.push_char(DcChar::from_short(559)); // Begin key-value array
        prog.push_char(DcChar::from_short(275));
        prog.push_char(DcChar::from_short(275));

        // Global member: `base = 100`
        prog.push_char(DcChar::from_short(514));
        prog.push_char(DcChar::from_short(270));
        prog.push_char(i32_dc);
        prog.push_str("base");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        i32::encode_dc_mixed(&100, &mut prog)?;
        prog.push_char(DcChar::from_short(515));

        // Routine member: `compute() -> i32` = `global.get 0 + (-25)` = 75
        prog.push_char(DcChar::from_short(514));
        prog.push_char(DcChar::from_short(270));
        prog.push_char(DcChar::from_short(262));
        prog.push_char(DcChar::from_short(280));
        prog.push_char(i32_dc);
        prog.push_char(DcChar::from_short(263));
        prog.push_str("compute");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        prog.push_char(DcChar::from_short(260));
        prog.push_char(DcChar::from_short(262));
        prog.push_char(DcChar::from_short(280));
        prog.push_char(DcChar::from_short(263));
        prog.push_char(DcChar::from_short(682)); // global.get 0
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(712)); // i32.const -25
        i32::encode_dc_mixed(&-25, &mut prog)?;
        prog.push_char(DcChar::from_short(753)); // i32.add
        prog.push_char(DcChar::from_short(261));
        prog.push_char(DcChar::from_short(515));

        prog.push_char(DcChar::from_short(560));
        prog.push_char(DcChar::from_short(1928));

        let prog_wasm = dcmstring_to_wasm(&prog)?;
        let prog_mod = Module::parse_bytes(&prog_wasm)
            .map_err(|e| anyhow!("tinywasm parse failed: {e:?}"))?;
        let mut prog_store = Store::default();
        let prog_inst = prog_mod
            .instantiate(&mut prog_store, None)
            .map_err(|e| anyhow!("tinywasm instantiate failed: {e:?}"))?;
        let compute_fn = prog_inst
            .exported_func::<(), i32>(&prog_store, "compute")
            .map_err(|e| anyhow!("exported_func compute failed: {e:?}"))?;
        assert_eq!(compute_fn.call(&mut prog_store, ()).unwrap(), 75);

        Ok(())
    }


    #[crate::ctb_test]
    fn test_symbolic_wasm_call_and_global_targets_forward_refs_and_unknown_error()
    -> Result<()> {
        // Forward-calling WAT module where `main` precedes `$forward_helper` and a data segment
        // precedes `$g_count` (testing both forward function resolution and data+global index order).
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (data $banner "OK")
              (global $g_count (mut i32) (i32.const 5))
              (func (export "main") (result i32)
                (global.set $g_count (call $forward_helper (global.get $g_count)))
                (i32.store (i32.const 8) (i32.const 512))
                (if (i32.eq (global.get $g_count) (i32.const 42))
                  (then
                    (i32.store8 (i32.const 512) (i32.load8_u (i32.const 32)))
                    (i32.store8 (i32.const 513) (i32.load8_u (i32.const 33)))
                    (i32.store (i32.const 12) (i32.const 2)))
                  (else
                    (unreachable)))
                (i32.const 0))
              (func $forward_helper (param $x i32) (result i32)
                (i32.add (local.get $x) (i32.const 37))))
        "#;
        let mk_dcmst = |s: &str| -> DcMstring {
            let mut m = DcMstring::new();
            for ch in s.chars() {
                m.push_char(DcChar::from_unicode(u32::from(ch)).unwrap());
            }
            m
        };
        let wasm_bytes = crate::converters::wat::wat_to_wasm(wat)?;
        let mut sess =
            DcWasmSession::from_wasm_bytes(&wasm_bytes, &mk_dcmst(""), None)?;
        let WasmStepOutcome::Complete(out) = sess.step()? else {
            bail!("Expected Complete from symbolic forward-calling WAT test");
        };
        assert_eq!(out, mk_dcmst("OK"));

        // Corrupt a symbolic call target to an unknown identifier and verify descriptive error.
        let mut shorthands =
            ctb_formats_dcdata::support::wat::wat_to_dc_shorthands(wat)?;
        // Replace Unicode 'f' (`u66`) in `forward_helper` call target inside `main` with 'z' (`u7a`).
        let first_f_pos = shorthands
            .iter()
            .position(|&t| {
                t == ctb_storage_minimal::shorthand::DcShorthand::Unicode(
                    u32::from(b'f'),
                )
            })
            .unwrap();
        shorthands[first_f_pos] =
            ctb_storage_minimal::shorthand::DcShorthand::Unicode(u32::from(
                b'z',
            ));
        let mut bad_mstr = DcMstring::new();
        for sh in shorthands {
            bad_mstr.push_char(DcChar::from_u128(sh.to_global_id()?));
        }
        let err = dcmstring_to_wasm(&bad_mstr).unwrap_err();
        assert!(
            err.to_string().contains(
                "Unknown symbolic WASM function target 'zorward_helper'"
            ),
            "Unexpected error: {err}"
        );
        Ok(())
    }
}
