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

//! Flat and folded S-expression WebAssembly instruction compiler to `.WASM` Document Character tokens.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

#[derive(Debug, Default)]
pub(super) struct FuncCompileCtx {
    pub(super) func_indices: BTreeMap<String, u32>,
    pub(super) func_symbols: Option<Vec<String>>,
    pub(super) func_param_types: Vec<Vec<WatValType>>,
    pub(super) global_indices: BTreeMap<String, u32>,
    pub(super) global_symbols: Option<Vec<String>>,
    pub(super) global_types: Vec<WatValType>,
    pub(super) local_indices: BTreeMap<String, u32>,
    pub(super) local_types: Vec<WatValType>,
    pub(super) const_values: BTreeMap<String, i64>,
    pub(super) label_stack: Vec<Option<String>>,
}

impl FuncCompileCtx {
    fn emit_func_target(&self, fn_idx: u32, out: &mut Vec<DcShorthand>) {
        if let Some(syms) = &self.func_symbols
            && let Ok(idx_usize) = usize::try_from(fn_idx)
            && let Some(sym) = syms.get(idx_usize)
        {
            push_identifier_shorthands(sym, &[], out);
        } else {
            out.extend(encode_u128_dc_shorthands(u128::from(fn_idx)));
        }
    }

    fn emit_global_target(&self, glob_idx: u32, out: &mut Vec<DcShorthand>) {
        if let Some(syms) = &self.global_symbols
            && let Ok(idx_usize) = usize::try_from(glob_idx)
            && let Some(sym) = syms.get(idx_usize)
        {
            push_identifier_shorthands(sym, &[], out);
        } else {
            out.extend(encode_u128_dc_shorthands(u128::from(glob_idx)));
        }
    }

    fn resolve_local(&self, tok: &str) -> Result<u32> {
        if tok.starts_with('$') {
            self.local_indices.get(tok).copied().with_context(|| {
                format!("Unknown WAT local or parameter '{tok}'")
            })
        } else {
            parse_wat_u32(tok)
        }
    }

    fn resolve_global(&self, tok: &str) -> Result<u32> {
        if tok.starts_with('$') {
            self.global_indices
                .get(tok)
                .copied()
                .with_context(|| format!("Unknown WAT global '{tok}'"))
        } else {
            parse_wat_u32(tok)
        }
    }

    fn resolve_func(&self, tok: &str) -> Result<u32> {
        if tok.starts_with('$') {
            self.func_indices
                .get(tok)
                .copied()
                .with_context(|| format!("Unknown WAT function '{tok}'"))
        } else {
            parse_wat_u32(tok)
        }
    }

    fn resolve_i32_const(&self, tok: &str) -> Result<i32> {
        if tok.starts_with('$') {
            let val = self
                .const_values
                .get(tok)
                .copied()
                .with_context(|| format!("Unknown WAT constant '{tok}'"))?;
            i32::try_from(val)
                .or_else(|_| u32::try_from(val).map(u32::cast_signed))
                .with_context(|| {
                    format!("WAT constant '{tok}' ({val}) overflows i32")
                })
        } else {
            parse_wat_i32(tok)
        }
    }

    fn resolve_i64_const(&self, tok: &str) -> Result<i64> {
        if tok.starts_with('$') {
            self.const_values
                .get(tok)
                .copied()
                .with_context(|| format!("Unknown WAT constant '{tok}'"))
        } else {
            parse_wat_i64(tok)
        }
    }

    fn resolve_u64_const(&self, tok: &str) -> Result<u64> {
        if tok.starts_with('$') {
            let val = self
                .const_values
                .get(tok)
                .copied()
                .with_context(|| format!("Unknown WAT constant '{tok}'"))?;
            u64::try_from(val).with_context(|| {
                format!(
                    "WAT constant '{tok}' ({val}) must be non-negative for unsigned offset/align"
                )
            })
        } else {
            parse_wat_u64(tok)
        }
    }

    fn resolve_label(&self, tok: &str) -> Result<u32> {
        if tok.starts_with('$') {
            for (depth, entry) in self.label_stack.iter().rev().enumerate() {
                if entry.as_deref() == Some(tok) {
                    return u32::try_from(depth)
                        .context("WAT label depth exceeds u32");
                }
            }
            bail!("Unknown WAT branch label '{tok}'");
        }
        parse_wat_u32(tok)
    }
}

pub(super) fn parse_result_type_list(list: &[SExpr]) -> Result<Option<WatValType>> {
    if list.first().and_then(SExpr::as_atom) != Some("result") {
        return Ok(None);
    }
    ensure!(
        list.len() == 2,
        "WAT (result ...) requires a single value type"
    );
    let ty_name = list
        .get(1)
        .and_then(SExpr::as_atom)
        .context("Expected value type atom inside (result ...)")?;
    let vt = WatValType::from_name(ty_name).with_context(|| {
        format!("Unsupported WAT result value type '{ty_name}'")
    })?;
    Ok(Some(vt))
}

fn emit_blocktype(bt: Option<WatValType>, out: &mut Vec<DcShorthand>) {
    if let Some(vt) = bt {
        out.push(vt.to_shorthand());
    } else {
        out.push(dc_to_sh(DC_OPTIONAL_ABSENT));
    }
}

fn emit_memarg_immediates(
    natural_align_exp: u32,
    memidx: u32,
    align_exp: u32,
    offset: u64,
    out: &mut Vec<DcShorthand>,
) {
    let _ = natural_align_exp;
    out.extend(encode_u128_dc_shorthands(u128::from(memidx)));
    out.extend(encode_u128_dc_shorthands(u128::from(align_exp)));
    out.extend(encode_u128_dc_shorthands(u128::from(offset)));
}

fn parse_align_exponent(raw_bytes_align: u64) -> Result<u32> {
    ensure!(
        raw_bytes_align > 0 && raw_bytes_align.is_power_of_two(),
        "WAT memory align={raw_bytes_align} must be a positive power of two"
    );
    Ok(raw_bytes_align.trailing_zeros())
}

fn consume_memarg_from_atoms(
    items: &[SExpr],
    cursor: &mut usize,
    natural_align_exp: u32,
    ctx: &FuncCompileCtx,
) -> Result<(u32, u32, u64)> {
    let mut memidx = 0u32;
    let mut align_exp = natural_align_exp;
    let mut offset = 0u64;

    if let Some(SExpr::Atom(a)) = items.get(*cursor)
        && !a.starts_with("offset=")
        && !a.starts_with("align=")
        && a.chars().next().is_some_and(|c| c.is_ascii_digit())
    {
        memidx = parse_wat_u32(a)?;
        *cursor = cursor.saturating_add(1);
    }

    while let Some(SExpr::Atom(a)) = items.get(*cursor) {
        if let Some(off_str) = a.strip_prefix("offset=") {
            offset = ctx.resolve_u64_const(off_str)?;
            *cursor = cursor.saturating_add(1);
        } else if let Some(align_str) = a.strip_prefix("align=") {
            let align_bytes = ctx.resolve_u64_const(align_str)?;
            align_exp = parse_align_exponent(align_bytes)?;
            *cursor = cursor.saturating_add(1);
        } else {
            break;
        }
    }

    Ok((memidx, align_exp, offset))
}

pub(super) fn parse_const_decl(
    sub: &[SExpr],
    consts: &mut BTreeMap<String, i64>,
) -> Result<()> {
    ensure!(
        sub.len() == 3,
        "WAT (const $NAME <integer>) requires a $-prefixed constant name and an integer value"
    );
    let cname = sub
        .get(1)
        .and_then(SExpr::as_atom)
        .context("Expected $-prefixed name in WAT (const $NAME <integer>)")?;
    ensure!(
        cname.starts_with('$'),
        "WAT constant name '{cname}' in (const ...) must start with '$'"
    );
    let val_tok = sub
        .get(2)
        .and_then(SExpr::as_atom)
        .context("Expected integer literal in WAT (const $NAME <integer>)")?;
    let val = if val_tok.starts_with('$') {
        *consts.get(val_tok).with_context(|| {
            format!("Unknown WAT constant '{val_tok}' referenced in (const {cname} ...)")
        })?
    } else {
        parse_wat_i64(val_tok)?
    };
    consts.insert(cname.to_owned(), val);
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Compiles both flat and folded S-expression WebAssembly instructions with label scoping"
)]
pub(super) fn compile_instr_sequence(
    items: &[SExpr],
    ctx: &mut FuncCompileCtx,
    out: &mut Vec<DcShorthand>,
) -> Result<()> {
    let mut idx = 0usize;
    while let Some(expr) = items.get(idx) {
        idx = idx.saturating_add(1);
        match expr {
            SExpr::List(list) => {
                if list.first().and_then(SExpr::as_atom) == Some("const") {
                    parse_const_decl(list, &mut ctx.const_values)?;
                } else {
                    compile_folded_sexpr(list, ctx, out)?;
                }
            }
            SExpr::StringLit(_) => {
                bail!("Unexpected string literal in WAT instruction stream");
            }
            SExpr::ContextDirective(_) => {
                bail!(
                    "Unexpected `;; @context(...)` directive inside WAT instruction stream"
                );
            }
            SExpr::Atom(raw_mnemonic) => {
                let mnemonic = normalize_wat_mnemonic(raw_mnemonic);
                let (short_dc, kind) = lookup_wat_instruction(mnemonic)
                    .with_context(|| {
                        format!("Unknown or unsupported WAT instruction '{raw_mnemonic}'")
                    })?;
                match kind {
                    WatImmediateKind::Block | WatImmediateKind::Loop => {
                        let mut label = None;
                        if let Some(SExpr::Atom(a)) = items.get(idx)
                            && a.starts_with('$')
                        {
                            label = Some(a.clone());
                            idx = idx.saturating_add(1);
                        }
                        let mut bt = None;
                        if let Some(SExpr::List(sub)) = items.get(idx)
                            && let Some(vt) = parse_result_type_list(sub)?
                        {
                            bt = Some(vt);
                            idx = idx.saturating_add(1);
                        }
                        out.push(DcShorthand::Short(short_dc));
                        emit_blocktype(bt, out);
                        ctx.label_stack.push(label);
                    }
                    WatImmediateKind::If => {
                        let mut label = None;
                        if let Some(SExpr::Atom(a)) = items.get(idx)
                            && a.starts_with('$')
                        {
                            label = Some(a.clone());
                            idx = idx.saturating_add(1);
                        }
                        let mut bt = None;
                        if let Some(SExpr::List(sub)) = items.get(idx)
                            && let Some(vt) = parse_result_type_list(sub)?
                        {
                            bt = Some(vt);
                            idx = idx.saturating_add(1);
                        }
                        out.push(DcShorthand::Short(short_dc));
                        emit_blocktype(bt, out);
                        ctx.label_stack.push(label);
                    }
                    WatImmediateKind::Else => {
                        if let Some(SExpr::Atom(a)) = items.get(idx)
                            && a.starts_with('$')
                        {
                            idx = idx.saturating_add(1);
                        }
                        out.push(DcShorthand::Short(short_dc));
                    }
                    WatImmediateKind::End => {
                        if let Some(SExpr::Atom(a)) = items.get(idx)
                            && a.starts_with('$')
                        {
                            idx = idx.saturating_add(1);
                        }
                        let _ = ctx.label_stack.pop().context(
                            "Unexpected 'end' without matching block/loop/if in WAT",
                        )?;
                        out.push(DcShorthand::Short(short_dc));
                    }
                    _ => {
                        emit_non_control_instruction_with_immediates(
                            mnemonic, short_dc, kind, items, &mut idx, ctx, out,
                        )?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn normalize_wat_mnemonic(raw: &str) -> &str {
    match raw {
        "get" => "local.get",
        "set" => "local.set",
        "tee" => "local.tee",
        other => other,
    }
}

fn expected_folded_operand_valtype(
    mnemonic: &str,
    imm_slice: &[SExpr],
    operand_idx: usize,
    ctx: &FuncCompileCtx,
) -> Result<WatValType> {
    match mnemonic {
        "local.set" | "local.tee" => {
            if let Some(tok) = imm_slice.get(1).and_then(SExpr::as_atom) {
                let loc_idx = usize::try_from(ctx.resolve_local(tok)?)?;
                if let Some(&vt) = ctx.local_types.get(loc_idx) {
                    return Ok(vt);
                }
            }
            Ok(WatValType::I32)
        }
        "global.set" => {
            if let Some(tok) = imm_slice.get(1).and_then(SExpr::as_atom) {
                let glob_idx = usize::try_from(ctx.resolve_global(tok)?)?;
                if let Some(&vt) = ctx.global_types.get(glob_idx) {
                    return Ok(vt);
                }
            }
            Ok(WatValType::I32)
        }
        "call" | "return_call" => {
            if let Some(tok) = imm_slice.get(1).and_then(SExpr::as_atom) {
                let fn_idx = usize::try_from(ctx.resolve_func(tok)?)?;
                if let Some(params) = ctx.func_param_types.get(fn_idx)
                    && let Some(&vt) = params.get(operand_idx)
                {
                    return Ok(vt);
                }
            }
            Ok(WatValType::I32)
        }
        "i32.wrap_i64" | "f32.convert_i64_s" | "f32.convert_i64_u"
        | "f64.convert_i64_s" | "f64.convert_i64_u" => Ok(WatValType::I64),
        "i64.extend_i32_s" | "i64.extend_i32_u" => Ok(WatValType::I32),
        _ if mnemonic.starts_with("i64.load") => Ok(WatValType::I32),
        _ if mnemonic.starts_with("i64.store") => {
            if operand_idx == 0 {
                Ok(WatValType::I32)
            } else {
                Ok(WatValType::I64)
            }
        }
        _ if mnemonic.starts_with("i64.") => Ok(WatValType::I64),
        _ => Ok(WatValType::I32),
    }
}

fn compile_folded_operand(
    op_expr: &SExpr,
    expected_vt: WatValType,
    ctx: &mut FuncCompileCtx,
    out: &mut Vec<DcShorthand>,
) -> Result<()> {
    match op_expr {
        SExpr::List(sub) => compile_folded_sexpr(sub, ctx, out),
        SExpr::StringLit(_) => {
            bail!("Unexpected string literal operand in folded WAT instruction")
        }
        SExpr::ContextDirective(_) => {
            bail!(
                "Unexpected `;; @context(...)` directive in folded WAT operand"
            )
        }
        SExpr::Atom(atom) => {
            if atom.starts_with('$') {
                if let Some(&loc_idx) = ctx.local_indices.get(atom) {
                    let (dc, _) = lookup_wat_instruction("local.get")
                        .context("Missing local.get opcode")?;
                    out.push(DcShorthand::Short(dc));
                    out.extend(encode_u128_dc_shorthands(u128::from(loc_idx)));
                    return Ok(());
                }
                if let Some(&glob_idx) = ctx.global_indices.get(atom) {
                    let (dc, _) = lookup_wat_instruction("global.get")
                        .context("Missing global.get opcode")?;
                    out.push(DcShorthand::Short(dc));
                    ctx.emit_global_target(glob_idx, out);
                    return Ok(());
                }
                if ctx.const_values.contains_key(atom) {
                    if expected_vt == WatValType::I64 {
                        let val = ctx.resolve_i64_const(atom)?;
                        let (dc, _) = lookup_wat_instruction("i64.const")
                            .context("Missing i64.const opcode")?;
                        out.push(DcShorthand::Short(dc));
                        out.extend(encode_i64_dc_shorthands(val));
                    } else {
                        let val = ctx.resolve_i32_const(atom)?;
                        let (dc, _) = lookup_wat_instruction("i32.const")
                            .context("Missing i32.const opcode")?;
                        out.push(DcShorthand::Short(dc));
                        out.extend(encode_i64_dc_shorthands(i64::from(val)));
                    }
                    return Ok(());
                }
                bail!(
                    "Unknown WAT local, global, or constant '{atom}' in folded operand"
                );
            }
            if expected_vt == WatValType::I64 {
                let val = parse_wat_i64(atom)?;
                let (dc, _) = lookup_wat_instruction("i64.const")
                    .context("Missing i64.const opcode")?;
                out.push(DcShorthand::Short(dc));
                out.extend(encode_i64_dc_shorthands(val));
            } else {
                let val = parse_wat_i32(atom)?;
                let (dc, _) = lookup_wat_instruction("i32.const")
                    .context("Missing i32.const opcode")?;
                out.push(DcShorthand::Short(dc));
                out.extend(encode_i64_dc_shorthands(i64::from(val)));
            }
            Ok(())
        }
    }
}

fn folded_immediate_end_index(
    mnemonic: &str,
    kind: WatImmediateKind,
    list: &[SExpr],
) -> usize {
    match kind {
        WatImmediateKind::None
        | WatImmediateKind::Block
        | WatImmediateKind::Loop
        | WatImmediateKind::If
        | WatImmediateKind::Else
        | WatImmediateKind::End => 1,
        WatImmediateKind::BrLabel
        | WatImmediateKind::FuncIdx
        | WatImmediateKind::LocalIdx
        | WatImmediateKind::GlobalIdx
        | WatImmediateKind::I32Const
        | WatImmediateKind::I64Const
        | WatImmediateKind::F32Const
        | WatImmediateKind::F64Const
        | WatImmediateKind::ValType => 2.min(list.len()),
        WatImmediateKind::BrTable => {
            let mut idx = 1usize;
            while matches!(list.get(idx), Some(SExpr::Atom(_))) {
                idx = idx.saturating_add(1);
            }
            idx
        }
        WatImmediateKind::CallIndirect => {
            if matches!(list.get(2), Some(SExpr::Atom(a)) if a.chars().next().is_some_and(|c| c.is_ascii_digit()))
            {
                3.min(list.len())
            } else {
                2.min(list.len())
            }
        }
        WatImmediateKind::TableIdx | WatImmediateKind::MemIdx => {
            let expected_ops = match mnemonic {
                "memory.size" | "table.size" | "data.drop" | "elem.drop" => 0,
                "memory.grow" => 1,
                "table.grow" => 2,
                "memory.fill" | "table.fill" => 3,
                _ => 0,
            };
            if list.len().saturating_sub(1) > expected_ops {
                2.min(list.len())
            } else {
                1
            }
        }
        WatImmediateKind::MemCopy => {
            let expected_ops = 3usize;
            let extra =
                list.len().saturating_sub(1).saturating_sub(expected_ops);
            1usize.saturating_add(extra.min(2)).min(list.len())
        }
        WatImmediateKind::MemArg { .. } => {
            let expected_ops = if mnemonic.contains(".store") {
                2usize
            } else {
                1usize
            };
            let mut idx = 1usize;
            let non_kv_count = list
                .iter()
                .skip(1)
                .filter(|item| {
                    !item.as_atom().is_some_and(|a| {
                        a.starts_with("offset=") || a.starts_with("align=")
                    })
                })
                .count();
            if non_kv_count > expected_ops
                && let Some(SExpr::Atom(a)) = list.get(idx)
                && !a.starts_with("offset=")
                && !a.starts_with("align=")
                && a.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                idx = idx.saturating_add(1);
            }
            while let Some(SExpr::Atom(a)) = list.get(idx) {
                if a.starts_with("offset=") || a.starts_with("align=") {
                    idx = idx.saturating_add(1);
                } else {
                    break;
                }
            }
            idx
        }
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Compiles folded S-expression instructions, control blocks, and inline operands"
)]
fn compile_folded_sexpr(
    list: &[SExpr],
    ctx: &mut FuncCompileCtx,
    out: &mut Vec<DcShorthand>,
) -> Result<()> {
    let raw_head = list.first().and_then(SExpr::as_atom).context(
        "WAT S-expression instruction must start with an opcode atom",
    )?;
    if raw_head == "when" {
        ensure!(
            list.len() >= 3,
            "Folded WAT (when <cond> <body>...) requires a condition and at least one body instruction"
        );
        let cond_expr =
            list.get(1).context("Missing condition in (when ...)")?;
        compile_folded_operand(cond_expr, WatValType::I32, ctx, out)?;
        let (if_dc, _) =
            lookup_wat_instruction("if").context("Missing 'if' opcode")?;
        out.push(DcShorthand::Short(if_dc));
        emit_blocktype(None, out);
        ctx.label_stack.push(None);
        let body = list
            .get(2..)
            .context("Missing body instructions in folded WAT (when ...)")?;
        compile_instr_sequence(body, ctx, out)?;
        let _ = ctx.label_stack.pop();
        let end_dc = lookup_wat_instruction("end")
            .map(|(dc, _)| dc)
            .context("Missing 'end' opcode")?;
        out.push(DcShorthand::Short(end_dc));
        return Ok(());
    }

    let head = normalize_wat_mnemonic(raw_head);
    let (short_dc, kind) = lookup_wat_instruction(head).with_context(|| {
        format!("Unknown or unsupported WAT instruction '{raw_head}'")
    })?;

    match kind {
        WatImmediateKind::Block | WatImmediateKind::Loop => {
            let mut pos = 1usize;
            let mut label = None;
            if let Some(SExpr::Atom(a)) = list.get(pos)
                && a.starts_with('$')
            {
                label = Some(a.clone());
                pos = pos.saturating_add(1);
            }
            let mut bt = None;
            if let Some(SExpr::List(sub)) = list.get(pos)
                && let Some(vt) = parse_result_type_list(sub)?
            {
                bt = Some(vt);
                pos = pos.saturating_add(1);
            }
            out.push(DcShorthand::Short(short_dc));
            emit_blocktype(bt, out);
            ctx.label_stack.push(label);
            let body = list
                .get(pos..)
                .context("Invalid block/loop body instruction slice")?;
            compile_instr_sequence(body, ctx, out)?;
            let _ = ctx.label_stack.pop();
            let end_dc = lookup_wat_instruction("end")
                .map(|(dc, _)| dc)
                .context("Missing 'end' opcode")?;
            out.push(DcShorthand::Short(end_dc));
        }
        WatImmediateKind::If => {
            let mut pos = 1usize;
            let mut label = None;
            if let Some(SExpr::Atom(a)) = list.get(pos)
                && a.starts_with('$')
                && !ctx.local_indices.contains_key(a)
                && !ctx.global_indices.contains_key(a)
                && !ctx.const_values.contains_key(a)
            {
                label = Some(a.clone());
                pos = pos.saturating_add(1);
            }
            let mut bt = None;
            if let Some(SExpr::List(sub)) = list.get(pos)
                && let Some(vt) = parse_result_type_list(sub)?
            {
                bt = Some(vt);
                pos = pos.saturating_add(1);
            }
            // Any expressions before `(then ...)` are condition operands pushed BEFORE `if`!
            while let Some(item) = list.get(pos) {
                if item
                    .as_list()
                    .and_then(|sub| sub.first())
                    .and_then(SExpr::as_atom)
                    == Some("then")
                {
                    break;
                }
                compile_folded_operand(item, WatValType::I32, ctx, out)?;
                pos = pos.saturating_add(1);
            }
            let then_list = list
                .get(pos)
                .and_then(SExpr::as_list)
                .context("Folded WAT (if ...) requires a (then ...) clause")?;
            ensure!(
                then_list.first().and_then(SExpr::as_atom) == Some("then"),
                "Expected (then ...) clause in folded WAT (if ...)"
            );
            pos = pos.saturating_add(1);

            out.push(DcShorthand::Short(short_dc));
            emit_blocktype(bt, out);
            ctx.label_stack.push(label);

            let then_body = then_list
                .get(1..)
                .context("Invalid (then ...) clause instruction slice")?;
            compile_instr_sequence(then_body, ctx, out)?;

            if let Some(else_expr) = list.get(pos) {
                let else_list = else_expr.as_list().context(
                    "Expected (else ...) list after (then ...) in folded WAT (if ...)",
                )?;
                ensure!(
                    else_list.first().and_then(SExpr::as_atom) == Some("else"),
                    "Expected (else ...) clause in folded WAT (if ...)"
                );
                pos = pos.saturating_add(1);
                let else_dc = lookup_wat_instruction("else")
                    .map(|(dc, _)| dc)
                    .context("Missing 'else' opcode")?;
                out.push(DcShorthand::Short(else_dc));
                let else_body = else_list
                    .get(1..)
                    .context("Invalid (else ...) clause instruction slice")?;
                compile_instr_sequence(else_body, ctx, out)?;
            }
            ensure!(
                pos == list.len(),
                "Unexpected trailing items in folded WAT (if ...)"
            );
            let _ = ctx.label_stack.pop();
            let end_dc = lookup_wat_instruction("end")
                .map(|(dc, _)| dc)
                .context("Missing 'end' opcode")?;
            out.push(DcShorthand::Short(end_dc));
        }
        _ => {
            let imm_end = folded_immediate_end_index(head, kind, list);
            let imm_slice = list
                .get(..imm_end)
                .context("Invalid folded instruction immediate slice")?;
            let operand_exprs = list
                .get(imm_end..)
                .context("Invalid folded instruction operand slice")?;
            for (op_idx, op_expr) in operand_exprs.iter().enumerate() {
                let expected_vt = expected_folded_operand_valtype(
                    head, imm_slice, op_idx, ctx,
                )?;
                compile_folded_operand(op_expr, expected_vt, ctx, out)?;
            }
            let mut imm_cursor = 1usize;
            emit_non_control_instruction_with_immediates(
                head,
                short_dc,
                kind,
                imm_slice,
                &mut imm_cursor,
                ctx,
                out,
            )?;
            ensure!(
                imm_cursor == imm_end,
                "Unconsumed immediate arguments in folded WAT instruction '({raw_head} ...)'"
            );
        }
    }
    Ok(())
}

#[allow(
    clippy::too_many_arguments,
    reason = "Emits opcode and immediate tokens from shared flat/folded immediate slice"
)]
fn emit_non_control_instruction_with_immediates(
    mnemonic: &str,
    short_dc: u32,
    kind: WatImmediateKind,
    items: &[SExpr],
    cursor: &mut usize,
    ctx: &FuncCompileCtx,
    out: &mut Vec<DcShorthand>,
) -> Result<()> {
    out.push(DcShorthand::Short(short_dc));
    match kind {
        WatImmediateKind::None => {}
        WatImmediateKind::BrLabel => {
            let lbl_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .with_context(|| {
                    format!(
                        "Expected label or depth immediate after '{mnemonic}'"
                    )
                })?;
            *cursor = cursor.saturating_add(1);
            let depth = ctx.resolve_label(lbl_tok)?;
            out.extend(encode_u128_dc_shorthands(u128::from(depth)));
        }
        WatImmediateKind::BrTable => {
            let mut depths = Vec::new();
            while let Some(SExpr::Atom(a)) = items.get(*cursor) {
                if let Ok(d) = ctx.resolve_label(a) {
                    depths.push(d);
                    *cursor = cursor.saturating_add(1);
                } else {
                    break;
                }
            }
            ensure!(
                !depths.is_empty(),
                "WAT 'br_table' requires at least a default label target"
            );
            let default_depth = depths
                .pop()
                .context("WAT 'br_table' missing default label")?;
            out.push(dc_to_sh(DC_BEGIN_LIST));
            out.push(DcShorthand::Format(FORMAT_INTEGER));
            for (i, d) in depths.iter().enumerate() {
                if i > 0 {
                    out.push(dc_to_sh(DC_LIST_ELEMENT_SEPARATOR));
                }
                out.extend(encode_u128_dc_shorthands(u128::from(*d)));
            }
            out.push(dc_to_sh(DC_END_LIST));
            out.extend(encode_u128_dc_shorthands(u128::from(default_depth)));
        }
        WatImmediateKind::FuncIdx => {
            let fn_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .with_context(|| {
                    format!(
                        "Expected function index or $name after '{mnemonic}'"
                    )
                })?;
            *cursor = cursor.saturating_add(1);
            let fn_idx = ctx.resolve_func(fn_tok)?;
            ctx.emit_func_target(fn_idx, out);
        }
        WatImmediateKind::CallIndirect => {
            let ty_tok =
                items.get(*cursor).and_then(SExpr::as_atom).with_context(
                    || format!("Expected type index after '{mnemonic}'"),
                )?;
            *cursor = cursor.saturating_add(1);
            let type_idx = parse_wat_u32(ty_tok)?;
            let table_idx = if let Some(SExpr::Atom(a)) = items.get(*cursor)
                && a.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                *cursor = cursor.saturating_add(1);
                parse_wat_u32(a)?
            } else {
                0
            };
            out.extend(encode_u128_dc_shorthands(u128::from(type_idx)));
            out.extend(encode_u128_dc_shorthands(u128::from(table_idx)));
        }
        WatImmediateKind::LocalIdx => {
            let loc_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .with_context(|| {
                    format!("Expected local index or $name after '{mnemonic}'")
                })?;
            *cursor = cursor.saturating_add(1);
            let loc_idx = ctx.resolve_local(loc_tok)?;
            out.extend(encode_u128_dc_shorthands(u128::from(loc_idx)));
        }
        WatImmediateKind::GlobalIdx => {
            let glob_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .with_context(|| {
                    format!("Expected global index or $name after '{mnemonic}'")
                })?;
            *cursor = cursor.saturating_add(1);
            let glob_idx = ctx.resolve_global(glob_tok)?;
            ctx.emit_global_target(glob_idx, out);
        }
        WatImmediateKind::TableIdx | WatImmediateKind::MemIdx => {
            let idx_val = if let Some(SExpr::Atom(a)) = items.get(*cursor)
                && a.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                *cursor = cursor.saturating_add(1);
                parse_wat_u32(a)?
            } else {
                0
            };
            out.extend(encode_u128_dc_shorthands(u128::from(idx_val)));
        }
        WatImmediateKind::MemCopy => {
            let idx0 = if let Some(SExpr::Atom(a)) = items.get(*cursor)
                && a.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                *cursor = cursor.saturating_add(1);
                parse_wat_u32(a)?
            } else {
                0
            };
            let idx1 = if let Some(SExpr::Atom(a)) = items.get(*cursor)
                && a.chars().next().is_some_and(|c| c.is_ascii_digit())
            {
                *cursor = cursor.saturating_add(1);
                parse_wat_u32(a)?
            } else {
                0
            };
            out.extend(encode_u128_dc_shorthands(u128::from(idx0)));
            out.extend(encode_u128_dc_shorthands(u128::from(idx1)));
        }
        WatImmediateKind::MemArg { natural_align_exp } => {
            let (memidx, align_exp, offset) = consume_memarg_from_atoms(
                items,
                cursor,
                natural_align_exp,
                ctx,
            )?;
            emit_memarg_immediates(
                natural_align_exp,
                memidx,
                align_exp,
                offset,
                out,
            );
        }
        WatImmediateKind::I32Const => {
            let num_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .context("Expected i32 literal or $const after 'i32.const'")?;
            *cursor = cursor.saturating_add(1);
            let val = ctx.resolve_i32_const(num_tok)?;
            out.extend(encode_i64_dc_shorthands(i64::from(val)));
        }
        WatImmediateKind::I64Const => {
            let num_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .context("Expected i64 literal or $const after 'i64.const'")?;
            *cursor = cursor.saturating_add(1);
            let val = ctx.resolve_i64_const(num_tok)?;
            out.extend(encode_i64_dc_shorthands(val));
        }
        WatImmediateKind::F32Const => {
            let num_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .context("Expected f32 literal after 'f32.const'")?;
            *cursor = cursor.saturating_add(1);
            let bits = if let Ok(u) = parse_wat_u32(num_tok) {
                u
            } else {
                let f = num_tok.parse::<f32>().with_context(|| {
                    format!("Invalid f32 literal '{num_tok}' in WAT")
                })?;
                f.to_bits()
            };
            out.extend(encode_u128_dc_shorthands(u128::from(bits)));
        }
        WatImmediateKind::F64Const => {
            let num_tok = items
                .get(*cursor)
                .and_then(SExpr::as_atom)
                .context("Expected f64 literal after 'f64.const'")?;
            *cursor = cursor.saturating_add(1);
            let bits = if let Ok(u) = parse_wat_u64(num_tok) {
                u
            } else {
                let f = num_tok.parse::<f64>().with_context(|| {
                    format!("Invalid f64 literal '{num_tok}' in WAT")
                })?;
                f.to_bits()
            };
            out.extend(encode_u128_dc_shorthands(u128::from(bits)));
        }
        WatImmediateKind::ValType => {
            let ty_tok =
                items.get(*cursor).and_then(SExpr::as_atom).with_context(
                    || format!("Expected value type after '{mnemonic}'"),
                )?;
            *cursor = cursor.saturating_add(1);
            let vt = WatValType::from_name(ty_tok).with_context(|| {
                format!("Unsupported WAT value type '{ty_tok}'")
            })?;
            out.push(vt.to_shorthand());
        }
        WatImmediateKind::Block
        | WatImmediateKind::Loop
        | WatImmediateKind::If
        | WatImmediateKind::Else
        | WatImmediateKind::End => {}
    }
    Ok(())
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

    #[crate::ctb_test]
    fn test_wat_single_function_and_folded_sexprs_to_shorthands() -> Result<()>
    {
        let wat = r#"
            ;; Workspace supervisor echo step
            (module
              (func (export "main") (result i32)
                (i32.store (i32.const 8) (i32.load (i32.const 0)))
                (i32.store (i32.const 12) (i32.load (i32.const 4)))
                (i32.const 0)))
        "#;
        let shorthands = wat_to_dc_shorthands(wat)?;
        let rendered = wat_to_dc_shorthand_string(wat)?;
        assert_eq!(
            rendered,
            "1927 260 262 280 f208 263 712 6 f199 135 7 712 6 f199 127 7 687 6 f199 127 7 6 f199 129 7 6 f199 127 7 701 6 f199 127 7 6 f199 129 7 6 f199 127 7 712 6 f199 139 7 712 6 f199 131 7 687 6 f199 127 7 6 f199 129 7 6 f199 127 7 701 6 f199 127 7 6 f199 129 7 6 f199 127 7 712 6 f199 127 7 261 1928"
        );
        assert_eq!(shorthands.first(), Some(&DcShorthand::Short(1927)));
        assert_eq!(shorthands.last(), Some(&DcShorthand::Short(1928)));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_wat_named_locals_labels_and_if_else() -> Result<()> {
        let wat = r#"
            (module
              (func (export "main") (local $ptr i32) (local $end i32) (result i32)
                (local.set $ptr (i32.load (i32.const 0)))
                (local.set $end (i32.add (local.get $ptr) (i32.load (i32.const 4))))
                (block $exit
                  (loop $top
                    (br_if $exit (i32.eq (local.get $ptr) (local.get $end)))
                    (local.set $ptr (i32.add (local.get $ptr) (i32.const 1)))
                    (br $top)))
                (if (result i32) (i32.eq (local.get $ptr) (local.get $end))
                  (then (i32.const 0))
                  (else (unreachable)))))
        "#;
        let shorthands = wat_to_dc_shorthands(wat)?;
        assert!(shorthands.contains(&DcShorthand::Short(649))); // block
        assert!(shorthands.contains(&DcShorthand::Short(650))); // loop
        assert!(shorthands.contains(&DcShorthand::Short(651))); // if
        assert!(shorthands.contains(&DcShorthand::Short(652))); // else
        assert!(shorthands.contains(&DcShorthand::Short(660))); // br_if
        Ok(())
    }

    #[crate::ctb_test]
    fn test_wat_readability_sugar_consts_inline_operands_and_when() -> Result<()>
    {
        let verbose_wat = r#"
            (module
              (func (export "_start") (result i32)
                (local $ptr i32)
                (local $val i32)
                (local.set $ptr (i32.load align=4 offset=0 (i32.const 0)))
                (if (i32.ge_u (local.get $ptr) (i32.const 64))
                  (then (unreachable)))
                (local.set $val (i32.load8_u align=1 offset=64 (local.get $ptr)))
                (i32.store align=4 offset=0 (i32.const 8) (i32.add (local.get $val) (i32.const 1)))
                (i64.store align=1 offset=0 (i32.const 68) (i64.const 1000000))
                (i32.const 0)))
        "#;
        let concise_wat = r#"
            (module
              (const $MB_IN_PTR 0)
              (const $MB_OUT_PTR 8)
              (const $CFG_BASE 64)
              (const $CFG_COMPUTE_QUOTA 68)
              (func (export "_start") (result i32)
                (local $ptr i32)
                (local $val i32)
                (set $ptr (i32.load $MB_IN_PTR))
                (when (i32.ge_u $ptr $CFG_BASE) (unreachable))
                (set $val (i32.load8_u offset=$CFG_BASE $ptr))
                (i32.store $MB_OUT_PTR (i32.add $val 1))
                (i64.store align=1 $CFG_COMPUTE_QUOTA 1000000)
                (i32.const 0)))
        "#;
        assert_eq!(
            wat_to_dc_shorthands(concise_wat)?,
            wat_to_dc_shorthands(verbose_wat)?
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_wat_folded_i64_operand_inference_and_memory_validation()
    -> Result<()> {
        let explicit_wat = r#"
            (module
              (memory (export "memory") 1)
              (global $g64 (mut i64) (i64.const 0))
              (func $helper (param $a i64) (param $b i32) (result i32)
                (i32.add (i32.wrap_i64 (local.get $a)) (local.get $b)))
              (func (export "main") (result i32)
                (local $x64 i64)
                (local.set $x64 (i64.const 0x1_0000_0005))
                (global.set $g64 (local.tee $x64 (i64.extend_i32_u (i32.const 42))))
                (return_call $helper (i64.const -9) (i32.wrap_i64 (i64.const 51)))))
        "#;
        let inferred_wat = r#"
            (module
              (memory (export "memory") 1)
              (const $FIFTY_ONE 51)
              (global $g64 (mut i64) (i64.const 0))
              (func $helper (param $a i64) (param $b i32) (result i32)
                (i32.add (i32.wrap_i64 $a) $b))
              (func (export "main") (result i32)
                (local $x64 i64)
                (set $x64 0x1_0000_0005)
                (global.set $g64 (tee $x64 (i64.extend_i32_u 42)))
                (return_call $helper -9 (i32.wrap_i64 $FIFTY_ONE))))
        "#;
        assert_eq!(
            wat_to_dc_shorthands(inferred_wat)?,
            wat_to_dc_shorthands(explicit_wat)?
        );

        let invalid_mem_wat = r#"
            (module
              (memory 2)
              (func (export "main") (result i32) (i32.const 0)))
        "#;
        assert!(wat_to_dc_shorthands(invalid_mem_wat).is_err());
        Ok(())
    }
}
