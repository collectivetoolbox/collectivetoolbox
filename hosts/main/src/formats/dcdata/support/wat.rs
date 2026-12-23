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

//! WebAssembly Text Format (`.wat`) to Document Character (`.WASM` Dc stream) converter
//! and staged Dc implementation loader (`bootstrap/stage1/`, `stage_1_impls/`, `impls/`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::dc::{
    DC_BASE64_PADDING, DC_BEGIN_IDENTIFIER, DC_BEGIN_KV_MAP, DC_BEGIN_KV_PAIR,
    DC_BEGIN_LIST, DC_BEGIN_LITERAL, DC_BEGIN_MODULE, DC_BEGIN_TYPE_DEF,
    DC_BEGIN_WASM_PROGRAM, DC_END_ENCAPSULATION_BINARY, DC_END_IDENTIFIER,
    DC_END_KV_MAP, DC_END_KV_PAIR, DC_END_LIST, DC_END_LITERAL,
    DC_END_TYPE_DEF, DC_END_WASM_PROGRAM, DC_LIST_ELEMENT_SEPARATOR,
    DC_NEGATIVE, DC_OPTIONAL_ABSENT, DC_START_ENCAPSULATION_BINARY,
    DC_TYPE_ANY, DC_TYPE_ROUTINE, DC_WASM_START,
};
use crate::dc_char::DcChar;
use crate::dc_number_minimal::{
    dc_base64_digit_to_char, u128_to_dc_number_chars,
};
use anyhow::anyhow;
use ctb_storage_minimal::shorthand::DcShorthand;
use std::collections::BTreeMap;
use std::path::Path;

mod instr_compiler;
use instr_compiler::*;
mod module_compiler;
pub use module_compiler::*;

const FORMAT_INTEGER: usize = 199;
const FORMAT_I32: usize = 208;
const FORMAT_I64: usize = 210;
const FORMAT_I128: usize = 212;
const FORMAT_F32: usize = 216;
const FORMAT_F64: usize = 217;
const SHORT_TYPE_META: u32 = 565;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WatValType {
    I32,
    I64,
    F32,
    F64,
    V128,
}

impl WatValType {
    fn from_name(s: &str) -> Option<Self> {
        match s {
            "i32" => Some(Self::I32),
            "i64" => Some(Self::I64),
            "f32" => Some(Self::F32),
            "f64" => Some(Self::F64),
            "v128" => Some(Self::V128),
            _ => None,
        }
    }

    const fn to_shorthand(self) -> DcShorthand {
        match self {
            Self::I32 => DcShorthand::Format(FORMAT_I32),
            Self::I64 => DcShorthand::Format(FORMAT_I64),
            Self::F32 => DcShorthand::Format(FORMAT_F32),
            Self::F64 => DcShorthand::Format(FORMAT_F64),
            Self::V128 => DcShorthand::Format(FORMAT_I128),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum WatToken {
    LParen,
    RParen,
    Atom(String),
    StringLit(Vec<u8>),
    ContextDirective(Vec<DcShorthand>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum SExpr {
    Atom(String),
    StringLit(Vec<u8>),
    List(Vec<Self>),
    ContextDirective(Vec<DcShorthand>),
}

impl SExpr {
    fn as_atom(&self) -> Option<&str> {
        match self {
            Self::Atom(s) => Some(s.as_str()),
            _ => None,
        }
    }

    fn as_list(&self) -> Option<&[Self]> {
        match self {
            Self::List(items) => Some(items.as_slice()),
            _ => None,
        }
    }
}

fn dc_to_sh(dc: DcChar) -> DcShorthand {
    DcShorthand::from_global_id(dc.to_u128())
}

/// Encodes an unsigned 128-bit integer into canonical `Dc 6 f199 ... Dc 7` shorthands.
#[must_use]
pub fn encode_u128_dc_shorthands(val: u128) -> Vec<DcShorthand> {
    u128_to_dc_number_chars(val)
        .into_iter()
        .map(dc_to_sh)
        .collect()
}

/// Encodes a signed 64-bit integer into canonical `Dc 6 f199 (11)? ... Dc 7` shorthands.
#[must_use]
pub fn encode_i64_dc_shorthands(val: i64) -> Vec<DcShorthand> {
    if val >= 0 {
        let abs = u128::from(val.unsigned_abs());
        encode_u128_dc_shorthands(abs)
    } else {
        let abs = u128::from(val.unsigned_abs());
        let mut toks = encode_u128_dc_shorthands(abs);
        toks.insert(2, dc_to_sh(DC_NEGATIVE));
        toks
    }
}

fn encode_binary_data_shorthands(bytes: &[u8]) -> Vec<DcShorthand> {
    let mut out = Vec::new();
    out.push(dc_to_sh(DC_START_ENCAPSULATION_BINARY));
    #[allow(
        clippy::expect_used,
        reason = "Provably infallible: usize fits in u128 on all supported 32-bit and 64-bit architectures"
    )]
    let len_u128 = u128::try_from(bytes.len()).expect("usize fits in u128");
    out.extend(encode_u128_dc_shorthands(len_u128));

    let mut idx = 0usize;
    while idx < bytes.len() {
        #[allow(
            clippy::expect_used,
            reason = "Range-checked bounds: loop condition idx < bytes.len() guarantees idx is in bounds"
        )]
        let b0 = *bytes.get(idx).expect("idx < bytes.len()");
        let b1_opt = bytes.get(idx.saturating_add(1)).copied();
        let b2_opt = bytes.get(idx.saturating_add(2)).copied();

        let d0 = b0 >> 2;
        // Reason for fallback: standard base64 chunk padding treats missing trailing bytes as zero.
        let d1 = ((b0 & 0x03) << 4) | (b1_opt.unwrap_or(0) >> 4);
        out.push(dc_to_sh(dc_base64_digit_to_char(d0)));
        out.push(dc_to_sh(dc_base64_digit_to_char(d1)));

        if let Some(b1) = b1_opt {
            // Reason for fallback: standard base64 chunk padding treats missing trailing bytes as zero.
            let d2 = ((b1 & 0x0F) << 2) | (b2_opt.unwrap_or(0) >> 6);
            out.push(dc_to_sh(dc_base64_digit_to_char(d2)));
        } else {
            out.push(dc_to_sh(DC_BASE64_PADDING));
        }

        if let Some(b2) = b2_opt {
            let d3 = b2 & 0x3F;
            out.push(dc_to_sh(dc_base64_digit_to_char(d3)));
        } else {
            out.push(dc_to_sh(DC_BASE64_PADDING));
        }

        idx = idx.saturating_add(3);
    }

    out.push(dc_to_sh(DC_END_ENCAPSULATION_BINARY));
    out
}

fn hex_nibble(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b.saturating_sub(b'0')),
        b'a'..=b'f' => Some(b.saturating_sub(b'a').saturating_add(10)),
        b'A'..=b'F' => Some(b.saturating_sub(b'A').saturating_add(10)),
        _ => None,
    }
}

fn parse_context_directive_comment(
    comment: &str,
) -> Result<Option<Vec<DcShorthand>>> {
    let trimmed = comment.trim();
    let Some(rest) = trimmed.strip_prefix("@context(") else {
        return Ok(None);
    };
    let Some((inner, trailing)) = rest.split_once(')') else {
        bail!("Unclosed `;; @context(...)` directive in WAT source");
    };
    let trailing_trimmed = trailing.trim();
    ensure!(
        trailing_trimmed.is_empty() || trailing_trimmed.starts_with(";;"),
        "Unexpected trailing text '{trailing_trimmed}' after `;; @context(...)`"
    );
    let mut ctx_tokens = Vec::new();
    for tok_str in inner.split_whitespace() {
        let parsed = DcShorthand::parse(tok_str).map_err(|e| {
            anyhow!(
                "Invalid DcShorthand '{tok_str}' in `;; @context(...)`: {e}"
            )
        })?;
        ctx_tokens.push(parsed);
    }
    ensure!(
        !ctx_tokens.is_empty(),
        "Empty `;; @context()` directive in WAT source"
    );
    Ok(Some(ctx_tokens))
}

fn tokenize_wat(src: &str) -> Result<Vec<WatToken>> {
    tokenize_wat_inner(src, false)
}

fn tokenize_wat_inner(
    src: &str,
    preserve_context_directives: bool,
) -> Result<Vec<WatToken>> {
    let bytes = src.as_bytes();
    let mut pos = 0usize;
    let mut tokens = Vec::new();

    while let Some(&b) = bytes.get(pos) {
        if b.is_ascii_whitespace() {
            pos = pos.saturating_add(1);
            continue;
        }
        // Line comment `;; ...`
        if b == b';' && bytes.get(pos.saturating_add(1)) == Some(&b';') {
            pos = pos.saturating_add(2);
            let comment_start = pos;
            let mut comment_end = pos;
            while let Some(&ch) = bytes.get(pos) {
                pos = pos.saturating_add(1);
                if ch == b'\n' {
                    break;
                }
                comment_end = pos;
            }
            if preserve_context_directives
                && let Some(comment_slice) = src.get(comment_start..comment_end)
                && let Some(ctx_tokens) =
                    parse_context_directive_comment(comment_slice)?
            {
                tokens.push(WatToken::ContextDirective(ctx_tokens));
            }
            continue;
        }
        // Block comment `(; ... ;)` (supports nesting)
        if b == b'(' && bytes.get(pos.saturating_add(1)) == Some(&b';') {
            pos = pos.saturating_add(2);
            let mut depth = 1usize;
            while depth > 0 {
                let Some(&c0) = bytes.get(pos) else {
                    bail!("Unclosed WAT block comment `(; ... ;)`");
                };
                if c0 == b'(' && bytes.get(pos.saturating_add(1)) == Some(&b';')
                {
                    depth = depth.saturating_add(1);
                    pos = pos.saturating_add(2);
                } else if c0 == b';'
                    && bytes.get(pos.saturating_add(1)) == Some(&b')')
                {
                    depth = depth.saturating_sub(1);
                    pos = pos.saturating_add(2);
                } else {
                    pos = pos.saturating_add(1);
                }
            }
            continue;
        }
        if b == b'(' {
            tokens.push(WatToken::LParen);
            pos = pos.saturating_add(1);
            continue;
        }
        if b == b')' {
            tokens.push(WatToken::RParen);
            pos = pos.saturating_add(1);
            continue;
        }
        if b == b'"' {
            pos = pos.saturating_add(1);
            let mut buf = Vec::new();
            let mut closed = false;
            while let Some(&ch) = bytes.get(pos) {
                pos = pos.saturating_add(1);
                if ch == b'"' {
                    closed = true;
                    break;
                }
                if ch == b'\\' {
                    let esc = *bytes.get(pos).context(
                        "Truncated escape sequence in WAT string literal",
                    )?;
                    pos = pos.saturating_add(1);
                    match esc {
                        b'n' => buf.push(b'\n'),
                        b'r' => buf.push(b'\r'),
                        b't' => buf.push(b'\t'),
                        b'\\' => buf.push(b'\\'),
                        b'"' => buf.push(b'"'),
                        b'\'' => buf.push(b'\''),
                        b'u' => {
                            ensure!(
                                bytes.get(pos) == Some(&b'{'),
                                "Expected '{{' after \\u in WAT string escape"
                            );
                            pos = pos.saturating_add(1);
                            let mut cp = 0u32;
                            let mut digits = 0usize;
                            while let Some(&hb) = bytes.get(pos) {
                                pos = pos.saturating_add(1);
                                if hb == b'}' {
                                    break;
                                }
                                if hb == b'_' {
                                    continue;
                                }
                                let nib = hex_nibble(hb).with_context(|| {
                                    format!(
                                        "Invalid hex digit '{}' in WAT \\u{{...}} escape",
                                        char::from(hb)
                                    )
                                })?;
                                cp = cp
                                    .checked_mul(16)
                                    .and_then(|v| v.checked_add(u32::from(nib)))
                                    .context("WAT \\u{...} escape overflow")?;
                                digits = digits.saturating_add(1);
                            }
                            ensure!(digits > 0, "Empty WAT \\u{{}} escape");
                            let scalar = char::from_u32(cp).with_context(|| {
                                format!("Invalid Unicode scalar U+{cp:04X} in WAT string")
                            })?;
                            let mut utf8 = [0u8; 4];
                            buf.extend_from_slice(
                                scalar.encode_utf8(&mut utf8).as_bytes(),
                            );
                        }
                        h0 => {
                            let n0 = hex_nibble(h0).with_context(|| {
                                format!(
                                    "Unsupported WAT string escape '\\{}'",
                                    char::from(h0)
                                )
                            })?;
                            let h1 = *bytes.get(pos).context(
                                "Truncated two-digit hex escape in WAT string",
                            )?;
                            pos = pos.saturating_add(1);
                            let n1 = hex_nibble(h1).with_context(|| {
                                format!(
                                    "Invalid second hex digit '{}' in WAT string escape",
                                    char::from(h1)
                                )
                            })?;
                            buf.push((n0 << 4) | n1);
                        }
                    }
                } else {
                    buf.push(ch);
                }
            }
            ensure!(closed, "Unclosed string literal in WAT source");
            tokens.push(WatToken::StringLit(buf));
            continue;
        }

        let start = pos;
        while let Some(&ch) = bytes.get(pos) {
            if ch.is_ascii_whitespace()
                || ch == b'('
                || ch == b')'
                || ch == b'"'
                || (ch == b';'
                    && bytes.get(pos.saturating_add(1)) == Some(&b';'))
            {
                break;
            }
            pos = pos.saturating_add(1);
        }
        let slice = src
            .get(start..pos)
            .context("Invalid UTF-8 atom slice in WAT source")?;
        tokens.push(WatToken::Atom(slice.to_owned()));
    }

    Ok(tokens)
}

fn parse_sexprs(tokens: &[WatToken]) -> Result<Vec<SExpr>> {
    let mut pos = 0usize;
    let mut top = Vec::new();
    while pos < tokens.len() {
        top.push(parse_one_sexpr(tokens, &mut pos)?);
    }
    Ok(top)
}

fn parse_one_sexpr(tokens: &[WatToken], pos: &mut usize) -> Result<SExpr> {
    let tok = tokens
        .get(*pos)
        .context("Unexpected end of WAT token stream")?;
    *pos = pos.saturating_add(1);
    match tok {
        WatToken::Atom(s) => Ok(SExpr::Atom(s.clone())),
        WatToken::StringLit(b) => Ok(SExpr::StringLit(b.clone())),
        WatToken::ContextDirective(ctx) => {
            Ok(SExpr::ContextDirective(ctx.clone()))
        }
        WatToken::RParen => bail!("Unexpected ')' in WAT source"),
        WatToken::LParen => {
            let mut items = Vec::new();
            loop {
                let Some(peek) = tokens.get(*pos) else {
                    bail!("Unclosed '(' in WAT source");
                };
                if matches!(peek, WatToken::RParen) {
                    *pos = pos.saturating_add(1);
                    return Ok(SExpr::List(items));
                }
                items.push(parse_one_sexpr(tokens, pos)?);
            }
        }
    }
}

fn parse_wat_u64(raw: &str) -> Result<u64> {
    let clean = raw.replace('_', "");
    if let Some(hex) = clean
        .strip_prefix("0x")
        .or_else(|| clean.strip_prefix("0X"))
    {
        u64::from_str_radix(hex, 16)
            .with_context(|| format!("Invalid hex u64 literal '{raw}' in WAT"))
    } else {
        clean
            .parse::<u64>()
            .with_context(|| format!("Invalid u64 literal '{raw}' in WAT"))
    }
}

fn parse_wat_u32(raw: &str) -> Result<u32> {
    let v = parse_wat_u64(raw)?;
    u32::try_from(v)
        .with_context(|| format!("WAT unsigned immediate '{raw}' exceeds u32"))
}

fn parse_wat_i64(raw: &str) -> Result<i64> {
    let clean = raw.replace('_', "");
    let (neg, body) = if let Some(rest) = clean.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = clean.strip_prefix('+') {
        (false, rest)
    } else {
        (false, clean.as_str())
    };
    let mag = if let Some(hex) =
        body.strip_prefix("0x").or_else(|| body.strip_prefix("0X"))
    {
        u64::from_str_radix(hex, 16)
            .with_context(|| format!("Invalid hex integer '{raw}' in WAT"))?
    } else {
        body.parse::<u64>()
            .with_context(|| format!("Invalid integer '{raw}' in WAT"))?
    };
    if neg {
        if mag == 0x8000_0000_0000_0000 {
            Ok(i64::MIN)
        } else {
            let signed = i64::try_from(mag).with_context(|| {
                format!("Negative WAT integer '{raw}' overflows i64")
            })?;
            Ok(signed.wrapping_neg())
        }
    } else {
        Ok(i64::from_le_bytes(mag.to_le_bytes()))
    }
}

fn parse_wat_i32(raw: &str) -> Result<i32> {
    let clean = raw.replace('_', "");
    let (neg, body) = if let Some(rest) = clean.strip_prefix('-') {
        (true, rest)
    } else if let Some(rest) = clean.strip_prefix('+') {
        (false, rest)
    } else {
        (false, clean.as_str())
    };
    let mag = if let Some(hex) =
        body.strip_prefix("0x").or_else(|| body.strip_prefix("0X"))
    {
        u32::from_str_radix(hex, 16).with_context(|| {
            format!("Invalid 32-bit hex integer '{raw}' in WAT")
        })?
    } else {
        body.parse::<u32>()
            .with_context(|| format!("Invalid 32-bit integer '{raw}' in WAT"))?
    };
    if neg {
        if mag == 0x8000_0000 {
            Ok(i32::MIN)
        } else {
            let signed = i32::try_from(mag).with_context(|| {
                format!("Negative WAT integer '{raw}' overflows i32")
            })?;
            Ok(signed.wrapping_neg())
        }
    } else {
        Ok(i32::from_le_bytes(mag.to_le_bytes()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum WatImmediateKind {
    None,
    Block,
    Loop,
    If,
    Else,
    End,
    BrLabel,
    BrTable,
    FuncIdx,
    CallIndirect,
    LocalIdx,
    GlobalIdx,
    TableIdx,
    MemIdx,
    MemCopy,
    MemArg { natural_align_exp: u32 },
    I32Const,
    I64Const,
    F32Const,
    F64Const,
    ValType,
}

#[allow(
    clippy::too_many_lines,
    reason = "Complete WebAssembly instruction mnemonic table mapping WAT mnemonics to short Dcs and immediate kinds"
)]
fn lookup_wat_instruction(mnemonic: &str) -> Option<(u32, WatImmediateKind)> {
    use WatImmediateKind as K;
    let base = DC_WASM_START.to_short_dc()?;
    let (offset, kind) = match mnemonic {
        "unreachable" => (0x00, K::None),
        "nop" => (0x01, K::None),
        "block" => (0x02, K::Block),
        "loop" => (0x03, K::Loop),
        "if" => (0x04, K::If),
        "else" => (0x05, K::Else),
        "end" => (0x0B, K::End),
        "br" => (0x0C, K::BrLabel),
        "br_if" => (0x0D, K::BrLabel),
        "br_table" => (0x0E, K::BrTable),
        "return" => (0x0F, K::None),
        "call" => (0x10, K::FuncIdx),
        "call_indirect" => (0x11, K::CallIndirect),
        "return_call" => (0x12, K::FuncIdx),
        "return_call_indirect" => (0x13, K::CallIndirect),
        "drop" => (0x1A, K::None),
        "select" => (0x1B, K::None),
        "local.get" => (0x20, K::LocalIdx),
        "local.set" => (0x21, K::LocalIdx),
        "local.tee" => (0x22, K::LocalIdx),
        "global.get" => (0x23, K::GlobalIdx),
        "global.set" => (0x24, K::GlobalIdx),
        "table.get" => (0x25, K::TableIdx),
        "table.set" => (0x26, K::TableIdx),
        "i32.load" => (
            0x28,
            K::MemArg {
                natural_align_exp: 2,
            },
        ),
        "i64.load" => (
            0x29,
            K::MemArg {
                natural_align_exp: 3,
            },
        ),
        "f32.load" => (
            0x2A,
            K::MemArg {
                natural_align_exp: 2,
            },
        ),
        "f64.load" => (
            0x2B,
            K::MemArg {
                natural_align_exp: 3,
            },
        ),
        "i32.load8_s" => (
            0x2C,
            K::MemArg {
                natural_align_exp: 0,
            },
        ),
        "i32.load8_u" => (
            0x2D,
            K::MemArg {
                natural_align_exp: 0,
            },
        ),
        "i32.load16_s" => (
            0x2E,
            K::MemArg {
                natural_align_exp: 1,
            },
        ),
        "i32.load16_u" => (
            0x2F,
            K::MemArg {
                natural_align_exp: 1,
            },
        ),
        "i64.load8_s" => (
            0x30,
            K::MemArg {
                natural_align_exp: 0,
            },
        ),
        "i64.load8_u" => (
            0x31,
            K::MemArg {
                natural_align_exp: 0,
            },
        ),
        "i64.load16_s" => (
            0x32,
            K::MemArg {
                natural_align_exp: 1,
            },
        ),
        "i64.load16_u" => (
            0x33,
            K::MemArg {
                natural_align_exp: 1,
            },
        ),
        "i64.load32_s" => (
            0x34,
            K::MemArg {
                natural_align_exp: 2,
            },
        ),
        "i64.load32_u" => (
            0x35,
            K::MemArg {
                natural_align_exp: 2,
            },
        ),
        "i32.store" => (
            0x36,
            K::MemArg {
                natural_align_exp: 2,
            },
        ),
        "i64.store" => (
            0x37,
            K::MemArg {
                natural_align_exp: 3,
            },
        ),
        "f32.store" => (
            0x38,
            K::MemArg {
                natural_align_exp: 2,
            },
        ),
        "f64.store" => (
            0x39,
            K::MemArg {
                natural_align_exp: 3,
            },
        ),
        "i32.store8" => (
            0x3A,
            K::MemArg {
                natural_align_exp: 0,
            },
        ),
        "i32.store16" => (
            0x3B,
            K::MemArg {
                natural_align_exp: 1,
            },
        ),
        "i64.store8" => (
            0x3C,
            K::MemArg {
                natural_align_exp: 0,
            },
        ),
        "i64.store16" => (
            0x3D,
            K::MemArg {
                natural_align_exp: 1,
            },
        ),
        "i64.store32" => (
            0x3E,
            K::MemArg {
                natural_align_exp: 2,
            },
        ),
        "memory.size" => (0x3F, K::MemIdx),
        "memory.grow" => (0x40, K::MemIdx),
        "i32.const" => (0x41, K::I32Const),
        "i64.const" => (0x42, K::I64Const),
        "f32.const" => (0x43, K::F32Const),
        "f64.const" => (0x44, K::F64Const),
        "i32.eqz" => (0x45, K::None),
        "i32.eq" => (0x46, K::None),
        "i32.ne" => (0x47, K::None),
        "i32.lt_s" => (0x48, K::None),
        "i32.lt_u" => (0x49, K::None),
        "i32.gt_s" => (0x4A, K::None),
        "i32.gt_u" => (0x4B, K::None),
        "i32.le_s" => (0x4C, K::None),
        "i32.le_u" => (0x4D, K::None),
        "i32.ge_s" => (0x4E, K::None),
        "i32.ge_u" => (0x4F, K::None),
        "i64.eqz" => (0x50, K::None),
        "i64.eq" => (0x51, K::None),
        "i64.ne" => (0x52, K::None),
        "i64.lt_s" => (0x53, K::None),
        "i64.lt_u" => (0x54, K::None),
        "i64.gt_s" => (0x55, K::None),
        "i64.gt_u" => (0x56, K::None),
        "i64.le_s" => (0x57, K::None),
        "i64.le_u" => (0x58, K::None),
        "i64.ge_s" => (0x59, K::None),
        "i64.ge_u" => (0x5A, K::None),
        "f32.eq" => (0x5B, K::None),
        "f32.ne" => (0x5C, K::None),
        "f32.lt" => (0x5D, K::None),
        "f32.gt" => (0x5E, K::None),
        "f32.le" => (0x5F, K::None),
        "f32.ge" => (0x60, K::None),
        "f64.eq" => (0x61, K::None),
        "f64.ne" => (0x62, K::None),
        "f64.lt" => (0x63, K::None),
        "f64.gt" => (0x64, K::None),
        "f64.le" => (0x65, K::None),
        "f64.ge" => (0x66, K::None),
        "i32.clz" => (0x67, K::None),
        "i32.ctz" => (0x68, K::None),
        "i32.popcnt" => (0x69, K::None),
        "i32.add" => (0x6A, K::None),
        "i32.sub" => (0x6B, K::None),
        "i32.mul" => (0x6C, K::None),
        "i32.div_s" => (0x6D, K::None),
        "i32.div_u" => (0x6E, K::None),
        "i32.rem_s" => (0x6F, K::None),
        "i32.rem_u" => (0x70, K::None),
        "i32.and" => (0x71, K::None),
        "i32.or" => (0x72, K::None),
        "i32.xor" => (0x73, K::None),
        "i32.shl" => (0x74, K::None),
        "i32.shr_s" => (0x75, K::None),
        "i32.shr_u" => (0x76, K::None),
        "i32.rotl" => (0x77, K::None),
        "i32.rotr" => (0x78, K::None),
        "i64.clz" => (0x79, K::None),
        "i64.ctz" => (0x7A, K::None),
        "i64.popcnt" => (0x7B, K::None),
        "i64.add" => (0x7C, K::None),
        "i64.sub" => (0x7D, K::None),
        "i64.mul" => (0x7E, K::None),
        "i64.div_s" => (0x7F, K::None),
        "i64.div_u" => (0x80, K::None),
        "i64.rem_s" => (0x81, K::None),
        "i64.rem_u" => (0x82, K::None),
        "i64.and" => (0x83, K::None),
        "i64.or" => (0x84, K::None),
        "i64.xor" => (0x85, K::None),
        "i64.shl" => (0x86, K::None),
        "i64.shr_s" => (0x87, K::None),
        "i64.shr_u" => (0x88, K::None),
        "i64.rotl" => (0x89, K::None),
        "i64.rotr" => (0x8A, K::None),
        "f32.abs" => (0x8B, K::None),
        "f32.neg" => (0x8C, K::None),
        "f32.ceil" => (0x8D, K::None),
        "f32.floor" => (0x8E, K::None),
        "f32.trunc" => (0x8F, K::None),
        "f32.nearest" => (0x90, K::None),
        "f32.sqrt" => (0x91, K::None),
        "f32.add" => (0x92, K::None),
        "f32.sub" => (0x93, K::None),
        "f32.mul" => (0x94, K::None),
        "f32.div" => (0x95, K::None),
        "f32.min" => (0x96, K::None),
        "f32.max" => (0x97, K::None),
        "f32.copysign" => (0x98, K::None),
        "f64.abs" => (0x99, K::None),
        "f64.neg" => (0x9A, K::None),
        "f64.ceil" => (0x9B, K::None),
        "f64.floor" => (0x9C, K::None),
        "f64.trunc" => (0x9D, K::None),
        "f64.nearest" => (0x9E, K::None),
        "f64.sqrt" => (0x9F, K::None),
        "f64.add" => (0xA0, K::None),
        "f64.sub" => (0xA1, K::None),
        "f64.mul" => (0xA2, K::None),
        "f64.div" => (0xA3, K::None),
        "f64.min" => (0xA4, K::None),
        "f64.max" => (0xA5, K::None),
        "f64.copysign" => (0xA6, K::None),
        "i32.wrap_i64" => (0xA7, K::None),
        "i32.trunc_f32_s" => (0xA8, K::None),
        "i32.trunc_f32_u" => (0xA9, K::None),
        "i32.trunc_f64_s" => (0xAA, K::None),
        "i32.trunc_f64_u" => (0xAB, K::None),
        "i64.extend_i32_s" => (0xAC, K::None),
        "i64.extend_i32_u" => (0xAD, K::None),
        "i64.trunc_f32_s" => (0xAE, K::None),
        "i64.trunc_f32_u" => (0xAF, K::None),
        "i64.trunc_f64_s" => (0xB0, K::None),
        "i64.trunc_f64_u" => (0xB1, K::None),
        "f32.convert_i32_s" => (0xB2, K::None),
        "f32.convert_i32_u" => (0xB3, K::None),
        "f32.convert_i64_s" => (0xB4, K::None),
        "f32.convert_i64_u" => (0xB5, K::None),
        "f32.demote_f64" => (0xB6, K::None),
        "f64.convert_i32_s" => (0xB7, K::None),
        "f64.convert_i32_u" => (0xB8, K::None),
        "f64.convert_i64_s" => (0xB9, K::None),
        "f64.convert_i64_u" => (0xBA, K::None),
        "f64.promote_f32" => (0xBB, K::None),
        "i32.reinterpret_f32" => (0xBC, K::None),
        "i64.reinterpret_f64" => (0xBD, K::None),
        "f32.reinterpret_i32" => (0xBE, K::None),
        "f64.reinterpret_i64" => (0xBF, K::None),
        "i32.extend8_s" => (0xC0, K::None),
        "i32.extend16_s" => (0xC1, K::None),
        "i64.extend8_s" => (0xC2, K::None),
        "i64.extend16_s" => (0xC3, K::None),
        "i64.extend32_s" => (0xC4, K::None),
        "ref.null" => (0xD0, K::ValType),
        "ref.is_null" => (0xD1, K::None),
        "ref.func" => (0xD2, K::FuncIdx),
        "ref.eq" => (0xD3, K::None),
        "ref.as_non_null" => (0xD4, K::None),
        "br_on_null" => (0xD5, K::BrLabel),
        "br_on_non_null" => (0xD6, K::BrLabel),
        // 0xFC Extended Instructions (Dc 1159 = base + 512)
        "i32.trunc_sat_f32_s" => (512, K::None),
        "i32.trunc_sat_f32_u" => (513, K::None),
        "i32.trunc_sat_f64_s" => (514, K::None),
        "i32.trunc_sat_f64_u" => (515, K::None),
        "i64.trunc_sat_f32_s" => (516, K::None),
        "i64.trunc_sat_f32_u" => (517, K::None),
        "i64.trunc_sat_f64_s" => (518, K::None),
        "i64.trunc_sat_f64_u" => (519, K::None),
        "memory.init" => (520, K::MemCopy),
        "data.drop" => (521, K::TableIdx),
        "memory.copy" => (522, K::MemCopy),
        "memory.fill" => (523, K::MemIdx),
        "table.init" => (524, K::MemCopy),
        "elem.drop" => (525, K::TableIdx),
        "table.copy" => (526, K::MemCopy),
        "table.grow" => (527, K::TableIdx),
        "table.size" => (528, K::TableIdx),
        "table.fill" => (529, K::TableIdx),
        _ => return None,
    };
    Some((base.saturating_add(offset), kind))
}

/// Stage classification for implementation files under `bootstrap/` and `src/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ImplStage {
    /// `bootstrap/stage1/`: Most basic language syntax Dcs and execution kernel implemented in `.wat`.
    Stage0,
    /// `bootstrap/stage2/`: Bootstrap StageL 3 standard library and StageR 3 compiler (`.sl3`/`.dcsh`).
    Stage1,
    /// `bootstrap/stage3/`: Core StageR 3 libraries and overlays (`.sr3`/`.sl3`/`.dcsh`).
    Stage2,
    /// `src/`: General implementations of remaining Dcs (`.em3`/`.sr3`/`.sl3`/`.dcsh`).
    Impls,
}

impl ImplStage {
    /// All implementation stages in bootstrap order.
    pub const ALL: [Self; 4] =
        [Self::Stage0, Self::Stage1, Self::Stage2, Self::Impls];

    /// Higher-level VSO / StageR stages above `bootstrap/stage1/` in bootstrap order.
    pub const NAMESPACE_STAGES: [Self; 3] =
        [Self::Stage1, Self::Stage2, Self::Impls];

    /// Relative directory name inside the repository root.
    #[must_use]
    pub const fn dir_name(self) -> &'static str {
        match self {
            Self::Stage0 => "bootstrap/stage1",
            Self::Stage1 => "bootstrap/stage2",
            Self::Stage2 => "bootstrap/stage3",
            Self::Impls => "src",
        }
    }
}

/// Resolves the directory containing `bootstrap/` and `src/` from either a
/// repository root or the `assets/dcdata` directory.
#[must_use]
pub(crate) fn impl_source_root(data_or_repo_dir: &Path) -> std::path::PathBuf {
    if data_or_repo_dir.file_name().is_some_and(|n| n == "dcdata")
        && let Some(assets_dir) = data_or_repo_dir.parent()
        && assets_dir.file_name().is_some_and(|n| n == "assets")
        && let Some(repo_root) = assets_dir.parent()
    {
        return repo_root.to_path_buf();
    }
    data_or_repo_dir.to_path_buf()
}

/// Callback type used to compile higher-stage `.sl3` / `.sr3` implementation files using
/// previously loaded lower-stage bootstrap compilers.
pub type StagedSourceCompiler<'a> = dyn Fn(ImplStage, &str, &str, &[StagedDcImpl]) -> Result<Vec<DcShorthand>>
    + 'a;

/// Parsed leading comment directives for a staged implementation file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct StagedHeaderDirectives {
    /// Decomposition tag (`"semantic"` or `"equiv"`).
    pub decomp_tag: String,
    /// Optional 1-based line and System-block entity ID from `@dc l<id>`.
    pub dc_entity: Option<(usize, u128)>,
    /// Optional 1-based line and `(src, dst)` shorthands from `@converts(<src> <dst>)`.
    pub converts: Option<(usize, DcShorthand, DcShorthand)>,
}

/// One compiled Dc, Format, or standalone converter Routine implementation loaded from
/// `bootstrap/stage1/`, `stage_1_impls/`, `stage_2_impls/`, or `impls/`.
#[derive(Debug, Clone)]
pub struct StagedDcImpl {
    /// Stage folder from which this implementation was loaded.
    pub stage: ImplStage,
    /// Repository-relative path (`src/formats/dcdata/data-src/...`).
    pub rel_path: String,
    /// Target Short Dc (`DcShorthand::Short`), Format Dc (`DcShorthand::Format`), or standalone
    /// System-block Routine entity (`DcShorthand::Long`) implemented by this file.
    pub target: DcShorthand,
    /// Optional `(src, dst)` conversion signature declared via `@converts(<src> <dst>)` on a
    /// standalone converter/compiler routine entity (`Dc 280 "Built-in type identifier: Routine"`
    /// with `Dc 595 "Data format or type description"` `[Dc 302 "Type conversion" <src> <dst>]`).
    pub converts: Option<(DcShorthand, DcShorthand)>,
    /// Optional `Dc 646 "In context of"` type/operation context shorthands qualifying this implementation.
    pub context_tokens: Vec<DcShorthand>,
    /// Decomposition tag (`"semantic"` or `"equiv"`).
    pub decomp_tag: String,
    /// Compiled Dc shorthand tokens.
    pub tokens: Vec<DcShorthand>,
}

impl StagedDcImpl {
    /// Formats this implementation as a `<semantic>...`, `<semantic@ctx>...`, or `<equiv>...`
    /// decomposition entry compatible with `DcDefn::decompositions`.
    #[must_use]
    pub fn to_decomposition_entry(&self) -> String {
        let joined: Vec<String> =
            self.tokens.iter().map(ToString::to_string).collect();
        if self.context_tokens.is_empty() {
            format!("<{}>{}", self.decomp_tag, joined.join(" "))
        } else {
            let ctx_joined: Vec<String> = self
                .context_tokens
                .iter()
                .map(ToString::to_string)
                .collect();
            format!(
                "<{}@{}>{}",
                self.decomp_tag,
                ctx_joined.join(" "),
                joined.join(" ")
            )
        }
    }
}

fn parse_target_from_stem(stem: &str, rel_path: &str) -> Result<DcShorthand> {
    let prefix = stem
        .split(['_', '-'])
        .next()
        .context("Missing filename stem prefix")?
        .trim();
    ensure!(
        !prefix.is_empty(),
        "Implementation file '{rel_path}' must start with a short Dc or format shorthand (e.g. '1936_kernel.wat'), or declare '@converts(<src> <dst>)'"
    );
    let parsed = DcShorthand::parse(prefix).map_err(|e| {
        anyhow!(
            "Implementation file '{rel_path}' stem prefix '{prefix}' is not a valid Dc shorthand ({e}); add ';; @converts(<src> <dst>)' if this is a standalone converter routine"
        )
    })?;
    match parsed {
        DcShorthand::Short(_) | DcShorthand::Format(_) => Ok(parsed),
        other => bail!(
            "Implementation file '{rel_path}' stem prefix '{other}' must be a short Dc (e.g. '1936') or transformation format Dc (e.g. 'f1680')"
        ),
    }
}

pub(crate) fn parse_staged_header_directives(
    src: &str,
    rel_path: &str,
) -> Result<StagedHeaderDirectives> {
    use ctb_storage_minimal::global_graph_layout::{
        SYSTEM_REGION_END, SYSTEM_REGION_START,
    };

    let mut decomp_tag = "semantic".to_owned();
    let mut dc_entity: Option<(usize, u128)> = None;
    let mut converts: Option<(usize, DcShorthand, DcShorthand)> = None;

    for (line_idx, raw_line) in src.lines().enumerate() {
        let one_based = line_idx.saturating_add(1);
        let trimmed = raw_line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let comment_opt = trimmed
            .strip_prefix(";;")
            .or_else(|| trimmed.strip_prefix('#'))
            .or_else(|| trimmed.strip_prefix(": "))
            .or_else(|| (trimmed == ":").then_some(""));
        let Some(rest) = comment_opt else {
            break;
        };
        let comment = rest.trim();
        if comment.contains("@decomp(equiv)") {
            decomp_tag = "equiv".to_owned();
        } else if comment.contains("@decomp(semantic)") {
            decomp_tag = "semantic".to_owned();
        }
        if let Some(after_dc) = comment.strip_prefix("@dc") {
            let arg = after_dc.trim();
            ensure!(
                !arg.is_empty() && !arg.contains(char::is_whitespace),
                "Invalid '@dc' directive at {rel_path}:{one_based}: expected '@dc l<id>'"
            );
            ensure!(
                dc_entity.is_none(),
                "Duplicate '@dc' directive at {rel_path}:{one_based}"
            );
            let parsed = DcShorthand::parse(arg).map_err(|e| {
                anyhow!(
                    "Invalid '@dc {arg}' shorthand at {rel_path}:{one_based}: {e}"
                )
            })?;
            let DcShorthand::Long(nid) = parsed else {
                bail!(
                    "'@dc {parsed}' at {rel_path}:{one_based} must be a System-block 'l<id>' node ID"
                );
            };
            ensure!(
                (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&nid),
                "'@dc l{nid}' at {rel_path}:{one_based} is outside System region ({SYSTEM_REGION_START}..={SYSTEM_REGION_END})"
            );
            dc_entity = Some((one_based, nid));
        } else if let Some(after_conv) = comment.strip_prefix("@converts(") {
            let inner = after_conv
                .strip_suffix(')')
                .with_context(|| {
                    format!(
                        "Malformed '@converts(...)' directive at {rel_path}:{one_based}: missing closing ')'"
                    )
                })?
                .trim();
            ensure!(
                converts.is_none(),
                "Duplicate '@converts(...)' directive at {rel_path}:{one_based}"
            );
            let parts: Vec<&str> = inner.split_whitespace().collect();
            ensure!(
                parts.len() == 2,
                "Invalid '@converts({inner})' at {rel_path}:{one_based}: expected exactly two Dc shorthands '@converts(<src> <dst>)'"
            );
            let src_raw =
                parts.first().copied().context("Missing @converts src")?;
            let dst_raw =
                parts.get(1).copied().context("Missing @converts dst")?;
            let src_sh = DcShorthand::parse(src_raw).map_err(|e| {
                anyhow!(
                    "Invalid source shorthand '{src_raw}' in '@converts' at {rel_path}:{one_based}: {e}"
                )
            })?;
            let dst_sh = DcShorthand::parse(dst_raw).map_err(|e| {
                anyhow!(
                    "Invalid destination shorthand '{dst_raw}' in '@converts' at {rel_path}:{one_based}: {e}"
                )
            })?;
            converts = Some((one_based, src_sh, dst_sh));
        }
    }

    Ok(StagedHeaderDirectives {
        decomp_tag,
        dc_entity,
        converts,
    })
}

/// Loads and compiles all staged implementation files under `data_dir`
/// (`bootstrap/stage1/`, `stage_1_impls/`, `stage_2_impls/`, `impls/`).
///
/// # Errors
/// Returns an error if any implementation file fails to parse or if two files target the same
/// `(target, decomp_tag)` pair.
pub fn load_staged_dc_impls(
    data_dir: &Path,
) -> Result<(Vec<StagedDcImpl>, BTreeMap<String, Vec<u8>>)> {
    load_staged_dc_impls_with_compiler(data_dir, None)
}

/// Loads and compiles all staged implementation files under `data_dir`, invoking `source_compiler`
/// when higher-stage `.sl3` (`stage_1_impls/`+) or `.sr3` (`stage_2_impls/`, `impls/`) files
/// are present.
///
/// # Errors
/// Returns an error if stage extension constraints are violated, required lower-stage language
/// compilers (`StageL3` / `StageR3`) are missing, duplicate targets exist, or compilation fails.
#[allow(
    clippy::too_many_lines,
    reason = "Validates per-stage file extension rules, bootstrap compiler prerequisites, target uniqueness, and compilation"
)]
pub fn load_staged_dc_impls_with_compiler(
    data_dir: &Path,
    source_compiler: Option<&StagedSourceCompiler<'_>>,
) -> Result<(Vec<StagedDcImpl>, BTreeMap<String, Vec<u8>>)> {
    let mut impls: Vec<StagedDcImpl> = Vec::new();
    let mut raw_files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut seen_targets: BTreeMap<(String, String, Vec<DcShorthand>), String> =
        BTreeMap::new();
    let stagel3_sh = ctb_utilities::format_id::FormatId::StageL3.shorthand();
    let stager3_sh = ctb_utilities::format_id::FormatId::StageR3.shorthand();
    let sh_begin_module = dc_to_sh(DC_BEGIN_MODULE);
    let sh_begin_stager_module = dc_to_sh(crate::dc::DC_BEGIN_STAGER_MODULE);
    let sh_begin_wasm = dc_to_sh(DC_BEGIN_WASM_PROGRAM);

    let transformations_csv =
        data_dir.join("categories/formats/transformations.csv");
    let mut transformation_converts: BTreeMap<
        DcShorthand,
        Option<(DcShorthand, DcShorthand)>,
    > = BTreeMap::new();
    let has_formats_dir = data_dir.join("categories/formats").is_dir();
    if transformations_csv.is_file() {
        let csv_bytes =
            std::fs::read(&transformations_csv).with_context(|| {
                format!("Failed to read {}", transformations_csv.display())
            })?;
        let mut dummy_report = crate::report::ValidationReport::new();
        let valid_variants = std::collections::HashSet::new();
        let rows = crate::format::validate_formats_category_file(
            &csv_bytes,
            "categories/formats/transformations.csv",
            &valid_variants,
            &mut dummy_report,
        );
        for row in rows {
            if let Some(fid) = row.short_id {
                let conv = row
                    .format
                    .as_ref()
                    .and_then(|f| f.format_spec.as_ref())
                    .and_then(|expr| match expr {
                        crate::format_spec::FormatExpr::Convert(l, r) => {
                            match (l.as_ref(), r.as_ref()) {
                                (
                                    crate::format_spec::FormatExpr::Dc(s),
                                    crate::format_spec::FormatExpr::Dc(d),
                                ) => Some((*s, *d)),
                                _ => None,
                            }
                        }
                        _ => None,
                    });
                transformation_converts.insert(DcShorthand::Format(fid), conv);
            }
        }
    }

    let impl_root = impl_source_root(data_dir);
    for stage in ImplStage::ALL {
        // Namespace stages (`bootstrap/stage2/`, `bootstrap/stage3/`, `src/`)
        // hold PSR-4 module trees directly and are discovered via
        // `discover_stagel_namespace_files`; only `bootstrap/stage1/` holds
        // standalone Dc-stem `.wat` files.
        if stage != ImplStage::Stage0 {
            continue;
        }
        let dir_path = impl_root.join(stage.dir_name());
        if !dir_path.exists() {
            continue;
        }
        let mut entries: Vec<_> = std::fs::read_dir(&dir_path)
            .with_context(|| {
                format!("Failed to read directory {}", dir_path.display())
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;
        entries.sort_by_key(std::fs::DirEntry::file_name);

        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                continue;
            }
            let Some(file_name) = path.file_name().and_then(|n| n.to_str())
            else {
                continue;
            };
            if file_name.starts_with('.') || file_name.ends_with(".md") {
                continue;
            }
            // Reason for fallback: files without an extension default to empty extension.
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            match stage {
                ImplStage::Stage0 => {
                    ensure!(
                        ext == "wat",
                        "stage_0_impls file '{}' must be a .wat file",
                        path.display()
                    );
                }
                ImplStage::Stage1 => {
                    if ext == "wat" {
                        bail!(
                            "stage_1_impls file '{}' cannot be a .wat file (.wat is restricted to bootstrap/stage1/)",
                            path.display()
                        );
                    }
                    ensure!(
                        matches!(ext, "dcsh" | "sl3"),
                        "Unsupported file extension '.{ext}' in {}: expected .dcsh or .sl3",
                        path.display()
                    );
                }
                ImplStage::Stage2 | ImplStage::Impls => {
                    if ext == "wat" {
                        bail!(
                            "{} file '{}' cannot be a .wat file (.wat is restricted to bootstrap/stage1/)",
                            stage.dir_name(),
                            path.display()
                        );
                    }
                    ensure!(
                        matches!(ext, "dcsh" | "sl3" | "sr3"),
                        "Unsupported file extension '.{ext}' in {}: expected .dcsh, .sl3, or .sr3",
                        path.display()
                    );
                }
            }

            let rel_path = format!(
                "{}/{file_name}",
                stage.dir_name()
            );
            let bytes = std::fs::read(&path).with_context(|| {
                format!("Failed to read {}", path.display())
            })?;
            let src = std::str::from_utf8(&bytes).with_context(|| {
                format!("Implementation file {rel_path} is not valid UTF-8")
            })?;
            let stem = path
                .file_stem()
                .and_then(|s| s.to_str())
                // Reason for fallback: files without stem default to entire file name.
                .unwrap_or(file_name);
            let directives = parse_staged_header_directives(src, &rel_path)?;
            let (target, converts) = match (
                directives.converts,
                directives.dc_entity,
            ) {
                (Some((_conv_line, src_sh, dst_sh)), Some((_, nid))) => {
                    ensure!(
                        parse_target_from_stem(stem, &rel_path).is_err(),
                        "Standalone '@converts({src_sh} {dst_sh})' file '{rel_path}' must use a descriptive stem (e.g. 'stagel3_to_wasm.wat'), not a Short or Format Dc stem"
                    );
                    (DcShorthand::Long(nid), Some((src_sh, dst_sh)))
                }
                (Some((conv_line, src_sh, dst_sh)), None) => {
                    bail!(
                        "Standalone '@converts({src_sh} {dst_sh})' file '{rel_path}' (line {conv_line}) is missing '@dc l<id>'; run validate-data-tables --write to allocate an entity ID"
                    );
                }
                (None, Some((dc_line, nid))) => {
                    bail!(
                        "'@dc l{nid}' at {rel_path}:{dc_line} is only permitted on standalone '@converts(<src> <dst>)' converter files in {} (Short/Format targets use filename stems)",
                        stage.dir_name()
                    );
                }
                (None, None) => {
                    (parse_target_from_stem(stem, &rel_path)?, None)
                }
            };
            if has_formats_dir
                && let DcShorthand::Format(fid) = target
                && !transformation_converts.contains_key(&target)
            {
                bail!(
                    "Implementation file '{rel_path}' cannot target Format Dc f{fid}: only document transformations (.Formats:transformation in transformations.csv) may own direct implementations"
                );
            }
            let effective_converts = converts.or_else(|| {
                transformation_converts.get(&target).copied().flatten()
            });
            let target_key = target.to_string();
            let decomp_tag = directives.decomp_tag;
            let stagel3_fmt_sh = DcShorthand::parse(&stagel3_sh)
                .context("Invalid StageL3 format shorthand")?;
            let stager3_fmt_sh = DcShorthand::parse(&stager3_sh)
                .context("Invalid StageR3 format shorthand")?;

            let compiled_entries: Vec<(Vec<DcShorthand>, Vec<DcShorthand>)> =
                match ext {
                    "wat" => {
                        wat_to_staged_dc_entries(src).with_context(|| {
                            format!("Failed to compile {rel_path}")
                        })?
                    }
                    "dcsh" => vec![(
                        Vec::new(),
                        parse_dcsh_impl_tokens(src).with_context(|| {
                            format!("Failed to parse {rel_path}")
                        })?,
                    )],
                    "sl3" => {
                        let has_sl3_compiler = impls.iter().any(|prior| {
                            prior.stage == ImplStage::Stage0
                                && (prior.converts
                                    == Some((sh_begin_module, sh_begin_wasm))
                                    || prior.converts
                                        == Some((
                                            stagel3_fmt_sh,
                                            sh_begin_wasm,
                                        )))
                        });
                        ensure!(
                            has_sl3_compiler,
                            "Cannot compile '{rel_path}': StageL 3 transformation (@chain(2192 > 1927) or @converts(2192 1927)) must be defined in bootstrap/stage1/ first"
                        );
                        let compiler = source_compiler.with_context(|| {
                            format!(
                                "Cannot compile '{rel_path}': no StageL 3 bootstrap execution hook was provided to load_staged_dc_impls_with_compiler"
                            )
                        })?;
                        vec![(
                            Vec::new(),
                            compiler(stage, ext, src, &impls).with_context(
                                || format!("Failed to compile {rel_path}"),
                            )?,
                        )]
                    }
                    "sr3" => {
                        let has_sr3_compiler = impls.iter().any(|prior| {
                            prior.stage < stage
                                && (prior.converts
                                    == Some((
                                        sh_begin_stager_module,
                                        sh_begin_module,
                                    ))
                                    || prior.converts
                                        == Some((
                                            sh_begin_stager_module,
                                            sh_begin_wasm,
                                        ))
                                    || prior.converts
                                        == Some((
                                            stager3_fmt_sh,
                                            sh_begin_wasm,
                                        )))
                        });
                        ensure!(
                            has_sr3_compiler,
                            "Cannot compile '{rel_path}': StageR 3 transformation (@chain(2221 > 2192) or @converts({stager3_sh} 1927)) must be defined in bootstrap/stage1/ or stage_1_impls/ first"
                        );
                        let compiler = source_compiler.with_context(|| {
                            format!(
                                "Cannot compile '{rel_path}': no StageR 3 bootstrap execution hook was provided to load_staged_dc_impls_with_compiler"
                            )
                        })?;
                        vec![(
                            Vec::new(),
                            compiler(stage, ext, src, &impls).with_context(
                                || format!("Failed to compile {rel_path}"),
                            )?,
                        )]
                    }
                    _ => {
                        bail!(
                            "Unhandled staged implementation extension '.{ext}'"
                        )
                    }
                };

            raw_files.insert(rel_path.clone(), bytes);
            for (context_tokens, tokens) in compiled_entries {
                if let Some(prev_path) = seen_targets.insert(
                    (
                        target_key.clone(),
                        decomp_tag.clone(),
                        context_tokens.clone(),
                    ),
                    rel_path.clone(),
                ) {
                    let ctx_desc = if context_tokens.is_empty() {
                        String::new()
                    } else {
                        let joined: Vec<String> = context_tokens
                            .iter()
                            .map(ToString::to_string)
                            .collect();
                        format!(" @context({})", joined.join(" "))
                    };
                    bail!(
                        "Duplicate <{decomp_tag}>{ctx_desc} implementation for {target_key} in '{rel_path}' and '{prev_path}'"
                    );
                }
                impls.push(StagedDcImpl {
                    stage,
                    rel_path: rel_path.clone(),
                    target,
                    converts: effective_converts,
                    context_tokens,
                    decomp_tag: decomp_tag.clone(),
                    tokens,
                });
            }
        }
    }

    Ok((impls, raw_files))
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
    fn test_load_staged_dc_impls_supports_format_stems_and_stage_gating()
    -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let s0 = tmp.path().join("stage_0_impls");
        let s1 = tmp.path().join("stage_1_impls");
        let s2 = tmp.path().join("stage_2_impls");
        let imp = tmp.path().join("impls");
        let fmt_dir = tmp.path().join("categories/formats");
        std::fs::create_dir_all(&s0)?;
        std::fs::create_dir_all(&s1)?;
        std::fs::create_dir_all(&s2)?;
        std::fs::create_dir_all(&imp)?;
        std::fs::create_dir_all(&fmt_dir)?;

        std::fs::write(
            fmt_dir.join("programming.csv"),
            "Dc,Short,Ident,Title,Category,Base,Extensions,MIME,Magic,Syntax,Nickname,Import support,Export support,Tests,Security audit,Comments,External links\n2228880,656,StageL3,StageL 3,programming,,,,,,sl3,,,,,,\n",
        )?;
        std::fs::write(
            fmt_dir.join("transformations.csv"),
            "Dc,Short,Ident,Title,Category,Base,Extensions,MIME,Magic,Syntax,Nickname,Import support,Export support,Tests,Security audit,Comments,External links\n2229904,1680,StageL3ToWasm,StageL 3 Dcs to WASM,transformation,@chain(2192 > 1927),,,,,stagel3_to_wasm,,,,,,\n2229905,1681,StageR3ToStageL3,StageR 3 Dcs to StageL 3 Dcs,transformation,@chain(2221 > 2192),,,,,stager3_to_stagel3,,,,,,\n",
        )?;

        let minimal_wat =
            r#"(module (func (export "main") (result i32) (i32.const 0)))"#;

        // `.sl3` in stage_1_impls without StageL3ToWasm in stage_0_impls must fail.
        std::fs::write(
            s1.join("f1681_stager3_to_stagel3.sl3"),
            ": @decomp(equiv)\nv/void/noop :: do ::.\n",
        )?;
        assert!(
            load_staged_dc_impls_with_compiler(
                tmp.path(),
                Some(&|_, _, _, _| Ok(vec![
                    DcShorthand::Short(1927),
                    DcShorthand::Short(1928)
                ]))
            )
            .is_err()
        );

        // Attaching `.wat` directly to non-transformation format `f656` must fail!
        std::fs::write(s0.join("f656_stagel3.wat"), minimal_wat)?;
        assert!(
            load_staged_dc_impls_with_compiler(
                tmp.path(),
                Some(&|_, _, _, _| Ok(vec![
                    DcShorthand::Short(1927),
                    DcShorthand::Short(1928)
                ]))
            )
            .is_err()
        );
        std::fs::remove_file(s0.join("f656_stagel3.wat"))?;

        // Adding `f1680_stagel3_to_wasm.wat` in stage_0_impls unlocks `.sl3` in stage_1_impls,
        // and `f1681_stager3_to_stagel3.sl3` in stage_1_impls unlocks `.sr3` in stage_2_impls/ and impls/.
        std::fs::write(s0.join("f1680_stagel3_to_wasm.wat"), minimal_wat)?;
        std::fs::write(
            s2.join("258_stage2.sr3"),
            "v/void/stageTwo :: do ::.\n",
        )?;
        std::fs::write(imp.join("256_say.sr3"), "v/void/say :: do ::.\n")?;

        let (loaded, _raw) = load_staged_dc_impls_with_compiler(
            tmp.path(),
            Some(&|_stage, _ext, _src, _prior| {
                Ok(vec![DcShorthand::Short(1927), DcShorthand::Short(1928)])
            }),
        )?;
        assert_eq!(loaded.len(), 4);
        assert_eq!(loaded[0].target.to_string(), "f1680");
        assert_eq!(loaded[0].decomp_tag, "semantic");
        assert_eq!(loaded[1].target.to_string(), "f1681");
        assert_eq!(loaded[1].decomp_tag, "equiv");
        assert_eq!(loaded[2].stage, ImplStage::Stage2);
        assert_eq!(loaded[2].target, DcShorthand::Short(258));
        assert_eq!(loaded[3].stage, ImplStage::Impls);
        assert_eq!(loaded[3].target, DcShorthand::Short(256));

        // `.sr3` is rejected in stage_1_impls/.
        std::fs::write(s1.join("257_bad.sr3"), "v/void/bad :: do ::.\n")?;
        assert!(
            load_staged_dc_impls_with_compiler(
                tmp.path(),
                Some(&|_, _, _, _| Ok(vec![
                    DcShorthand::Short(1927),
                    DcShorthand::Short(1928)
                ]))
            )
            .is_err()
        );
        Ok(())
    }


    #[crate::ctb_test]
    fn test_load_staged_dc_impls_supports_standalone_converter_routines()
    -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let s0 = tmp.path().join("stage_0_impls");
        let s1 = tmp.path().join("stage_1_impls");
        std::fs::create_dir_all(&s0)?;
        std::fs::create_dir_all(&s1)?;

        // Missing `@dc` on `@converts` must fail until allocated.
        std::fs::write(
            s0.join("stagel3_to_wasm.wat"),
            ";; @converts(2192 1927)\n(module (func (export \"main\") (result i32) (i32.const 0)))\n",
        )?;
        assert!(load_staged_dc_impls(tmp.path()).is_err());

        // With `@dc l8589935000` + `@converts(2192 1927)`, loads as standalone Long target and unlocks `.sl3` in Stage 1.
        std::fs::write(
            s0.join("stagel3_to_wasm.wat"),
            ";; @dc l8589935000\n;; @converts(2192 1927)\n(module (func (export \"main\") (result i32) (i32.const 0)))\n",
        )?;
        std::fs::write(s1.join("256_say.sl3"), "v/void/say :: do ::.\n")?;

        let (loaded, _raw) = load_staged_dc_impls_with_compiler(
            tmp.path(),
            Some(&|_stage, _ext, _src, _prior| {
                Ok(vec![DcShorthand::Short(1927), DcShorthand::Short(1928)])
            }),
        )?;
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].target, DcShorthand::Long(8_589_935_000));
        assert_eq!(
            loaded[0].converts,
            Some((DcShorthand::Short(2192), DcShorthand::Short(1927)))
        );
        assert_eq!(loaded[1].target, DcShorthand::Short(256));
        Ok(())
    }
}
