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

//! Zero-table assembler from Dc-WASM (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
//! and `wasm_routine`) to standard binary WebAssembly (`.wasm`).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use crate::dc_number::read_dc_number_from_reader_with_resolver;
use crate::navigator::{
    BootstrapKernelVersion, tokens_match_named_construct_with_resolver,
};
use crate::{
    DCMM_HEADER_LEN, DCMM_MAGIC, DCMM_UUID, DcChar, DcCharExt,
    DcDocumentNavigator, DcMstr, DcMstring, DcProjectionPolicy, DcStr,
    DcString, Integer,
};
use anyhow::{Context, Result, anyhow, bail, ensure};
use ctb_formats_dcdata::dc::{
    DC_WASM_FB_START, DC_WASM_FC_START, DC_WASM_FD_PAGE0_START,
    DC_WASM_FD_PAGE1_START, DC_WASM_START,
};
use ctb_formats_dcdata::syntax::{
    CharTarget, DcRole, Quantifier, SyntaxElement, SyntaxPattern,
    SyntaxRuleResolver, SyntaxTerm, default_syntax_resolver,
};
use ctb_formats_dcdata::tinywasm::interpreter::TinyWasmValue;
use ctb_formats_dcdata::tinywasm::types::ExternVal;
use ctb_formats_dcdata::tinywasm::{
    Extern, FuncContext, Imports, MemoryRefMut, Module, ModuleInstance, Store,
};
use ctb_utilities::format_id::FormatId;
use ctb_wasm_substitute_rt::{
    SubstituteVm, WasmLinearMemory, WasmSubstituteDescriptor,
    WasmSubstituteHost, WasmSubstituteInstance, WasmTrap, lookup_substitute,
    lookup_substitute_by_graph_revision,
};
use sha2::{Digest, Sha256};

pub use super::wasm_quota::{
    CTB_CAPABILITY_YIELD_EXPORT, CTB_EXHAUSTED_EXPORT,
    CTB_HOST_CAPABILITY_IMPORT_NAME, CTB_HOST_IMPORT_MODULE,
    CTB_HOST_SUSPEND_IMPORT_NAME, CTB_INTERRUPTED_OP_EXPORT,
    CTB_MAX_MEM_PAGES_EXPORT, CTB_MAX_TABLE_ELEMS_EXPORT,
    CTB_OP_ORDINAL_EXPORT, CTB_PHYS_MAX_MEM_PAGES_EXPORT,
    CTB_PHYS_MAX_TABLE_ELEMS_EXPORT, CTB_QUOTA_CONSUMED_EXPORT,
    CTB_QUOTA_REMAINING_EXPORT, CTB_REQUIRED_COST_EXPORT,
    CTB_RESUME_TARGET_OP_EXPORT, CTB_TOTAL_MEM_PAGES_EXPORT,
    CTB_TOTAL_TABLE_ELEMS_EXPORT, CTB_WASM_START_EXPORT,
    InstrumentedWasmModule, SharedWasmTaskQuota, SharedWasmTaskQuotaState,
    instrument_wasm_module_bytes,
};

/// Linear-memory byte offset (`0..4`) holding the `u32` little-endian input slice pointer.
pub const DC_WASM_MAILBOX_INPUT_PTR: u32 = 0;

/// Linear-memory byte offset (`4..8`) holding the `u32` little-endian input slice byte length.
pub const DC_WASM_MAILBOX_INPUT_LEN: u32 = 4;

/// Linear-memory byte offset (`8..12`) holding the `u32` little-endian output slice pointer.
pub const DC_WASM_MAILBOX_OUTPUT_PTR: u32 = 8;

/// Linear-memory byte offset (`12..16`) holding the `u32` little-endian output slice byte length.
pub const DC_WASM_MAILBOX_OUTPUT_LEN: u32 = 12;

/// Linear-memory byte offset (`16..32`) holding the `u128` little-endian
/// `Dc 641 "Global graph system block most recent node ID at time of document creation"`.
pub const DC_WASM_MAILBOX_MOST_RECENT_NODE_ID: u32 = 16;

/// Total byte length (`32`) of the standard linear-memory mailbox header at `0..32`.
pub const DC_WASM_MAILBOX_HEADER_LEN: u32 = 32;

/// Minimum default linear-memory byte offset (`256`) where the host places input/output slices,
/// leaving `0..32` for the mailbox header and `32..256` for scratch state or small data segments.
pub const DC_WASM_MIN_IO_BUFFER_OFFSET: usize = 256;

/// `step()` return status code `0`: execution or conversion completed.
pub const WASM_STEP_STATUS_COMPLETE: i32 = 0;

/// `step()` return status code `1`: streaming frame yielded; call `step()` again to continue.
pub const WASM_STEP_STATUS_YIELD_FRAME: i32 = 1;

/// `step()` return status code `2`: capability requested; provide response and call `step()` again.
pub const WASM_STEP_STATUS_REQUEST_CAPABILITY: i32 = 2;

/// Default maximum number of `step()` quanta allowed in a one-shot pure conversion.
pub const DEFAULT_MAX_PURE_CONVERSION_STEPS: usize = 1024;

const WASM_MAGIC_AND_VERSION: [u8; 8] =
    [0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];

const WASM_SECTION_TYPE: u8 = 1;
const WASM_SECTION_FUNCTION: u8 = 3;
const WASM_SECTION_MEMORY: u8 = 5;
const WASM_SECTION_GLOBAL: u8 = 6;
const WASM_SECTION_EXPORT: u8 = 7;
const WASM_SECTION_CODE: u8 = 10;
const WASM_SECTION_DATA: u8 = 11;
const WASM_SECTION_DATA_COUNT: u8 = 12;

const WASM_VALTYPE_I32: u8 = 0x7F;
const WASM_VALTYPE_I64: u8 = 0x7E;
const WASM_VALTYPE_F32: u8 = 0x7D;
const WASM_VALTYPE_F64: u8 = 0x7C;
const WASM_VALTYPE_V128: u8 = 0x7B;
const WASM_VALTYPE_FUNCREF: u8 = 0x70;
const WASM_BLOCKTYPE_EMPTY: u8 = 0x40;

const WASM_OPCODE_BLOCK: u32 = 0x02;
const WASM_OPCODE_LOOP: u32 = 0x03;
const WASM_OPCODE_IF: u32 = 0x04;
const WASM_OPCODE_ELSE: u32 = 0x05;
const WASM_OPCODE_END: u32 = 0x0B;
const WASM_OPCODE_BR_TABLE: u32 = 0x0E;
const WASM_OPCODE_CALL: u32 = 0x10;
const WASM_OPCODE_RETURN_CALL: u32 = 0x12;
const WASM_OPCODE_SELECT_T: u32 = 0x1C;
const WASM_OPCODE_TRY_TABLE: u32 = 0x1F;
const WASM_OPCODE_GLOBAL_GET: u32 = 0x23;
const WASM_OPCODE_GLOBAL_SET: u32 = 0x24;
const WASM_OPCODE_I32_CONST: u32 = 0x41;
const WASM_OPCODE_I64_CONST: u32 = 0x42;
const WASM_OPCODE_F32_CONST: u32 = 0x43;
const WASM_OPCODE_F64_CONST: u32 = 0x44;
const WASM_OPCODE_REF_FUNC: u32 = 0xD2;

const WASM_FD_V128_CONST: u32 = 0x0C;
const WASM_FD_I8X16_SHUFFLE: u32 = 0x0D;
const WASM_FD_LANE_FIRST: u32 = 0x15;
const WASM_FD_LANE_LAST: u32 = 0x22;

#[derive(Debug, Clone, PartialEq, Eq)]
struct WasmFuncSignature {
    params: Vec<u8>,
    results: Vec<u8>,
}

#[derive(Debug, Clone)]
struct WasmRoutineDef {
    name: String,
    signature: WasmFuncSignature,
    locals: Vec<u8>,
    body_bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
struct WasmGlobalDef {
    name: String,
    valtype: u8,
    mutable: bool,
    init_val: i64,
}

#[derive(Debug, Clone)]
struct WasmDataDef {
    offset: u32,
    bytes: Vec<u8>,
}

#[derive(Debug, Clone)]
enum ParsedKeyType {
    None,
    ValueType(u8),
    Routine(WasmFuncSignature),
}

struct TokenCursor<'a> {
    tokens: &'a [DcChar],
    pos: usize,
    resolver: &'a dyn SyntaxRuleResolver,
}

impl<'a> TokenCursor<'a> {
    fn new(tokens: &'a [DcChar], resolver: &'a dyn SyntaxRuleResolver) -> Self {
        Self {
            tokens,
            pos: 0,
            resolver,
        }
    }

    fn is_eof(&self) -> bool {
        self.pos >= self.tokens.len()
    }

    fn peek(&self) -> Option<DcChar> {
        self.tokens.get(self.pos).copied()
    }

    fn next(&mut self) -> Result<DcChar> {
        let ch = self
            .tokens
            .get(self.pos)
            .copied()
            .context("Unexpected end of Dc-WASM token stream")?;
        self.pos = self.pos.saturating_add(1);
        Ok(ch)
    }

    fn token_fills_role(&self, ch: DcChar, role: DcRole) -> bool {
        self.resolver.token_fills_role(ch.to_u128(), role)
    }

    fn read_number(&mut self) -> Result<Integer> {
        let resolver = self.resolver;
        read_dc_number_from_reader_with_resolver(|| self.next(), resolver)
    }

    fn emit_blocktype(&mut self, out: &mut Vec<u8>) -> Result<()> {
        let token = self.peek().context("Missing WASM block type")?;
        if self.token_fills_role(token, DcRole::OptionalAbsent) {
            let _ = self.next()?;
            out.push(WASM_BLOCKTYPE_EMPTY);
        } else if self.token_fills_role(token, DcRole::BeginNumber) {
            let index =
                u32::try_from(&self.read_number()?).map_err(|error| {
                    anyhow!("WASM block type index out of u32 range: {error:?}")
                })?;
            push_sleb128_i64(i64::from(index), out);
        } else {
            out.push(self.read_valtype()?);
        }
        Ok(())
    }

    fn read_valtype(&mut self) -> Result<u8> {
        let tok = self.next()?;
        if self.token_fills_role(tok, DcRole::BeginTypeDef) {
            let inner = self.next()?;
            let vtype = if self.token_fills_role(inner, DcRole::TypeRoutine) {
                let mut depth = 1usize;
                while let Some(peek_tok) = self.peek() {
                    if self.token_fills_role(peek_tok, DcRole::BeginTypeDef) {
                        let _ = self.next()?;
                        depth = depth.saturating_add(1);
                    } else if self
                        .token_fills_role(peek_tok, DcRole::EndTypeDef)
                    {
                        if depth == 1 {
                            break;
                        }
                        let _ = self.next()?;
                        depth = depth.saturating_sub(1);
                    } else {
                        let _ = self.next()?;
                    }
                }
                WASM_VALTYPE_FUNCREF
            } else {
                map_format_token_to_valtype(inner, self.resolver)?
            };
            let closer = self.next()?;
            ensure!(
                self.token_fills_role(closer, DcRole::EndTypeDef),
                "Expected Dc 263 (End type definition) closing value type, found {closer}"
            );
            Ok(vtype)
        } else {
            map_format_token_to_valtype(tok, self.resolver)
        }
    }

    fn read_routine_signature_after_280(
        &mut self,
    ) -> Result<Option<WasmFuncSignature>> {
        let Some(peek) = self.peek() else {
            bail!(
                "Unexpected end of stream inside Dc 280 Routine type definition"
            );
        };
        if self.token_fills_role(peek, DcRole::EndTypeDef) {
            let _ = self.next()?;
            return Ok(None);
        }

        let results = if self.token_fills_role(peek, DcRole::OptionalAbsent) {
            let _ = self.next()?;
            Vec::new()
        } else {
            vec![self.read_valtype()?]
        };

        let mut params = Vec::new();
        if let Some(next_peek) = self.peek()
            && self.token_fills_role(next_peek, DcRole::BeginList)
        {
            let _ = self.next()?;
            if let Some(len_peek) = self.peek()
                && self.token_fills_role(len_peek, DcRole::BeginNumber)
            {
                let _ = self.read_number()?;
            }
            // Consume list element type header (`*` or `[type]`)
            let elem_hdr = self.next()?;
            if self.token_fills_role(elem_hdr, DcRole::BeginTypeDef) {
                let mut depth = 1usize;
                while depth > 0 {
                    let t = self.next()?;
                    if self.token_fills_role(t, DcRole::BeginTypeDef) {
                        depth = depth.saturating_add(1);
                    } else if self.token_fills_role(t, DcRole::EndTypeDef) {
                        depth = depth.saturating_sub(1);
                    }
                }
            }
            while let Some(item_peek) = self.peek() {
                if self.token_fills_role(item_peek, DcRole::EndList) {
                    let _ = self.next()?;
                    break;
                }
                if self
                    .token_fills_role(item_peek, DcRole::ListElementSeparator)
                {
                    let _ = self.next()?;
                    continue;
                }
                let param_open = self.next()?;
                ensure!(
                    self.token_fills_role(param_open, DcRole::BeginIdentifier),
                    "Expected Dc 270 (Begin identifier) for routine parameter, found {param_open}"
                );
                let param_ty = self.read_valtype()?;
                params.push(param_ty);
                while let Some(name_ch) = self.peek() {
                    let _ = self.next()?;
                    if self.token_fills_role(name_ch, DcRole::EndIdentifier) {
                        break;
                    }
                    if self.token_fills_role(name_ch, DcRole::Escape)
                        || self.token_fills_role(
                            name_ch,
                            DcRole::QuoteFollowingDcAsAtom,
                        )
                    {
                        let _ = self.next()?;
                    }
                }
            }
        }

        let closer = self.next()?;
        ensure!(
            self.token_fills_role(closer, DcRole::EndTypeDef),
            "Expected Dc 263 (End type definition) after Dc 280 Routine signature, found {closer}"
        );
        Ok(Some(WasmFuncSignature { params, results }))
    }

    fn read_identifier_with_type(&mut self) -> Result<(String, ParsedKeyType)> {
        let open = self.next()?;
        ensure!(
            self.token_fills_role(open, DcRole::BeginIdentifier),
            "Expected Dc 270 (Begin identifier), found {open}"
        );
        let key_type = if let Some(first) = self.peek() {
            if self.token_fills_role(first, DcRole::BeginTypeDef) {
                let _ = self.next()?;
                let inner = self.next()?;
                if self.token_fills_role(inner, DcRole::TypeRoutine) {
                    if let Some(sig) =
                        self.read_routine_signature_after_280()?
                    {
                        ParsedKeyType::Routine(sig)
                    } else {
                        // Bare `Dc 280` without an inline signature in the key identifier
                        // leaves the signature unspecified at the key level so the routine
                        // literal's header (or void->void default) supplies it.
                        ParsedKeyType::None
                    }
                } else {
                    let vt = map_format_token_to_valtype(inner, self.resolver)?;
                    let close = self.next()?;
                    ensure!(
                        self.token_fills_role(close, DcRole::EndTypeDef),
                        "Expected Dc 263 (End type definition), found {close}"
                    );
                    ParsedKeyType::ValueType(vt)
                }
            } else if FormatId::from_dc_id(
                self.resolver.canonical_token(first.to_u128()),
            )
            .is_some()
            {
                let _ = self.next()?;
                ParsedKeyType::ValueType(map_format_token_to_valtype(
                    first,
                    self.resolver,
                )?)
            } else {
                ParsedKeyType::None
            }
        } else {
            ParsedKeyType::None
        };

        let mut name = String::new();
        let mut closed = false;
        while !self.is_eof() {
            let mut ch = self.next()?;
            if self.token_fills_role(ch, DcRole::EndIdentifier) {
                closed = true;
                break;
            }
            let mut suppress_expand = false;
            if self.token_fills_role(ch, DcRole::QuoteFollowingDcAsAtom) {
                suppress_expand = true;
                ch = self.next()?;
                if self.token_fills_role(ch, DcRole::Escape) {
                    ch = self.next()?;
                }
            } else if self.token_fills_role(ch, DcRole::Escape) {
                suppress_expand = true;
                ch = self.next()?;
            }
            if !suppress_expand
                && let ctb_storage_minimal::shorthand::DcShorthand::Long(
                    node_id,
                ) =
                    ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                        ch.to_u128(),
                    )
                && let Some(sg) = self.resolver.seed_graph()
                && let Some(s) = sg.get_string(
                    ctb_storage_minimal::shorthand::DcShorthand::Long(node_id),
                )
            {
                name.push_str(s);
                continue;
            }
            let cp = ch.to_unicode().with_context(|| {
                format!(
                    "WASM identifier name character {ch} is not a Unicode codepoint"
                )
            })?;
            let c = char::from_u32(cp).with_context(|| {
                format!("Invalid Unicode scalar U+{cp:04X} in WASM identifier")
            })?;
            name.push(c);
        }
        ensure!(closed, "Unclosed Dc 270 (Begin identifier)");
        ensure!(!name.is_empty(), "WASM identifier name cannot be empty");
        Ok((name, key_type))
    }

    fn read_number_list(&mut self) -> Result<Vec<Integer>> {
        self.read_list(Self::read_number)
    }

    fn read_type_list(&mut self) -> Result<Vec<u8>> {
        self.read_list(Self::read_valtype)
    }

    fn read_catch(&mut self) -> Result<Vec<u8>> {
        let fields = self.read_number_list()?;
        let kind =
            u8::try_from(fields.first().context("Missing WASM catch kind")?)
                .map_err(|error| {
                    anyhow!("WASM catch kind out of u8 range: {error:?}")
                })?;
        let expected_len = match kind {
            0 | 1 => 3,
            2 | 3 => 2,
            _ => bail!("Invalid WASM catch kind {kind}"),
        };
        ensure!(
            fields.len() == expected_len,
            "WASM catch kind {kind} requires {expected_len} fields, found {}",
            fields.len()
        );
        let mut encoded = vec![kind];
        for field in fields.iter().skip(1) {
            let index = u32::try_from(field).map_err(|error| {
                anyhow!("WASM catch index out of u32 range: {error:?}")
            })?;
            push_uleb128_u32(index, &mut encoded);
        }
        Ok(encoded)
    }

    fn read_list<T>(
        &mut self,
        mut read_item: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<Vec<T>> {
        let open = self.next()?;
        ensure!(
            self.token_fills_role(open, DcRole::BeginList),
            "Expected Dc 310 (Begin list), found {open}"
        );
        let declared_len = if let Some(peek) = self.peek()
            && self.token_fills_role(peek, DcRole::BeginNumber)
        {
            Some(usize::try_from(&self.read_number()?).map_err(|error| {
                anyhow!("WASM list length out of usize range: {error:?}")
            })?)
        } else {
            None
        };
        // Consume element type header (`*` or `[type]`)
        let elem_hdr = self.next()?;
        if self.token_fills_role(elem_hdr, DcRole::BeginTypeDef) {
            let mut depth = 1usize;
            while depth > 0 {
                let t = self.next()?;
                if self.token_fills_role(t, DcRole::BeginTypeDef) {
                    depth = depth.saturating_add(1);
                } else if self.token_fills_role(t, DcRole::EndTypeDef) {
                    depth = depth.saturating_sub(1);
                }
            }
        }
        let mut items = Vec::new();
        while let Some(peek) = self.peek() {
            if self.token_fills_role(peek, DcRole::EndList) {
                let _ = self.next()?;
                if let Some(length) = declared_len {
                    ensure!(
                        length == items.len(),
                        "WASM list declares {length} items, found {}",
                        items.len()
                    );
                }
                return Ok(items);
            }
            if self.token_fills_role(peek, DcRole::ListElementSeparator) {
                let _ = self.next()?;
                continue;
            }
            items.push(read_item(self)?);
        }
        bail!("Unclosed Dc 310 (Begin list) in WASM immediate operand")
    }

    fn read_encapsulated_data(&mut self) -> Result<Vec<u8>> {
        let start_pos = self.pos;
        let open = self.next()?;
        ensure!(
            self.token_fills_role(open, DcRole::StartEncapsulationBinary),
            "Expected Dc 203 (Start of encapsulated data — binary), found {open}"
        );
        let mut depth = 1usize;
        while depth > 0 {
            let tok = self.next()?;
            if self.token_fills_role(tok, DcRole::Escape) {
                let _ = self.next()?;
                continue;
            }
            if self.token_fills_role(tok, DcRole::StartEncapsulationBinary) {
                depth = depth.saturating_add(1);
            } else if self.token_fills_role(tok, DcRole::EndEncapsulationBinary)
            {
                depth = depth.saturating_sub(1);
            }
        }
        let slice = self
            .tokens
            .get(start_pos..self.pos)
            .context("Invalid encapsulated data token slice")?;
        let mut dc_str = DcString::new();
        for &ch in slice {
            dc_str.push(ch);
        }
        let (_, bytes, _) =
            crate::encapsulation::parse_text_with_policy_and_resolver(
                &dc_str,
                &DcProjectionPolicy::strict(),
                self.resolver,
            )?;
        Ok(bytes)
    }
}

fn map_format_token_to_valtype(
    tok: DcChar,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<u8> {
    let canonical = resolver.canonical_token(tok.to_u128());
    let Some(fid) = FormatId::from_dc_id(canonical) else {
        bail!("Token {tok} is not a recognized WebAssembly value type format");
    };
    ensure!(
        resolver.token_fills_role(tok.to_u128(), DcRole::DeterministicWasmToken),
        "Format {} ({}) is not permitted as a deterministic WebAssembly value type (missing @deterministic() in DcData)",
        fid.shorthand(),
        fid.ident()
    );
    match fid {
        FormatId::I32
        | FormatId::U32
        | FormatId::I16
        | FormatId::U16
        | FormatId::I8
        | FormatId::U8
        | FormatId::Boolean
        | FormatId::Integer
        | FormatId::Natural0
        | FormatId::Natural1
        | FormatId::Positive
        | FormatId::Negative => Ok(WASM_VALTYPE_I32),
        FormatId::I64 | FormatId::U64 => Ok(WASM_VALTYPE_I64),
        FormatId::I128 | FormatId::U128 => Ok(WASM_VALTYPE_V128),
        other => bail!(
            "Format {} ({}) does not map to a deterministic WebAssembly value type",
            other.shorthand(),
            other.ident()
        ),
    }
}

/// Decodes a canonical `.WASM` instruction Dc into `(prefix_byte_opt, subopcode)`
/// using zero-table arithmetic from the five 256-entry range start constants.
fn decode_wasm_opcode(
    tok: DcChar,
    resolver: &dyn SyntaxRuleResolver,
) -> Option<(Option<u8>, u32)> {
    let canonical = resolver.canonical_token(tok.to_u128());
    let start_00 = DC_WASM_START.to_u128();
    let start_fb = DC_WASM_FB_START.to_u128();
    let start_fc = DC_WASM_FC_START.to_u128();
    let start_fd0 = DC_WASM_FD_PAGE0_START.to_u128();
    let start_fd1 = DC_WASM_FD_PAGE1_START.to_u128();
    let end_fd1 = start_fd1.saturating_add(256);

    if canonical >= start_00 && canonical < start_fb {
        let sub = u32::try_from(canonical.saturating_sub(start_00)).ok()?;
        Some((None, sub))
    } else if canonical >= start_fb && canonical < start_fc {
        let sub = u32::try_from(canonical.saturating_sub(start_fb)).ok()?;
        Some((Some(0xFB), sub))
    } else if canonical >= start_fc && canonical < start_fd0 {
        let sub = u32::try_from(canonical.saturating_sub(start_fc)).ok()?;
        Some((Some(0xFC), sub))
    } else if canonical >= start_fd0 && canonical < start_fd1 {
        let sub = u32::try_from(canonical.saturating_sub(start_fd0)).ok()?;
        Some((Some(0xFD), sub))
    } else if canonical >= start_fd1 && canonical < end_fd1 {
        let sub = u32::try_from(canonical.saturating_sub(start_fd1))
            .ok()?
            .checked_add(256)?;
        Some((Some(0xFD), sub))
    } else {
        None
    }
}

#[allow(
    clippy::expect_used,
    reason = "Bitmask `val & 0x7F` is provably in 0..=127 and always fits in u8"
)]
fn push_uleb128_u64(mut val: u64, out: &mut Vec<u8>) {
    loop {
        let mut byte = u8::try_from(val & 0x7F).expect("7-bit mask fits in u8");
        val >>= 7;
        if val != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if val == 0 {
            break;
        }
    }
}

fn push_uleb128_u32(val: u32, out: &mut Vec<u8>) {
    push_uleb128_u64(u64::from(val), out);
}

#[allow(
    clippy::expect_used,
    reason = "Bitmask `val & 0x7F` is provably in 0..=127 and always fits in u8"
)]
fn push_sleb128_i64(mut val: i64, out: &mut Vec<u8>) {
    loop {
        let byte = u8::try_from(val & 0x7F).expect("7-bit mask fits in u8");
        val >>= 7;
        let sign_bit_set = (byte & 0x40) != 0;
        if (val == 0 && !sign_bit_set) || (val == -1 && sign_bit_set) {
            out.push(byte);
            break;
        }
        out.push(byte | 0x80);
    }
}

fn push_sleb128_i32(val: i32, out: &mut Vec<u8>) {
    push_sleb128_i64(i64::from(val), out);
}

fn emit_memarg(
    memidx_int: &Integer,
    align_int: &Integer,
    offset_int: &Integer,
    out: &mut Vec<u8>,
) -> Result<()> {
    let memidx = u32::try_from(memidx_int)
        .map_err(|e| anyhow!("WASM memarg memidx out of u32 range: {e:?}"))?;
    let align = u32::try_from(align_int)
        .map_err(|e| anyhow!("WASM memarg align out of u32 range: {e:?}"))?;
    let offset = u64::try_from(offset_int)
        .map_err(|e| anyhow!("WASM memarg offset out of u64 range: {e:?}"))?;
    ensure!(align < 64, "WASM memarg align exponent must be < 64");
    if memidx == 0 {
        push_uleb128_u32(align, out);
        push_uleb128_u64(offset, out);
    } else {
        push_uleb128_u32(align | 0x40, out);
        push_uleb128_u32(memidx, out);
        push_uleb128_u64(offset, out);
    }
    Ok(())
}

#[derive(Debug, Default)]
struct WasmSymbolTable {
    func_by_name: std::collections::HashMap<String, u32>,
    global_by_name: std::collections::HashMap<String, u32>,
}

fn syntax_term_allows_identifier(term: &SyntaxTerm) -> bool {
    match term {
        SyntaxTerm::NamedConstruct { name, .. } => name == "identifier",
        SyntaxTerm::Group(SyntaxPattern::Alternation(branches)) => {
            branches.iter().any(|branch| match branch {
                SyntaxPattern::Sequence(elems) if elems.len() == 1 => elems
                    .first()
                    .is_some_and(|e| syntax_term_allows_identifier(&e.term)),
                _ => false,
            })
        }
        SyntaxTerm::Group(SyntaxPattern::Sequence(elems))
            if elems.len() == 1 =>
        {
            elems
                .first()
                .is_some_and(|e| syntax_term_allows_identifier(&e.term))
        }
        _ => false,
    }
}

fn read_index_or_symbol_u32(
    cursor: &mut TokenCursor<'_>,
    instr_dc: DcChar,
    allows_ident: bool,
    sym_table: &std::collections::HashMap<String, u32>,
    target_kind: &str,
) -> Result<u32> {
    let peek = cursor.peek().with_context(|| {
        format!("Missing {target_kind} target after {instr_dc}")
    })?;
    if cursor.token_fills_role(peek, DcRole::BeginNumber) {
        let num = cursor.read_number()?;
        u32::try_from(&num).map_err(|_| {
            anyhow!(
                "WASM {target_kind} index {num} for {instr_dc} out of u32 range"
            )
        })
    } else if allows_ident
        && cursor.token_fills_role(peek, DcRole::BeginIdentifier)
    {
        let (sym_name, key_ty) = cursor.read_identifier_with_type()?;
        ensure!(
            matches!(key_ty, ParsedKeyType::None),
            "Symbolic WASM {target_kind} target '{sym_name}' on {instr_dc} cannot carry an inline type header"
        );
        sym_table.get(&sym_name).copied().with_context(|| {
            format!(
                "Unknown symbolic WASM {target_kind} target '{sym_name}' on {instr_dc}"
            )
        })
    } else {
        bail!(
            "Expected numeric index{} after {instr_dc}, found {peek}",
            if allows_ident {
                " or symbolic Dc 270..271 identifier"
            } else {
                ""
            }
        );
    }
}

#[allow(
    clippy::too_many_lines,
    reason = "Dispatches structured control flow and immediate encodings across all WebAssembly opcodes"
)]
fn assemble_instruction_sequence(
    cursor: &mut TokenCursor<'_>,
    stop_predicate: fn(&TokenCursor<'_>, DcChar) -> bool,
    allow_else: bool,
    enforce_kernel_v1_gate: bool,
    syms: &WasmSymbolTable,
    out: &mut Vec<u8>,
) -> Result<DcChar> {
    let mut seen_else = false;
    while let Some(peek) = cursor.peek() {
        if stop_predicate(cursor, peek) {
            return cursor.next();
        }
        let instr_dc = cursor.next()?;
        let Some((prefix_opt, subopcode)) =
            decode_wasm_opcode(instr_dc, cursor.resolver)
        else {
            bail!(
                "Unexpected non-WASM instruction token {instr_dc} in WASM instruction stream"
            );
        };

        if prefix_opt.is_none() && subopcode == WASM_OPCODE_END {
            bail!(
                "Unexpected WASM end (Dc 658) without matching block/loop/if/try_table opener"
            );
        }
        if prefix_opt.is_none() && subopcode == WASM_OPCODE_ELSE {
            ensure!(
                allow_else && !seen_else,
                "Unexpected or repeated WASM else (Dc 652) in instruction sequence"
            );
            seen_else = true;
            out.push(0x05);
            continue;
        }

        ensure!(
            cursor.resolver.matches_named_type_starter(
                "wasm_instr",
                cursor.resolver.canonical_token(instr_dc.to_u128()),
            ),
            "Token {instr_dc} is not a defined WebAssembly instruction"
        );
        if enforce_kernel_v1_gate {
            BootstrapKernelVersion::V1
                .ensure_wasm_opcode_supported_with_resolver(
                    prefix_opt,
                    subopcode,
                    Some(cursor.resolver),
                )?;
        }

        // Emit opcode byte(s)
        if let Some(prefix) = prefix_opt {
            out.push(prefix);
            push_uleb128_u32(subopcode, out);
        } else {
            let op_byte = u8::try_from(subopcode)
                .context("Single-byte WASM opcode out of u8 range")?;
            out.push(op_byte);
        }

        // Structured control-flow instructions (`block`, `loop`, `if`, `try_table`)
        if prefix_opt.is_none()
            && matches!(
                subopcode,
                WASM_OPCODE_BLOCK
                    | WASM_OPCODE_LOOP
                    | WASM_OPCODE_IF
                    | WASM_OPCODE_TRY_TABLE
            )
        {
            cursor.emit_blocktype(out)?;

            if subopcode == WASM_OPCODE_TRY_TABLE {
                let catches = cursor.read_list(TokenCursor::read_catch)?;
                let catch_len = u32::try_from(catches.len())?;
                push_uleb128_u32(catch_len, out);
                for catch in &catches {
                    out.extend_from_slice(catch);
                }
            }

            let is_if = subopcode == WASM_OPCODE_IF;
            let _end_dc = assemble_instruction_sequence(
                cursor,
                |cur, ch| {
                    decode_wasm_opcode(ch, cur.resolver)
                        == Some((None, WASM_OPCODE_END))
                },
                is_if,
                enforce_kernel_v1_gate,
                syms,
                out,
            )?;
            out.push(0x0B);
            continue;
        }

        // Inspect the instruction's syntax rule in the seed graph for immediate operands
        let canonical = cursor.resolver.canonical_token(instr_dc.to_u128());
        let Some(target) = CharTarget::from_u128(canonical) else {
            continue;
        };
        let Some(rule) = cursor.resolver.resolve_rule(&target) else {
            continue;
        };
        let SyntaxPattern::Sequence(elements) = &rule.pattern else {
            continue;
        };
        let operand_elems: Vec<&SyntaxElement> = elements
            .iter()
            .skip_while(|el| matches!(el.term, SyntaxTerm::SelfChar))
            .collect();

        if operand_elems.is_empty() {
            continue;
        }

        // Special immediate encodings determined by standard WebAssembly opcode + rule shape
        match (prefix_opt, subopcode, operand_elems.len()) {
            (
                None,
                WASM_OPCODE_CALL | WASM_OPCODE_RETURN_CALL | WASM_OPCODE_REF_FUNC,
                1,
            ) => {
                let allows_ident = operand_elems
                    .first()
                    .is_some_and(|el| syntax_term_allows_identifier(&el.term));
                let idx = read_index_or_symbol_u32(
                    cursor,
                    instr_dc,
                    allows_ident,
                    &syms.func_by_name,
                    "function",
                )?;
                push_uleb128_u32(idx, out);
            }
            (None, WASM_OPCODE_GLOBAL_GET | WASM_OPCODE_GLOBAL_SET, 1) => {
                let allows_ident = operand_elems
                    .first()
                    .is_some_and(|el| syntax_term_allows_identifier(&el.term));
                let idx = read_index_or_symbol_u32(
                    cursor,
                    instr_dc,
                    allows_ident,
                    &syms.global_by_name,
                    "global",
                )?;
                push_uleb128_u32(idx, out);
            }
            (None, WASM_OPCODE_I32_CONST, 1) => {
                let num = cursor.read_number()?;
                let val = i32::try_from(&num).or_else(|_| {
                    u32::try_from(&num).map(i32::from_ne_bytes_of_u32)
                }).map_err(|_| {
                    anyhow!("i32.const immediate {num} out of 32-bit range")
                })?;
                push_sleb128_i32(val, out);
            }
            (None, WASM_OPCODE_I64_CONST, 1) => {
                let num = cursor.read_number()?;
                let val = i64::try_from(&num).or_else(|_| {
                    u64::try_from(&num).map(i64::from_ne_bytes_of_u64)
                }).map_err(|_| {
                    anyhow!("i64.const immediate {num} out of 64-bit range")
                })?;
                push_sleb128_i64(val, out);
            }
            (None, WASM_OPCODE_F32_CONST, 1) => {
                let num = cursor.read_number()?;
                let bits = u32::try_from(&num).map_err(|_| {
                    anyhow!(
                        "f32.const immediate {num} must be a 32-bit IEEE-754 bit pattern (u32)"
                    )
                })?;
                out.extend_from_slice(&bits.to_le_bytes());
            }
            (None, WASM_OPCODE_F64_CONST, 1) => {
                let num = cursor.read_number()?;
                let bits = u64::try_from(&num).map_err(|_| {
                    anyhow!(
                        "f64.const immediate {num} must be a 64-bit IEEE-754 bit pattern (u64)"
                    )
                })?;
                out.extend_from_slice(&bits.to_le_bytes());
            }
            (Some(0xFD), WASM_FD_V128_CONST, 1) => {
                let num = cursor.read_number()?;
                let bytes = if let Ok(u) = u128::try_from(&num) {
                    u.to_le_bytes()
                } else if let Ok(i) = i128::try_from(&num) {
                    i.to_le_bytes()
                } else {
                    bail!("v128.const immediate {num} out of 128-bit range");
                };
                out.extend_from_slice(&bytes);
            }
            (Some(0xFD), WASM_FD_I8X16_SHUFFLE, 1) => {
                let lanes = cursor.read_number_list()?;
                ensure!(
                    lanes.len() == 16,
                    "i8x16.shuffle requires a list of exactly 16 lane indices, found {}",
                    lanes.len()
                );
                for lane in &lanes {
                    let b = u8::try_from(lane).map_err(|_| {
                        anyhow!("i8x16.shuffle lane index {lane} out of u8 range")
                    })?;
                    out.push(b);
                }
            }
            (Some(0xFD), op, 1)
                if (WASM_FD_LANE_FIRST..=WASM_FD_LANE_LAST).contains(&op) =>
            {
                let lane = cursor.read_number()?;
                let b = u8::try_from(&lane).map_err(|_| {
                    anyhow!("SIMD lane index {lane} out of u8 range")
                })?;
                out.push(b);
            }
            (None, WASM_OPCODE_BR_TABLE, 2) => {
                let labels = cursor.read_number_list()?;
                let default_lbl = cursor.read_number()?;
                let len = u32::try_from(labels.len())?;
                push_uleb128_u32(len, out);
                for lbl in &labels {
                    let idx = u32::try_from(lbl).map_err(|_| {
                        anyhow!("br_table label index {lbl} out of u32 range")
                    })?;
                    push_uleb128_u32(idx, out);
                }
                let def_idx = u32::try_from(&default_lbl).map_err(|_| {
                    anyhow!(
                        "br_table default label index {default_lbl} out of u32 range"
                    )
                })?;
                push_uleb128_u32(def_idx, out);
            }
            (None, WASM_OPCODE_SELECT_T, 1) => {
                let vt = cursor.read_valtype()?;
                out.push(0x01);
                out.push(vt);
            }
            (_, _, 3)
                if operand_elems.iter().all(|el| {
                    matches!(
                        &el.term,
                        SyntaxTerm::NamedConstruct { name, .. } if name == "number"
                    )
                }) =>
            {
                let memidx = cursor.read_number()?;
                let align = cursor.read_number()?;
                let offset = cursor.read_number()?;
                emit_memarg(&memidx, &align, &offset, out)?;
            }
            (_, _, 4)
                if operand_elems.iter().all(|el| {
                    matches!(
                        &el.term,
                        SyntaxTerm::NamedConstruct { name, .. } if name == "number"
                    )
                }) =>
            {
                let memidx = cursor.read_number()?;
                let align = cursor.read_number()?;
                let offset = cursor.read_number()?;
                let lane = cursor.read_number()?;
                emit_memarg(&memidx, &align, &offset, out)?;
                let lane_b = u8::try_from(&lane).map_err(|_| {
                    anyhow!("SIMD lane index {lane} out of u8 range")
                })?;
                out.push(lane_b);
            }
            _ => {
                for el in operand_elems {
                    match &el.term {
                        SyntaxTerm::NamedConstruct { name, .. }
                            if name == "number" =>
                        {
                            let num = cursor.read_number()?;
                            let val = u32::try_from(&num).map_err(|_| {
                                anyhow!(
                                    "WASM immediate {num} for {instr_dc} out of u32 range"
                                )
                            })?;
                            push_uleb128_u32(val, out);
                        }
                        SyntaxTerm::NamedConstruct { name, .. }
                            if name == "type" =>
                        {
                            let vt = cursor.read_valtype()?;
                            out.push(vt);
                        }
                        other => bail!(
                            "Unsupported immediate syntax term {other:?} on WASM instruction {instr_dc}"
                        ),
                    }
                }
            }
        }
    }
    bail!("Unclosed WASM instruction sequence (missing closing delimiter)")
}

trait FromNeBytesExt {
    fn from_ne_bytes_of_u32(v: u32) -> i32 {
        i32::from_le_bytes(v.to_le_bytes())
    }
    fn from_ne_bytes_of_u64(v: u64) -> i64 {
        i64::from_le_bytes(v.to_le_bytes())
    }
}
impl FromNeBytesExt for i32 {}
impl FromNeBytesExt for i64 {}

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

    let mut idx = 0usize;
    while let Some(&tok) = tokens.get(idx) {
        let gid = tok.to_u128();
        if let Some(block_desc) = unsupported_graph_block_description(gid) {
            bail!(
                "Unsupported graph block reference {tok} ({block_desc}) in WASM-lowered document"
            );
        }
        if resolver.token_fills_role(gid, DcRole::BeginSingleLineComment)
            || resolver
                .token_fills_role(gid, DcRole::BeginSingleLineCommentNewLine)
        {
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
                if resolver
                    .token_fills_role(inner_gid, DcRole::EndSingleLineComment)
                {
                    break;
                }
            }
            continue;
        }
        if resolver.token_fills_role(gid, DcRole::BeginBlockComment)
            || resolver.token_fills_role(gid, DcRole::BeginBlockCommentNewLine)
        {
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
            continue;
        }
        if resolver.token_fills_role(gid, DcRole::StartEncapsulationBinary) {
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
                } else if resolver
                    .token_fills_role(inner_gid, DcRole::EndEncapsulationBinary)
                {
                    depth = depth.saturating_sub(1);
                }
            }
            continue;
        }

        let is_unicode = gid <= 0x10_FFFF;
        let is_system_node =
            (SYSTEM_REGION_START..=SYSTEM_REGION_END).contains(&gid);
        let is_allowed_role =
            resolver.token_fills_role(gid, DcRole::AllowedWasmDocumentToken);
        let is_routine_grammar_hdr = routine_layout
            .prefix_tokens
            .iter()
            .chain(routine_layout.post_sig_tokens.iter())
            .any(|hdr| {
                hdr.token == tok
                    || resolver.is_equivalent_to(gid, hdr.token.to_u128())
            });
        ensure!(
            is_unicode
                || is_system_node
                || is_allowed_role
                || is_routine_grammar_hdr,
            "Disallowed or non-deterministic Document Character {tok} in WASM-lowered document (only @deterministic() WASM/format Dcs and allow-listed WASM structural/capability Dcs are permitted)"
        );
        idx = idx.saturating_add(1);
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

    // Validate top-level `Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"` document
    let mut nav = DcDocumentNavigator::from_dc_str(&expanded_doc);
    nav.validate_document_with_resolver(
        &DcProjectionPolicy::strict(),
        active_resolver,
    )?;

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

/// Status code returned by a pure-compute WebAssembly `step()` quantum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WasmStepStatus {
    /// `0 = Complete`: Execution or conversion finished; the output region holds the converted Dc document.
    Complete,
    /// `1 = YieldFrame`: Streaming execution; the output region holds an emitted frame, and the
    /// instance's linear memory and globals remain intact for the next `step()` call.
    YieldFrame,
    /// `2 = RequestCapability`: Execution paused requesting a privileged capability; the output
    /// region holds the capability request Dc document.
    RequestCapability,
}

impl WasmStepStatus {
    /// Converts a raw `i32` return value from `step()` into a [`WasmStepStatus`].
    ///
    /// # Errors
    /// Returns an error if `code` is not `0`, `1`, or `2`.
    pub fn from_i32(code: i32) -> Result<Self> {
        match code {
            WASM_STEP_STATUS_COMPLETE => Ok(Self::Complete),
            WASM_STEP_STATUS_YIELD_FRAME => Ok(Self::YieldFrame),
            WASM_STEP_STATUS_REQUEST_CAPABILITY => Ok(Self::RequestCapability),
            other => bail!(
                "Invalid WASM step() return status code {other}: expected 0 (Complete), 1 (YieldFrame), or 2 (RequestCapability)"
            ),
        }
    }

    /// Returns the canonical `i32` status code (`0`, `1`, or `2`).
    #[must_use]
    pub const fn as_i32(self) -> i32 {
        match self {
            Self::Complete => WASM_STEP_STATUS_COMPLETE,
            Self::YieldFrame => WASM_STEP_STATUS_YIELD_FRAME,
            Self::RequestCapability => WASM_STEP_STATUS_REQUEST_CAPABILITY,
        }
    }
}

/// Legacy V2 WebAssembly bytecode basic-block accounting version retained for
/// historical `WasmReplayLog` (`Dc 1943..Dc 1944`) replay until V2/V3 quota
/// instrumentation moves into `Dc 1936` (`issues/issues.md`).
pub const WASM_V2_BYTECODE_ACCOUNTING_VERSION: u32 = 2;

/// Version identifier for the portable WebAssembly resource-accounting rule set.
pub const WASM_RESOURCE_ACCOUNTING_VERSION: u32 = 3;

/// Default maximum number of portable WASM compute quota units permitted in a [`DcWasmSession`].
pub const DEFAULT_MAX_WASM_INSTRUCTIONS_PER_STEP: u64 = 10_000_000;

/// Default maximum number of 64 KiB linear memory pages permitted for a [`DcWasmSession`] (16 MiB).
pub const DEFAULT_MAX_WASM_MEMORY_PAGES: usize = 256;

/// Default maximum number of table elements permitted across a [`DcWasmSession`] store.
pub const DEFAULT_MAX_WASM_TABLE_ELEMENTS: usize = 65_536;

/// Default maximum byte length permitted for a single step's output mailbox slice (4 MiB).
pub const DEFAULT_MAX_WASM_STEP_OUTPUT_BYTES: usize = 4 * 1024 * 1024;

/// Default maximum cumulative output bytes permitted across a [`DcWasmSession`] (16 MiB).
pub const DEFAULT_MAX_WASM_SESSION_OUTPUT_BYTES: usize = 16 * 1024 * 1024;

/// Default maximum byte length permitted for a single capability request or response payload (1 MiB).
pub const DEFAULT_MAX_WASM_CAPABILITY_PAYLOAD_BYTES: usize = 1024 * 1024;

/// Default maximum cumulative byte length permitted for a retained execution trace buffer (16 MiB).
pub const DEFAULT_MAX_WASM_TRACE_BYTES: usize = 16 * 1024 * 1024;

/// Emergency host watchdog bounds that protect the host process from runaway execution
/// or supervisor faults, distinct from the System supervisor's logical resource policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DcWasmWatchdogLimits {
    /// Physical host cap on 64 KiB linear memory pages across the store.
    pub physical_max_memory_pages: usize,
    /// Physical host cap on table elements across the store.
    pub physical_max_table_elements: usize,
    /// Emergency upper bound on portable compute units per step.
    pub hard_max_instructions_per_step: u64,
    /// Emergency upper bound on cumulative session output bytes.
    pub hard_max_session_output_bytes: usize,
}

impl Default for DcWasmWatchdogLimits {
    fn default() -> Self {
        Self::new()
    }
}

impl DcWasmWatchdogLimits {
    /// Returns the default emergency host watchdog bounds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            physical_max_memory_pages: 4096, // 256 MiB host emergency ceiling
            physical_max_table_elements: 1_048_576,
            hard_max_instructions_per_step: 100_000_000,
            hard_max_session_output_bytes: 64 * 1024 * 1024,
        }
    }

    /// Returns a copy with `physical_max_memory_pages` set to the given emergency page ceiling.
    #[must_use]
    pub const fn with_physical_max_memory_pages(
        mut self,
        physical_max_memory_pages: usize,
    ) -> Self {
        self.physical_max_memory_pages = physical_max_memory_pages;
        self
    }

    /// Returns a copy with `physical_max_table_elements` set to the given emergency table ceiling.
    #[must_use]
    pub const fn with_physical_max_table_elements(
        mut self,
        physical_max_table_elements: usize,
    ) -> Self {
        self.physical_max_table_elements = physical_max_table_elements;
        self
    }

    /// Returns a copy with `hard_max_instructions_per_step` set to the given emergency compute ceiling.
    #[must_use]
    pub const fn with_hard_max_instructions_per_step(
        mut self,
        hard_max_instructions_per_step: u64,
    ) -> Self {
        self.hard_max_instructions_per_step = hard_max_instructions_per_step;
        self
    }

    /// Returns a copy with `hard_max_session_output_bytes` set to the given emergency output ceiling.
    #[must_use]
    pub const fn with_hard_max_session_output_bytes(
        mut self,
        hard_max_session_output_bytes: usize,
    ) -> Self {
        self.hard_max_session_output_bytes = hard_max_session_output_bytes;
        self
    }
}

/// Resource budgets enforced on a [`DcWasmSession`] for portable compute quota,
/// linear memory growth, table element capacity, single-step output slice length,
/// cumulative session output bytes, capability request/response payloads, and trace retention.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DcWasmResourceLimits {
    /// Deterministic resource-accounting rule version (`WASM_RESOURCE_ACCOUNTING_VERSION`).
    pub accounting_version: u32,
    /// Maximum portable WASM compute quota units allowed before raising [`WasmResourceInterruption::ComputeQuotaExhausted`].
    pub max_instructions_per_step: u64,
    /// Logical maximum number of 64 KiB linear memory pages allowed across the session store.
    pub max_memory_pages: usize,
    /// Physical host allocation limit for 64 KiB linear memory pages (`usize::MAX` unless constrained).
    pub physical_max_memory_pages: usize,
    /// Logical maximum number of table elements allowed across the session store.
    pub max_table_elements: usize,
    /// Physical host allocation limit for table elements (`usize::MAX` unless constrained).
    pub physical_max_table_elements: usize,
    /// Maximum byte length allowed for a single step's output slice (`out_len` in the mailbox).
    pub max_step_output_bytes: usize,
    /// Maximum cumulative output bytes allowed across all steps in a session.
    pub max_session_output_bytes: usize,
    /// Maximum byte length allowed for a single capability request or response payload
    /// (separate from `max_session_output_bytes`).
    pub max_capability_payload_bytes: usize,
    /// Maximum cumulative byte length allowed for a retained execution trace buffer
    /// (separate from `max_session_output_bytes`).
    pub max_trace_bytes: usize,
}

impl Default for DcWasmResourceLimits {
    fn default() -> Self {
        Self::new()
    }
}

impl DcWasmResourceLimits {
    /// Returns the default resource budgets for a [`DcWasmSession`].
    #[must_use]
    pub const fn new() -> Self {
        Self {
            accounting_version: WASM_RESOURCE_ACCOUNTING_VERSION,
            max_instructions_per_step: DEFAULT_MAX_WASM_INSTRUCTIONS_PER_STEP,
            max_memory_pages: DEFAULT_MAX_WASM_MEMORY_PAGES,
            physical_max_memory_pages: usize::MAX,
            max_table_elements: DEFAULT_MAX_WASM_TABLE_ELEMENTS,
            physical_max_table_elements: usize::MAX,
            max_step_output_bytes: DEFAULT_MAX_WASM_STEP_OUTPUT_BYTES,
            max_session_output_bytes: DEFAULT_MAX_WASM_SESSION_OUTPUT_BYTES,
            max_capability_payload_bytes:
                DEFAULT_MAX_WASM_CAPABILITY_PAYLOAD_BYTES,
            max_trace_bytes: DEFAULT_MAX_WASM_TRACE_BYTES,
        }
    }

    /// Returns a copy with `accounting_version` set to the given accounting version.
    #[must_use]
    pub const fn with_accounting_version(
        mut self,
        accounting_version: u32,
    ) -> Self {
        self.accounting_version = accounting_version;
        self
    }

    /// Returns a copy with `max_instructions_per_step` set to the given compute quota allowance.
    #[must_use]
    pub const fn with_max_instructions_per_step(
        mut self,
        max_instructions_per_step: u64,
    ) -> Self {
        self.max_instructions_per_step = max_instructions_per_step;
        self
    }

    /// Returns a copy with `max_memory_pages` set to the given logical 64 KiB page cap.
    #[must_use]
    pub const fn with_max_memory_pages(
        mut self,
        max_memory_pages: usize,
    ) -> Self {
        self.max_memory_pages = max_memory_pages;
        self
    }

    /// Returns a copy with `physical_max_memory_pages` set to the given physical 64 KiB page cap.
    #[must_use]
    pub const fn with_physical_max_memory_pages(
        mut self,
        physical_max_memory_pages: usize,
    ) -> Self {
        self.physical_max_memory_pages = physical_max_memory_pages;
        self
    }

    /// Returns a copy with `max_table_elements` set to the given logical table element cap.
    #[must_use]
    pub const fn with_max_table_elements(
        mut self,
        max_table_elements: usize,
    ) -> Self {
        self.max_table_elements = max_table_elements;
        self
    }

    /// Returns a copy with `physical_max_table_elements` set to the given physical table element cap.
    #[must_use]
    pub const fn with_physical_max_table_elements(
        mut self,
        physical_max_table_elements: usize,
    ) -> Self {
        self.physical_max_table_elements = physical_max_table_elements;
        self
    }

    /// Returns a copy with `max_step_output_bytes` set to the given single-step output cap.
    #[must_use]
    pub const fn with_max_step_output_bytes(
        mut self,
        max_step_output_bytes: usize,
    ) -> Self {
        self.max_step_output_bytes = max_step_output_bytes;
        self
    }

    /// Returns a copy with `max_session_output_bytes` set to the given cumulative session output cap.
    #[must_use]
    pub const fn with_max_session_output_bytes(
        mut self,
        max_session_output_bytes: usize,
    ) -> Self {
        self.max_session_output_bytes = max_session_output_bytes;
        self
    }

    /// Returns a copy with `max_capability_payload_bytes` set to the given capability payload cap.
    #[must_use]
    pub const fn with_max_capability_payload_bytes(
        mut self,
        max_capability_payload_bytes: usize,
    ) -> Self {
        self.max_capability_payload_bytes = max_capability_payload_bytes;
        self
    }

    /// Returns a copy with `max_trace_bytes` set to the given retained trace buffer cap.
    #[must_use]
    pub const fn with_max_trace_bytes(
        mut self,
        max_trace_bytes: usize,
    ) -> Self {
        self.max_trace_bytes = max_trace_bytes;
        self
    }

    /// Applies emergency host [`DcWasmWatchdogLimits`] on top of this logical supervisor policy.
    ///
    /// Physical memory and table ceilings are clamped to the watchdog's physical bounds
    /// (while preserving `max_memory_pages` and `max_table_elements` so physical exhaustion
    /// below logical quota interrupts externally rather than returning a normal `-1`).
    #[must_use]
    pub const fn apply_watchdog_bounds(
        mut self,
        watchdog: DcWasmWatchdogLimits,
    ) -> Self {
        if watchdog.physical_max_memory_pages < self.physical_max_memory_pages {
            self.physical_max_memory_pages = watchdog.physical_max_memory_pages;
        }
        if watchdog.physical_max_table_elements
            < self.physical_max_table_elements
        {
            self.physical_max_table_elements =
                watchdog.physical_max_table_elements;
        }
        if watchdog.hard_max_instructions_per_step
            < self.max_instructions_per_step
        {
            self.max_instructions_per_step =
                watchdog.hard_max_instructions_per_step;
        }
        if watchdog.hard_max_session_output_bytes
            < self.max_session_output_bytes
        {
            self.max_session_output_bytes =
                watchdog.hard_max_session_output_bytes;
        }
        self
    }

    /// Serializes these compiled resource limits into a canonical 76-byte little-endian
    /// configuration snapshot for deterministic execution trace recording and replay.
    #[must_use]
    pub fn encode_canonical_config_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(76);
        out.extend_from_slice(&self.accounting_version.to_le_bytes());
        out.extend_from_slice(&self.max_instructions_per_step.to_le_bytes());
        // Reason for fallback: on hypothetical >64-bit platforms, usize caps saturate to u64::MAX.
        let u64_of = |v: usize| u64::try_from(v).unwrap_or(u64::MAX);
        out.extend_from_slice(&u64_of(self.max_memory_pages).to_le_bytes());
        out.extend_from_slice(
            &u64_of(self.physical_max_memory_pages).to_le_bytes(),
        );
        out.extend_from_slice(&u64_of(self.max_table_elements).to_le_bytes());
        out.extend_from_slice(
            &u64_of(self.physical_max_table_elements).to_le_bytes(),
        );
        out.extend_from_slice(
            &u64_of(self.max_step_output_bytes).to_le_bytes(),
        );
        out.extend_from_slice(
            &u64_of(self.max_session_output_bytes).to_le_bytes(),
        );
        out.extend_from_slice(
            &u64_of(self.max_capability_payload_bytes).to_le_bytes(),
        );
        out.extend_from_slice(&u64_of(self.max_trace_bytes).to_le_bytes());
        out
    }

    /// Decodes a canonical 76-byte configuration snapshot produced by
    /// [`Self::encode_canonical_config_bytes`].
    ///
    /// # Errors
    /// Returns an error if `bytes.len() != 76` or if `accounting_version` is unsupported.
    pub fn decode_canonical_config_bytes(bytes: &[u8]) -> Result<Self> {
        ensure!(
            bytes.len() == 76,
            "Invalid canonical resource config byte length: expected 76 bytes, found {}",
            bytes.len()
        );
        let read_u32 = |offset: usize| -> Result<u32> {
            let slice = bytes
                .get(offset..offset.saturating_add(4))
                .context("Out-of-bounds u32 read in canonical config")?;
            let arr: [u8; 4] = slice.try_into()?;
            Ok(u32::from_le_bytes(arr))
        };
        let read_u64 = |offset: usize| -> Result<u64> {
            let slice = bytes
                .get(offset..offset.saturating_add(8))
                .context("Out-of-bounds u64 read in canonical config")?;
            let arr: [u8; 8] = slice.try_into()?;
            Ok(u64::from_le_bytes(arr))
        };
        let read_usize = |offset: usize| -> Result<usize> {
            let v = read_u64(offset)?;
            // Reason for fallback: u64::MAX represents an unbounded usize::MAX cap on 32/64-bit targets.
            Ok(usize::try_from(v).unwrap_or(usize::MAX))
        };
        let accounting_version = read_u32(0)?;
        ensure!(
            accounting_version == WASM_RESOURCE_ACCOUNTING_VERSION
                || accounting_version == WASM_V2_BYTECODE_ACCOUNTING_VERSION,
            "Unsupported WASM resource accounting version {accounting_version} (expected {WASM_RESOURCE_ACCOUNTING_VERSION} or {WASM_V2_BYTECODE_ACCOUNTING_VERSION})"
        );
        Ok(Self {
            accounting_version,
            max_instructions_per_step: read_u64(4)?,
            max_memory_pages: read_usize(12)?,
            physical_max_memory_pages: read_usize(20)?,
            max_table_elements: read_usize(28)?,
            physical_max_table_elements: read_usize(36)?,
            max_step_output_bytes: read_usize(44)?,
            max_session_output_bytes: read_usize(52)?,
            max_capability_payload_bytes: read_usize(60)?,
            max_trace_bytes: read_usize(68)?,
        })
    }
}

/// External resource interruption raised when a [`DcWasmSession`] exceeds a compute or memory/output budget.
///
/// Resource metering is distinct from capability requests: when a compute quota or physical memory
/// limit interrupts execution, the host exposes and records this interruption as an external
/// resource event in the execution trace (`Privilege::ExcessiveCompute`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmResourceInterruption {
    /// Portable compute quota was exhausted before the next WebAssembly operation took effect.
    ComputeQuotaExhausted {
        /// Active compute quota limit that was exhausted.
        limit: u64,
    },
    /// Linear memory page allocation or physical growth exceeded the active page limit.
    MemoryLimitExceeded {
        /// Total 64 KiB pages requested or required.
        requested_pages: usize,
        /// Maximum 64 KiB pages permitted.
        max_pages: usize,
    },
    /// Table element allocation or physical growth exceeded the active element limit.
    TableLimitExceeded {
        /// Total table elements requested or required.
        requested_elements: usize,
        /// Maximum table elements permitted.
        max_elements: usize,
    },
    /// Single-step output slice (`out_len`) exceeded `max_step_output_bytes`.
    StepOutputSliceTooLarge {
        /// Byte length reported in the step's output mailbox (`out_len`).
        output_bytes: usize,
        /// Maximum single-step output byte length permitted.
        max_step_output_bytes: usize,
    },
    /// Cumulative output bytes across the session exceeded `max_session_output_bytes`.
    SessionOutputBudgetExceeded {
        /// Cumulative output bytes including the attempted step output.
        cumulative_output_bytes: usize,
        /// Maximum cumulative session output byte length permitted.
        max_session_output_bytes: usize,
    },
    /// Capability request or response payload exceeded `max_capability_payload_bytes`.
    CapabilityPayloadTooLarge {
        /// Byte length of the capability request or response payload.
        payload_bytes: usize,
        /// Maximum capability payload byte length permitted.
        max_capability_payload_bytes: usize,
    },
    /// Retained execution trace buffer exceeded `max_trace_bytes`.
    TraceBufferBudgetExceeded {
        /// Cumulative trace buffer byte length including the attempted event.
        cumulative_trace_bytes: usize,
        /// Maximum retained trace buffer byte length permitted.
        max_trace_bytes: usize,
    },
}

impl std::fmt::Display for WasmResourceInterruption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ComputeQuotaExhausted { limit } => write!(
                f,
                "WASM compute quota exhausted (limit: {limit} compute units)"
            ),
            Self::MemoryLimitExceeded {
                requested_pages,
                max_pages,
            } => write!(
                f,
                "WASM linear memory limit exceeded: requested {requested_pages} pages (max: {max_pages} pages)"
            ),
            Self::TableLimitExceeded {
                requested_elements,
                max_elements,
            } => write!(
                f,
                "WASM table element limit exceeded: requested {requested_elements} elements (max: {max_elements} elements)"
            ),
            Self::StepOutputSliceTooLarge {
                output_bytes,
                max_step_output_bytes,
            } => write!(
                f,
                "WASM single-step output slice length {output_bytes} bytes exceeds limit ({max_step_output_bytes} bytes)"
            ),
            Self::SessionOutputBudgetExceeded {
                cumulative_output_bytes,
                max_session_output_bytes,
            } => write!(
                f,
                "WASM cumulative session output {cumulative_output_bytes} bytes exceeds budget ({max_session_output_bytes} bytes)"
            ),
            Self::CapabilityPayloadTooLarge {
                payload_bytes,
                max_capability_payload_bytes,
            } => write!(
                f,
                "WASM capability payload length {payload_bytes} bytes exceeds limit ({max_capability_payload_bytes} bytes)"
            ),
            Self::TraceBufferBudgetExceeded {
                cumulative_trace_bytes,
                max_trace_bytes,
            } => write!(
                f,
                "WASM execution trace buffer {cumulative_trace_bytes} bytes exceeds budget ({max_trace_bytes} bytes)"
            ),
        }
    }
}

impl std::error::Error for WasmResourceInterruption {}

/// Non-resource WebAssembly trap raised while executing the hoisted module `start` function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmStartSectionTrap {
    /// Diagnostic description of the trap raised during `start`.
    pub message: String,
}

impl std::fmt::Display for WasmStartSectionTrap {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for WasmStartSectionTrap {}

/// Outcome of a single [`DcWasmSession::step`] invocation, pairing the [`WasmStepStatus`]
/// with the [`DcMstring`] decoded from the WASM instance's output slice in linear memory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WasmStepOutcome {
    /// `0 = Complete`: Conversion or execution finished with the output [`DcMstring`].
    Complete(DcMstring),
    /// `1 = YieldFrame`: Emitted a streaming frame [`DcMstring`]; call `step()` again to continue.
    YieldFrame(DcMstring),
    /// `2 = RequestCapability`: Paused requesting a capability described by [`DcMstring`];
    /// write the response via [`DcWasmSession::provide_input`] and call `step()` again to resume.
    RequestCapability(DcMstring),
}

/// Execution backend selection for instantiating a [`DcWasmSession`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DcWasmExecutionBackend {
    /// Automatically dispatch to a registered native safe-Rust substitute when
    /// `(WASM_RESOURCE_ACCOUNTING_VERSION, sha256(wasm))` matches, falling back
    /// cleanly to instrumented `tinywasm` otherwise.
    #[default]
    Auto,
    /// Force instrumented WebAssembly execution on `tinywasm`, bypassing native
    /// substitutes.
    ForceTinyWasm,
}

static FORCE_TINYWASM_BACKEND_DEPTH: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

struct ForceTinyWasmBackendGuard;

impl Drop for ForceTinyWasmBackendGuard {
    fn drop(&mut self) {
        FORCE_TINYWASM_BACKEND_DEPTH
            .fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
    }
}

/// Resolves `requested` against any active [`with_force_tinywasm_backend_for_test`]
/// process-wide override.
#[inline]
#[must_use]
pub fn effective_wasm_execution_backend(
    requested: DcWasmExecutionBackend,
) -> DcWasmExecutionBackend {
    if FORCE_TINYWASM_BACKEND_DEPTH.load(std::sync::atomic::Ordering::SeqCst)
        != 0
    {
        DcWasmExecutionBackend::ForceTinyWasm
    } else {
        requested
    }
}

/// Runs `run` with process-wide enforcement (across all threads and nested
/// compiler, bundler, capability, runtime, and renderer sessions) that native
/// WASM substitutes are bypassed in favor of `tinywasm` bytecode execution.
pub fn with_force_tinywasm_backend_for_test<R>(
    run: impl FnOnce() -> R,
) -> R {
    FORCE_TINYWASM_BACKEND_DEPTH
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    let _guard = ForceTinyWasmBackendGuard;
    run()
}

#[derive(Debug, Clone, Copy)]
struct CtbGlobalAddrs {
    quota_rem: u32,
    quota_consumed: u32,
    exhausted: u32,
    interrupted_op: u32,
    required_cost: u32,
    op_ordinal: u32,
    total_mem_pages: u32,
    max_mem_pages: u32,
    phys_max_mem_pages: u32,
    total_table_elems: u32,
    max_table_elems: u32,
    phys_max_table_elems: u32,
    resume_target_op: u32,
}

impl CtbGlobalAddrs {
    fn resolve(instance: &ModuleInstance) -> Result<Self> {
        let lookup = |name: &str| -> Result<u32> {
            match instance.export_addr(name) {
                Some(ExternVal::Global(addr)) => Ok(addr),
                other => bail!(
                    "Instrumented WASM module missing exported global '{name}' (found {other:?})"
                ),
            }
        };
        Ok(Self {
            quota_rem: lookup(CTB_QUOTA_REMAINING_EXPORT)?,
            quota_consumed: lookup(CTB_QUOTA_CONSUMED_EXPORT)?,
            exhausted: lookup(CTB_EXHAUSTED_EXPORT)?,
            interrupted_op: lookup(CTB_INTERRUPTED_OP_EXPORT)?,
            required_cost: lookup(CTB_REQUIRED_COST_EXPORT)?,
            op_ordinal: lookup(CTB_OP_ORDINAL_EXPORT)?,
            total_mem_pages: lookup(CTB_TOTAL_MEM_PAGES_EXPORT)?,
            max_mem_pages: lookup(CTB_MAX_MEM_PAGES_EXPORT)?,
            phys_max_mem_pages: lookup(CTB_PHYS_MAX_MEM_PAGES_EXPORT)?,
            total_table_elems: lookup(CTB_TOTAL_TABLE_ELEMS_EXPORT)?,
            max_table_elems: lookup(CTB_MAX_TABLE_ELEMS_EXPORT)?,
            phys_max_table_elems: lookup(CTB_PHYS_MAX_TABLE_ELEMS_EXPORT)?,
            resume_target_op: lookup(CTB_RESUME_TARGET_OP_EXPORT)?,
        })
    }
}

type Reply<T> = std::sync::mpsc::Sender<T>;

enum WorkerCommand {
    ConfigureLimits {
        limits: DcWasmResourceLimits,
        reply: Reply<()>,
    },
    ExportedGlobalI32 {
        name: String,
        reply: Reply<Option<i32>>,
    },
    ExportedGlobalI64 {
        name: String,
        reply: Reply<Option<i64>>,
    },
    ReadMemory {
        offset: usize,
        len: usize,
        reply: Reply<Result<Vec<u8>>>,
    },
    ReadOutputMailboxHeader {
        reply: Reply<Result<(usize, usize)>>,
    },
    ReadCurrentMemoryPages {
        reply: Reply<Result<usize>>,
    },
    ReadCurrentTableElements {
        reply: Reply<usize>,
    },
    ReadExportedMemoryPages {
        reply: Reply<Result<usize>>,
    },
    ReadQuotaConsumed {
        reply: Reply<u64>,
    },
    WriteInput {
        input_ptr: usize,
        payload: Vec<u8>,
        header: [u8; 32],
        required_mem_bytes: usize,
        total_store_pages: usize,
        other_mem_pages: usize,
        effective_max_pages: usize,
        reply: Reply<Result<()>>,
    },
    StartStep {
        entry_func_name: String,
        in_ptr_i32: i32,
        in_len_i32: i32,
        default_output_ptr: u32,
        quota_rem: u64,
        limits: DcWasmResourceLimits,
    },
    ResumeStep {
        quota_rem: u64,
        limits: DcWasmResourceLimits,
    },
    ResumeCapability {
        response_bytes: Vec<u8>,
        quota_rem: u64,
        limits: DcWasmResourceLimits,
    },
    Shutdown,
}

enum WorkerEvent {
    StepPausedOnQuota {
        consumed: u64,
        remaining: u64,
        interrupted_op: u64,
        required_cost: u64,
    },
    StepPausedOnCapability {
        consumed: u64,
        remaining: u64,
        out_ptr: usize,
        out_len: usize,
    },
    StepFinished {
        call_res: std::result::Result<i32, String>,
        consumed: u64,
        remaining: u64,
        exhausted: i32,
        interrupted_op: u64,
        required_cost: u64,
    },
}

struct WorkerInitSuccess {
    entry_func_name: String,
    base_io_offset: usize,
    remaining_compute_quota: u64,
    total_instructions_executed: u64,
}

struct SessionWorkerHandle {
    cmd_tx: std::sync::mpsc::Sender<WorkerCommand>,
    evt_rx: std::sync::mpsc::Receiver<WorkerEvent>,
}

impl std::fmt::Debug for SessionWorkerHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SessionWorkerHandle")
            .finish_non_exhaustive()
    }
}

impl Drop for SessionWorkerHandle {
    fn drop(&mut self) {
        let _ = self.cmd_tx.send(WorkerCommand::Shutdown);
    }
}

/// Pure-compute WebAssembly execution state machine (`step() -> StatusCode`) backed by
/// either `tinywasm` (with portable bytecode compute-quota instrumentation) or a
/// bit-for-bit equivalent Guix-style compiled safe-Rust substitute.
///
/// Owns a persistent worker thread whose call stack, locals, linear memory, tables,
/// and globals survive across `step()` calls and mid-step compute-quota pauses without
/// re-executing earlier instructions.
#[derive(Debug)]
pub struct DcWasmSession {
    raw_wasm_bytes: Vec<u8>,
    instrumented_bytes: std::sync::OnceLock<Vec<u8>>,
    used_native_substitute: bool,
    execution_backend: DcWasmExecutionBackend,
    worker: std::sync::Mutex<SessionWorkerHandle>,
    entry_func_name: String,
    base_io_offset: usize,
    current_input_ptr: u32,
    current_input_len: u32,
    default_output_ptr: u32,
    most_recent_node_id: Option<u128>,
    resource_limits: DcWasmResourceLimits,
    remaining_compute_quota: u64,
    current_compute_quota_limit: u64,
    cumulative_output_bytes: usize,
    last_step_instructions: u64,
    total_instructions_executed: u64,
    last_interrupted_op_ordinal: Option<u64>,
    last_interrupted_op_required_cost: Option<u64>,
    last_resource_interruption: Option<WasmResourceInterruption>,
    current_input_doc: DcMstring,
    paused_on_compute_quota: bool,
    paused_on_capability: bool,
    pending_capability_response: Option<Vec<u8>>,
    pending_quota_increase_since_pause: u64,
    shared_task_quota: Option<SharedWasmTaskQuota>,
}

fn align_up_8(val: usize) -> Result<usize> {
    let rem = val & 7;
    if rem == 0 {
        Ok(val)
    } else {
        val.checked_add(8usize.saturating_sub(rem))
            .context("Linear memory offset overflow during 8-byte alignment")
    }
}

fn decode_output_bytes_to_dcmstring(out_bytes: &[u8]) -> Result<DcMstring> {
    if out_bytes.len() >= DCMM_HEADER_LEN
        && out_bytes.get(0..5) == Some(DCMM_MAGIC.as_slice())
    {
        return DcMstring::from_slice(out_bytes).map_err(|e| {
            anyhow!("WASM output buffer contains invalid DcMixed document: {e}")
        });
    }
    let mut full =
        Vec::with_capacity(DCMM_HEADER_LEN.saturating_add(out_bytes.len()));
    full.extend_from_slice(&DCMM_MAGIC);
    full.extend_from_slice(&DCMM_UUID);
    full.extend_from_slice(out_bytes);
    match DcMstring::from_bytes(full) {
        Ok(mst) => Ok(mst),
        Err(mixed_err) => {
            if let Ok(dc_str) = DcStr::from_bytes(out_bytes)
                && let Ok(mst) = DcMstring::from_dc_str(dc_str)
            {
                return Ok(mst);
            }
            Err(anyhow!(
                "WASM output buffer contains invalid DcTF payload: {mixed_err}"
            ))
        }
    }
}

fn read_store_global_u64(store: &Store, addr: u32) -> u64 {
    match store.get_global_val(addr) {
        TinyWasmValue::Value64(v) => v,
        TinyWasmValue::Value32(v) => u64::from(v),
        _ => 0,
    }
}

fn read_store_global_i32(store: &Store, addr: u32) -> i32 {
    match store.get_global_val(addr) {
        TinyWasmValue::Value32(v) => i32::from_le_bytes(v.to_le_bytes()),
        TinyWasmValue::Value64(v) => {
            // Reason for fallback: callers reading i32 globals only pass i32-typed global addresses;
            // out-of-range i64 values cannot arise for valid i32 globals and safely saturate to 0.
            i32::try_from(i64::from_le_bytes(v.to_le_bytes())).unwrap_or(0)
        }
        _ => 0,
    }
}

fn write_store_global_u64(store: &mut Store, addr: u32, val: u64) {
    store.set_global_val(addr, TinyWasmValue::Value64(val));
}

fn write_store_global_i32(store: &mut Store, addr: u32, val: i32) {
    store.set_global_val(
        addr,
        TinyWasmValue::Value32(u32::from_le_bytes(val.to_le_bytes())),
    );
}

fn configure_store_limits(
    store: &mut Store,
    addrs: &CtbGlobalAddrs,
    limits: &DcWasmResourceLimits,
) {
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let max_mem = u64::try_from(limits.max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let phys_max_mem =
        u64::try_from(limits.physical_max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let max_tbl = u64::try_from(limits.max_table_elements).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit WASM quota global.
    let phys_max_tbl =
        u64::try_from(limits.physical_max_table_elements).unwrap_or(u64::MAX);
    write_store_global_u64(store, addrs.max_mem_pages, max_mem);
    write_store_global_u64(store, addrs.phys_max_mem_pages, phys_max_mem);
    write_store_global_u64(store, addrs.max_table_elems, max_tbl);
    write_store_global_u64(store, addrs.phys_max_table_elems, phys_max_tbl);
}

fn configure_vm_limits(vm: &mut SubstituteVm, limits: &DcWasmResourceLimits) {
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.max_mem_pages =
        u64::try_from(limits.max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.phys_max_mem_pages =
        u64::try_from(limits.physical_max_memory_pages).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.max_table_elems =
        u64::try_from(limits.max_table_elements).unwrap_or(u64::MAX);
    // Reason for fallback: on hypothetical >64-bit usize platforms, values above u64::MAX
    // saturate to u64::MAX in the 64-bit VM resource ceiling.
    vm.phys_max_table_elems =
        u64::try_from(limits.physical_max_table_elements).unwrap_or(u64::MAX);
}

trait HostLinearMemory {
    fn mem_page_count(&mut self) -> usize;
    fn mem_load(&self, offset: usize, len: usize) -> Result<Vec<u8>>;
    fn mem_store(&mut self, offset: usize, bytes: &[u8]) -> Result<()>;
    fn mem_grow(&mut self, delta: i32) -> Option<i32>;
}

impl HostLinearMemory for MemoryRefMut<'_> {
    fn mem_page_count(&mut self) -> usize {
        self.page_count()
    }

    fn mem_load(&self, offset: usize, len: usize) -> Result<Vec<u8>> {
        self.load(offset, len)
            .map(<[u8]>::to_vec)
            .map_err(|e| anyhow!("WASM memory load failed: {e:?}"))
    }

    fn mem_store(&mut self, offset: usize, bytes: &[u8]) -> Result<()> {
        self.store(offset, bytes.len(), bytes)
            .map_err(|e| anyhow!("WASM memory store failed: {e:?}"))
    }

    fn mem_grow(&mut self, delta: i32) -> Option<i32> {
        self.grow(delta)
    }
}

impl HostLinearMemory for WasmLinearMemory {
    fn mem_page_count(&mut self) -> usize {
        self.page_count()
    }

    fn mem_load(&self, offset: usize, len: usize) -> Result<Vec<u8>> {
        self.load_bytes(offset, len)
            .map(<[u8]>::to_vec)
            .map_err(|e| anyhow!("WASM substitute memory load failed: {e}"))
    }

    fn mem_store(&mut self, offset: usize, bytes: &[u8]) -> Result<()> {
        self.store_bytes(offset, bytes)
            .map_err(|e| anyhow!("WASM substitute memory store failed: {e}"))
    }

    fn mem_grow(&mut self, delta: i32) -> Option<i32> {
        let delta_u32 = u32::try_from(delta).ok()?;
        self.grow_host(delta_u32)
    }
}

fn read_output_mailbox_header_from_mem<M: HostLinearMemory>(
    mem: &M,
) -> Result<(usize, usize)> {
    let hdr = mem.mem_load(8, 8).map_err(|e| {
        anyhow!("Failed to read WASM output mailbox header at 8..16: {e}")
    })?;
    let hdr_arr: [u8; 8] = hdr.try_into().map_err(|_| {
        anyhow!("WASM output mailbox header slice is not 8 bytes")
    })?;
    let out_ptr = usize::try_from(u32::from_le_bytes([
        hdr_arr[0], hdr_arr[1], hdr_arr[2], hdr_arr[3],
    ]))?;
    let out_len = usize::try_from(u32::from_le_bytes([
        hdr_arr[4], hdr_arr[5], hdr_arr[6], hdr_arr[7],
    ]))?;
    Ok((out_ptr, out_len))
}

#[allow(
    clippy::too_many_arguments,
    reason = "Shared mailbox write and growth helper across WASM and substitute engines"
)]
fn write_input_on_memory<M: HostLinearMemory>(
    mem: &mut M,
    input_ptr: usize,
    payload: &[u8],
    header: &[u8; 32],
    required_mem_bytes: usize,
    total_store_pages: usize,
    other_mem_pages: usize,
    effective_max_pages: usize,
) -> Result<usize> {
    let current_pages = mem.mem_page_count();
    let current_bytes = current_pages.saturating_mul(65_536);
    let mut new_total_store_pages = total_store_pages;
    if required_mem_bytes > current_bytes {
        let missing_bytes = required_mem_bytes.saturating_sub(current_bytes);
        // Reason for fallback: 65_536 is a non-zero constant page divisor.
        let extra_pages = missing_bytes
            .saturating_add(65_535)
            .checked_div(65_536)
            .unwrap_or(1);
        let delta = i32::try_from(extra_pages)
            .context("WASM memory page growth exceeds i32")?;
        if mem.mem_grow(delta).is_none() {
            return Err(anyhow::Error::new(
                WasmResourceInterruption::MemoryLimitExceeded {
                    requested_pages: other_mem_pages
                        .saturating_add(current_pages)
                        .saturating_add(extra_pages),
                    max_pages: effective_max_pages,
                },
            ));
        }
        new_total_store_pages = other_mem_pages
            .saturating_add(current_pages.saturating_add(extra_pages));
    }
    if !payload.is_empty() {
        mem.mem_store(input_ptr, payload)?;
    }
    mem.mem_store(0, header)?;
    Ok(new_total_store_pages)
}

fn apply_capability_response_on_memory<M: HostLinearMemory>(
    mem: &mut M,
    base_io_offset: usize,
    response_bytes: &[u8],
    heap_ptr: usize,
    total_store_pages: usize,
    max_allowed_pages: usize,
) -> std::result::Result<(Option<usize>, usize), Option<u64>> {
    let hdr = mem.mem_load(0, 16).map_err(|_| None)?;
    let [
        b0,
        b1,
        b2,
        b3,
        b4,
        b5,
        b6,
        b7,
        b8,
        b9,
        b10,
        b11,
        b12,
        b13,
        b14,
        b15,
    ]: [u8; 16] = hdr.try_into().map_err(|_| None)?;
    let prev_in_ptr = usize::try_from(u32::from_le_bytes([b0, b1, b2, b3]))
        .map_err(|_| None)?;
    let prev_in_len = usize::try_from(u32::from_le_bytes([b4, b5, b6, b7]))
        .map_err(|_| None)?;
    let prev_out_ptr = usize::try_from(u32::from_le_bytes([b8, b9, b10, b11]))
        .map_err(|_| None)?;
    let prev_out_len =
        usize::try_from(u32::from_le_bytes([b12, b13, b14, b15]))
            .map_err(|_| None)?;
    let prev_in_end = prev_in_ptr.saturating_add(prev_in_len);
    let prev_out_end = prev_out_ptr.saturating_add(prev_out_len);
    let resp_ptr = align_up_8(
        base_io_offset
            .max(prev_in_end)
            .max(prev_out_end)
            .max(heap_ptr),
    )
    .map_err(|_| None)?;
    let resp_len = response_bytes.len();
    let required_bytes = resp_ptr.checked_add(resp_len).ok_or(None)?;
    let current_pages = mem.mem_page_count();
    let current_bytes = current_pages.saturating_mul(65_536);
    let other_mem_pages = total_store_pages.saturating_sub(current_pages);
    let mut updated_total = None;
    if required_bytes > current_bytes {
        let missing = required_bytes.saturating_sub(current_bytes);
        // Reason for fallback: 65_536 is a non-zero constant page size divisor.
        let extra_pages = missing
            .saturating_add(65_535)
            .checked_div(65_536)
            .unwrap_or(1);
        let new_total = other_mem_pages
            .saturating_add(current_pages.saturating_add(extra_pages));
        if new_total > max_allowed_pages {
            return Err(Some(u64::try_from(new_total).map_err(|_| None)?));
        }
        let delta = i32::try_from(extra_pages).map_err(|_| None)?;
        if mem.mem_grow(delta).is_none() {
            return Err(Some(u64::try_from(new_total).map_err(|_| None)?));
        }
        updated_total = Some(new_total);
    }
    if !response_bytes.is_empty() {
        mem.mem_store(resp_ptr, response_bytes).map_err(|_| None)?;
    }
    let resp_ptr_u32 = u32::try_from(resp_ptr).map_err(|_| None)?;
    let resp_len_u32 = u32::try_from(resp_len).map_err(|_| None)?;
    let mut next_hdr = [0u8; 16];
    next_hdr[0..4].copy_from_slice(&resp_ptr_u32.to_le_bytes());
    next_hdr[4..8].copy_from_slice(&resp_len_u32.to_le_bytes());
    mem.mem_store(0, &next_hdr).map_err(|_| None)?;
    let aligned_end = align_up_8(required_bytes).map_err(|_| None)?;
    Ok((updated_total, aligned_end))
}

fn reset_output_mailbox_on_mem<M: HostLinearMemory>(
    mem: &mut M,
    default_output_ptr: u32,
) {
    let mut out_reset = [0u8; 8];
    out_reset[0..4].copy_from_slice(&default_output_ptr.to_le_bytes());
    out_reset[4..8].copy_from_slice(&0u32.to_le_bytes());
    if let Ok(out_off) = usize::try_from(DC_WASM_MAILBOX_OUTPUT_PTR) {
        let _ = mem.mem_store(out_off, &out_reset);
    }
}

fn last_nonzero_memory_end_on_slice(slice: &[u8]) -> usize {
    // Reason for fallback: an all-zero initial memory has 0 nonzero bytes written.
    slice
        .iter()
        .rposition(|&b| b != 0)
        .map_or(0, |idx| idx.saturating_add(1))
}

fn map_start_section_error(
    exhausted: i32,
    interrupted_op: u64,
    limit: u64,
    effective_max_mem: usize,
    effective_max_tbl: usize,
    trap_desc: impl std::fmt::Display,
) -> anyhow::Error {
    match exhausted {
        1 => anyhow::Error::new(
            WasmResourceInterruption::ComputeQuotaExhausted { limit },
        ),
        2 => {
            // Reason for fallback: on 32-bit hosts, a 64-bit requested page count
            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
            let requested_pages =
                usize::try_from(interrupted_op).unwrap_or(usize::MAX);
            anyhow::Error::new(WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages,
                max_pages: effective_max_mem,
            })
        }
        3 => {
            // Reason for fallback: on 32-bit hosts, a 64-bit requested element count
            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
            let requested_elements =
                usize::try_from(interrupted_op).unwrap_or(usize::MAX);
            anyhow::Error::new(WasmResourceInterruption::TableLimitExceeded {
                requested_elements,
                max_elements: effective_max_tbl,
            })
        }
        _ => anyhow::Error::new(WasmStartSectionTrap {
            message: format!(
                "Failed to execute WebAssembly start section: {trap_desc}"
            ),
        }),
    }
}

fn tinywasm_handle_query(
    store: &mut Store,
    instance: &ModuleInstance,
    addrs: &CtbGlobalAddrs,
    cmd: WorkerCommand,
) -> Option<WorkerCommand> {
    match cmd {
        WorkerCommand::ConfigureLimits { limits, reply } => {
            configure_store_limits(store, addrs, &limits);
            let _ = reply.send(());
            None
        }
        WorkerCommand::ExportedGlobalI32 { name, reply } => {
            let val = if let Some(ExternVal::Global(addr)) =
                instance.export_addr(&name)
            {
                Some(read_store_global_i32(store, addr))
            } else {
                None
            };
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ExportedGlobalI64 { name, reply } => {
            let val = if let Some(ExternVal::Global(addr)) =
                instance.export_addr(&name)
            {
                let u = read_store_global_u64(store, addr);
                Some(i64::from_le_bytes(u.to_le_bytes()))
            } else {
                None
            };
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ReadMemory { offset, len, reply } => {
            let res = (|| -> Result<Vec<u8>> {
                let mem =
                    instance.exported_memory(store, "memory").map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                mem.load_vec(offset, len).map_err(|e| {
                    anyhow!(
                        "Failed to read WASM memory at {offset}..{}: {e:?}",
                        offset.saturating_add(len)
                    )
                })
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadOutputMailboxHeader { reply } => {
            let res = (|| -> Result<(usize, usize)> {
                let mut mem = instance
                    .exported_memory_mut(store, "memory")
                    .map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                read_output_mailbox_header_from_mem(&mut mem)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let _mem =
                    instance.exported_memory(store, "memory").map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                let total = read_store_global_u64(store, addrs.total_mem_pages);
                Ok(usize::try_from(total)?)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentTableElements { reply } => {
            let total = read_store_global_u64(store, addrs.total_table_elems);
            // Reason for fallback: on 32-bit hosts, a 64-bit table count exceeding usize::MAX
            // saturates to usize::MAX.
            let _ = reply.send(usize::try_from(total).unwrap_or(usize::MAX));
            None
        }
        WorkerCommand::ReadExportedMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let mut mem = instance
                    .exported_memory_mut(store, "memory")
                    .map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                Ok(mem.page_count())
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadQuotaConsumed { reply } => {
            let _ =
                reply.send(read_store_global_u64(store, addrs.quota_consumed));
            None
        }
        WorkerCommand::WriteInput {
            input_ptr,
            payload,
            header,
            required_mem_bytes,
            total_store_pages,
            other_mem_pages,
            effective_max_pages,
            reply,
        } => {
            let res = (|| -> Result<()> {
                let mut mem = instance
                    .exported_memory_mut(store, "memory")
                    .map_err(|e| {
                        anyhow!(
                            "Failed to access WASM exported 'memory': {e:?}"
                        )
                    })?;
                let new_total_store_pages = write_input_on_memory(
                    &mut mem,
                    input_ptr,
                    &payload,
                    &header,
                    required_mem_bytes,
                    total_store_pages,
                    other_mem_pages,
                    effective_max_pages,
                )?;
                drop(mem);
                write_store_global_u64(
                    store,
                    addrs.total_mem_pages,
                    u64::try_from(new_total_store_pages)?,
                );
                Ok(())
            })();
            let _ = reply.send(res);
            None
        }
        other => Some(other),
    }
}

fn read_vm_ctb_global_i32(vm: &SubstituteVm, name: &str) -> Option<i32> {
    if name == CTB_EXHAUSTED_EXPORT {
        Some(vm.exhausted)
    } else {
        None
    }
}

fn read_vm_ctb_global_u64(vm: &SubstituteVm, name: &str) -> Option<u64> {
    match name {
        n if n == CTB_QUOTA_REMAINING_EXPORT => Some(vm.quota_remaining),
        n if n == CTB_QUOTA_CONSUMED_EXPORT => Some(vm.quota_consumed),
        n if n == CTB_INTERRUPTED_OP_EXPORT => Some(vm.interrupted_op),
        n if n == CTB_REQUIRED_COST_EXPORT => Some(vm.required_cost),
        n if n == CTB_OP_ORDINAL_EXPORT => Some(vm.op_ordinal),
        n if n == CTB_TOTAL_MEM_PAGES_EXPORT => Some(vm.total_mem_pages),
        n if n == CTB_MAX_MEM_PAGES_EXPORT => Some(vm.max_mem_pages),
        n if n == CTB_PHYS_MAX_MEM_PAGES_EXPORT => Some(vm.phys_max_mem_pages),
        n if n == CTB_TOTAL_TABLE_ELEMS_EXPORT => Some(vm.total_table_elems),
        n if n == CTB_MAX_TABLE_ELEMS_EXPORT => Some(vm.max_table_elems),
        n if n == CTB_PHYS_MAX_TABLE_ELEMS_EXPORT => {
            Some(vm.phys_max_table_elems)
        }
        n if n == CTB_RESUME_TARGET_OP_EXPORT => Some(vm.resume_target_op),
        _ => None,
    }
}

fn native_vm_handle_query(
    vm: &mut SubstituteVm,
    mem_export_idx: Option<usize>,
    cmd: WorkerCommand,
) -> Option<WorkerCommand> {
    match cmd {
        WorkerCommand::ConfigureLimits { limits, reply } => {
            configure_vm_limits(vm, &limits);
            let _ = reply.send(());
            None
        }
        WorkerCommand::ExportedGlobalI32 { name, reply } => {
            let val = if let Some(v) = read_vm_ctb_global_i32(vm, &name) {
                Some(v)
            } else if name == "__heap_ptr" {
                vm.has_heap_ptr.then_some(vm.heap_ptr)
            } else {
                None
            };
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ExportedGlobalI64 { name, reply } => {
            vm.sync_fast_budget();
            let val = read_vm_ctb_global_u64(vm, &name)
                .map(|u| i64::from_le_bytes(u.to_le_bytes()));
            let _ = reply.send(val);
            None
        }
        WorkerCommand::ReadMemory { offset, len, reply } => {
            let res = (|| -> Result<Vec<u8>> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                mem.load_bytes(offset, len)
                    .map(<[u8]>::to_vec)
                    .map_err(|e| {
                        anyhow!(
                            "Failed to read WASM memory at {offset}..{}: {e}",
                            offset.saturating_add(len)
                        )
                    })
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadOutputMailboxHeader { reply } => {
            let res = (|| -> Result<(usize, usize)> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                read_output_mailbox_header_from_mem(mem)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let _ = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                Ok(usize::try_from(vm.total_mem_pages)?)
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadCurrentTableElements { reply } => {
            // Reason for fallback: on 32-bit hosts, a 64-bit table count exceeding usize::MAX
            // saturates to usize::MAX.
            let _ = reply.send(
                usize::try_from(vm.total_table_elems).unwrap_or(usize::MAX),
            );
            None
        }
        WorkerCommand::ReadExportedMemoryPages { reply } => {
            let res = (|| -> Result<usize> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                Ok(mem.page_count())
            })();
            let _ = reply.send(res);
            None
        }
        WorkerCommand::ReadQuotaConsumed { reply } => {
            vm.sync_fast_budget();
            let _ = reply.send(vm.quota_consumed);
            None
        }
        WorkerCommand::WriteInput {
            input_ptr,
            payload,
            header,
            required_mem_bytes,
            total_store_pages,
            other_mem_pages,
            effective_max_pages,
            reply,
        } => {
            let res = (|| -> Result<()> {
                let mem_idx = mem_export_idx
                    .context("Failed to access WASM exported 'memory'")?;
                let mem = vm
                    .memory_mut(mem_idx)
                    .context("WASM exported memory index out of bounds")?;
                let new_total_store_pages = write_input_on_memory(
                    mem,
                    input_ptr,
                    &payload,
                    &header,
                    required_mem_bytes,
                    total_store_pages,
                    other_mem_pages,
                    effective_max_pages,
                )?;
                vm.total_mem_pages = u64::try_from(new_total_store_pages)?;
                Ok(())
            })();
            let _ = reply.send(res);
            None
        }
        other => Some(other),
    }
}

struct WorkerSubstituteHost<'a> {
    mem_export_idx: Option<usize>,
    base_io_offset: usize,
    allow_suspend: bool,
    shutdown_requested: &'a mut bool,
    cmd_rx: &'a std::sync::mpsc::Receiver<WorkerCommand>,
    evt_tx: &'a std::sync::mpsc::Sender<WorkerEvent>,
}

impl WasmSubstituteHost for WorkerSubstituteHost<'_> {
    fn suspend_on_quota(
        &mut self,
        vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        if !self.allow_suspend || vm.exhausted != 1 {
            return Err(WasmTrap::HostAbort);
        }
        if self
            .evt_tx
            .send(WorkerEvent::StepPausedOnQuota {
                consumed: vm.quota_consumed,
                remaining: vm.quota_remaining,
                interrupted_op: vm.interrupted_op,
                required_cost: vm.required_cost,
            })
            .is_err()
        {
            *self.shutdown_requested = true;
            return Err(WasmTrap::HostAbort);
        }
        loop {
            let Ok(cmd) = self.cmd_rx.recv() else {
                *self.shutdown_requested = true;
                return Err(WasmTrap::HostAbort);
            };
            let Some(ctrl) =
                native_vm_handle_query(vm, self.mem_export_idx, cmd)
            else {
                continue;
            };
            match ctrl {
                WorkerCommand::ResumeStep { quota_rem, limits } => {
                    configure_vm_limits(vm, &limits);
                    vm.quota_remaining = quota_rem;
                    vm.exhausted = 0;
                    vm.interrupted_op = 0;
                    vm.required_cost = 0;
                    vm.resume_target_op = 0;
                    return Ok(());
                }
                WorkerCommand::Shutdown
                | WorkerCommand::StartStep { .. }
                | WorkerCommand::ResumeCapability { .. } => {
                    *self.shutdown_requested = true;
                    return Err(WasmTrap::HostAbort);
                }
                _ => {}
            }
        }
    }

    fn request_capability(
        &mut self,
        vm: &mut SubstituteVm,
    ) -> std::result::Result<(), WasmTrap> {
        vm.sync_fast_budget();
        if !self.allow_suspend {
            return Err(WasmTrap::HostAbort);
        }
        let mem_idx = self.mem_export_idx.ok_or(WasmTrap::HostAbort)?;
        let (out_ptr, out_len) = {
            let mem = vm.memory(mem_idx).ok_or(WasmTrap::HostAbort)?;
            read_output_mailbox_header_from_mem(mem)
                .map_err(|_| WasmTrap::HostAbort)?
        };
        if self
            .evt_tx
            .send(WorkerEvent::StepPausedOnCapability {
                consumed: vm.quota_consumed,
                remaining: vm.quota_remaining,
                out_ptr,
                out_len,
            })
            .is_err()
        {
            *self.shutdown_requested = true;
            return Err(WasmTrap::HostAbort);
        }
        loop {
            let Ok(cmd) = self.cmd_rx.recv() else {
                *self.shutdown_requested = true;
                return Err(WasmTrap::HostAbort);
            };
            let Some(ctrl) =
                native_vm_handle_query(vm, self.mem_export_idx, cmd)
            else {
                continue;
            };
            match ctrl {
                WorkerCommand::ResumeCapability {
                    response_bytes,
                    quota_rem,
                    limits,
                } => {
                    configure_vm_limits(vm, &limits);
                    vm.quota_remaining = quota_rem;
                    vm.exhausted = 0;
                    vm.interrupted_op = 0;
                    vm.required_cost = 0;
                    vm.resume_target_op = 0;
                    let heap_ptr_usize = if vm.has_heap_ptr {
                        usize::try_from(vm.heap_ptr)
                            .map_err(|_| WasmTrap::HostAbort)?
                    } else {
                        0
                    };
                    let total_store_pages = usize::try_from(vm.total_mem_pages)
                        .map_err(|_| WasmTrap::HostAbort)?;
                    let max_allowed_pages = limits
                        .max_memory_pages
                        .min(limits.physical_max_memory_pages);
                    let mem =
                        vm.memory_mut(mem_idx).ok_or(WasmTrap::HostAbort)?;
                    let (new_total_pages_opt, resp_end_aligned) =
                        match apply_capability_response_on_memory(
                            mem,
                            self.base_io_offset,
                            &response_bytes,
                            heap_ptr_usize,
                            total_store_pages,
                            max_allowed_pages,
                        ) {
                            Ok(res) => res,
                            Err(Some(new_total)) => {
                                vm.exhausted = 2;
                                vm.interrupted_op = new_total;
                                return Err(WasmTrap::HostAbort);
                            }
                            Err(None) => return Err(WasmTrap::HostAbort),
                        };
                    if let Some(new_total) = new_total_pages_opt {
                        vm.total_mem_pages = u64::try_from(new_total)
                            .map_err(|_| WasmTrap::HostAbort)?;
                    }
                    if vm.has_heap_ptr {
                        vm.heap_ptr = i32::try_from(resp_end_aligned)
                            .map_err(|_| WasmTrap::HostAbort)?;
                    }
                    vm.rearm_fast_budget();
                    return Ok(());
                }
                WorkerCommand::Shutdown
                | WorkerCommand::StartStep { .. }
                | WorkerCommand::ResumeStep { .. } => {
                    *self.shutdown_requested = true;
                    return Err(WasmTrap::HostAbort);
                }
                _ => {}
            }
        }
    }
}

enum WorkerInitBackend {
    TinyWasm {
        parsed_suspendable: ctb_formats_dcdata::tinywasm::types::TinyWasmModule,
        has_start_func: bool,
        static_data_end: usize,
    },
    NativeSubstitute(WasmSubstituteDescriptor),
}

type SessionWorkerJob = Box<dyn FnOnce() + Send + 'static>;

fn dispatch_pooled_wasm_session_worker(job: SessionWorkerJob) -> Result<()> {
    const MAX_IDLE_WASM_SESSION_WORKERS: usize = 32;
    const SESSION_WORKER_STACK_BYTES: usize =
        if cfg!(target_pointer_width = "32") {
            8 * 1024 * 1024
        } else {
            16 * 1024 * 1024
        };

    static IDLE_WASM_SESSION_WORKERS: std::sync::OnceLock<
        std::sync::Mutex<Vec<std::sync::mpsc::Sender<SessionWorkerJob>>>,
    > = std::sync::OnceLock::new();

    let pool = IDLE_WASM_SESSION_WORKERS
        .get_or_init(|| std::sync::Mutex::new(Vec::new()));
    let mut pending_job = Some(job);
    while let Some(idle_tx) = pool.lock().ok().and_then(|mut g| g.pop()) {
        let Some(next_job) = pending_job.take() else {
            break;
        };
        match idle_tx.send(next_job) {
            Ok(()) => return Ok(()),
            Err(send_err) => {
                pending_job = Some(send_err.0);
            }
        }
    }
    let Some(initial_job) = pending_job else {
        return Ok(());
    };

    let (job_tx, job_rx) = std::sync::mpsc::channel::<SessionWorkerJob>();
    job_tx
        .send(initial_job)
        .map_err(|_| anyhow!("Failed to enqueue initial WASM worker job"))?;
    std::thread::Builder::new()
        .name("ctb-wasm-session".to_owned())
        .stack_size(SESSION_WORKER_STACK_BYTES)
        .spawn(move || {
            while let Ok(task) = job_rx.recv() {
                let _ =
                    std::panic::catch_unwind(std::panic::AssertUnwindSafe(task));
                let returned = IDLE_WASM_SESSION_WORKERS
                    .get_or_init(|| std::sync::Mutex::new(Vec::new()))
                    .lock()
                    .is_ok_and(|mut guard| {
                        if guard.len() < MAX_IDLE_WASM_SESSION_WORKERS {
                            guard.push(job_tx.clone());
                            true
                        } else {
                            false
                        }
                    });
                if !returned {
                    break;
                }
            }
        })
        .map_err(|e| anyhow!("Failed to spawn WASM continuation worker: {e}"))?;
    Ok(())
}

#[allow(
    clippy::too_many_lines,
    reason = "Coordinates unified continuation worker initialization across TinyWasm and NativeSubstitute backends"
)]
fn spawn_session_worker(
    backend_init: WorkerInitBackend,
    resource_limits: DcWasmResourceLimits,
    effective_max_mem: usize,
    effective_max_tbl: usize,
) -> Result<(SessionWorkerHandle, WorkerInitSuccess)> {
    let (cmd_tx, cmd_rx) = std::sync::mpsc::channel::<WorkerCommand>();
    let (evt_tx, evt_rx) = std::sync::mpsc::channel::<WorkerEvent>();
    let (init_tx, init_rx) =
        std::sync::mpsc::channel::<Result<WorkerInitSuccess>>();

    dispatch_pooled_wasm_session_worker(Box::new(move || {
            enum LiveEngine {
                TinyWasm {
                    store: Store,
                    instance: ModuleInstance,
                    addrs: CtbGlobalAddrs,
                    allow_suspend: std::rc::Rc<std::cell::Cell<bool>>,
                    shutdown_requested: std::rc::Rc<std::cell::Cell<bool>>,
                    cmd_rx: std::rc::Rc<std::sync::mpsc::Receiver<WorkerCommand>>,
                    evt_tx: std::rc::Rc<std::sync::mpsc::Sender<WorkerEvent>>,
                },
                NativeSubstitute {
                    inst: Box<dyn WasmSubstituteInstance>,
                    mem_export_idx: Option<usize>,
                    base_io_offset: usize,
                    cmd_rx: std::sync::mpsc::Receiver<WorkerCommand>,
                    evt_tx: std::sync::mpsc::Sender<WorkerEvent>,
                },
            }

            let init_outcome = (|| -> Result<(LiveEngine, WorkerInitSuccess)> {
                match backend_init {
                    WorkerInitBackend::TinyWasm {
                        parsed_suspendable,
                        has_start_func,
                        static_data_end,
                    } => {
                        let allow_suspend =
                            std::rc::Rc::new(std::cell::Cell::new(false));
                        let shutdown_requested =
                            std::rc::Rc::new(std::cell::Cell::new(false));
                        let global_addrs_cell =
                            std::rc::Rc::new(std::cell::Cell::new(None::<CtbGlobalAddrs>));
                        let base_io_offset_cell = std::rc::Rc::new(
                            std::cell::Cell::new(DC_WASM_MIN_IO_BUFFER_OFFSET),
                        );
                        let cmd_rx_rc = std::rc::Rc::new(cmd_rx);
                        let evt_tx_rc = std::rc::Rc::new(evt_tx);

                        let mut imports = Imports::new();
                        let allow_suspend_cb = std::rc::Rc::clone(&allow_suspend);
                        let shutdown_cb = std::rc::Rc::clone(&shutdown_requested);
                        let addrs_cb = std::rc::Rc::clone(&global_addrs_cell);
                        let cmd_rx_cb = std::rc::Rc::clone(&cmd_rx_rc);
                        let evt_tx_cb = std::rc::Rc::clone(&evt_tx_rc);

                        let allow_suspend_cap = std::rc::Rc::clone(&allow_suspend);
                        let shutdown_cap = std::rc::Rc::clone(&shutdown_requested);
                        let addrs_cap = std::rc::Rc::clone(&global_addrs_cell);
                        let base_io_cap = std::rc::Rc::clone(&base_io_offset_cell);
                        let cmd_rx_cap = std::rc::Rc::clone(&cmd_rx_rc);
                        let evt_tx_cap = std::rc::Rc::clone(&evt_tx_rc);

                        imports
                            .define(
                                CTB_HOST_IMPORT_MODULE,
                                CTB_HOST_SUSPEND_IMPORT_NAME,
                                Extern::typed_func(
                                    move |mut ctx: FuncContext<'_>, (): ()| -> std::result::Result<(), ctb_formats_dcdata::tinywasm::Error> {
                                        let Some(addrs) = addrs_cb.get() else {
                                            return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            ));
                                        };
                                        let exhausted = read_store_global_i32(ctx.store(), addrs.exhausted);
                                        if !allow_suspend_cb.get() || exhausted != 1 {
                                            return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            ));
                                        }

                                        let consumed = read_store_global_u64(ctx.store(), addrs.quota_consumed);
                                        let remaining = read_store_global_u64(ctx.store(), addrs.quota_rem);
                                        let interrupted_op =
                                            read_store_global_u64(ctx.store(), addrs.interrupted_op);
                                        let required_cost =
                                            read_store_global_u64(ctx.store(), addrs.required_cost);

                                        if evt_tx_cb
                                            .send(WorkerEvent::StepPausedOnQuota {
                                                consumed,
                                                remaining,
                                                interrupted_op,
                                                required_cost,
                                            })
                                            .is_err()
                                        {
                                            shutdown_cb.set(true);
                                            return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            ));
                                        }

                                        loop {
                                            let Ok(cmd) = cmd_rx_cb.recv() else {
                                                shutdown_cb.set(true);
                                                return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                    ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                                ));
                                            };
                                            let inst = ctx.module();
                                            let Some(ctrl) = tinywasm_handle_query(ctx.store_mut(), &inst, &addrs, cmd) else {
                                                continue;
                                            };
                                            match ctrl {
                                                WorkerCommand::ResumeStep { quota_rem, limits } => {
                                                    configure_store_limits(ctx.store_mut(), &addrs, &limits);
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.quota_rem,
                                                        quota_rem,
                                                    );
                                                    write_store_global_i32(
                                                        ctx.store_mut(),
                                                        addrs.exhausted,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.interrupted_op,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.required_cost,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.resume_target_op,
                                                        0,
                                                    );
                                                    return Ok(());
                                                }
                                                WorkerCommand::Shutdown
                                                | WorkerCommand::StartStep { .. }
                                                | WorkerCommand::ResumeCapability { .. } => {
                                                    shutdown_cb.set(true);
                                                    return Err(ctb_formats_dcdata::tinywasm::Error::Trap(
                                                        ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                                    ));
                                                }
                                                _ => {}
                                            }
                                        }
                                    },
                                ),
                            )
                            .map_err(|e| {
                                anyhow!("Failed to register __ctb_suspend_on_quota host import: {e:?}")
                            })?;

                        imports
                            .define(
                                CTB_HOST_IMPORT_MODULE,
                                CTB_HOST_CAPABILITY_IMPORT_NAME,
                                Extern::typed_func(
                                    move |mut ctx: FuncContext<'_>, (): ()| -> std::result::Result<(), ctb_formats_dcdata::tinywasm::Error> {
                                        let trap = || {
                                            ctb_formats_dcdata::tinywasm::Error::Trap(
                                                ctb_formats_dcdata::tinywasm::Trap::Unreachable,
                                            )
                                        };
                                        let Some(addrs) = addrs_cap.get() else {
                                            return Err(trap());
                                        };
                                        if !allow_suspend_cap.get() {
                                            return Err(trap());
                                        }
                                        let (out_ptr, out_len) = {
                                            let mem = ctx
                                                .exported_memory_mut("memory")
                                                .map_err(|_| trap())?;
                                            read_output_mailbox_header_from_mem(&mem)
                                                .map_err(|_| trap())?
                                        };
                                        let consumed = read_store_global_u64(
                                            ctx.store(),
                                            addrs.quota_consumed,
                                        );
                                        let remaining = read_store_global_u64(
                                            ctx.store(),
                                            addrs.quota_rem,
                                        );
                                        if evt_tx_cap
                                            .send(WorkerEvent::StepPausedOnCapability {
                                                consumed,
                                                remaining,
                                                out_ptr,
                                                out_len,
                                            })
                                            .is_err()
                                        {
                                            shutdown_cap.set(true);
                                            return Err(trap());
                                        }

                                        loop {
                                            let Ok(cmd) = cmd_rx_cap.recv() else {
                                                shutdown_cap.set(true);
                                                return Err(trap());
                                            };
                                            let inst = ctx.module();
                                            let Some(ctrl) = tinywasm_handle_query(ctx.store_mut(), &inst, &addrs, cmd) else {
                                                continue;
                                            };
                                            match ctrl {
                                                WorkerCommand::ResumeCapability {
                                                    response_bytes,
                                                    quota_rem,
                                                    limits,
                                                } => {
                                                    configure_store_limits(
                                                        ctx.store_mut(),
                                                        &addrs,
                                                        &limits,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.quota_rem,
                                                        quota_rem,
                                                    );
                                                    write_store_global_i32(
                                                        ctx.store_mut(),
                                                        addrs.exhausted,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.interrupted_op,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.required_cost,
                                                        0,
                                                    );
                                                    write_store_global_u64(
                                                        ctx.store_mut(),
                                                        addrs.resume_target_op,
                                                        0,
                                                    );
                                                    let inst = ctx.module();
                                                    let heap_global_addr = inst
                                                        .export_addr("__heap_ptr")
                                                        .and_then(|ev| match ev {
                                                            ExternVal::Global(addr) => {
                                                                Some(addr)
                                                            }
                                                            _ => None,
                                                        });
                                                    let heap_ptr = if let Some(addr) =
                                                        heap_global_addr
                                                    {
                                                        usize::try_from(
                                                            read_store_global_i32(
                                                                ctx.store(),
                                                                addr,
                                                            ),
                                                        )
                                                        .map_err(|_| trap())?
                                                    } else {
                                                        0
                                                    };
                                                    let total_store_pages = usize::try_from(
                                                        read_store_global_u64(
                                                            ctx.store(),
                                                            addrs.total_mem_pages,
                                                        ),
                                                    )
                                                    .map_err(|_| trap())?;
                                                    let max_allowed_pages = limits
                                                        .max_memory_pages
                                                        .min(limits.physical_max_memory_pages);

                                                    let cap_outcome = {
                                                        let mut mem = ctx
                                                            .exported_memory_mut("memory")
                                                            .map_err(|_| trap())?;
                                                        apply_capability_response_on_memory(
                                                            &mut mem,
                                                            base_io_cap.get(),
                                                            &response_bytes,
                                                            heap_ptr,
                                                            total_store_pages,
                                                            max_allowed_pages,
                                                        )
                                                    };
                                                    let (new_total_pages_opt, resp_end_aligned) =
                                                        match cap_outcome {
                                                            Ok(res) => res,
                                                            Err(Some(new_total)) => {
                                                                write_store_global_i32(
                                                                    ctx.store_mut(),
                                                                    addrs.exhausted,
                                                                    2,
                                                                );
                                                                write_store_global_u64(
                                                                    ctx.store_mut(),
                                                                    addrs.interrupted_op,
                                                                    new_total,
                                                                );
                                                                return Err(trap());
                                                            }
                                                            Err(None) => return Err(trap()),
                                                        };

                                                    if let Some(new_total) = new_total_pages_opt {
                                                        write_store_global_u64(
                                                            ctx.store_mut(),
                                                            addrs.total_mem_pages,
                                                            u64::try_from(new_total)
                                                                .map_err(|_| trap())?,
                                                        );
                                                    }
                                                    if let Some(addr) = heap_global_addr {
                                                        let end_i32 = i32::try_from(
                                                            resp_end_aligned,
                                                        )
                                                        .map_err(|_| trap())?;
                                                        write_store_global_i32(
                                                            ctx.store_mut(),
                                                            addr,
                                                            end_i32,
                                                        );
                                                    }
                                                    return Ok(());
                                                }
                                                WorkerCommand::Shutdown
                                                | WorkerCommand::StartStep { .. }
                                                | WorkerCommand::ResumeStep { .. } => {
                                                    shutdown_cap.set(true);
                                                    return Err(trap());
                                                }
                                                _ => {}
                                            }
                                        }
                                    },
                                ),
                            )
                            .map_err(|e| {
                                anyhow!(
                                    "Failed to register __ctb_request_capability host import: {e:?}"
                                )
                            })?;

                        let module = Module::from(parsed_suspendable);
                        let mut store = Store::default();
                        let instance =
                            ModuleInstance::instantiate(&mut store, module, Some(imports))
                                .map_err(|e| {
                                    anyhow!(
                                        "Failed to instantiate WebAssembly module in tinywasm: {e:?}"
                                    )
                                })?;
                        let global_addrs = CtbGlobalAddrs::resolve(&instance)?;
                        global_addrs_cell.set(Some(global_addrs));
                        configure_store_limits(&mut store, &global_addrs, &resource_limits);
                        write_store_global_u64(
                            &mut store,
                            global_addrs.quota_rem,
                            resource_limits.max_instructions_per_step,
                        );
                        write_store_global_u64(&mut store, global_addrs.quota_consumed, 0);
                        write_store_global_i32(&mut store, global_addrs.exhausted, 0);
                        write_store_global_u64(&mut store, global_addrs.interrupted_op, 0);
                        write_store_global_u64(&mut store, global_addrs.required_cost, 0);
                        write_store_global_u64(&mut store, global_addrs.op_ordinal, 0);
                        write_store_global_u64(&mut store, global_addrs.resume_target_op, 0);

                        let mut remaining_compute_quota =
                            resource_limits.max_instructions_per_step;
                        let mut total_instructions_executed = 0u64;

                        if has_start_func {
                            let start_fn = instance
                                .exported_func::<(), ()>(&store, CTB_WASM_START_EXPORT)
                                .map_err(|e| {
                                    anyhow!(
                                        "Failed to resolve hoisted WASM start function: {e:?}"
                                    )
                                })?;
                            if let Err(e) = start_fn.call(&mut store, ()) {
                                let exhausted =
                                    read_store_global_i32(&store, global_addrs.exhausted);
                                let interrupted_op =
                                    read_store_global_u64(&store, global_addrs.interrupted_op);
                                return Err(map_start_section_error(
                                    exhausted,
                                    interrupted_op,
                                    resource_limits.max_instructions_per_step,
                                    effective_max_mem,
                                    effective_max_tbl,
                                    format_args!("{e:?}"),
                                ));
                            }
                            let start_consumed =
                                read_store_global_u64(&store, global_addrs.quota_consumed);
                            remaining_compute_quota =
                                read_store_global_u64(&store, global_addrs.quota_rem);
                            total_instructions_executed = start_consumed;
                        }

                        let entry_func_name = if instance.export_addr("step").is_some() {
                            "step".to_owned()
                        } else if instance.export_addr("main").is_some() {
                            "main".to_owned()
                        } else {
                            bail!(
                                "WebAssembly module must export a 'step' or 'main' entry function"
                            );
                        };

                        // Reason for fallback: modules without `__heap_base`/`__data_end` contribute 0.
                        let exported_heap_bound = ["__heap_base", "__data_end"]
                            .into_iter()
                            .filter_map(|name| {
                                if let Some(ExternVal::Global(addr)) =
                                    instance.export_addr(name)
                                {
                                    usize::try_from(read_store_global_i32(&store, addr))
                                        .ok()
                                } else {
                                    None
                                }
                            })
                            .max()
                            .unwrap_or(0);
                        let base_io_offset = {
                            let mut mem = instance
                                .exported_memory_mut(&mut store, "memory")
                                .map_err(|e| {
                                    anyhow!(
                                        "WebAssembly module is missing exported 'memory': {e:?}"
                                    )
                                })?;
                            let total_len = mem.page_count().saturating_mul(65_536);
                            let slice = mem.load(0, total_len).map_err(|e| {
                                anyhow!(
                                    "Failed to inspect initial WASM linear memory: {e:?}"
                                )
                            })?;
                            let last_nonzero_end = last_nonzero_memory_end_on_slice(slice);
                            let reserved_end = static_data_end
                                .max(exported_heap_bound)
                                .max(last_nonzero_end)
                                .max(DC_WASM_MIN_IO_BUFFER_OFFSET);
                            let base_io_offset = align_up_8(reserved_end)?;
                            base_io_offset_cell.set(base_io_offset);
                            base_io_offset
                        };

                        Ok((
                            LiveEngine::TinyWasm {
                                store,
                                instance,
                                addrs: global_addrs,
                                allow_suspend,
                                shutdown_requested,
                                cmd_rx: cmd_rx_rc,
                                evt_tx: evt_tx_rc,
                            },
                            WorkerInitSuccess {
                                entry_func_name,
                                base_io_offset,
                                remaining_compute_quota,
                                total_instructions_executed,
                            },
                        ))
                    }
                    WorkerInitBackend::NativeSubstitute(desc) => {
                        let mut inst = (desc.instantiate)();
                        let meta = inst.meta();
                        let mem_export_idx = inst.exported_memory_index();
                        {
                            let vm = inst.vm_mut();
                            configure_vm_limits(vm, &resource_limits);
                            vm.quota_remaining =
                                resource_limits.max_instructions_per_step;
                            vm.quota_consumed = 0;
                            vm.exhausted = 0;
                            vm.interrupted_op = 0;
                            vm.required_cost = 0;
                            vm.op_ordinal = 0;
                            vm.resume_target_op = 0;
                        }

                        let mut remaining_compute_quota =
                            resource_limits.max_instructions_per_step;
                        let mut total_instructions_executed = 0u64;

                        if meta.has_start_func {
                            let mut start_shutdown = false;
                            let mut start_host = WorkerSubstituteHost {
                                mem_export_idx,
                                base_io_offset: DC_WASM_MIN_IO_BUFFER_OFFSET,
                                allow_suspend: false,
                                shutdown_requested: &mut start_shutdown,
                                cmd_rx: &cmd_rx,
                                evt_tx: &evt_tx,
                            };
                            if let Err(err) = inst.call_start(&mut start_host) {
                                let exhausted = inst.vm().exhausted;
                                let interrupted_op = inst.vm().interrupted_op;
                                return Err(map_start_section_error(
                                    exhausted,
                                    interrupted_op,
                                    resource_limits.max_instructions_per_step,
                                    effective_max_mem,
                                    effective_max_tbl,
                                    format_args!("{err}"),
                                ));
                            }
                            remaining_compute_quota = inst.vm().quota_remaining;
                            total_instructions_executed = inst.vm().quota_consumed;
                        }

                        // Reason for fallback: modules without `__heap_base`/`__data_end` contribute 0.
                        let exported_heap_bound = ["__heap_base", "__data_end"]
                            .into_iter()
                            .filter_map(|name| {
                                inst.exported_global_i32(name)
                                    .and_then(|v| usize::try_from(v).ok())
                            })
                            .max()
                            .unwrap_or(0);
                        let base_io_offset = {
                            let mem_idx = mem_export_idx.context(
                                "WebAssembly module is missing exported 'memory'",
                            )?;
                            let mem = inst
                                .vm()
                                .memory(mem_idx)
                                .context("WASM exported memory index out of bounds")?;
                            let last_nonzero_end =
                                last_nonzero_memory_end_on_slice(mem.as_slice());
                            let reserved_end = meta
                                .static_data_end
                                .max(exported_heap_bound)
                                .max(last_nonzero_end)
                                .max(DC_WASM_MIN_IO_BUFFER_OFFSET);
                            align_up_8(reserved_end)?
                        };

                        Ok((
                            LiveEngine::NativeSubstitute {
                                inst,
                                mem_export_idx,
                                base_io_offset,
                                cmd_rx,
                                evt_tx,
                            },
                            WorkerInitSuccess {
                                entry_func_name: meta.entry_func_name.to_owned(),
                                base_io_offset,
                                remaining_compute_quota,
                                total_instructions_executed,
                            },
                        ))
                    }
                }
            })();

            let mut engine = match init_outcome {
                Ok((eng, info)) => {
                    if init_tx.send(Ok(info)).is_err() {
                        return;
                    }
                    eng
                }
                Err(err) => {
                    let _ = init_tx.send(Err(err));
                    return;
                }
            };

            match &mut engine {
                LiveEngine::TinyWasm {
                    store,
                    instance,
                    addrs,
                    allow_suspend,
                    shutdown_requested,
                    cmd_rx: rx,
                    evt_tx: tx,
                } => {
                    while let Ok(cmd) = rx.recv() {
                        let Some(ctrl) = tinywasm_handle_query(store, instance, addrs, cmd) else {
                            continue;
                        };
                        match ctrl {
                            WorkerCommand::StartStep {
                                entry_func_name,
                                in_ptr_i32,
                                in_len_i32,
                                default_output_ptr,
                                quota_rem,
                                limits,
                            } => {
                                configure_store_limits(store, addrs, &limits);
                                if let Ok(mut mem) =
                                    instance.exported_memory_mut(store, "memory")
                                {
                                    reset_output_mailbox_on_mem(
                                        &mut mem,
                                        default_output_ptr,
                                    );
                                }
                                write_store_global_u64(store, addrs.quota_rem, quota_rem);
                                write_store_global_u64(store, addrs.quota_consumed, 0);
                                write_store_global_i32(store, addrs.exhausted, 0);
                                write_store_global_u64(store, addrs.interrupted_op, 0);
                                write_store_global_u64(store, addrs.required_cost, 0);
                                write_store_global_u64(store, addrs.resume_target_op, 0);

                                allow_suspend.set(true);
                                let call_res = match DcWasmSession::call_entry_once(
                                    store,
                                    instance,
                                    &entry_func_name,
                                    in_ptr_i32,
                                    in_len_i32,
                                ) {
                                    Ok(Ok(code)) => Ok(code),
                                    Ok(Err(trap_err)) => Err(format!("{trap_err:?}")),
                                    Err(sig_err) => Err(format!("{sig_err}")),
                                };
                                allow_suspend.set(false);
                                if shutdown_requested.get() {
                                    break;
                                }

                                let consumed =
                                    read_store_global_u64(store, addrs.quota_consumed);
                                let remaining =
                                    read_store_global_u64(store, addrs.quota_rem);
                                let exhausted =
                                    read_store_global_i32(store, addrs.exhausted);
                                let interrupted_op =
                                    read_store_global_u64(store, addrs.interrupted_op);
                                let required_cost =
                                    read_store_global_u64(store, addrs.required_cost);
                                if tx
                                    .send(WorkerEvent::StepFinished {
                                        call_res,
                                        consumed,
                                        remaining,
                                        exhausted,
                                        interrupted_op,
                                        required_cost,
                                    })
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            WorkerCommand::ResumeStep { .. }
                            | WorkerCommand::ResumeCapability { .. }
                            | WorkerCommand::Shutdown => {
                                break;
                            }
                            _ => {}
                        }
                    }
                }
                LiveEngine::NativeSubstitute {
                    inst,
                    mem_export_idx,
                    base_io_offset,
                    cmd_rx: rx,
                    evt_tx: tx,
                } => {
                    while let Ok(cmd) = rx.recv() {
                        let ctrl_opt = match &cmd {
                            WorkerCommand::ExportedGlobalI32 { name, .. } => {
                                if let Some(v) = inst.exported_global_i32(name) {
                                    if let WorkerCommand::ExportedGlobalI32 {
                                        reply,
                                        ..
                                    } = cmd
                                    {
                                        let _ = reply.send(Some(v));
                                    }
                                    None
                                } else {
                                    native_vm_handle_query(
                                        inst.vm_mut(),
                                        *mem_export_idx,
                                        cmd,
                                    )
                                }
                            }
                            WorkerCommand::ExportedGlobalI64 { name, .. } => {
                                if let Some(v) = inst.exported_global_i64(name) {
                                    if let WorkerCommand::ExportedGlobalI64 {
                                        reply,
                                        ..
                                    } = cmd
                                    {
                                        let _ = reply.send(Some(v));
                                    }
                                    None
                                } else {
                                    native_vm_handle_query(
                                        inst.vm_mut(),
                                        *mem_export_idx,
                                        cmd,
                                    )
                                }
                            }
                            _ => native_vm_handle_query(
                                inst.vm_mut(),
                                *mem_export_idx,
                                cmd,
                            ),
                        };
                        let Some(ctrl) = ctrl_opt else {
                            continue;
                        };
                        match ctrl {
                            WorkerCommand::StartStep {
                                entry_func_name: _,
                                in_ptr_i32,
                                in_len_i32,
                                default_output_ptr,
                                quota_rem,
                                limits,
                            } => {
                                {
                                    let vm = inst.vm_mut();
                                    configure_vm_limits(vm, &limits);
                                    if let Some(mem_idx) = *mem_export_idx
                                        && let Some(mem) = vm.memory_mut(mem_idx)
                                    {
                                        reset_output_mailbox_on_mem(
                                            mem,
                                            default_output_ptr,
                                        );
                                    }
                                    vm.quota_remaining = quota_rem;
                                    vm.quota_consumed = 0;
                                    vm.exhausted = 0;
                                    vm.interrupted_op = 0;
                                    vm.required_cost = 0;
                                    vm.resume_target_op = 0;
                                }

                                let mut shutdown_req = false;
                                let call_res = {
                                    let mut host = WorkerSubstituteHost {
                                        mem_export_idx: *mem_export_idx,
                                        base_io_offset: *base_io_offset,
                                        allow_suspend: true,
                                        shutdown_requested: &mut shutdown_req,
                                        cmd_rx: rx,
                                        evt_tx: tx,
                                    };
                                    inst.call_entry(in_ptr_i32, in_len_i32, &mut host)
                                        .map_err(|trap| format!("{trap:?}"))
                                };
                                if shutdown_req {
                                    break;
                                }

                                let vm = inst.vm();
                                if tx
                                    .send(WorkerEvent::StepFinished {
                                        call_res,
                                        consumed: vm.quota_consumed,
                                        remaining: vm.quota_remaining,
                                        exhausted: vm.exhausted,
                                        interrupted_op: vm.interrupted_op,
                                        required_cost: vm.required_cost,
                                    })
                                    .is_err()
                                {
                                    break;
                                }
                            }
                            WorkerCommand::ResumeStep { .. }
                            | WorkerCommand::ResumeCapability { .. }
                            | WorkerCommand::Shutdown => {
                                break;
                            }
                            _ => {}
                        }
                    }
                }
            }
        }))?;

    let init_info = init_rx.recv().map_err(|_| {
        anyhow!("WASM continuation worker exited during initialization")
    })??;
    Ok((SessionWorkerHandle { cmd_tx, evt_rx }, init_info))
}

impl DcWasmSession {
    fn query_worker<R, F>(&self, build: F) -> Result<R>
    where
        F: FnOnce(Reply<R>) -> WorkerCommand,
    {
        let guard = self
            .worker
            .lock()
            .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
        let (res_tx, res_rx) = std::sync::mpsc::channel::<R>();
        guard.cmd_tx.send(build(res_tx)).map_err(|_| {
            anyhow!("WASM session continuation worker exited unexpectedly")
        })?;
        res_rx.recv().map_err(|_| {
            anyhow!("WASM session continuation worker failed to respond")
        })
    }

    /// Instantiates a pure-compute [`DcWasmSession`] from compiled `.wasm` module bytes,
    /// loading `initial_input` and `most_recent_node_id` (`Dc 641`) into linear memory
    /// using [`DcWasmResourceLimits::default()`].
    ///
    /// # Errors
    /// Returns an error if parsing, instrumenting, or instantiating the module fails,
    /// if the module exports neither `"step"` nor `"main"`, or if writing the initial
    /// input into linear memory fails.
    pub fn from_wasm_bytes(
        wasm_bytes: &[u8],
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
    ) -> Result<Self> {
        Self::from_wasm_bytes_with_limits(
            wasm_bytes,
            initial_input,
            most_recent_node_id,
            DcWasmResourceLimits::default(),
        )
    }

    /// Instantiates a pure-compute [`DcWasmSession`] from compiled `.wasm` module bytes
    /// with explicit [`DcWasmResourceLimits`] using [`DcWasmExecutionBackend::Auto`].
    ///
    /// # Errors
    /// Returns an error if parsing, instrumenting, or instantiating the module fails,
    /// if initial memory exceeds `resource_limits.max_memory_pages`, if the module exports
    /// neither `"step"` nor `"main"`, or if writing the initial input into linear memory fails.
    pub fn from_wasm_bytes_with_limits(
        wasm_bytes: &[u8],
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resource_limits: DcWasmResourceLimits,
    ) -> Result<Self> {
        Self::from_wasm_bytes_with_limits_and_backend(
            wasm_bytes,
            initial_input,
            most_recent_node_id,
            resource_limits,
            DcWasmExecutionBackend::Auto,
        )
    }

    /// Instantiates a pure-compute [`DcWasmSession`] from compiled `.wasm` module bytes
    /// with explicit [`DcWasmResourceLimits`] and [`DcWasmExecutionBackend`].
    ///
    /// # Errors
    /// Returns an error if parsing, instrumenting, or instantiating the module fails,
    /// if initial memory/tables exceed `resource_limits`, if the module exports neither
    /// `"step"` nor `"main"`, or if writing the initial input into linear memory fails.
    pub fn from_wasm_bytes_with_limits_and_backend(
        wasm_bytes: &[u8],
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resource_limits: DcWasmResourceLimits,
        backend: DcWasmExecutionBackend,
    ) -> Result<Self> {
        let effective_max_mem = resource_limits
            .max_memory_pages
            .min(resource_limits.physical_max_memory_pages);
        let effective_max_tbl = resource_limits
            .max_table_elements
            .min(resource_limits.physical_max_table_elements);

        let raw_wasm_bytes = wasm_bytes.to_vec();
        let instrumented_bytes = std::sync::OnceLock::new();
        let backend = effective_wasm_execution_backend(backend);

        let matched_desc = if resource_limits.accounting_version
            == WASM_V2_BYTECODE_ACCOUNTING_VERSION
        {
            None
        } else {
            match backend {
                DcWasmExecutionBackend::Auto => {
                    #[cfg(any(test, feature = "wasm-substitutes"))]
                    ctb_wasm_substitutes::ensure_registered();
                    let wasm_sha256: [u8; 32] =
                        Sha256::digest(wasm_bytes).into();
                    lookup_substitute(
                        WASM_RESOURCE_ACCOUNTING_VERSION,
                        &wasm_sha256,
                    )
                }
                DcWasmExecutionBackend::ForceTinyWasm => None,
            }
        };

        let (used_native_substitute, backend_init) = if let Some(desc) =
            matched_desc
        {
            if desc.meta.initial_memory_pages > effective_max_mem {
                return Err(anyhow::Error::new(
                    WasmResourceInterruption::MemoryLimitExceeded {
                        requested_pages: desc.meta.initial_memory_pages,
                        max_pages: effective_max_mem,
                    },
                ));
            }
            if desc.meta.initial_table_elements > effective_max_tbl {
                return Err(anyhow::Error::new(
                    WasmResourceInterruption::TableLimitExceeded {
                        requested_elements: desc.meta.initial_table_elements,
                        max_elements: effective_max_tbl,
                    },
                ));
            }
            (true, WorkerInitBackend::NativeSubstitute(desc))
        } else {
            let instrumented = instrument_wasm_module_bytes(wasm_bytes)?;
            if instrumented.initial_memory_pages > effective_max_mem {
                return Err(anyhow::Error::new(
                    WasmResourceInterruption::MemoryLimitExceeded {
                        requested_pages: instrumented.initial_memory_pages,
                        max_pages: effective_max_mem,
                    },
                ));
            }
            if instrumented.initial_table_elements > effective_max_tbl {
                return Err(anyhow::Error::new(
                    WasmResourceInterruption::TableLimitExceeded {
                        requested_elements: instrumented.initial_table_elements,
                        max_elements: effective_max_tbl,
                    },
                ));
            }
            let _ = instrumented_bytes.set(instrumented.wasm_bytes);
            (
                false,
                WorkerInitBackend::TinyWasm {
                    parsed_suspendable: instrumented.parsed_suspendable,
                    has_start_func: instrumented.has_start_func,
                    static_data_end: instrumented.static_data_end,
                },
            )
        };

        let (worker, init_info) = spawn_session_worker(
            backend_init,
            resource_limits,
            effective_max_mem,
            effective_max_tbl,
        )?;

        let mut session = Self {
            raw_wasm_bytes,
            instrumented_bytes,
            used_native_substitute,
            execution_backend: backend,
            worker: std::sync::Mutex::new(worker),
            entry_func_name: init_info.entry_func_name,
            base_io_offset: init_info.base_io_offset,
            current_input_ptr: 0,
            current_input_len: 0,
            default_output_ptr: 0,
            most_recent_node_id,
            resource_limits,
            remaining_compute_quota: init_info.remaining_compute_quota,
            current_compute_quota_limit: resource_limits
                .max_instructions_per_step,
            cumulative_output_bytes: 0,
            last_step_instructions: 0,
            total_instructions_executed: init_info.total_instructions_executed,
            last_interrupted_op_ordinal: None,
            last_interrupted_op_required_cost: None,
            last_resource_interruption: None,
            current_input_doc: initial_input.to_owned(),
            paused_on_compute_quota: false,
            paused_on_capability: false,
            pending_capability_response: None,
            pending_quota_increase_since_pause: 0,
            shared_task_quota: None,
        };
        session.provide_input(initial_input)?;
        Ok(session)
    }

    /// Instantiates a [`DcWasmSession`] directly from a pre-resolved native
    /// [`WasmSubstituteDescriptor`], skipping WebAssembly binary compilation and
    /// hashing when the graph revision closure already matches a linked substitute.
    ///
    /// # Errors
    /// Returns an error if initial memory or table counts exceed `resource_limits`,
    /// if the start section traps, or if writing `initial_input` into memory fails.
    pub fn from_substitute_descriptor_with_limits(
        desc: WasmSubstituteDescriptor,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resource_limits: DcWasmResourceLimits,
    ) -> Result<Self> {
        let effective_max_mem = resource_limits
            .max_memory_pages
            .min(resource_limits.physical_max_memory_pages);
        let effective_max_tbl = resource_limits
            .max_table_elements
            .min(resource_limits.physical_max_table_elements);

        if desc.meta.initial_memory_pages > effective_max_mem {
            return Err(anyhow::Error::new(
                WasmResourceInterruption::MemoryLimitExceeded {
                    requested_pages: desc.meta.initial_memory_pages,
                    max_pages: effective_max_mem,
                },
            ));
        }
        if desc.meta.initial_table_elements > effective_max_tbl {
            return Err(anyhow::Error::new(
                WasmResourceInterruption::TableLimitExceeded {
                    requested_elements: desc.meta.initial_table_elements,
                    max_elements: effective_max_tbl,
                },
            ));
        }

        let (worker, init_info) = spawn_session_worker(
            WorkerInitBackend::NativeSubstitute(desc),
            resource_limits,
            effective_max_mem,
            effective_max_tbl,
        )?;

        let mut session = Self {
            raw_wasm_bytes: Vec::new(),
            instrumented_bytes: std::sync::OnceLock::new(),
            used_native_substitute: true,
            execution_backend: DcWasmExecutionBackend::Auto,
            worker: std::sync::Mutex::new(worker),
            entry_func_name: init_info.entry_func_name,
            base_io_offset: init_info.base_io_offset,
            current_input_ptr: 0,
            current_input_len: 0,
            default_output_ptr: 0,
            most_recent_node_id,
            resource_limits,
            remaining_compute_quota: init_info.remaining_compute_quota,
            current_compute_quota_limit: resource_limits
                .max_instructions_per_step,
            cumulative_output_bytes: 0,
            last_step_instructions: 0,
            total_instructions_executed: init_info.total_instructions_executed,
            last_interrupted_op_ordinal: None,
            last_interrupted_op_required_cost: None,
            last_resource_interruption: None,
            current_input_doc: initial_input.to_owned(),
            paused_on_compute_quota: false,
            paused_on_capability: false,
            pending_capability_response: None,
            pending_quota_increase_since_pause: 0,
            shared_task_quota: None,
        };
        session.provide_input(initial_input)?;
        Ok(session)
    }

    /// Assembles a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
    /// or `wasm_routine`) using the default syntax resolver and instantiates a [`DcWasmSession`].
    ///
    /// # Errors
    /// Returns an error if assembling or instantiating the Dc-WASM program fails.
    pub fn from_dc_wasm(
        wasm_doc: &DcMstr,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
    ) -> Result<Self> {
        let resolver = default_syntax_resolver();
        Self::from_dc_wasm_with_resolver(
            wasm_doc,
            initial_input,
            most_recent_node_id,
            resolver.as_ref(),
        )
    }

    /// Assembles a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
    /// or `wasm_routine`) using `resolver` and instantiates a [`DcWasmSession`].
    ///
    /// # Errors
    /// Returns an error if assembling or instantiating the Dc-WASM program fails.
    pub fn from_dc_wasm_with_resolver(
        wasm_doc: &DcMstr,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resolver: &dyn SyntaxRuleResolver,
    ) -> Result<Self> {
        Self::from_dc_wasm_with_limits(
            wasm_doc,
            initial_input,
            most_recent_node_id,
            resolver,
            DcWasmResourceLimits::default(),
        )
    }

    /// Assembles a Dc-WASM document (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
    /// or `wasm_routine`) using `resolver` and instantiates a [`DcWasmSession`] with explicit
    /// [`DcWasmResourceLimits`].
    ///
    /// # Errors
    /// Returns an error if assembling or instantiating the Dc-WASM program fails.
    pub fn from_dc_wasm_with_limits(
        wasm_doc: &DcMstr,
        initial_input: &DcMstr,
        most_recent_node_id: Option<u128>,
        resolver: &dyn SyntaxRuleResolver,
        resource_limits: DcWasmResourceLimits,
    ) -> Result<Self> {
        let wasm_bytes = dcmstring_to_wasm_with_resolver(wasm_doc, resolver)?;
        Self::from_wasm_bytes_with_limits(
            &wasm_bytes,
            initial_input,
            most_recent_node_id,
            resource_limits,
        )
    }

    /// Returns `true` if this session is backed by a registered native substitute.
    #[must_use]
    pub const fn used_native_substitute(&self) -> bool {
        self.used_native_substitute
    }

    /// Returns the uninstrumented `.wasm` bytes used to instantiate this session
    /// (empty when instantiated directly from a pre-resolved substitute descriptor).
    #[must_use]
    pub fn raw_wasm_bytes(&self) -> &[u8] {
        &self.raw_wasm_bytes
    }

    /// Returns the `Dc 641` System-block pin bound to this session's mailbox, if any.
    #[must_use]
    pub const fn most_recent_node_id(&self) -> Option<u128> {
        self.most_recent_node_id
    }

    /// Returns the portable instrumented `.wasm` bytes executed by this session.
    ///
    /// Because compute-quota accounting is embedded in standard WebAssembly bytecode,
    /// running these bytes on any compliant WASM runtime (`tinywasm`, V8/Node `WebAssembly`,
    /// Wasmtime, etc.) produces identical interruption points and state transitions.
    #[must_use]
    pub fn instrumented_wasm_bytes(&self) -> &[u8] {
        self.instrumented_bytes.get_or_init(|| {
            match instrument_wasm_module_bytes(&self.raw_wasm_bytes) {
                Ok(m) => m.wasm_bytes,
                Err(err) => {
                    warn_fmt!(
                        "Lazy WASM quota instrumentation failed after native substitute instantiation: {err:#}"
                    );
                    Vec::new()
                }
            }
        })
    }

    /// Returns the active [`DcWasmResourceLimits`] for this session.
    #[must_use]
    pub const fn resource_limits(&self) -> DcWasmResourceLimits {
        self.resource_limits
    }

    /// Updates the [`DcWasmResourceLimits`] enforced by this session.
    pub fn set_resource_limits(&mut self, limits: DcWasmResourceLimits) {
        let new_rem = limits
            .max_instructions_per_step
            .saturating_sub(self.total_instructions_executed);
        if self.paused_on_compute_quota
            && new_rem > self.remaining_compute_quota
        {
            self.pending_quota_increase_since_pause =
                self.pending_quota_increase_since_pause.saturating_add(
                    new_rem.saturating_sub(self.remaining_compute_quota),
                );
        }
        self.resource_limits = limits;
        self.current_compute_quota_limit = limits.max_instructions_per_step;
        self.remaining_compute_quota = new_rem;
        let _ = self.query_worker(|reply| WorkerCommand::ConfigureLimits {
            limits,
            reply,
        });
    }

    /// Builder-style method returning `self` with updated [`DcWasmResourceLimits`].
    #[must_use]
    pub fn with_resource_limits(
        mut self,
        limits: DcWasmResourceLimits,
    ) -> Self {
        self.set_resource_limits(limits);
        self
    }

    /// Attaches a [`SharedWasmTaskQuota`] so that this session shares its compute and
    /// cumulative output quota with other sessions in the same evaluation task.
    ///
    /// # Errors
    /// Returns an error if the shared quota mutex is poisoned or if `start` already
    /// exceeded the shared task's remaining compute quota.
    pub fn set_shared_task_quota(
        &mut self,
        shared: SharedWasmTaskQuota,
    ) -> Result<()> {
        let start_used = self.total_instructions_executed;
        let interruption_opt = shared.with_lock(|state| {
            if start_used > state.remaining_compute_quota {
                let err = WasmResourceInterruption::ComputeQuotaExhausted {
                    limit: state.current_compute_quota_limit,
                };
                state.last_resource_interruption = Some(err.clone());
                return Some(err);
            }
            state.remaining_compute_quota =
                state.remaining_compute_quota.saturating_sub(start_used);
            state.total_instructions_executed =
                state.total_instructions_executed.saturating_add(start_used);
            self.remaining_compute_quota = state.remaining_compute_quota;
            self.current_compute_quota_limit =
                state.current_compute_quota_limit;
            self.cumulative_output_bytes = state.cumulative_output_bytes;
            self.resource_limits.max_session_output_bytes =
                state.max_session_output_bytes;
            None
        })?;
        if let Some(interruption) = interruption_opt {
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }
        self.shared_task_quota = Some(shared);
        Ok(())
    }

    /// Returns `true` if this session is attached to a [`SharedWasmTaskQuota`].
    #[must_use]
    pub const fn has_shared_task_quota(&self) -> bool {
        self.shared_task_quota.is_some()
    }

    /// Returns a clone of the attached [`SharedWasmTaskQuota`], if any.
    #[must_use]
    pub fn shared_task_quota(&self) -> Option<SharedWasmTaskQuota> {
        self.shared_task_quota.clone()
    }

    /// Builder-style method attaching a [`SharedWasmTaskQuota`].
    ///
    /// # Errors
    /// Returns an error if [`Self::set_shared_task_quota`] fails.
    pub fn with_shared_task_quota(
        mut self,
        shared: SharedWasmTaskQuota,
    ) -> Result<Self> {
        self.set_shared_task_quota(shared)?;
        Ok(self)
    }

    /// Increases the session's compute quota allowance by `additional_units`.
    ///
    /// When called after a [`WasmResourceInterruption::ComputeQuotaExhausted`] pause,
    /// the next [`Self::step`] call resumes the paused computation with the increased
    /// quota without repeating earlier step side effects.
    pub fn increase_compute_quota(&mut self, additional_units: u64) {
        self.remaining_compute_quota = self
            .remaining_compute_quota
            .saturating_add(additional_units);
        self.current_compute_quota_limit = self
            .current_compute_quota_limit
            .saturating_add(additional_units);
        self.resource_limits.max_instructions_per_step =
            self.current_compute_quota_limit;
        if self.paused_on_compute_quota {
            self.pending_quota_increase_since_pause = self
                .pending_quota_increase_since_pause
                .saturating_add(additional_units);
        }
        if let Some(shared) = &self.shared_task_quota {
            let _ = shared.increase_compute_quota(additional_units);
        }
    }

    /// Returns the remaining compute quota units currently available to this session.
    #[must_use]
    pub const fn remaining_compute_quota(&self) -> u64 {
        self.remaining_compute_quota
    }

    /// Returns the active compute quota limit (initial allowance plus any granted increases).
    #[must_use]
    pub const fn current_compute_quota_limit(&self) -> u64 {
        self.current_compute_quota_limit
    }

    /// Returns the 1-based ordinal of the operation that triggered the most recent
    /// [`WasmResourceInterruption::ComputeQuotaExhausted`], if any.
    #[must_use]
    pub const fn last_interrupted_op_ordinal(&self) -> Option<u64> {
        self.last_interrupted_op_ordinal
    }

    /// Returns the compute unit cost required by the operation that triggered the most recent
    /// [`WasmResourceInterruption::ComputeQuotaExhausted`], if any.
    #[must_use]
    pub const fn last_interrupted_op_required_cost(&self) -> Option<u64> {
        self.last_interrupted_op_required_cost
    }

    /// Returns the value of an exported `i32` global by name, if present.
    #[must_use]
    pub fn exported_global_i32(&self, name: &str) -> Option<i32> {
        let name_owned = name.to_owned();
        self.query_worker(|reply| WorkerCommand::ExportedGlobalI32 {
            name: name_owned,
            reply,
        })
        .ok()
        .flatten()
    }

    /// Returns the value of an exported `i64` global by name, if present.
    #[must_use]
    pub fn exported_global_i64(&self, name: &str) -> Option<i64> {
        let name_owned = name.to_owned();
        self.query_worker(|reply| WorkerCommand::ExportedGlobalI64 {
            name: name_owned,
            reply,
        })
        .ok()
        .flatten()
    }

    /// Reads `len` bytes starting at `offset` from exported `"memory"`.
    ///
    /// # Errors
    /// Returns an error if exported `"memory"` is missing or `offset..offset + len` is out of bounds.
    pub fn read_memory(
        &mut self,
        offset: usize,
        len: usize,
    ) -> Result<Vec<u8>> {
        self.query_worker(|reply| WorkerCommand::ReadMemory {
            offset,
            len,
            reply,
        })?
    }

    /// Returns the number of portable compute units consumed during the most recent `step()` call.
    #[must_use]
    pub const fn last_step_instructions(&self) -> u64 {
        self.last_step_instructions
    }

    /// Returns the cumulative number of portable compute units consumed across this session.
    #[must_use]
    pub const fn total_instructions_executed(&self) -> u64 {
        self.total_instructions_executed
    }

    /// Returns the cumulative number of output bytes decoded across all `step()` calls in this session.
    #[must_use]
    pub const fn cumulative_output_bytes(&self) -> usize {
        self.cumulative_output_bytes
    }

    /// Returns the most recent [`WasmResourceInterruption`] raised by this session, if any.
    #[must_use]
    pub const fn last_resource_interruption(
        &self,
    ) -> Option<&WasmResourceInterruption> {
        self.last_resource_interruption.as_ref()
    }

    /// Returns the most recent input document provided to [`Self::provide_input`].
    #[must_use]
    pub fn current_input(&self) -> &DcMstr {
        &self.current_input_doc
    }

    /// Returns the current number of 64 KiB pages allocated across the session store's linear memories.
    ///
    /// # Errors
    /// Returns an error if the exported `"memory"` cannot be accessed.
    pub fn current_memory_pages(&mut self) -> Result<usize> {
        self.query_worker(|reply| WorkerCommand::ReadCurrentMemoryPages {
            reply,
        })?
    }

    /// Returns the total number of table elements currently allocated across the session store.
    #[must_use]
    pub fn current_table_elements(&self) -> usize {
        // Reason for fallback: if the worker channel closed, 0 table elements remain accessible.
        self.query_worker(|reply| WorkerCommand::ReadCurrentTableElements {
            reply,
        })
        .unwrap_or(0)
    }

    /// Returns the execution backend selection configured for this session.
    #[must_use]
    pub const fn execution_backend(&self) -> DcWasmExecutionBackend {
        self.execution_backend
    }

    /// Returns the byte offset (`input_ptr`) where the host places the input payload in linear memory.
    #[must_use]
    pub const fn base_io_offset(&self) -> usize {
        self.base_io_offset
    }

    const fn effective_max_memory_pages(&self) -> usize {
        if self.resource_limits.max_memory_pages
            < self.resource_limits.physical_max_memory_pages
        {
            self.resource_limits.max_memory_pages
        } else {
            self.resource_limits.physical_max_memory_pages
        }
    }

    const fn effective_max_table_elements(&self) -> usize {
        if self.resource_limits.max_table_elements
            < self.resource_limits.physical_max_table_elements
        {
            self.resource_limits.max_table_elements
        } else {
            self.resource_limits.physical_max_table_elements
        }
    }

    /// Writes a new input [`DcMstr`] payload into WASM linear memory and updates the
    /// 32-byte mailbox header at `0..32`.
    ///
    /// Used both for initial document loading and for supplying the response/mock Dc document
    /// before resuming after [`WasmStepOutcome::RequestCapability`].
    ///
    /// # Errors
    /// Returns an error if linear memory cannot grow to accommodate the input and output buffers
    /// within [`DcWasmResourceLimits::max_memory_pages`].
    pub fn provide_input(&mut self, input: &DcMstr) -> Result<()> {
        ensure!(
            !self.paused_on_capability && !self.paused_on_compute_quota,
            "Cannot reset input via provide_input while WASM session is suspended mid-step; use provide_capability_response"
        );
        let raw_bytes = input.as_bytes();
        // Strip the 21-byte `DcMM\0` + UUID file header so `input_ptr` points directly
        // to the DcTF character/encapsulation stream.
        // Reason for fallback: slices shorter than DCMM_HEADER_LEN are already raw payload slices.
        let payload_bytes =
            raw_bytes.get(DCMM_HEADER_LEN..).unwrap_or(raw_bytes);
        let input_ptr = self.base_io_offset;
        let input_len = payload_bytes.len();
        let after_input = input_ptr
            .checked_add(input_len)
            .context("WASM input buffer end offset overflow")?;
        let default_output_ptr = align_up_8(after_input)?;
        let min_output_reserve = input_len.saturating_mul(2).max(4096);
        let required_mem_bytes = default_output_ptr
            .checked_add(min_output_reserve)
            .context("WASM required linear memory size overflow")?;
        // Reason for fallback: 65_536 is a non-zero constant divisor.
        let required_pages = required_mem_bytes
            .saturating_add(65_535)
            .checked_div(65_536)
            .unwrap_or(1);
        let total_store_pages = self.current_memory_pages()?;
        let exported_pages = self.query_worker(|reply| {
            WorkerCommand::ReadExportedMemoryPages { reply }
        })??;
        let other_mem_pages = total_store_pages.saturating_sub(exported_pages);
        let required_total_pages =
            other_mem_pages.saturating_add(required_pages.max(exported_pages));
        let effective_max_pages = self.effective_max_memory_pages();
        if required_total_pages > effective_max_pages {
            let interruption = WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: required_total_pages,
                max_pages: effective_max_pages,
            };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }

        let input_ptr_u32 = u32::try_from(input_ptr)
            .context("WASM input_ptr exceeds u32 address space")?;
        let input_len_u32 = u32::try_from(input_len)
            .context("WASM input_len exceeds u32 address space")?;
        let output_ptr_u32 = u32::try_from(default_output_ptr)
            .context("WASM default_output_ptr exceeds u32 address space")?;
        let payload_vec = payload_bytes.to_vec();
        // Reason for fallback: when no Dc 641 watermark is bound, the mailbox slot is 0.
        let watermark = self.most_recent_node_id.unwrap_or(0);

        let mut header = [0u8; 32];
        header[0..4].copy_from_slice(&input_ptr_u32.to_le_bytes());
        header[4..8].copy_from_slice(&input_len_u32.to_le_bytes());
        header[8..12].copy_from_slice(&output_ptr_u32.to_le_bytes());
        header[12..16].copy_from_slice(&0u32.to_le_bytes());
        header[16..32].copy_from_slice(&watermark.to_le_bytes());

        let write_res =
            self.query_worker(|reply| WorkerCommand::WriteInput {
                input_ptr,
                payload: payload_vec,
                header,
                required_mem_bytes,
                total_store_pages,
                other_mem_pages,
                effective_max_pages,
                reply,
            })?;
        if let Err(err) = write_res {
            if let Some(interruption) =
                err.downcast_ref::<WasmResourceInterruption>()
            {
                self.last_resource_interruption = Some(interruption.clone());
            }
            return Err(err);
        }

        self.current_input_ptr = input_ptr_u32;
        self.current_input_len = input_len_u32;
        self.default_output_ptr = output_ptr_u32;
        self.current_input_doc = input.to_owned();
        Ok(())
    }

    /// Validates and writes a capability response [`DcMstr`] into WASM linear memory,
    /// enforcing [`DcWasmResourceLimits::max_capability_payload_bytes`] **before**
    /// writing the response into the guest mailbox.
    ///
    /// # Errors
    /// Returns [`WasmResourceInterruption::CapabilityPayloadTooLarge`] if the capability
    /// response payload exceeds `max_capability_payload_bytes`, or an error if writing
    /// the payload into linear memory fails.
    pub fn provide_capability_response(
        &mut self,
        response: &DcMstr,
    ) -> Result<()> {
        let raw_bytes = response.as_bytes();
        // Reason for fallback: slices shorter than DCMM_HEADER_LEN are already raw payload slices.
        let payload_bytes =
            raw_bytes.get(DCMM_HEADER_LEN..).unwrap_or(raw_bytes);
        if payload_bytes.len()
            > self.resource_limits.max_capability_payload_bytes
        {
            let interruption =
                WasmResourceInterruption::CapabilityPayloadTooLarge {
                    payload_bytes: payload_bytes.len(),
                    max_capability_payload_bytes: self
                        .resource_limits
                        .max_capability_payload_bytes,
                };
            self.last_resource_interruption = Some(interruption.clone());
            if let Some(shared) = &self.shared_task_quota {
                let _ = shared.with_lock(|state| {
                    state.last_resource_interruption =
                        Some(interruption.clone());
                });
            }
            return Err(anyhow::Error::new(interruption));
        }
        if self.paused_on_capability {
            self.pending_capability_response = Some(payload_bytes.to_vec());
            return Ok(());
        }
        self.provide_input(response)
    }

    fn record_step_compute_usage(
        &mut self,
        consumed_before_call: u64,
        consumed: u64,
        remaining: u64,
    ) -> Result<()> {
        let delta_consumed = consumed.saturating_sub(consumed_before_call);
        self.last_step_instructions = consumed;
        self.remaining_compute_quota = remaining;
        self.total_instructions_executed = self
            .total_instructions_executed
            .saturating_add(delta_consumed);
        if let Some(shared) = &self.shared_task_quota {
            shared.with_lock(|state| {
                state.remaining_compute_quota = remaining;
                state.total_instructions_executed = state
                    .total_instructions_executed
                    .saturating_add(delta_consumed);
            })?;
        }
        Ok(())
    }

    fn read_and_decode_capability_request(
        &mut self,
        out_ptr: usize,
        out_len: usize,
    ) -> Result<DcMstring> {
        if out_len > self.resource_limits.max_capability_payload_bytes {
            let interruption =
                WasmResourceInterruption::CapabilityPayloadTooLarge {
                    payload_bytes: out_len,
                    max_capability_payload_bytes: self
                        .resource_limits
                        .max_capability_payload_bytes,
                };
            self.last_resource_interruption = Some(interruption.clone());
            if let Some(shared) = &self.shared_task_quota {
                let _ = shared.with_lock(|state| {
                    state.last_resource_interruption =
                        Some(interruption.clone());
                });
            }
            return Err(anyhow::Error::new(interruption));
        }
        let out_bytes = self.read_memory(out_ptr, out_len).map_err(|e| {
            anyhow!(
                "WASM capability request slice ({out_ptr}..{}) is out of linear memory bounds: {e}",
                out_ptr.saturating_add(out_len)
            )
        })?;
        decode_output_bytes_to_dcmstring(&out_bytes)
    }

    fn call_entry_once(
        store: &mut Store,
        instance: &ModuleInstance,
        entry_func_name: &str,
        in_ptr_i32: i32,
        in_len_i32: i32,
    ) -> Result<std::result::Result<i32, ctb_formats_dcdata::tinywasm::Error>>
    {
        if let Ok(func) =
            instance.exported_func::<(), i32>(store, entry_func_name)
        {
            Ok(func.call(store, ()))
        } else if let Ok(func) =
            instance.exported_func::<(i32, i32), i32>(store, entry_func_name)
        {
            Ok(func.call(store, (in_ptr_i32, in_len_i32)))
        } else if let Ok(func) =
            instance.exported_func::<(), ()>(store, entry_func_name)
        {
            Ok(func.call(store, ()).map(|()| WASM_STEP_STATUS_COMPLETE))
        } else if let Ok(func) =
            instance.exported_func::<(i32, i32), ()>(store, entry_func_name)
        {
            Ok(func
                .call(store, (in_ptr_i32, in_len_i32))
                .map(|()| WASM_STEP_STATUS_COMPLETE))
        } else {
            bail!(
                "Exported WASM entry function '{entry_func_name}' must have signature () -> i32, (i32, i32) -> i32, () -> (), or (i32, i32) -> ()"
            )
        }
    }

    /// Executes one pure-compute quantum by calling the module's exported `"step"` (or `"main"`)
    /// function (or resuming its live suspended continuation after a compute-quota increase)
    /// and decoding the output [`DcMstring`] from linear memory according to the returned
    /// [`WasmStepStatus`].
    ///
    /// # Errors
    /// Returns an error if the WASM function traps, exhausts its portable compute quota,
    /// returns an invalid status code, exceeds single-step or cumulative output byte budgets, or
    /// writes an out-of-bounds or malformed Dc output slice.
    #[allow(
        clippy::too_many_lines,
        reason = "Coordinates resumable compute quota, mailbox I/O, and shared task budgets"
    )]
    pub fn step(&mut self) -> Result<WasmStepOutcome> {
        self.last_resource_interruption = None;

        if let Some(shared) = &self.shared_task_quota {
            let _ = shared.apply_staged_boundary_limits()?;
            let snap = shared.snapshot()?;
            if self.paused_on_compute_quota
                && snap.remaining_compute_quota > self.remaining_compute_quota
            {
                self.pending_quota_increase_since_pause =
                    self.pending_quota_increase_since_pause.saturating_add(
                        snap.remaining_compute_quota
                            .saturating_sub(self.remaining_compute_quota),
                    );
            }
            self.resource_limits = snap.active_limits;
            self.remaining_compute_quota = snap.remaining_compute_quota;
            self.current_compute_quota_limit = snap.current_compute_quota_limit;
            self.cumulative_output_bytes = snap.cumulative_output_bytes;
            self.resource_limits.max_session_output_bytes =
                snap.max_session_output_bytes;
        }

        if self.paused_on_compute_quota
            && self.pending_quota_increase_since_pause == 0
        {
            let interruption =
                WasmResourceInterruption::ComputeQuotaExhausted {
                    limit: self.current_compute_quota_limit,
                };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }

        let current_pages = self.current_memory_pages()?;
        let effective_max_pages = self.effective_max_memory_pages();
        if current_pages > effective_max_pages {
            let interruption = WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: current_pages,
                max_pages: effective_max_pages,
            };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }
        let current_table_elems = self.current_table_elements();
        let effective_max_elems = self.effective_max_table_elements();
        if current_table_elems > effective_max_elems {
            let interruption = WasmResourceInterruption::TableLimitExceeded {
                requested_elements: current_table_elems,
                max_elements: effective_max_elems,
            };
            self.last_resource_interruption = Some(interruption.clone());
            return Err(anyhow::Error::new(interruption));
        }

        let (consumed_before_call, evt) = if self.paused_on_capability {
            let response_bytes = self
                .pending_capability_response
                .take()
                .context("WASM session paused on capability request without a response; call provide_capability_response first")?;
            let prev_consumed = self.query_worker(|reply| {
                WorkerCommand::ReadQuotaConsumed { reply }
            })?;
            let guard = self
                .worker
                .lock()
                .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
            guard
                .cmd_tx
                .send(WorkerCommand::ResumeCapability {
                    response_bytes,
                    quota_rem: self.remaining_compute_quota,
                    limits: self.resource_limits,
                })
                .map_err(|_| {
                    anyhow!(
                        "WASM session continuation worker exited unexpectedly"
                    )
                })?;
            let evt = guard.evt_rx.recv().map_err(|_| {
                anyhow!("WASM session continuation worker failed to respond")
            })?;
            drop(guard);
            (prev_consumed, evt)
        } else if self.paused_on_compute_quota {
            let prev_consumed = self.query_worker(|reply| {
                WorkerCommand::ReadQuotaConsumed { reply }
            })?;
            self.pending_quota_increase_since_pause = 0;
            let guard = self
                .worker
                .lock()
                .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
            guard
                .cmd_tx
                .send(WorkerCommand::ResumeStep {
                    quota_rem: self.remaining_compute_quota,
                    limits: self.resource_limits,
                })
                .map_err(|_| {
                    anyhow!(
                        "WASM session continuation worker exited unexpectedly"
                    )
                })?;
            let evt = guard.evt_rx.recv().map_err(|_| {
                anyhow!("WASM session continuation worker failed to respond")
            })?;
            drop(guard);
            (prev_consumed, evt)
        } else {
            let in_ptr_i32 =
                i32::from_le_bytes(self.current_input_ptr.to_le_bytes());
            let in_len_i32 =
                i32::from_le_bytes(self.current_input_len.to_le_bytes());
            let guard = self
                .worker
                .lock()
                .map_err(|_| anyhow!("WASM session worker mutex poisoned"))?;
            guard
                .cmd_tx
                .send(WorkerCommand::StartStep {
                    entry_func_name: self.entry_func_name.clone(),
                    in_ptr_i32,
                    in_len_i32,
                    default_output_ptr: self.default_output_ptr,
                    quota_rem: self.remaining_compute_quota,
                    limits: self.resource_limits,
                })
                .map_err(|_| {
                    anyhow!(
                        "WASM session continuation worker exited unexpectedly"
                    )
                })?;
            let evt = guard.evt_rx.recv().map_err(|_| {
                anyhow!("WASM session continuation worker failed to respond")
            })?;
            drop(guard);
            (0u64, evt)
        };

        let raw_status = match evt {
            WorkerEvent::StepPausedOnCapability {
                consumed,
                remaining,
                out_ptr,
                out_len,
            } => {
                self.record_step_compute_usage(
                    consumed_before_call,
                    consumed,
                    remaining,
                )?;
                self.paused_on_compute_quota = false;
                self.paused_on_capability = true;
                self.pending_capability_response = None;
                let req_doc =
                    self.read_and_decode_capability_request(out_ptr, out_len)?;
                return Ok(WasmStepOutcome::RequestCapability(req_doc));
            }
            WorkerEvent::StepPausedOnQuota {
                consumed,
                remaining,
                interrupted_op,
                required_cost,
            } => {
                self.record_step_compute_usage(
                    consumed_before_call,
                    consumed,
                    remaining,
                )?;
                self.paused_on_capability = false;
                self.paused_on_compute_quota = true;
                self.pending_quota_increase_since_pause = 0;
                self.last_interrupted_op_ordinal = Some(interrupted_op);
                self.last_interrupted_op_required_cost = Some(required_cost);
                let interruption =
                    WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: self.current_compute_quota_limit,
                    };
                self.last_resource_interruption = Some(interruption.clone());
                if let Some(shared) = &self.shared_task_quota {
                    let _ = shared.with_lock(|state| {
                        state.last_resource_interruption =
                            Some(interruption.clone());
                    });
                }
                return Err(anyhow::Error::new(interruption));
            }
            WorkerEvent::StepFinished {
                call_res,
                consumed,
                remaining,
                exhausted,
                interrupted_op,
                required_cost,
            } => {
                self.record_step_compute_usage(
                    consumed_before_call,
                    consumed,
                    remaining,
                )?;
                self.paused_on_compute_quota = false;
                self.paused_on_capability = false;
                match call_res {
                    Ok(code) => {
                        self.last_interrupted_op_ordinal = None;
                        self.last_interrupted_op_required_cost = None;
                        code
                    }
                    Err(call_err) => match exhausted {
                        1 => {
                            self.last_interrupted_op_ordinal =
                                Some(interrupted_op);
                            self.last_interrupted_op_required_cost =
                                Some(required_cost);
                            let interruption =
                                WasmResourceInterruption::ComputeQuotaExhausted {
                                    limit: self.current_compute_quota_limit,
                                };
                            self.last_resource_interruption =
                                Some(interruption.clone());
                            if let Some(shared) = &self.shared_task_quota {
                                let _ = shared.with_lock(|state| {
                                    state.last_resource_interruption =
                                        Some(interruption.clone());
                                });
                            }
                            return Err(anyhow::Error::new(interruption));
                        }
                        2 => {
                            // Reason for fallback: on 32-bit hosts, a 64-bit requested page count
                            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
                            let requested_pages =
                                usize::try_from(interrupted_op)
                                    .unwrap_or(usize::MAX);
                            let interruption =
                                WasmResourceInterruption::MemoryLimitExceeded {
                                    requested_pages,
                                    max_pages: effective_max_pages,
                                };
                            self.last_resource_interruption =
                                Some(interruption.clone());
                            if let Some(shared) = &self.shared_task_quota {
                                let _ = shared.with_lock(|state| {
                                    state.last_resource_interruption =
                                        Some(interruption.clone());
                                });
                            }
                            return Err(anyhow::Error::new(interruption));
                        }
                        3 => {
                            // Reason for fallback: on 32-bit hosts, a 64-bit requested element count
                            // exceeding usize::MAX saturates to usize::MAX in the diagnostic report.
                            let requested_elements =
                                usize::try_from(interrupted_op)
                                    .unwrap_or(usize::MAX);
                            let interruption =
                                WasmResourceInterruption::TableLimitExceeded {
                                    requested_elements,
                                    max_elements: effective_max_elems,
                                };
                            self.last_resource_interruption =
                                Some(interruption.clone());
                            if let Some(shared) = &self.shared_task_quota {
                                let _ = shared.with_lock(|state| {
                                    state.last_resource_interruption =
                                        Some(interruption.clone());
                                });
                            }
                            return Err(anyhow::Error::new(interruption));
                        }
                        _ => {
                            bail!(
                                "WASM execution trapped in '{}': {call_err}",
                                self.entry_func_name
                            );
                        }
                    },
                }
            }
        };

        let status = WasmStepStatus::from_i32(raw_status)?;

        let (out_ptr, out_len) = self.query_worker(|reply| {
            WorkerCommand::ReadOutputMailboxHeader { reply }
        })??;

        if status == WasmStepStatus::RequestCapability {
            let req_doc =
                self.read_and_decode_capability_request(out_ptr, out_len)?;
            return Ok(WasmStepOutcome::RequestCapability(req_doc));
        }

        if out_len > self.resource_limits.max_step_output_bytes {
            let interruption =
                WasmResourceInterruption::StepOutputSliceTooLarge {
                    output_bytes: out_len,
                    max_step_output_bytes: self
                        .resource_limits
                        .max_step_output_bytes,
                };
            self.last_resource_interruption = Some(interruption.clone());
            if let Some(shared) = &self.shared_task_quota {
                let _ = shared.with_lock(|state| {
                    state.last_resource_interruption =
                        Some(interruption.clone());
                });
            }
            return Err(anyhow::Error::new(interruption));
        }

        let new_cumulative =
            self.cumulative_output_bytes.saturating_add(out_len);
        if new_cumulative > self.resource_limits.max_session_output_bytes {
            let interruption =
                WasmResourceInterruption::SessionOutputBudgetExceeded {
                    cumulative_output_bytes: new_cumulative,
                    max_session_output_bytes: self
                        .resource_limits
                        .max_session_output_bytes,
                };
            self.last_resource_interruption = Some(interruption.clone());
            if let Some(shared) = &self.shared_task_quota {
                let _ = shared.with_lock(|state| {
                    state.last_resource_interruption =
                        Some(interruption.clone());
                });
            }
            return Err(anyhow::Error::new(interruption));
        }

        let out_bytes = self.read_memory(out_ptr, out_len).map_err(|e| {
            anyhow!(
                "WASM output slice ({out_ptr}..{}) is out of linear memory bounds: {e}",
                out_ptr.saturating_add(out_len)
            )
        })?;

        let out_doc = decode_output_bytes_to_dcmstring(&out_bytes)?;
        self.cumulative_output_bytes = new_cumulative;
        if let Some(shared) = &self.shared_task_quota {
            shared.with_lock(|state| {
                state.cumulative_output_bytes = new_cumulative;
            })?;
        }
        Ok(match status {
            WasmStepStatus::Complete => WasmStepOutcome::Complete(out_doc),
            WasmStepStatus::YieldFrame => WasmStepOutcome::YieldFrame(out_doc),
            WasmStepStatus::RequestCapability => {
                unreachable!("handled immediately above")
            }
        })
    }
}

/// Runs a pure-compute Dc-WASM conversion (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or `wasm_routine`) over `input` using the default syntax resolver.
///
/// Any `2 = RequestCapability` status returned during a pure conversion is immediately denied with
/// an error. If the program emits streaming frames via `1 = YieldFrame`, they are concatenated in
/// order ahead of the final `0 = Complete` document.
///
/// # Errors
/// Returns an error if assembly or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exceeds [`DEFAULT_MAX_PURE_CONVERSION_STEPS`].
pub fn run_dc_wasm_pure_conversion(
    wasm_doc: &DcMstr,
    input: &DcMstr,
) -> Result<DcMstring> {
    let resolver = default_syntax_resolver();
    run_dc_wasm_pure_conversion_with_resolver(
        wasm_doc,
        input,
        resolver.as_ref(),
    )
}

/// Runs a pure-compute Dc-WASM conversion (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or `wasm_routine`) over `input` using the supplied [`SyntaxRuleResolver`].
///
/// # Errors
/// Returns an error if assembly or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exceeds [`DEFAULT_MAX_PURE_CONVERSION_STEPS`].
pub fn run_dc_wasm_pure_conversion_with_resolver(
    wasm_doc: &DcMstr,
    input: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    run_dc_wasm_pure_conversion_with_resolver_and_quota(
        wasm_doc, input, resolver, None,
    )
}

const MAX_MEMOIZED_PURE_WASM_MODULE_BYTES: usize = 8 * 1024 * 1024;
const MAX_MEMOIZED_PURE_INPUT_BYTES: usize = 256 * 1024;
const MAX_MEMOIZED_PURE_OUTPUT_BYTES: usize = 1024 * 1024;
const MAX_MEMOIZED_PURE_CACHE_ENTRIES: usize =
    if cfg!(target_pointer_width = "32") {
        64
    } else {
        512
    };

#[derive(Clone)]
struct CachedPureWasmConversion {
    output_doc_bytes: std::sync::Arc<Vec<u8>>,
    executed_instructions: u64,
    peak_memory_pages: usize,
    peak_table_elements: usize,
    max_step_output_bytes: usize,
    total_output_payload_bytes: usize,
}

static PURE_WASM_CONVERSION_CACHE: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<[u8; 32], CachedPureWasmConversion>,
    >,
> = std::sync::OnceLock::new();

fn hash_pure_wasm_conversion_key(
    wasm_sha256: &[u8; 32],
    most_recent: Option<u128>,
    input_bytes: &[u8],
) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-pure-wasm-conv-v1");
    hasher.update(WASM_RESOURCE_ACCOUNTING_VERSION.to_le_bytes());
    hasher.update(wasm_sha256);
    match most_recent {
        Some(pin) => {
            hasher.update([1u8]);
            hasher.update(pin.to_le_bytes());
        }
        None => hasher.update([0u8]),
    }
    hasher.update(input_bytes);
    hasher.finalize().into()
}

fn try_charge_cached_pure_conversion(
    entry: &CachedPureWasmConversion,
    limits: &DcWasmResourceLimits,
    shared_quota: Option<&SharedWasmTaskQuota>,
) -> Result<Option<DcMstring>> {
    let eff_mem = limits
        .max_memory_pages
        .min(limits.physical_max_memory_pages);
    let eff_tbl = limits
        .max_table_elements
        .min(limits.physical_max_table_elements);
    if eff_mem < entry.peak_memory_pages
        || eff_tbl < entry.peak_table_elements
        || entry.max_step_output_bytes > limits.max_step_output_bytes
    {
        return Ok(None);
    }
    if let Some(shared) = shared_quota {
        let charged = shared.with_lock(|st| {
            let next_out = st
                .cumulative_output_bytes
                .saturating_add(entry.total_output_payload_bytes);
            if st.remaining_compute_quota >= entry.executed_instructions
                && next_out <= st.max_session_output_bytes
            {
                st.remaining_compute_quota = st
                    .remaining_compute_quota
                    .saturating_sub(entry.executed_instructions);
                st.total_instructions_executed = st
                    .total_instructions_executed
                    .saturating_add(entry.executed_instructions);
                st.cumulative_output_bytes = next_out;
                true
            } else {
                false
            }
        })?;
        if !charged {
            return Ok(None);
        }
    } else if limits.max_instructions_per_step < entry.executed_instructions
        || entry.total_output_payload_bytes > limits.max_session_output_bytes
    {
        return Ok(None);
    }
    Ok(Some(DcMstring {
        inner: (*entry.output_doc_bytes).clone(),
    }))
}

fn run_pure_conversion_session_and_maybe_cache(
    mut session: DcWasmSession,
    shared_quota: Option<SharedWasmTaskQuota>,
    cache_key: Option<[u8; 32]>,
) -> Result<DcMstring> {
    if let Some(shared) = shared_quota {
        session.set_shared_task_quota(shared)?;
    }
    let mut accumulated = DcMstring::new();
    let mut max_step_out = 0usize;
    for _ in 0..DEFAULT_MAX_PURE_CONVERSION_STEPS {
        match session.step()? {
            WasmStepOutcome::Complete(doc) => {
                let step_payload_len =
                    doc.as_bytes().len().saturating_sub(DCMM_HEADER_LEN);
                max_step_out = max_step_out.max(step_payload_len);
                let final_doc = if accumulated.is_empty() {
                    doc
                } else {
                    if let Some(tail) = doc.as_bytes().get(DCMM_HEADER_LEN..) {
                        accumulated.inner.extend_from_slice(tail);
                    }
                    accumulated
                };
                if let Some(key) = cache_key
                    && final_doc.as_bytes().len()
                        <= MAX_MEMOIZED_PURE_OUTPUT_BYTES
                    && let Ok(peak_mem) = session.current_memory_pages()
                {
                    let entry = CachedPureWasmConversion {
                        output_doc_bytes: std::sync::Arc::new(
                            final_doc.as_bytes().to_vec(),
                        ),
                        executed_instructions: session
                            .total_instructions_executed(),
                        peak_memory_pages: peak_mem,
                        peak_table_elements: session.current_table_elements(),
                        max_step_output_bytes: max_step_out,
                        total_output_payload_bytes: session
                            .cumulative_output_bytes(),
                    };
                    let map_lock =
                        PURE_WASM_CONVERSION_CACHE.get_or_init(|| {
                            std::sync::Mutex::new(
                                std::collections::HashMap::new(),
                            )
                        });
                    if let Ok(mut guard) = map_lock.lock() {
                        if guard.len() >= MAX_MEMOIZED_PURE_CACHE_ENTRIES {
                            guard.clear();
                        }
                        guard.insert(key, entry);
                    }
                }
                return Ok(final_doc);
            }
            WasmStepOutcome::YieldFrame(frame) => {
                let step_payload_len =
                    frame.as_bytes().len().saturating_sub(DCMM_HEADER_LEN);
                max_step_out = max_step_out.max(step_payload_len);
                if let Some(tail) = frame.as_bytes().get(DCMM_HEADER_LEN..) {
                    accumulated.inner.extend_from_slice(tail);
                }
            }
            WasmStepOutcome::RequestCapability(req) => {
                bail!(
                    "Pure Dc-WASM conversion denied capability request: {req}"
                );
            }
        }
    }
    bail!(
        "Pure Dc-WASM conversion exceeded maximum step limit ({DEFAULT_MAX_PURE_CONVERSION_STEPS})"
    )
}

fn run_substitute_descriptor_pure_conversion_with_quota(
    desc: WasmSubstituteDescriptor,
    input: &DcMstr,
    most_recent: Option<u128>,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let limits = if let Some(ref shared) = shared_quota {
        shared.active_limits()?
    } else {
        DcWasmResourceLimits::default()
    };
    let cache_key = (input.as_bytes().len() <= MAX_MEMOIZED_PURE_INPUT_BYTES)
        .then(|| {
            hash_pure_wasm_conversion_key(
                &desc.meta.wasm_sha256,
                most_recent,
                input.as_bytes(),
            )
        });
    if let Some(ref key) = cache_key {
        let map_lock = PURE_WASM_CONVERSION_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let cached_opt = map_lock.lock().ok().and_then(|g| g.get(key).cloned());
        if let Some(entry) = cached_opt
            && let Some(hit) = try_charge_cached_pure_conversion(
                &entry,
                &limits,
                shared_quota.as_ref(),
            )?
        {
            return Ok(hit);
        }
    }
    let session = DcWasmSession::from_substitute_descriptor_with_limits(
        desc,
        input,
        most_recent,
        limits,
    )?;
    run_pure_conversion_session_and_maybe_cache(
        session,
        shared_quota,
        cache_key,
    )
}

/// Runs a pure-compute WebAssembly conversion from pre-assembled `.wasm` bytes over `input`
/// using an optional [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if instantiation or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exhausts its compute/output quota or step limit.
pub fn run_wasm_bytes_pure_conversion_with_quota(
    wasm_bytes: &[u8],
    input: &DcMstr,
    most_recent: Option<u128>,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let limits = if let Some(ref shared) = shared_quota {
        shared.active_limits()?
    } else {
        DcWasmResourceLimits::default()
    };
    let cache_key = (wasm_bytes.len() <= MAX_MEMOIZED_PURE_WASM_MODULE_BYTES
        && input.as_bytes().len() <= MAX_MEMOIZED_PURE_INPUT_BYTES)
        .then(|| {
            let wasm_sha256: [u8; 32] = Sha256::digest(wasm_bytes).into();
            hash_pure_wasm_conversion_key(
                &wasm_sha256,
                most_recent,
                input.as_bytes(),
            )
        });
    if let Some(ref key) = cache_key {
        let map_lock = PURE_WASM_CONVERSION_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let cached_opt = map_lock.lock().ok().and_then(|g| g.get(key).cloned());
        if let Some(entry) = cached_opt
            && let Some(hit) = try_charge_cached_pure_conversion(
                &entry,
                &limits,
                shared_quota.as_ref(),
            )?
        {
            return Ok(hit);
        }
    }
    let session = DcWasmSession::from_wasm_bytes_with_limits(
        wasm_bytes,
        input,
        most_recent,
        limits,
    )?;
    run_pure_conversion_session_and_maybe_cache(
        session,
        shared_quota,
        cache_key,
    )
}

/// Runs a pure-compute Dc-WASM conversion (`Dc 1927 "Begin WASM program"`..`Dc 1928 "End WASM program"`
/// or `wasm_routine`) over `input` using `resolver` and an optional [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if assembly or execution fails, if the program requests a privileged
/// capability during pure conversion, or if it exhausts its compute/output quota or step limit.
pub fn run_dc_wasm_pure_conversion_with_resolver_and_quota(
    wasm_doc: &DcMstr,
    input: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    let most_recent = resolver
        .seed_graph()
        .and_then(ctb_formats_dcdata::seed_graph::SeedGraphIndex::system_block_most_recent_node_id);
    let wasm_bytes = dcmstring_to_wasm_with_resolver(wasm_doc, resolver)?;
    run_wasm_bytes_pure_conversion_with_quota(
        &wasm_bytes,
        input,
        most_recent,
        shared_quota,
    )
}

fn strip_nested_wasm_program_delimiters<'a>(
    tokens: &'a [ctb_storage_minimal::shorthand::DcShorthand],
    wasm_prog_depth: usize,
    resolver: &dyn SyntaxRuleResolver,
) -> &'a [ctb_storage_minimal::shorthand::DcShorthand] {
    if wasm_prog_depth > 0
        && tokens.len() >= 2
        && let (Some(first), Some(last)) = (tokens.first(), tokens.last())
        && let (Ok(first_gid), Ok(last_gid)) =
            (first.to_global_id(), last.to_global_id())
        && resolver.token_fills_role(first_gid, DcRole::BeginWasmProgram)
        && resolver.token_fills_role(last_gid, DcRole::EndWasmProgram)
        && let Some(inner) = tokens.get(1..tokens.len().saturating_sub(1))
    {
        return inner;
    }
    tokens
}

fn is_non_helper_wasm_stream_token(
    gid: u128,
    resolver: &dyn SyntaxRuleResolver,
) -> bool {
    if resolver.token_fills_role(gid, DcRole::RequestHostCapabilityOp) {
        return false;
    }
    if resolver.token_fills_role(gid, DcRole::DeterministicWasmToken)
        || resolver.matches_script(".WASM", gid)
    {
        return true;
    }
    [
        DcRole::LangSay,
        DcRole::BeginLiteral,
        DcRole::LangAssign,
        DcRole::ReferenceNamedObject,
        DcRole::RoutineInvocation,
        DcRole::LangInvoke,
        DcRole::ReferenceBoundValue,
        DcRole::EnterIdentifierScope,
        DcRole::HasA,
        DcRole::IsEqualTo,
        DcRole::HasValue,
        DcRole::EvaluateValueAsAtom,
        DcRole::DistributeStatementOverEach,
        DcRole::DcDocumentExecutionKernel,
        DcRole::CollectiveToolboxWorkspace,
    ]
    .into_iter()
    .any(|role| resolver.token_fills_role(gid, role))
}

fn expand_graph_wasm_shorthands(
    shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    resolver: &dyn SyntaxRuleResolver,
    out_doc: &mut DcMstring,
) -> Result<()> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    struct WasmExpansionFrame<'a> {
        iter: std::slice::Iter<'a, DcShorthand>,
        node_id: Option<u128>,
        shorthand: Option<DcShorthand>,
    }

    let mut visited_nodes = std::collections::HashSet::new();
    let mut visited_shorthands = std::collections::HashSet::new();
    let mut wasm_prog_depth = 0usize;
    let mut expanded_dc_str =
        DcString::with_capacity(shorthands.len().saturating_mul(4));
    let mut frames = vec![WasmExpansionFrame {
        iter: shorthands.iter(),
        node_id: None,
        shorthand: None,
    }];
    while let Some(frame) = frames.last_mut() {
        let Some(&sh) = frame.iter.next() else {
            if let Some(popped) = frames.pop() {
                if let Some(node_id) = popped.node_id {
                    visited_nodes.remove(&node_id);
                }
                if let Some(short_tok) = popped.shorthand {
                    visited_shorthands.remove(&short_tok);
                }
            }
            continue;
        };
        let gid = sh
            .to_global_id()
            .map_err(|e| anyhow!("Invalid graph WASM shorthand {sh}: {e}"))?;
        if resolver.token_fills_role(gid, DcRole::Escape)
            || resolver.token_fills_role(gid, DcRole::QuoteFollowingDcAsAtom)
        {
            out_doc.push_char(DcChar::from_u128(gid));
            let escaped_sh = frame.iter.next().copied().context(
                "Dangling escape or atom quote in graph WASM definition",
            )?;
            let escaped_gid = escaped_sh.to_global_id().map_err(|e| {
                anyhow!(
                    "Invalid escaped graph WASM shorthand {escaped_sh}: {e}"
                )
            })?;
            out_doc.push_char(DcChar::from_u128(escaped_gid));
            continue;
        }
        if let DcShorthand::Long(node_id) = sh {
            if let Some(block_desc) = ctb_storage_minimal::global_graph_layout::unsupported_graph_block_description(node_id) {
                bail!(
                    "Graph WASM helper or value reference l{node_id} targets unsupported graph block ({block_desc})"
                );
            }
            let Some(sg) = resolver.seed_graph() else {
                bail!(
                    "Graph WASM helper or value reference l{node_id} requires a seed graph snapshot on the active SyntaxRuleResolver"
                );
            };
            if let Some(pin_id) = sg.system_block_most_recent_node_id()
                && node_id > pin_id
            {
                bail!(
                    "Graph WASM helper or value reference l{node_id} exceeds pinned System graph snapshot l{pin_id}"
                );
            }
            let Some(node) = sg.get_active_node(node_id) else {
                if sg.retracted_by(node_id).is_some() {
                    bail!(
                        "Graph WASM helper or value node l{node_id} was retracted in the active System graph snapshot"
                    );
                }
                bail!(
                    "Graph WASM helper or value node l{node_id} is not present or active in the System graph snapshot"
                );
            };
            if let Some(pin_id) = sg.system_block_most_recent_node_id()
                && node.id > pin_id
            {
                bail!(
                    "Graph WASM helper or value reference l{} exceeds pinned System graph snapshot l{pin_id}",
                    node.id
                );
            }
            if sg.get_entity_class(node_id).is_some() {
                if let Some((opt_node_id, helper_tokens)) =
                    sg.resolve_wasm_helper_shorthand(sh)?
                {
                    ensure!(
                        visited_shorthands.insert(sh),
                        "Cycle detected while expanding graph WASM helper shorthand {sh}"
                    );
                    if let Some(nid) = opt_node_id {
                        ensure!(
                            visited_nodes.insert(nid),
                            "Cycle detected while expanding graph WASM helper node l{nid}"
                        );
                    }
                    let child_tokens = strip_nested_wasm_program_delimiters(
                        helper_tokens,
                        wasm_prog_depth,
                        resolver,
                    );
                    frames.push(WasmExpansionFrame {
                        iter: child_tokens.iter(),
                        node_id: opt_node_id,
                        shorthand: Some(sh),
                    });
                    continue;
                }
                bail!(
                    "Graph entity l{node_id} has no active WASM decomposition in the System graph snapshot"
                );
            }
            ensure!(
                visited_nodes.insert(node.id),
                "Cycle detected while expanding graph WASM helper node l{}",
                node.id
            );
            let child_tokens = strip_nested_wasm_program_delimiters(
                &node.tokens,
                wasm_prog_depth,
                resolver,
            );
            frames.push(WasmExpansionFrame {
                iter: child_tokens.iter(),
                node_id: Some(node.id),
                shorthand: None,
            });
            continue;
        }
        if matches!(sh, DcShorthand::Short(_) | DcShorthand::Format(_))
            && !is_non_helper_wasm_stream_token(gid, resolver)
        {
            if let Some(sg) = resolver.seed_graph() {
                if let Some((opt_node_id, helper_tokens)) =
                    sg.resolve_wasm_helper_shorthand(sh)?
                {
                    ensure!(
                        visited_shorthands.insert(sh),
                        "Cycle detected while expanding graph WASM helper shorthand {sh}"
                    );
                    if let Some(nid) = opt_node_id {
                        ensure!(
                            visited_nodes.insert(nid),
                            "Cycle detected while expanding graph WASM helper node l{nid}"
                        );
                    }
                    let child_tokens = strip_nested_wasm_program_delimiters(
                        helper_tokens,
                        wasm_prog_depth,
                        resolver,
                    );
                    frames.push(WasmExpansionFrame {
                        iter: child_tokens.iter(),
                        node_id: opt_node_id,
                        shorthand: Some(sh),
                    });
                    continue;
                }
            } else if let Some(def_tokens) =
                resolver.resolve_wasm_definition_tokens(gid)
            {
                ensure!(
                    visited_shorthands.insert(sh),
                    "Cycle detected while expanding graph WASM helper shorthand {sh}"
                );
                let child_tokens = strip_nested_wasm_program_delimiters(
                    def_tokens,
                    wasm_prog_depth,
                    resolver,
                );
                frames.push(WasmExpansionFrame {
                    iter: child_tokens.iter(),
                    node_id: None,
                    shorthand: Some(sh),
                });
                continue;
            }
        }
        if resolver.token_fills_role(gid, DcRole::BeginWasmProgram)
            || resolver.token_fills_role(gid, DcRole::BeginLiteral)
        {
            wasm_prog_depth = wasm_prog_depth.saturating_add(1);
        } else if resolver.token_fills_role(gid, DcRole::EndWasmProgram)
            || resolver.token_fills_role(gid, DcRole::EndLiteral)
        {
            wasm_prog_depth = wasm_prog_depth.saturating_sub(1);
        }
        expanded_dc_str.push(DcChar::from_u128(gid));
    }
    let parsed_mstr = DcMstring::from_dc_str_with_policy_and_resolver(
        &expanded_dc_str,
        &DcProjectionPolicy::strict(),
        resolver,
    )?;
    if out_doc.is_empty() {
        *out_doc = parsed_mstr;
    } else {
        let mut combined = out_doc.to_dc_string_with_policy_and_resolver(
            &DcProjectionPolicy::strict(),
            resolver,
        )?;
        combined.push_dc_str(&expanded_dc_str);
        *out_doc = DcMstring::from_dc_str_with_policy_and_resolver(
            &combined,
            &DcProjectionPolicy::strict(),
            resolver,
        )?;
    }
    Ok(())
}

/// Expands a slice of [`ctb_storage_minimal::shorthand::DcShorthand`] graph WASM tokens
/// (resolving nested helper shorthands and standalone `Routine` entities) into an executable
/// [`DcMstring`] Dc-WASM document.
///
/// # Errors
/// Returns an error if any helper shorthand or graph reference fails to resolve or forms a cycle.
pub fn expand_graph_wasm_shorthands_to_dcmstring(
    wasm_shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let mut wasm_doc = DcMstring::new();
    expand_graph_wasm_shorthands(wasm_shorthands, resolver, &mut wasm_doc)?;
    Ok(wasm_doc)
}

/// Runs a pure-compute Dc-WASM conversion from a slice of [`ctb_storage_minimal::shorthand::DcShorthand`]
/// tokens (such as a `.WASM` definition stored in the system graph) over `input_tokens`.
///
/// # Errors
/// Returns an error if the shorthand tokens cannot be converted or if the WASM conversion fails.
pub fn run_graph_wasm_tokens_on_dc_slice(
    wasm_shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    input_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    run_graph_wasm_tokens_on_dc_slice_with_quota(
        wasm_shorthands,
        input_tokens,
        resolver,
        None,
    )
}

fn lookup_graph_target_substitute_any_backend(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    target: &ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget,
) -> Result<Option<WasmSubstituteDescriptor>> {
    #[cfg(not(any(test, feature = "wasm-substitutes")))]
    {
        let _ = (sg, target);
        return Ok(None);
    }

    #[cfg(any(test, feature = "wasm-substitutes"))]
    {
        ctb_wasm_substitutes::ensure_registered();

        let kind_tag = target.kind.abi_kind_tag();
        if sg.is_pure_bundled_system_snapshot()
            && let Some(pin_id) = sg.system_block_most_recent_node_id()
            && let Some(hit) =
                ctb_wasm_substitute_rt::lookup_substitute_by_bundled_pin(
                    WASM_RESOURCE_ACCOUNTING_VERSION,
                    target.global_id,
                    kind_tag,
                    pin_id,
                )
        {
            return Ok(Some(hit));
        }

        static TARGET_SUB_CACHE: std::sync::OnceLock<
            std::sync::Mutex<
                std::collections::HashMap<
                    ((u64, u128), u128, u8),
                    Option<WasmSubstituteDescriptor>,
                >,
            >,
        > = std::sync::OnceLock::new();
        let key = (seed_graph_cache_identity(sg), target.global_id, kind_tag);
        let cache = TARGET_SUB_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        if let Ok(guard) = cache.lock()
            && let Some(&cached) = guard.get(&key)
        {
            return Ok(cached);
        }
        let rev_sha256 = sg.compute_substitute_target_revision_sha256(target)?;
        let found = lookup_substitute_by_graph_revision(
            WASM_RESOURCE_ACCOUNTING_VERSION,
            target.global_id,
            &rev_sha256,
        );
        if let Ok(mut guard) = cache.lock() {
            if guard.len() >= 1024 {
                guard.clear();
            }
            guard.insert(key, found);
        }
        Ok(found)
    }
}

fn lookup_cached_graph_target_substitute(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    target: &ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget,
) -> Result<Option<WasmSubstituteDescriptor>> {
    if effective_wasm_execution_backend(DcWasmExecutionBackend::Auto)
        == DcWasmExecutionBackend::ForceTinyWasm
    {
        return Ok(None);
    }
    lookup_graph_target_substitute_any_backend(sg, target)
}

/// Runs a pure-compute Dc-WASM conversion from a slice of [`ctb_storage_minimal::shorthand::DcShorthand`]
/// tokens over `input_tokens` using an optional [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if the shorthand tokens cannot be converted or if the WASM conversion fails.
pub fn run_graph_wasm_tokens_on_dc_slice_with_quota(
    wasm_shorthands: &[ctb_storage_minimal::shorthand::DcShorthand],
    input_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    static GRAPH_WASM_SHORTHANDS_BYTECODE_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<
                (u64, Option<u128>, [u8; 32]),
                std::sync::Arc<Vec<u8>>,
            >,
        >,
    > = std::sync::OnceLock::new();

    let mut input_doc = DcMstring::new();
    for &tok in input_tokens {
        input_doc.push_char(tok);
    }

    if let Some(sg) = resolver.seed_graph() {
        let most_recent = sg.system_block_most_recent_node_id();
        let mut hasher = Sha256::new();
        hasher.update(b"ctb-graph-wasm-sh-v1");
        let mut all_valid = true;
        for sh in wasm_shorthands {
            if let Ok(gid) = sh.to_global_id() {
                hasher.update(gid.to_le_bytes());
            } else {
                all_valid = false;
                break;
            }
        }
        if all_valid {
            let sh_digest: [u8; 32] = hasher.finalize().into();
            let key = (sg.instance_id(), most_recent, sh_digest);
            let cache =
                GRAPH_WASM_SHORTHANDS_BYTECODE_CACHE.get_or_init(|| {
                    std::sync::Mutex::new(std::collections::HashMap::new())
                });
            let cached_bytes =
                cache.lock().ok().and_then(|g| g.get(&key).cloned());
            if let Some(wasm_bytes) = cached_bytes {
                return run_wasm_bytes_pure_conversion_with_quota(
                    &wasm_bytes,
                    &input_doc,
                    most_recent,
                    shared_quota,
                );
            }
            let mut wasm_doc = DcMstring::new();
            expand_graph_wasm_shorthands(
                wasm_shorthands,
                resolver,
                &mut wasm_doc,
            )?;
            let assembled = std::sync::Arc::new(
                dcmstring_to_wasm_with_resolver(&wasm_doc, resolver)?,
            );
            if let Ok(mut guard) = cache.lock() {
                const MAX_GRAPH_WASM_SHORTHANDS_CACHE_ENTRIES: usize =
                    if cfg!(target_pointer_width = "32") {
                        64
                    } else {
                        512
                    };
                if guard.len() >= MAX_GRAPH_WASM_SHORTHANDS_CACHE_ENTRIES {
                    guard.clear();
                }
                guard.insert(key, std::sync::Arc::clone(&assembled));
            }
            return run_wasm_bytes_pure_conversion_with_quota(
                &assembled,
                &input_doc,
                most_recent,
                shared_quota,
            );
        }
    }

    let mut wasm_doc = DcMstring::new();
    expand_graph_wasm_shorthands(wasm_shorthands, resolver, &mut wasm_doc)?;

    run_dc_wasm_pure_conversion_with_resolver_and_quota(
        &wasm_doc,
        &input_doc,
        resolver,
        shared_quota,
    )
}

/// Executes a single [`ctb_formats_dcdata::seed_graph::ActiveConverterStep`] from `sg`
/// (either a Stage 0 `.WASM` converter or a Stage 1 StageL Token-Dc converter compiled
/// via the active StageL-to-WASM converter) on `input_tokens` under `shared_quota`.
///
/// When `shared_quota` is `None` (direct host document transformation outside a supervisor
/// session), a bounded converter-step [`SharedWasmTaskQuota`] is allocated so self-hosted
/// Stage 0 / Stage 1 compiler transforms have sufficient compute, memory, and output budget.
///
/// # Errors
/// Returns an error if dependency bundling, StageL-to-WASM compilation, or WASM execution fails.
pub fn run_active_converter_step_on_dc_slice_with_quota(
    step: &ctb_formats_dcdata::seed_graph::ActiveConverterStep,
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    run_active_converter_step_on_dc_slice_inner(
        step,
        input_tokens,
        sg,
        resolver,
        shared_quota,
        false,
    )
}

fn run_active_converter_step_on_dc_slice_inner(
    step: &ctb_formats_dcdata::seed_graph::ActiveConverterStep,
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    prebundled_stager_input: bool,
) -> Result<DcMstring> {
    use ctb_formats_dcdata::seed_graph::ActiveConverterBody;
    use ctb_storage_minimal::shorthand::DcShorthand;

    const DEFAULT_CONVERTER_MAX_INSTRUCTIONS: u64 = 4_000_000_000;
    const DEFAULT_CONVERTER_MAX_MEMORY_PAGES: usize = 32768;
    const DEFAULT_CONVERTER_MAX_STEP_OUTPUT_BYTES: usize = 128 * 1024 * 1024;
    const DEFAULT_CONVERTER_MAX_SESSION_OUTPUT_BYTES: usize = 256 * 1024 * 1024;

    let caller_has_shared_quota = shared_quota.is_some();
    // Reason for fallback: Direct host document transformations without an enclosing
    // supervisor SharedWasmTaskQuota use a bounded compiler-step quota sufficient to
    // compile and run self-hosted Stage 0 / Stage 1 transformations (`f1680`, `f1681`).
    let shared_quota = Some(shared_quota.unwrap_or_else(|| {
        SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(
                    DEFAULT_CONVERTER_MAX_INSTRUCTIONS,
                )
                .with_max_memory_pages(DEFAULT_CONVERTER_MAX_MEMORY_PAGES)
                .with_max_step_output_bytes(
                    DEFAULT_CONVERTER_MAX_STEP_OUTPUT_BYTES,
                )
                .with_max_session_output_bytes(
                    DEFAULT_CONVERTER_MAX_SESSION_OUTPUT_BYTES,
                ),
        )
    }));

    let wasm_dst_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
    );
    let stagel_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
    );
    let stager_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
    );

    let first_structural_tok = {
        let mut idx = 0usize;
        let mut found = None;
        while let Some(&tok) = input_tokens.get(idx) {
            let is_single = tok
                .fills_role_with(DcRole::BeginSingleLineComment, resolver)
                || tok.fills_role_with(
                    DcRole::BeginSingleLineCommentNewLine,
                    resolver,
                );
            let is_block = tok
                .fills_role_with(DcRole::BeginBlockComment, resolver)
                || tok.fills_role_with(
                    DcRole::BeginBlockCommentNewLine,
                    resolver,
                );
            if !is_single && !is_block {
                found = Some(tok);
                break;
            }
            let close_role = if is_single {
                DcRole::EndSingleLineComment
            } else {
                DcRole::EndBlockComment
            };
            idx = idx.saturating_add(1);
            while let Some(&inner) = input_tokens.get(idx) {
                idx = idx.saturating_add(1);
                if inner.fills_role_with(DcRole::Escape, resolver) {
                    idx = idx.saturating_add(1);
                    continue;
                }
                if inner.fills_role_with(close_role, resolver) {
                    break;
                }
            }
        }
        found
    };

    let bundled_storage: Option<Vec<DcChar>> = if step.dst == wasm_dst_sh
        && first_structural_tok
            .is_some_and(|c| c.fills_role_with(DcRole::BeginModule, resolver))
    {
        Some(bundle_stage1_for_wasm_in_graph(
            input_tokens,
            sg,
            resolver,
        )?)
    } else if !prebundled_stager_input
        && step.src == stager_src_sh
        && first_structural_tok.is_some_and(|c| {
            c.fills_role_with(DcRole::BeginStagerModule, resolver)
                || c.fills_role_with(DcRole::BeginModule, resolver)
        })
    {
        Some(bundle_module_deps_in_graph(
            input_tokens,
            None,
            sg,
            resolver,
        )?)
    } else {
        None
    };
    let converter_input: &[DcChar] = if let Some(ref bundled) = bundled_storage
    {
        bundled.as_slice()
    } else {
        input_tokens
    };

    match &step.body {
        ActiveConverterBody::Wasm(wasm_tokens) => {
            if let Ok(subject_gid) = step.subject.to_global_id() {
                let target =
                    ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
                        subject: step.subject,
                        global_id: subject_gid,
                        defining_node_id: 0,
                        chunk_prefix: String::new(),
                        kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::WasmConverter {
                            src: step.src,
                            dst: step.dst,
                        },
                    };
                if let Ok(Some(desc)) =
                    lookup_cached_graph_target_substitute(sg, &target)
                {
                    let mut input_doc = DcMstring::new();
                    for &tok in converter_input {
                        input_doc.push_char(tok);
                    }
                    return run_substitute_descriptor_pure_conversion_with_quota(
                        desc,
                        &input_doc,
                        sg.system_block_most_recent_node_id(),
                        shared_quota,
                    )
                    .with_context(|| {
                        format!(
                            "WASM converter step {} ({} -> {}) failed",
                            step.subject, step.src, step.dst
                        )
                    });
                }
            }
            run_graph_wasm_tokens_on_dc_slice_with_quota(
                wasm_tokens,
                converter_input,
                resolver,
                shared_quota,
            )
            .with_context(|| {
                format!(
                    "WASM converter step {} ({} -> {}) failed",
                    step.subject, step.src, step.dst
                )
            })
        }
        ActiveConverterBody::StageL(_) => {
            if !caller_has_shared_quota
                && let Ok(subject_gid) = step.subject.to_global_id()
            {
                let target =
                    ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
                        subject: step.subject,
                        global_id: subject_gid,
                        defining_node_id: 0,
                        chunk_prefix: String::new(),
                        kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::StageLConverter {
                            src: step.src,
                            dst: step.dst,
                        },
                    };
                if let Ok(Some(desc)) =
                    lookup_cached_graph_target_substitute(sg, &target)
                {
                    let mut input_doc = DcMstring::new();
                    for &tok in converter_input {
                        input_doc.push_char(tok);
                    }
                    return run_substitute_descriptor_pure_conversion_with_quota(
                        desc,
                        &input_doc,
                        sg.system_block_most_recent_node_id(),
                        shared_quota,
                    )
                    .with_context(|| {
                        format!(
                            "Executing compiled StageL converter {} ({} -> {}) failed",
                            step.subject, step.src, step.dst
                        )
                    });
                }
            }

            #[derive(Clone)]
            struct CachedStageLConverterWasm {
                wasm_bytes: std::sync::Arc<Vec<u8>>,
                compile_instructions: u64,
                compile_output_bytes: usize,
            }

            static STAGEL_CONVERTER_CACHE: std::sync::OnceLock<
                std::sync::Mutex<
                    std::collections::HashMap<
                        [u8; 32],
                        CachedStageLConverterWasm,
                    >,
                >,
            > = std::sync::OnceLock::new();
            static STAGEL_CONVERTER_COMPILE_LOCK: std::sync::OnceLock<
                std::sync::Mutex<()>,
            > = std::sync::OnceLock::new();

            let converter_dc = DcChar::from_u128(step.subject.to_global_id()?);
            let bundled_converter_entry =
                cached_bundle_stagel_converter_entry_for_wasm(
                    converter_dc,
                    sg,
                    resolver,
                )?;
            let Some((_, stagel_to_wasm_tokens)) = sg
                .resolve_active_converter_routine(stagel_src_sh, wasm_dst_sh)?
            else {
                bail!(
                    "Cannot execute StageL converter {}: no active StageL-to-WASM converter ([Dc 302 {stagel_src_sh} {wasm_dst_sh}]) in System graph snapshot",
                    step.subject
                );
            };
            let most_recent = sg.system_block_most_recent_node_id();
            let cache_key = hash_stagel_converter_cache_key(
                stagel_to_wasm_tokens,
                &bundled_converter_entry,
            )?;
            let cache_map = STAGEL_CONVERTER_CACHE.get_or_init(|| {
                std::sync::Mutex::new(std::collections::HashMap::new())
            });
            let try_use_cached = |entry: CachedStageLConverterWasm| -> Result<
                Option<std::sync::Arc<Vec<u8>>>,
            > {
                let Some(ref quota) = shared_quota else {
                    return Ok(Some(entry.wasm_bytes));
                };
                let charged = quota.with_lock(|st| {
                    let next_out = st
                        .cumulative_output_bytes
                        .saturating_add(entry.compile_output_bytes);
                    if st.remaining_compute_quota >= entry.compile_instructions
                        && entry.compile_output_bytes
                            <= st.active_limits.max_step_output_bytes
                        && next_out <= st.max_session_output_bytes
                        && st.active_limits.max_memory_pages >= 256
                        && st.active_limits.physical_max_memory_pages >= 256
                    {
                        st.remaining_compute_quota = st
                            .remaining_compute_quota
                            .saturating_sub(entry.compile_instructions);
                        st.total_instructions_executed = st
                            .total_instructions_executed
                            .saturating_add(entry.compile_instructions);
                        st.cumulative_output_bytes = next_out;
                        true
                    } else {
                        false
                    }
                })?;
                Ok(charged.then_some(entry.wasm_bytes))
            };

            let maybe_cached_entry = cache_map
                .lock()
                .map_err(|_| anyhow!("STAGEL_CONVERTER_CACHE mutex poisoned"))?
                .get(&cache_key)
                .cloned();
            let mut converter_wasm_bytes = match maybe_cached_entry {
                Some(cached) => try_use_cached(cached)?,
                None => None,
            };

            let wasm_bytes = if let Some(bytes) = converter_wasm_bytes {
                bytes
            } else {
                let _compile_guard = STAGEL_CONVERTER_COMPILE_LOCK
                    .get_or_init(|| std::sync::Mutex::new(()))
                    .lock()
                    .map_err(|_| {
                        anyhow!("STAGEL_CONVERTER_COMPILE_LOCK mutex poisoned")
                    })?;
                let recheck_entry = cache_map
                    .lock()
                    .map_err(|_| {
                        anyhow!("STAGEL_CONVERTER_CACHE mutex poisoned")
                    })?
                    .get(&cache_key)
                    .cloned();
                converter_wasm_bytes = match recheck_entry {
                    Some(cached) => try_use_cached(cached)?,
                    None => None,
                };
                if let Some(bytes) = converter_wasm_bytes {
                    bytes
                } else {
                    let before_snap = match shared_quota {
                        Some(ref q) => Some(q.snapshot()?),
                        None => None,
                    };
                    let raw_converter_wasm =
                        run_graph_wasm_tokens_on_dc_slice_with_quota(
                            stagel_to_wasm_tokens,
                            &bundled_converter_entry,
                            resolver,
                            shared_quota.clone(),
                        )
                        .with_context(|| {
                            format!(
                                "StageL-to-WASM compilation of converter {} ({} -> {}) failed",
                                step.subject, step.src, step.dst
                            )
                        })?;
                    let after_snap = match shared_quota {
                        Some(ref q) => Some(q.snapshot()?),
                        None => None,
                    };
                    let raw_wasm_chars: Vec<DcChar> =
                        raw_converter_wasm.to_dc_string()?.chars().collect();
                    let raw_wasm_shorthands: Vec<DcShorthand> = raw_wasm_chars
                        .iter()
                        .map(|c| DcShorthand::from_global_id(c.to_u128()))
                        .collect();
                    let compiled_converter_wasm =
                        expand_graph_wasm_shorthands_to_dcmstring(
                            &raw_wasm_shorthands,
                            resolver,
                        )?;
                    let assembled_bytes =
                        std::sync::Arc::new(dcmstring_to_wasm_with_resolver(
                            &compiled_converter_wasm,
                            resolver,
                        )?);
                    if let (Some(b), Some(a)) = (before_snap, after_snap) {
                        let compile_instructions = a
                            .total_instructions_executed
                            .saturating_sub(b.total_instructions_executed);
                        let compile_output_bytes = a
                            .cumulative_output_bytes
                            .saturating_sub(b.cumulative_output_bytes);
                        let mut guard = cache_map.lock().map_err(|_| {
                            anyhow!("STAGEL_CONVERTER_CACHE mutex poisoned")
                        })?;
                        const MAX_STAGEL_CONVERTER_CACHE_ENTRIES: usize =
                            if cfg!(target_pointer_width = "32") {
                                8
                            } else {
                                64
                            };
                        if guard.len() >= MAX_STAGEL_CONVERTER_CACHE_ENTRIES {
                            guard.clear();
                        }
                        guard.insert(
                            cache_key,
                            CachedStageLConverterWasm {
                                wasm_bytes: assembled_bytes.clone(),
                                compile_instructions,
                                compile_output_bytes,
                            },
                        );
                    }
                    assembled_bytes
                }
            };

            let mut input_doc = DcMstring::new();
            for &tok in converter_input {
                input_doc.push_char(tok);
            }
            run_wasm_bytes_pure_conversion_with_quota(
                &wasm_bytes,
                &input_doc,
                most_recent,
                shared_quota,
            )
            .with_context(|| {
                format!(
                    "Executing compiled StageL converter {} ({} -> {}) failed",
                    step.subject, step.src, step.dst
                )
            })
        }
    }
}

/// Executes an ordered multi-step chain of [`ctb_formats_dcdata::seed_graph::ActiveConverterStep`]s
/// sequentially on `input_tokens` under a shared [`SharedWasmTaskQuota`].
///
/// # Errors
/// Returns an error if `chain` is empty or if any step fails.
pub fn run_graph_converter_chain_on_dc_slice_with_quota(
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    run_graph_converter_chain_inner(
        chain,
        input_tokens,
        sg,
        resolver,
        shared_quota,
        false,
    )
}

fn run_graph_converter_chain_on_prebundled_dc_slice_with_quota(
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<DcMstring> {
    run_graph_converter_chain_inner(
        chain,
        input_tokens,
        sg,
        resolver,
        shared_quota,
        true,
    )
}

fn run_graph_converter_chain_inner(
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    input_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
    first_step_prebundled: bool,
) -> Result<DcMstring> {
    ensure!(!chain.is_empty(), "Converter chain must not be empty");
    let mut current_tokens: Vec<DcChar> = input_tokens.to_vec();
    let mut last_doc = DcMstring::new();
    for (idx, step) in chain.iter().enumerate() {
        last_doc = run_active_converter_step_on_dc_slice_inner(
            step,
            &current_tokens,
            sg,
            resolver,
            shared_quota.clone(),
            idx == 0 && first_step_prebundled,
        )?;
        if let Some(err_msg) =
            decode_dc_error_record_if_present(&last_doc, resolver)?
        {
            bail!(
                "Converter step {} ({} -> {}) failed: {err_msg}",
                step.subject,
                step.src,
                step.dst
            );
        }
        if idx.saturating_add(1) < chain.len() {
            current_tokens = last_doc.to_dc_string()?.chars().collect();
        }
    }
    Ok(last_doc)
}

fn format_dc_gid(fmt: ctb_utilities::format_id::FormatId) -> Result<u128> {
    fmt.dc_id().with_context(|| {
        format!("FormatId::{} has no assigned Document Character ID", fmt.ident())
    })
}

std::thread_local! {
    static BOOTSTRAP_BUNDLER_DEPTH: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
}

struct BootstrapBundlerDepthGuard {
    active: bool,
}

impl Drop for BootstrapBundlerDepthGuard {
    fn drop(&mut self) {
        if self.active {
            BOOTSTRAP_BUNDLER_DEPTH.with(|d| {
                d.set(d.get().saturating_sub(1));
            });
        }
    }
}

fn with_bootstrap_bundler_depth_if<R>(
    enable: bool,
    run: impl FnOnce() -> R,
) -> R {
    if enable {
        BOOTSTRAP_BUNDLER_DEPTH.with(|d| {
            d.set(d.get().saturating_add(1));
        });
    }
    let _guard = BootstrapBundlerDepthGuard { active: enable };
    run()
}

fn in_bootstrap_bundler_depth() -> bool {
    BOOTSTRAP_BUNDLER_DEPTH.with(std::cell::Cell::get) != 0
}

#[derive(Debug, Clone, Copy)]
struct PrimaryBundlerExports {
    for_wasm_converter: DcChar,
    module_deps: DcChar,
    routine_entry: DcChar,
}

fn resolve_primary_bundler_exports_from_sg(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> Result<Option<PrimaryBundlerExports>> {
    type CacheKey = (u64, Option<u128>);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<CacheKey, Option<PrimaryBundlerExports>>,
        >,
    > = std::sync::OnceLock::new();

    let key: CacheKey =
        (sg.instance_id(), sg.system_block_most_recent_node_id());
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(&cached) = guard.get(&key)
    {
        return Ok(cached);
    }
    let exports = sg.resolve_stagel_namespace_exports(&[
        String::from("std"),
        String::from("formats"),
        String::from("dcstring"),
        String::from("bundler_entry"),
    ])?;
    let lookup_dc = |name: &str| -> Result<Option<DcChar>> {
        let Some(&sh) = exports.get(name).and_then(|v| v.first()) else {
            return Ok(None);
        };
        Ok(Some(DcChar::from_u128(sh.to_global_id()?)))
    };
    let resolved = match (
        lookup_dc("bundleModuleForWasmConverterDcs")?,
        lookup_dc("bundleModuleDepsDcs")?,
        lookup_dc("bundleRoutineEntryForWasmDcs")?,
    ) {
        (Some(for_wasm_converter), Some(module_deps), Some(routine_entry)) => {
            Some(PrimaryBundlerExports {
                for_wasm_converter,
                module_deps,
                routine_entry,
            })
        }
        _ => None,
    };
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 128 {
            guard.clear();
        }
        guard.insert(key, resolved);
    }
    Ok(resolved)
}

fn is_bootstrap_infrastructure_routine(
    routine_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> bool {
    use ctb_utilities::format_id::FormatId;

    let gid = routine_dc.to_u128();
    if gid == ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY.to_u128()
        || FormatId::StageR3ToStageL3.dc_id() == Some(gid)
        || FormatId::BundleStage1ForWasm.dc_id() == Some(gid)
        || FormatId::BundleStageRBootstrap.dc_id() == Some(gid)
    {
        return true;
    }
    if let Ok(Some(ex)) = resolve_primary_bundler_exports_from_sg(sg)
        && (routine_dc == ex.for_wasm_converter
            || routine_dc == ex.module_deps
            || routine_dc == ex.routine_entry)
    {
        return true;
    }
    if let Ok(head_sg) = ctb_formats_dcdata::SeedGraphIndex::shared()
        && let Ok(Some(ex)) = resolve_primary_bundler_exports_from_sg(head_sg)
        && (routine_dc == ex.for_wasm_converter
            || routine_dc == ex.module_deps
            || routine_dc == ex.routine_entry)
    {
        return true;
    }
    false
}

fn default_bootstrap_bundler_limits() -> DcWasmResourceLimits {
    DcWasmResourceLimits::default()
        .with_max_instructions_per_step(4_000_000_000)
        .with_max_memory_pages(32768)
        .with_max_step_output_bytes(128 * 1024 * 1024)
        .with_max_session_output_bytes(256 * 1024 * 1024)
        .with_max_capability_payload_bytes(32 * 1024 * 1024)
}

fn push_ascii_ident_tokens(out: &mut Vec<DcChar>, ascii: &[u8]) {
    out.push(ctb_formats_dcdata::dc::DC_BEGIN_IDENTIFIER);
    for &b in ascii {
        out.push(DcChar::from_u128(u128::from(b)));
    }
    out.push(ctb_formats_dcdata::dc::DC_END_IDENTIFIER);
}

fn build_stage1_bytes_entry_module_tokens(
    routine_dc: DcChar,
) -> Result<Vec<DcChar>> {
    use ctb_formats_dcdata::dc::{
        DC_BEGIN_MODULE, DC_BEGIN_ROUTINE_CALL, DC_BEGIN_ROUTINE_DECL,
        DC_BOOLEAN_FALSE, DC_END_MODULE, DC_END_ROUTINE_CALL,
        DC_END_ROUTINE_DECL, DC_ESCAPE, DC_EVALUATE_VALUE_AS_ATOM,
        DC_OPTIONAL_ABSENT, DC_QUOTE_FOLLOWING_DC_AS_ATOM, DC_ROUTINE_PARAM,
        DC_STAGEL_LIST_TYPE, DC_START_ENCAPSULATION_BINARY, DC_TYPED_VALUE_REF,
    };

    let fmt_u8 = DcChar::from_u128(format_dc_gid(
        ctb_utilities::format_id::FormatId::U8,
    )?);
    let mut out = Vec::with_capacity(32);
    out.push(DC_BEGIN_MODULE);
    out.push(DC_OPTIONAL_ABSENT);
    out.push(DC_BEGIN_ROUTINE_DECL);
    out.push(DC_BOOLEAN_FALSE);
    out.push(DC_OPTIONAL_ABSENT);
    out.push(DC_STAGEL_LIST_TYPE);
    out.push(fmt_u8);
    push_ascii_ident_tokens(&mut out, b"step");
    out.push(DC_ROUTINE_PARAM);
    out.push(DC_STAGEL_LIST_TYPE);
    out.push(fmt_u8);
    push_ascii_ident_tokens(&mut out, b"input");
    out.push(DC_BEGIN_ROUTINE_CALL);
    if routine_dc == DC_START_ENCAPSULATION_BINARY
        || routine_dc == DC_ESCAPE
        || routine_dc == DC_EVALUATE_VALUE_AS_ATOM
        || routine_dc == DC_QUOTE_FOLLOWING_DC_AS_ATOM
    {
        out.push(DC_ESCAPE);
    }
    out.push(routine_dc);
    out.push(DC_TYPED_VALUE_REF);
    out.push(DC_OPTIONAL_ABSENT);
    push_ascii_ident_tokens(&mut out, b"input");
    out.push(DC_END_ROUTINE_CALL);
    out.push(DC_END_ROUTINE_DECL);
    out.push(DC_END_MODULE);
    Ok(out)
}

/// First System-block node ID at which Stage 0 `f1683` (`BundleStage1ForWasm`),
/// Stage 1 `f1684` (`BundleStageRBootstrap`), and the `(dcs -> dcs)` primary
/// StageR 3 bundler entrypoints (`bundler_entry::*`) stabilized.
const FIRST_STABLE_BOOTSTRAP_BUNDLER_PIN_NODE_ID: u128 = 8_590_046_225;

fn snapshot_has_stable_bootstrap_bundlers(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> bool {
    sg.system_block_most_recent_node_id()
        .is_none_or(|pin| pin >= FIRST_STABLE_BOOTSTRAP_BUNDLER_PIN_NODE_ID)
}

fn seed_graph_cache_identity(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
) -> (u64, u128) {
    // Reason for fallback: Unpinned snapshots use `u128::MAX` as their full-graph sentinel.
    let pin = sg.system_block_most_recent_node_id().unwrap_or(u128::MAX);
    if sg.is_pure_bundled_system_snapshot() {
        (0, pin)
    } else {
        (sg.instance_id(), pin)
    }
}

fn compile_and_cache_stage0_f1683_wasm_bytes(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<(
    std::sync::Arc<Vec<u8>>,
    Option<WasmSubstituteDescriptor>,
)> {
    use ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind;
    use ctb_storage_minimal::shorthand::DcShorthand;

    type Key = (u64, u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();

    let f1683_gid =
        format_dc_gid(ctb_utilities::format_id::FormatId::BundleStage1ForWasm)?;
    let f1683_sh = DcShorthand::from_global_id(f1683_gid);
    let head_res_holder;
    let (boot_sg, boot_res): (
        &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
        &dyn SyntaxRuleResolver,
    ) = if snapshot_has_stable_bootstrap_bundlers(sg)
        && sg.resolve_wasm_helper_shorthand(f1683_sh)?.is_some()
    {
        (sg, resolver)
    } else {
        head_res_holder =
            ctb_formats_dcdata::syntax::default_syntax_resolver();
        let head_sg = head_res_holder
            .seed_graph()
            .context("Default syntax resolver missing SeedGraphIndex")?;
        (head_sg, head_res_holder.as_ref())
    };

    let sub_target =
        ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
            subject: f1683_sh,
            global_id: f1683_gid,
            defining_node_id: 0,
            chunk_prefix: String::new(),
            kind: SystemWasmSubstituteTargetKind::StandaloneWasm,
        };
    let sub_desc =
        lookup_cached_graph_target_substitute(boot_sg, &sub_target)
            .ok()
            .flatten();

    let key: Key = seed_graph_cache_identity(boot_sg);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok((std::sync::Arc::clone(hit), sub_desc));
    }

    let (_, wasm_tokens) = boot_sg
        .resolve_wasm_helper_shorthand(f1683_sh)?
        .context("Missing Stage 0 f1683 (BundleStage1ForWasm) .WASM in System graph")?;
    let doc =
        expand_graph_wasm_shorthands_to_dcmstring(wasm_tokens, boot_res)?;
    let bytes =
        std::sync::Arc::new(dcmstring_to_wasm_with_resolver(&doc, boot_res)?);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 32 {
            guard.clear();
        }
        guard.insert(key, std::sync::Arc::clone(&bytes));
    }
    Ok((bytes, sub_desc))
}

fn run_stage0_f1683_bundler(
    stagel_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let (wasm_bytes, sub_desc) =
        compile_and_cache_stage0_f1683_wasm_bytes(sg, resolver)?;
    let mut input_doc = DcMstring::new();
    for &tok in stagel_tokens {
        input_doc.push_char(tok);
    }
    let limits = default_bootstrap_bundler_limits();
    let quota = SharedWasmTaskQuota::new(limits);
    let most_recent = sg.system_block_most_recent_node_id();
    let mut session = if let Some(desc) = sub_desc {
        DcWasmSession::from_substitute_descriptor_with_limits(
            desc,
            &input_doc,
            most_recent,
            limits,
        )?
    } else {
        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            wasm_bytes.as_slice(),
            &input_doc,
            most_recent,
            limits,
            DcWasmExecutionBackend::Auto,
        )?
    };
    session.set_shared_task_quota(quota.clone())?;
    let out_doc = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(quota),
    )
    .context("Stage 0 f1683 (BundleStage1ForWasm) execution failed")?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&out_doc, resolver)?
    {
        bail!("Stage 0 f1683 (BundleStage1ForWasm) failed: {err_msg}");
    }
    Ok(out_doc.to_dc_string()?.chars().collect())
}

fn compile_and_cache_stage1_f1684_wasm_bytes(
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<(
    std::sync::Arc<Vec<u8>>,
    Option<WasmSubstituteDescriptor>,
)> {
    use ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind;
    use ctb_storage_minimal::shorthand::DcShorthand;

    type Key = (u64, u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();
    static COMPILE_LOCK: std::sync::OnceLock<std::sync::Mutex<()>> =
        std::sync::OnceLock::new();

    let f1684_gid = format_dc_gid(
        ctb_utilities::format_id::FormatId::BundleStageRBootstrap,
    )?;
    let f1684_sh = DcShorthand::from_global_id(f1684_gid);
    let head_res_holder;
    let (boot_sg, boot_res): (
        &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
        &dyn SyntaxRuleResolver,
    ) = if snapshot_has_stable_bootstrap_bundlers(sg)
        && sg.resolve_stagel_decomposition_tokens(f1684_sh)?.is_some()
    {
        (sg, resolver)
    } else {
        head_res_holder =
            ctb_formats_dcdata::syntax::default_syntax_resolver();
        let head_sg = head_res_holder
            .seed_graph()
            .context("Default syntax resolver missing SeedGraphIndex")?;
        (head_sg, head_res_holder.as_ref())
    };

    let sub_target =
        ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
            subject: f1684_sh,
            global_id: f1684_gid,
            defining_node_id: 0,
            chunk_prefix: String::new(),
            kind: SystemWasmSubstituteTargetKind::StageLRoutineBytes,
        };
    let sub_desc =
        lookup_cached_graph_target_substitute(boot_sg, &sub_target)
            .ok()
            .flatten();
    if let Some(desc) = sub_desc {
        return Ok((std::sync::Arc::new(Vec::new()), Some(desc)));
    }

    let key: Key = seed_graph_cache_identity(boot_sg);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok((std::sync::Arc::clone(hit), None));
    }

    let _compile_guard = COMPILE_LOCK
        .get_or_init(|| std::sync::Mutex::new(()))
        .lock()
        .map_err(|_| anyhow!("f1684 compile mutex poisoned"))?;
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok((std::sync::Arc::clone(hit), None));
    }

    let entry_mod =
        build_stage1_bytes_entry_module_tokens(DcChar::from_u128(f1684_gid))?;
    let bundled = run_stage0_f1683_bundler(&entry_mod, boot_sg, boot_res)?;
    let stagel_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
    );
    let wasm_dst_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
    );
    let (_, stagel_to_wasm_tokens) = boot_sg
        .resolve_active_converter_routine(stagel_src_sh, wasm_dst_sh)?
        .context("Missing Stage 0 f1680 (StageL3ToWasm) while compiling f1684")?;
    let raw_wasm_doc = run_graph_wasm_tokens_on_dc_slice_with_quota(
        stagel_to_wasm_tokens,
        &bundled,
        boot_res,
        Some(SharedWasmTaskQuota::new(default_bootstrap_bundler_limits())),
    )
    .with_context(|| {
        format!(
            "Stage 0 f1680 compilation of Stage 1 f1684 failed (bundled_len={}, boot_pin={:?}, boot_from_bundle={}, entry_mod_len={})",
            bundled.len(),
            boot_sg.system_block_most_recent_node_id(),
            boot_sg.is_from_asset_bundle(),
            entry_mod.len(),
        )
    })?;
    let bytes = std::sync::Arc::new(assemble_compiled_wasm_doc(
        &raw_wasm_doc,
        boot_res,
    )?);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 16 {
            guard.clear();
        }
        guard.insert(key, std::sync::Arc::clone(&bytes));
    }
    Ok((bytes, None))
}

fn run_stage1_f1684_bundler(
    req_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let (wasm_bytes, sub_desc) =
        compile_and_cache_stage1_f1684_wasm_bytes(sg, resolver)?;
    let mut input_doc = DcMstring::new();
    for &tok in req_tokens {
        input_doc.push_char(tok);
    }
    let limits = default_bootstrap_bundler_limits();
    let quota = SharedWasmTaskQuota::new(limits);
    let most_recent = sg.system_block_most_recent_node_id();
    let mut session = if let Some(desc) = sub_desc {
        DcWasmSession::from_substitute_descriptor_with_limits(
            desc,
            &input_doc,
            most_recent,
            limits,
        )?
    } else {
        DcWasmSession::from_wasm_bytes_with_limits_and_backend(
            wasm_bytes.as_slice(),
            &input_doc,
            most_recent,
            limits,
            DcWasmExecutionBackend::Auto,
        )?
    };
    session.set_shared_task_quota(quota.clone())?;
    let out_doc = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(quota),
    )
    .context("Stage 1 f1684 (BundleStageRBootstrap) execution failed")?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&out_doc, resolver)?
    {
        bail!("Stage 1 f1684 (BundleStageRBootstrap) failed: {err_msg}");
    }
    Ok(out_doc.to_dc_string()?.chars().collect())
}

/// Runs the Stage 0 `.WASM` seed bundler (`FormatId::BundleStage1ForWasm`, `f1683`)
/// directly on a StageL 3 [`DcMstr`] under `resolver`.
///
/// # Errors
/// Returns an error if `resolver` has no seed graph or if `f1683` execution fails.
pub fn run_stage0_f1683_on_dcmstr(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let sg = resolver
        .seed_graph()
        .context("Stage 0 f1683 (BundleStage1ForWasm) requires a SeedGraphIndex on resolver")?;
    let tokens: Vec<DcChar> = doc
        .to_dc_string_with_policy_and_resolver(
            &DcProjectionPolicy::strict(),
            resolver,
        )?
        .chars()
        .collect();
    let bundled = run_stage0_f1683_bundler(&tokens, sg, resolver)?;
    let mut out = DcMstring::new();
    for tok in bundled {
        out.push_char(tok);
    }
    Ok(out)
}

/// Runs the Stage 1 bootstrap bundler (`FormatId::BundleStageRBootstrap`, `f1684`)
/// directly on a StageR 3 module stream or routine-entry request [`DcMstr`] under `resolver`.
///
/// # Errors
/// Returns an error if `resolver` has no seed graph or if `f1684` execution fails.
pub fn run_stage1_f1684_on_dcmstr(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<DcMstring> {
    let sg = resolver
        .seed_graph()
        .context("Stage 1 f1684 (BundleStageRBootstrap) requires a SeedGraphIndex on resolver")?;
    let tokens: Vec<DcChar> = doc
        .to_dc_string_with_policy_and_resolver(
            &DcProjectionPolicy::strict(),
            resolver,
        )?
        .chars()
        .collect();
    let bundled = run_stage1_f1684_bundler(&tokens, sg, resolver)?;
    let mut out = DcMstring::new();
    for tok in bundled {
        out.push_char(tok);
    }
    Ok(out)
}

fn run_primary_bundler_dcs_routine(
    select: impl FnOnce(PrimaryBundlerExports) -> DcChar,
    req_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Option<Vec<DcChar>>> {
    let head_res_holder;
    let (routine_dc, compile_res): (DcChar, &dyn SyntaxRuleResolver) =
        if snapshot_has_stable_bootstrap_bundlers(sg)
            && let Some(ex) = resolve_primary_bundler_exports_from_sg(sg)?
        {
            (select(ex), resolver)
        } else {
            head_res_holder =
                ctb_formats_dcdata::syntax::default_syntax_resolver();
            let Some(head_sg) = head_res_holder.seed_graph() else {
                return Ok(None);
            };
            let Some(ex) = resolve_primary_bundler_exports_from_sg(head_sg)?
            else {
                return Ok(None);
            };
            (select(ex), head_res_holder.as_ref())
        };

    let mut input_doc = DcMstring::new();
    for &tok in req_tokens {
        input_doc.push_char(tok);
    }
    let limits = default_bootstrap_bundler_limits();
    let Some(mut session) = with_bootstrap_bundler_depth_if(true, || {
        instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
            routine_dc,
            &input_doc,
            compile_res,
            limits,
            DcWasmExecutionBackend::Auto,
        )
    })?
    else {
        return Ok(None);
    };
    let quota = SharedWasmTaskQuota::new(limits);
    session.set_shared_task_quota(quota.clone())?;
    let out_doc = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(quota),
    )?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&out_doc, resolver)?
    {
        bail!("Primary StageR 3 bundler failed: {err_msg}");
    }
    Ok(Some(out_doc.to_dc_string()?.chars().collect()))
}

fn bundle_stage1_for_wasm_in_graph(
    stagel_tokens: &[DcChar],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    if !in_bootstrap_bundler_depth()
        && let Some(out) = run_primary_bundler_dcs_routine(
            |ex| ex.for_wasm_converter,
            stagel_tokens,
            sg,
            resolver,
        )?
    {
        return Ok(out);
    }
    run_stage0_f1683_bundler(stagel_tokens, sg, resolver)
}

fn bundle_module_deps_in_graph(
    module_tokens: &[DcChar],
    allow_stager: Option<bool>,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    if !in_bootstrap_bundler_depth() {
        let mut req = Vec::with_capacity(module_tokens.len().saturating_add(1));
        if let Some(allow) = allow_stager {
            req.push(if allow {
                ctb_formats_dcdata::dc::DC_BOOLEAN_TRUE
            } else {
                ctb_formats_dcdata::dc::DC_BOOLEAN_FALSE
            });
        }
        req.extend_from_slice(module_tokens);
        if let Some(out) = run_primary_bundler_dcs_routine(
            |ex| ex.module_deps,
            &req,
            sg,
            resolver,
        )? {
            return Ok(out);
        }
    }
    run_stage1_f1684_bundler(module_tokens, sg, resolver)
}

fn bundle_routine_entry_in_graph(
    routine_dc: DcChar,
    abi_tag: Option<DcChar>,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<DcChar>> {
    let gid = routine_dc.to_u128();
    if ctb_utilities::format_id::FormatId::StageR3ToStageL3.dc_id() == Some(gid)
        || ctb_utilities::format_id::FormatId::BundleStageRBootstrap.dc_id()
            == Some(gid)
    {
        return build_stage1_bytes_entry_module_tokens(routine_dc);
    }

    let mut spec = Vec::with_capacity(3);
    if let Some(tag) = abi_tag {
        spec.push(tag);
    }
    if routine_dc == ctb_formats_dcdata::dc::DC_START_ENCAPSULATION_BINARY
        || routine_dc == ctb_formats_dcdata::dc::DC_ESCAPE
        || routine_dc == ctb_formats_dcdata::dc::DC_EVALUATE_VALUE_AS_ATOM
        || routine_dc == ctb_formats_dcdata::dc::DC_QUOTE_FOLLOWING_DC_AS_ATOM
    {
        spec.push(ctb_formats_dcdata::dc::DC_ESCAPE);
    }
    spec.push(routine_dc);

    let use_bootstrap = in_bootstrap_bundler_depth()
        || is_bootstrap_infrastructure_routine(routine_dc, sg);
    if !use_bootstrap
        && let Some(out) = run_primary_bundler_dcs_routine(
            |ex| ex.routine_entry,
            &spec,
            sg,
            resolver,
        )?
    {
        return Ok(out);
    }
    with_bootstrap_bundler_depth_if(true, || {
        run_stage1_f1684_bundler(&spec, sg, resolver)
    })
}

fn cached_bundle_stagel_converter_entry_for_wasm(
    converter_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<std::sync::Arc<Vec<DcChar>>> {
    type Key = ((u64, u128), u128);
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<Vec<DcChar>>>,
        >,
    > = std::sync::OnceLock::new();
    static KEY_LOCKS: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<Key, std::sync::Arc<std::sync::Mutex<()>>>,
        >,
    > = std::sync::OnceLock::new();

    let conv_gid = converter_dc.to_u128();
    let key: Key = (seed_graph_cache_identity(sg), conv_gid);
    let map = CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok(std::sync::Arc::clone(hit));
    }

    let key_mutex = {
        let locks_map = KEY_LOCKS.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let mut guard = locks_map
            .lock()
            .map_err(|_| anyhow!("StageL bundle KEY_LOCKS mutex poisoned"))?;
        std::sync::Arc::clone(
            guard
                .entry(key)
                .or_insert_with(|| std::sync::Arc::new(std::sync::Mutex::new(()))),
        )
    };
    let _key_guard = key_mutex
        .lock()
        .map_err(|_| anyhow!("StageL bundle per-key mutex poisoned"))?;
    if let Ok(guard) = map.lock()
        && let Some(hit) = guard.get(&key)
    {
        return Ok(std::sync::Arc::clone(hit));
    }

    let is_seed = ctb_utilities::format_id::FormatId::StageR3ToStageL3.dc_id()
        == Some(converter_dc.to_u128())
        || ctb_utilities::format_id::FormatId::BundleStageRBootstrap.dc_id()
            == Some(converter_dc.to_u128());
    let bundled = with_bootstrap_bundler_depth_if(is_seed, || {
        let entry_or_bundled = bundle_routine_entry_in_graph(
            converter_dc,
            Some(ctb_formats_dcdata::dc::DC_STAGEL_LIST_TYPE),
            sg,
            resolver,
        )?;
        ensure!(
            entry_or_bundled.first().is_some_and(|c| {
                c.fills_role_with(DcRole::BeginModule, resolver)
            }),
            "Graph routine {converter_dc} is not a pure StageL 3 (l/u8 -> l/u8) routine"
        );
        bundle_stage1_for_wasm_in_graph(&entry_or_bundled, sg, resolver)
    })?;
    let arc = std::sync::Arc::new(bundled);
    if let Ok(mut guard) = map.lock() {
        if guard.len() >= 64 {
            guard.clear();
        }
        guard.insert(key, std::sync::Arc::clone(&arc));
    }
    Ok(arc)
}

fn hash_dc_shorthand_slice(
    hasher: &mut sha2::Sha256,
    tokens: &[ctb_storage_minimal::shorthand::DcShorthand],
) -> Result<()> {
    use sha2::Digest;

    hasher.update(
        u64::try_from(tokens.len())
            .map_err(|_| anyhow!("Token length overflows u64"))?
            .to_le_bytes(),
    );
    for &sh in tokens {
        hasher.update(sh.to_global_id()?.to_le_bytes());
    }
    Ok(())
}

fn hash_dc_char_slice(
    hasher: &mut sha2::Sha256,
    tokens: &[DcChar],
) -> Result<()> {
    use sha2::Digest;

    hasher.update(
        u64::try_from(tokens.len())
            .map_err(|_| anyhow!("DcChar length overflows u64"))?
            .to_le_bytes(),
    );
    for &ch in tokens {
        hasher.update(ch.to_u128().to_le_bytes());
    }
    Ok(())
}

fn hash_stagel_converter_cache_key(
    stagel_to_wasm_tokens: &[ctb_storage_minimal::shorthand::DcShorthand],
    bundled_converter_entry: &[DcChar],
) -> Result<[u8; 32]> {
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(b"stagel-converter-v1");
    hash_dc_shorthand_slice(&mut hasher, stagel_to_wasm_tokens)?;
    hash_dc_char_slice(&mut hasher, bundled_converter_entry)?;
    Ok(hasher.finalize().into())
}

fn hash_stager_routine_cache_key(
    bundled_stager_entry: &[DcChar],
    chain: &[ctb_formats_dcdata::seed_graph::ActiveConverterStep],
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<[u8; 32]> {
    use ctb_formats_dcdata::seed_graph::ActiveConverterBody;
    use sha2::{Digest, Sha256};

    let mut hasher = Sha256::new();
    hasher.update(b"stager-dcs-routine-v2");
    hash_dc_char_slice(&mut hasher, bundled_stager_entry)?;
    hasher.update(
        u64::try_from(chain.len())
            .map_err(|_| anyhow!("Converter chain length overflows u64"))?
            .to_le_bytes(),
    );
    for step in chain {
        let step_gid = step.subject.to_global_id()?;
        hasher.update(step_gid.to_le_bytes());
        hasher.update(step.src.to_global_id()?.to_le_bytes());
        hasher.update(step.dst.to_global_id()?.to_le_bytes());
        match &step.body {
            ActiveConverterBody::Wasm(toks) => {
                hasher.update([0u8]);
                hash_dc_shorthand_slice(&mut hasher, toks)?;
            }
            ActiveConverterBody::StageL(_) => {
                hasher.update([1u8]);
                let bundled_step = cached_bundle_stagel_converter_entry_for_wasm(
                    DcChar::from_u128(step_gid),
                    sg,
                    resolver,
                )?;
                hash_dc_char_slice(&mut hasher, &bundled_step)?;
            }
        }
    }
    Ok(hasher.finalize().into())
}

fn compile_and_cache_graph_stager_dcs_routine_to_wasm_bytes(
    routine_dc: DcChar,
    sg: &ctb_formats_dcdata::seed_graph::SeedGraphIndex,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Option<std::sync::Arc<Vec<u8>>>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    type FastRoutineKey = ((u64, u128), u128);

    static FAST_GRAPH_ROUTINE_WASM_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<FastRoutineKey, std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();
    static GRAPH_STAGER_ROUTINE_WASM_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<[u8; 32], std::sync::Arc<Vec<u8>>>,
        >,
    > = std::sync::OnceLock::new();
    static GRAPH_STAGER_ROUTINE_KEY_LOCKS: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<
                FastRoutineKey,
                std::sync::Arc<std::sync::Mutex<()>>,
            >,
        >,
    > = std::sync::OnceLock::new();

    let routine_gid = routine_dc.to_u128();
    let routine_sh = DcShorthand::from_global_id(routine_gid);
    if sg
        .resolve_stagel_decomposition_tokens(routine_sh)?
        .is_none()
    {
        return Ok(None);
    }

    let fast_key: FastRoutineKey = (seed_graph_cache_identity(sg), routine_gid);
    let fast_cache = FAST_GRAPH_ROUTINE_WASM_CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Some(hit) = fast_cache
        .lock()
        .map_err(|_| anyhow!("FAST_GRAPH_ROUTINE_WASM_CACHE mutex poisoned"))?
        .get(&fast_key)
        .cloned()
    {
        return Ok(Some(hit));
    }

    let key_mutex = {
        let locks_map = GRAPH_STAGER_ROUTINE_KEY_LOCKS.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let mut guard = locks_map.lock().map_err(|_| {
            anyhow!("GRAPH_STAGER_ROUTINE_KEY_LOCKS mutex poisoned")
        })?;
        std::sync::Arc::clone(
            guard
                .entry(fast_key)
                .or_insert_with(|| std::sync::Arc::new(std::sync::Mutex::new(()))),
        )
    };
    let _compile_guard = key_mutex
        .lock()
        .map_err(|_| anyhow!("StageR routine per-key compile mutex poisoned"))?;
    if let Some(hit) = fast_cache
        .lock()
        .map_err(|_| anyhow!("FAST_GRAPH_ROUTINE_WASM_CACHE mutex poisoned"))?
        .get(&fast_key)
        .cloned()
    {
        return Ok(Some(hit));
    }

    let is_bootstrap_infra = is_bootstrap_infrastructure_routine(routine_dc, sg);
    let bundled_stager_entry = with_bootstrap_bundler_depth_if(
        is_bootstrap_infra,
        || {
            bundle_routine_entry_in_graph(
                routine_dc,
                Some(ctb_formats_dcdata::dc::DC_TYPE_STRING),
                sg,
                resolver,
            )
        },
    )?;

    let stager_src_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
    );
    let wasm_dst_sh = DcShorthand::from_global_id(
        ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
    );
    let Some(chain) =
        sg.resolve_active_converter_chain(stager_src_sh, wasm_dst_sh)?
    else {
        bail!(
            "Cannot compile StageR 3 graph routine {routine_sh}: no active converter chain ([Dc 302 {stager_src_sh} ... {wasm_dst_sh}]) in System graph snapshot"
        );
    };

    let cache_key = hash_stager_routine_cache_key(
        &bundled_stager_entry,
        &chain,
        sg,
        resolver,
    )?;
    let cache = GRAPH_STAGER_ROUTINE_WASM_CACHE.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Some(hit) = cache
        .lock()
        .map_err(|_| anyhow!("GRAPH_STAGER_ROUTINE_WASM_CACHE mutex poisoned"))?
        .get(&cache_key)
        .cloned()
    {
        if let Ok(mut fast_guard) = fast_cache.lock() {
            if fast_guard.len() >= 256 {
                fast_guard.clear();
            }
            fast_guard.insert(fast_key, std::sync::Arc::clone(&hit));
        }
        return Ok(Some(hit));
    }

    // Bootstrap lowering of System-graph StageR 3 `(dcs -> dcs)` routines uses
    // the dedicated compiler-step quota rather than charging user documents,
    // and skips re-bundling Step 0 because `bundled_stager_entry` already
    // contains the transitive dependency closure.
    let compiled_wasm_doc = with_bootstrap_bundler_depth_if(
        is_bootstrap_infra,
        || {
            run_graph_converter_chain_on_prebundled_dc_slice_with_quota(
                &chain,
                &bundled_stager_entry,
                sg,
                resolver,
                None,
            )
        },
    )
    .with_context(|| {
        format!(
            "System bootstrap compilation of StageR 3 graph routine {routine_sh} failed"
        )
    })?;

    assemble_compiled_wasm_doc(&compiled_wasm_doc, resolver).map(|bytes| {
        let assembled = std::sync::Arc::new(bytes);
        if let Ok(mut guard) = cache.lock() {
            const MAX_STAGER_ROUTINE_WASM_CACHE_ENTRIES: usize =
                if cfg!(target_pointer_width = "32") {
                    16
                } else {
                    128
                };
            if guard.len() >= MAX_STAGER_ROUTINE_WASM_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(cache_key, std::sync::Arc::clone(&assembled));
        }
        if let Ok(mut fast_guard) = fast_cache.lock() {
            if fast_guard.len() >= 256 {
                fast_guard.clear();
            }
            fast_guard.insert(fast_key, std::sync::Arc::clone(&assembled));
        }
        Some(assembled)
    })
}

fn assemble_compiled_wasm_doc(
    compiled_wasm_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    let raw_chars: Vec<DcChar> =
        compiled_wasm_doc.to_dc_string()?.chars().collect();
    let raw_shorthands: Vec<DcShorthand> = raw_chars
        .iter()
        .map(|c| DcShorthand::from_global_id(c.to_u128()))
        .collect();
    let expanded =
        expand_graph_wasm_shorthands_to_dcmstring(&raw_shorthands, resolver)?;
    dcmstring_to_wasm_with_resolver(&expanded, resolver)
}

fn default_substitute_compiler_quota() -> SharedWasmTaskQuota {
    SharedWasmTaskQuota::new(
        DcWasmResourceLimits::default()
            .with_max_instructions_per_step(4_000_000_000)
            .with_max_memory_pages(32768)
            .with_max_step_output_bytes(128 * 1024 * 1024)
            .with_max_session_output_bytes(256 * 1024 * 1024),
    )
}

fn decode_dc_error_record_if_present(
    doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Option<String>> {
    let chars: Vec<DcChar> = doc.to_dc_string()?.chars().collect();
    let Some(first) = chars.first().copied() else {
        return Ok(None);
    };
    if !first.fills_role_with(DcRole::BeginErrorRecord, resolver) {
        return Ok(None);
    }
    let mut msg = String::new();
    let mut idx = 1usize;
    while let Some(&ch) = chars.get(idx) {
        idx = idx.saturating_add(1);
        if ch.fills_role_with(DcRole::EndErrorRecord, resolver) {
            return Ok(Some(msg));
        }
        let actual = if ch.fills_role_with(DcRole::Escape, resolver) {
            let Some(next) = chars.get(idx).copied() else {
                bail!(
                    "Malformed Dc 552..Dc 553 error record: dangling escape token"
                );
            };
            idx = idx.saturating_add(1);
            next
        } else {
            ch
        };
        if let Some(uc) = u32::try_from(actual.to_u128())
            .ok()
            .and_then(char::from_u32)
        {
            msg.push(uc);
        } else {
            msg.push_str(&format!("<Dc {actual}>"));
        }
    }
    Ok(Some(msg))
}

/// Aggregated call statistics and return tokens recorded for a Dc routine invocation
/// when opt-in profiling ([`set_dc_routine_profiling_enabled`]) is active.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DcRoutineProfileEntry {
    /// Invoked routine Document Character.
    pub routine_dc: DcChar,
    /// Active `Dc 641` System-block snapshot pin, if any.
    pub most_recent_node_id: Option<u128>,
    /// Exact input / call parameter tokens supplied to the routine.
    pub call_tokens: Vec<DcChar>,
    /// Deterministic return tokens emitted by the routine.
    pub return_tokens: Vec<DcChar>,
    /// Number of invocations observed with these exact inputs.
    pub call_count: u64,
    /// Cumulative wall-clock execution time in nanoseconds across all observed calls.
    pub total_duration_ns: u128,
    /// Portable V2 compute units consumed by a single invocation, if known.
    pub executed_instructions: u64,
}

static DC_ROUTINE_PROFILING_ENABLED: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

static DC_ROUTINE_PROFILE_MAP: std::sync::OnceLock<
    std::sync::Mutex<
        std::collections::HashMap<[u8; 32], DcRoutineProfileEntry>,
    >,
> = std::sync::OnceLock::new();

/// Enables or disables opt-in Dc routine invocation profiling for harvesting
/// frequent and expensive pure routine calls.
pub fn set_dc_routine_profiling_enabled(enabled: bool) {
    DC_ROUTINE_PROFILING_ENABLED
        .store(enabled, std::sync::atomic::Ordering::Relaxed);
}

/// Returns `true` when opt-in Dc routine invocation profiling is enabled.
#[must_use]
pub fn is_dc_routine_profiling_enabled() -> bool {
    DC_ROUTINE_PROFILING_ENABLED.load(std::sync::atomic::Ordering::Relaxed)
}

/// Drains and returns all recorded [`DcRoutineProfileEntry`] items sorted by
/// descending cumulative execution time (`total_duration_ns`).
#[must_use]
pub fn take_dc_routine_profile_snapshot() -> Vec<DcRoutineProfileEntry> {
    let Some(lock) = DC_ROUTINE_PROFILE_MAP.get() else {
        return Vec::new();
    };
    let Ok(mut guard) = lock.lock() else {
        return Vec::new();
    };
    let mut entries: Vec<DcRoutineProfileEntry> =
        guard.drain().map(|(_, v)| v).collect();
    entries.sort_by(|a, b| {
        b.total_duration_ns
            .cmp(&a.total_duration_ns)
            .then_with(|| b.call_count.cmp(&a.call_count))
    });
    entries
}

/// Records a single Dc routine invocation into the opt-in profiler table.
pub fn record_dc_routine_invocation_profile(
    routine_dc: DcChar,
    most_recent_node_id: Option<u128>,
    call_tokens: &[DcChar],
    return_tokens: &[DcChar],
    duration_ns: u128,
    executed_instructions: u64,
) {
    if !is_dc_routine_profiling_enabled() {
        return;
    }
    let mut hasher = Sha256::new();
    hasher.update(b"ctb-dc-routine-prof-v1");
    hasher.update(routine_dc.to_u128().to_le_bytes());
    match most_recent_node_id {
        Some(pin) => {
            hasher.update([1u8]);
            hasher.update(pin.to_le_bytes());
        }
        None => hasher.update([0u8]),
    }
    for &tok in call_tokens {
        hasher.update(tok.to_u128().to_le_bytes());
    }
    let key: [u8; 32] = hasher.finalize().into();
    let map = DC_ROUTINE_PROFILE_MAP.get_or_init(|| {
        std::sync::Mutex::new(std::collections::HashMap::new())
    });
    if let Ok(mut guard) = map.lock() {
        if let Some(existing) = guard.get_mut(&key) {
            existing.call_count = existing.call_count.saturating_add(1);
            existing.total_duration_ns =
                existing.total_duration_ns.saturating_add(duration_ns);
            if executed_instructions > 0 {
                existing.executed_instructions = executed_instructions;
            }
        } else if guard.len() < 4096 {
            guard.insert(
                key,
                DcRoutineProfileEntry {
                    routine_dc,
                    most_recent_node_id,
                    call_tokens: call_tokens.to_vec(),
                    return_tokens: return_tokens.to_vec(),
                    call_count: 1,
                    total_duration_ns: duration_ns,
                    executed_instructions,
                },
            );
        }
    }
}

/// Instantiates a [`DcWasmSession`] for a standalone computable Dc document
/// character/entity (`doc_dc`, such as `idiomatic-hello-world` `l8590053886`),
/// preferring the registered `ComputableDcDocument` native substitute when
/// `backend` resolves to `Auto` and lowering via `f1682 -> f1681 -> f1680` when
/// `ForceTinyWasm` is requested.
///
/// # Errors
/// Returns an error if `doc_dc` is not a computable Dc document in `resolver`
/// or if lowering/instantiation fails.
pub fn instantiate_graph_computable_dc_document_session_with_limits_and_backend(
    doc_dc: DcChar,
    input_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
    backend: DcWasmExecutionBackend,
) -> Result<Option<DcWasmSession>> {
    use ctb_formats_dcdata::seed_graph::{
        SystemWasmSubstituteTarget, SystemWasmSubstituteTargetKind,
    };
    use ctb_storage_minimal::shorthand::DcShorthand;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let subj = DcShorthand::from_global_id(doc_dc.to_u128());
    let Some((def_node_id, _)) =
        sg.resolve_computable_dc_document_decomposition_tokens(subj)?
    else {
        return Ok(None);
    };
    let most_recent = sg.system_block_most_recent_node_id();
    let backend = effective_wasm_execution_backend(backend);
    let target = SystemWasmSubstituteTarget {
        subject: subj,
        global_id: doc_dc.to_u128(),
        defining_node_id: def_node_id,
        chunk_prefix: ctb_formats_dcdata::seed_graph::substitute_chunk_prefix_for_node_id(
            def_node_id,
        ),
        kind: SystemWasmSubstituteTargetKind::ComputableDcDocument,
    };
    if backend == DcWasmExecutionBackend::Auto
        && let Ok(Some(desc)) = lookup_cached_graph_target_substitute(sg, &target)
    {
        return Ok(Some(
            DcWasmSession::from_substitute_descriptor_with_limits(
                desc,
                input_doc,
                most_recent,
                limits,
            )?,
        ));
    }
    let wasm_bytes = compile_system_substitute_target_wasm_bytes(&target, resolver)?;
    Ok(Some(DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        &wasm_bytes,
        input_doc,
        most_recent,
        limits,
        backend,
    )?))
}

/// Instantiates a [`DcWasmSession`] for a System-graph StageR 3 `(dcs -> dcs)`
/// routine (`routine_dc`, such as `Dc 1937 "Collective Toolbox Workspace"` or
/// `Dc 2608 "Convert Dc string to WASM"`), preferring the registered
/// precompiled substitute when available and falling back to pure-graph WASM
/// compilation.
///
/// Returns `Ok(None)` when `resolver` carries no [`SeedGraphIndex`] snapshot or
/// the snapshot predates `routine_dc` having an active StageL/StageR
/// decomposition.
///
/// # Errors
/// Returns an error if compiling or instantiating `routine_dc` fails.
pub fn instantiate_graph_stager_dcs_routine_session_with_limits(
    routine_dc: DcChar,
    input_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
) -> Result<Option<DcWasmSession>> {
    instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
        routine_dc,
        input_doc,
        resolver,
        limits,
        DcWasmExecutionBackend::Auto,
    )
}

/// Same as [`instantiate_graph_stager_dcs_routine_session_with_limits`],
/// selecting `backend` (`Auto` prefers registered native substitutes;
/// `ForceTinyWasm` forces bytecode execution in TinyWasm).
///
/// # Errors
/// Returns an error if compiling or instantiating `routine_dc` fails.
pub fn instantiate_graph_stager_dcs_routine_session_with_limits_and_backend(
    routine_dc: DcChar,
    input_doc: &DcMstr,
    resolver: &dyn SyntaxRuleResolver,
    limits: DcWasmResourceLimits,
    backend: DcWasmExecutionBackend,
) -> Result<Option<DcWasmSession>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let routine_sh = DcShorthand::from_global_id(routine_dc.to_u128());
    if sg
        .resolve_stagel_decomposition_tokens(routine_sh)?
        .is_none()
    {
        return Ok(None);
    }
    let most_recent = sg.system_block_most_recent_node_id();
    let backend = effective_wasm_execution_backend(backend);
    if backend == DcWasmExecutionBackend::Auto {
        let graph_target =
            ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget {
                subject: routine_sh,
                global_id: routine_dc.to_u128(),
                defining_node_id: 0,
                chunk_prefix: String::new(),
                kind: ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTargetKind::StageRRoutineDcs,
            };
        if let Ok(Some(desc)) =
            lookup_cached_graph_target_substitute(sg, &graph_target)
        {
            return Ok(Some(
                DcWasmSession::from_substitute_descriptor_with_limits(
                    desc,
                    input_doc,
                    most_recent,
                    limits,
                )?,
            ));
        }
    }
    let Some(wasm_bytes) =
        compile_and_cache_graph_stager_dcs_routine_to_wasm_bytes(
            routine_dc, sg, resolver,
        )?
    else {
        return Ok(None);
    };
    Ok(Some(DcWasmSession::from_wasm_bytes_with_limits_and_backend(
        wasm_bytes.as_slice(),
        input_doc,
        most_recent,
        limits,
        backend,
    )?))
}

/// Executes a System-graph StageR 3 `(dcs -> dcs)` routine (`routine_dc`, such as
/// `Dc 2608 "Convert Dc string to WASM"` or `f19 "Semantic Dcs to text"`) via
/// [`DcWasmSession`] with Option B capability support (`Dc 1939` / `Dc 1940`),
/// charging runtime execution to `shared_quota`.
///
/// Returns `Ok(None)` when `resolver` carries no `SeedGraphIndex` snapshot or
/// the pinned snapshot predates `routine_dc` having an active StageR 3
/// decomposition, allowing callers to fall back strictly for pre-migration pins.
///
/// # Errors
/// Returns an error on bootstrap compilation failure, quota exhaustion
/// (`WasmResourceInterruption`), WASM runtime traps, or `Dc 552..Dc 553` error
/// records emitted by `routine_dc`.
pub fn run_graph_stager_dcs_routine_with_quota(
    routine_dc: DcChar,
    input_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<Option<DcMstring>> {
    use ctb_storage_minimal::shorthand::DcShorthand;

    static PURE_STAGER_DCS_ROUTINE_CACHE: std::sync::OnceLock<
        std::sync::Mutex<
            std::collections::HashMap<[u8; 32], CachedPureWasmConversion>,
        >,
    > = std::sync::OnceLock::new();

    const DIRECT_STAGER_DCS_MAX_INSTRUCTIONS: u64 = 4_000_000_000;
    const DIRECT_STAGER_DCS_MAX_MEMORY_PAGES: usize = 32768;
    const DIRECT_STAGER_DCS_MAX_STEP_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
    const DIRECT_STAGER_DCS_MAX_SESSION_OUTPUT_BYTES: usize = 64 * 1024 * 1024;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let routine_sh = DcShorthand::from_global_id(routine_dc.to_u128());
    if sg
        .resolve_stagel_decomposition_tokens(routine_sh)?
        .is_none()
    {
        return Ok(None);
    }

    let prof_start =
        is_dc_routine_profiling_enabled().then(std::time::Instant::now);

    let mut input_doc = DcMstring::new();
    for &tok in input_tokens {
        input_doc.push_char(tok);
    }
    let most_recent = sg.system_block_most_recent_node_id();
    // Reason for fallback: Direct un-metered host calls allocate a bounded
    // routine-step quota sufficient for self-hosted `f1680`/`f1681` and `Dc 1939` queries.
    let active_quota = shared_quota.unwrap_or_else(|| {
        SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(
                    DIRECT_STAGER_DCS_MAX_INSTRUCTIONS,
                )
                .with_max_memory_pages(DIRECT_STAGER_DCS_MAX_MEMORY_PAGES)
                .with_max_step_output_bytes(
                    DIRECT_STAGER_DCS_MAX_STEP_OUTPUT_BYTES,
                )
                .with_max_session_output_bytes(
                    DIRECT_STAGER_DCS_MAX_SESSION_OUTPUT_BYTES,
                )
                .with_max_capability_payload_bytes(
                    DIRECT_STAGER_DCS_MAX_STEP_OUTPUT_BYTES,
                ),
        )
    });
    let before_snap = active_quota.snapshot()?;
    let mut limits = before_snap.active_limits;
    limits.max_capability_payload_bytes = limits
        .max_capability_payload_bytes
        .max(limits.max_step_output_bytes);

    let cache_key = (input_doc.as_bytes().len()
        <= MAX_MEMOIZED_PURE_INPUT_BYTES)
        .then(|| {
            let mut hasher = Sha256::new();
            hasher.update(b"ctb-stager-dcs-routine-v1");
            hasher.update(WASM_RESOURCE_ACCOUNTING_VERSION.to_le_bytes());
            hasher.update(sg.instance_id().to_le_bytes());
            match most_recent {
                Some(pin) => {
                    hasher.update([1u8]);
                    hasher.update(pin.to_le_bytes());
                }
                None => hasher.update([0u8]),
            }
            hasher.update(routine_dc.to_u128().to_le_bytes());
            hasher.update(input_doc.as_bytes());
            let key: [u8; 32] = hasher.finalize().into();
            key
        });

    if let Some(ref key) = cache_key {
        let map_lock = PURE_STAGER_DCS_ROUTINE_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        let cached_opt = map_lock.lock().ok().and_then(|g| g.get(key).cloned());
        if let Some(entry) = cached_opt
            && let Some(hit) = try_charge_cached_pure_conversion(
                &entry,
                &limits,
                Some(&active_quota),
            )?
        {
            if let Some(t0) = prof_start
                && let Ok(ret_str) = hit.to_dc_string()
            {
                let ret_chars: Vec<DcChar> = ret_str.chars().collect();
                record_dc_routine_invocation_profile(
                    routine_dc,
                    most_recent,
                    input_tokens,
                    &ret_chars,
                    t0.elapsed().as_nanos(),
                    entry.executed_instructions,
                );
            }
            if let Some(err_msg) =
                decode_dc_error_record_if_present(&hit, resolver)?
            {
                if routine_dc
                    == ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM
                {
                    bail!(
                        "Dc 2608 Convert Dc string to WASM failed: {err_msg}"
                    );
                }
                bail!("StageR 3 graph routine {routine_sh} failed: {err_msg}");
            }
            return Ok(Some(hit));
        }
    }

    let Some(mut session) =
        instantiate_graph_stager_dcs_routine_session_with_limits(
            routine_dc, &input_doc, resolver, limits,
        )?
    else {
        return Ok(None);
    };
    session.set_shared_task_quota(active_quota.clone())?;
    let output = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(active_quota.clone()),
    )?;
    let after_snap = active_quota.snapshot()?;
    let delta_instructions = after_snap
        .total_instructions_executed
        .saturating_sub(before_snap.total_instructions_executed);
    let delta_output_bytes = after_snap
        .cumulative_output_bytes
        .saturating_sub(before_snap.cumulative_output_bytes);
    if let Some(key) = cache_key
        && output.as_bytes().len() <= MAX_MEMOIZED_PURE_OUTPUT_BYTES
        && let Ok(peak_mem) = session.current_memory_pages()
    {
        let out_payload_len =
            output.as_bytes().len().saturating_sub(DCMM_HEADER_LEN);
        let entry = CachedPureWasmConversion {
            output_doc_bytes: std::sync::Arc::new(output.as_bytes().to_vec()),
            executed_instructions: delta_instructions,
            peak_memory_pages: peak_mem.max(64),
            peak_table_elements: session.current_table_elements(),
            max_step_output_bytes: out_payload_len.max(delta_output_bytes),
            total_output_payload_bytes: delta_output_bytes,
        };
        let map_lock = PURE_STAGER_DCS_ROUTINE_CACHE.get_or_init(|| {
            std::sync::Mutex::new(std::collections::HashMap::new())
        });
        if let Ok(mut guard) = map_lock.lock() {
            if guard.len() >= MAX_MEMOIZED_PURE_CACHE_ENTRIES {
                guard.clear();
            }
            guard.insert(key, entry);
        }
    }
    if let Some(t0) = prof_start
        && let Ok(ret_str) = output.to_dc_string()
    {
        let ret_chars: Vec<DcChar> = ret_str.chars().collect();
        record_dc_routine_invocation_profile(
            routine_dc,
            most_recent,
            input_tokens,
            &ret_chars,
            t0.elapsed().as_nanos(),
            delta_instructions,
        );
    }
    if let Some(err_msg) = decode_dc_error_record_if_present(&output, resolver)?
    {
        if routine_dc == ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM {
            bail!("Dc 2608 Convert Dc string to WASM failed: {err_msg}");
        }
        bail!("StageR 3 graph routine {routine_sh} failed: {err_msg}");
    }
    Ok(Some(output))
}

/// First immutable System-graph node ID whose `Dc 2608` (`Convert Dc string to
/// WASM`) supports pre-StageR-`Dc 2608` snapshots (`< l8589993123`) and
/// in-graph `Dc 1938` (`Resolve to pin`).
pub const PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID: u128 = 8_590_029_659;

/// Loads the frozen [`DatasetRuleResolver`](ctb_formats_dcdata::syntax::DatasetRuleResolver)
/// at [`PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`].
pub(crate) fn pre_dc_2608_bootstrap_syntax_resolver()
-> Result<std::sync::Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>> {
    ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
        PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID,
    )
}

/// Executes the System-graph StageR 3 implementation of `Dc 2608`
/// (`Convert Dc string to WASM`) via [`DcWasmSession`] with Option B
/// capability support (`Dc 1939` / `Dc 1940`), charging runtime execution to
/// `shared_quota`.
///
/// When `resolver`'s snapshot predates `Dc 2608` having an active StageR 3
/// decomposition (`< l8589993361`), instantiates the frozen `Dc 2608` WASM at
/// [`PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID`] while executing all `Dc 1939` /
/// `Dc 1940` capabilities strictly against `resolver`.
///
/// # Errors
/// Returns an error on bootstrap compilation failure, quota exhaustion
/// (`WasmResourceInterruption`), WASM runtime traps, or `Dc 552..Dc 553` error
/// records emitted by `Dc 2608`.
pub fn run_graph_stager_dc_2608_with_quota(
    call_tokens: &[DcChar],
    resolver: &dyn SyntaxRuleResolver,
    shared_quota: Option<SharedWasmTaskQuota>,
) -> Result<Option<DcMstring>> {
    const BOOTSTRAP_DC_2608_MAX_INSTRUCTIONS: u64 = 4_000_000_000;
    const BOOTSTRAP_DC_2608_MAX_MEMORY_PAGES: usize = 32768;
    const BOOTSTRAP_DC_2608_MAX_STEP_OUTPUT_BYTES: usize = 32 * 1024 * 1024;
    const BOOTSTRAP_DC_2608_MAX_SESSION_OUTPUT_BYTES: usize = 64 * 1024 * 1024;

    const FIRST_STAGER_DC_2608_PIN_NODE_ID: u128 = 8_589_993_123;

    let Some(sg) = resolver.seed_graph() else {
        return Ok(None);
    };
    let dc2608 = ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM;
    if sg
        .system_block_most_recent_node_id()
        .is_none_or(|pin| pin >= FIRST_STAGER_DC_2608_PIN_NODE_ID)
    {
        if let Some(wasm_shorthands) =
            resolver.resolve_wasm_definition_tokens(dc2608.to_u128())
        {
            let output = run_graph_wasm_tokens_on_dc_slice_with_quota(
                wasm_shorthands,
                call_tokens,
                resolver,
                shared_quota,
            )?;
            if let Some(err_msg) =
                decode_dc_error_record_if_present(&output, resolver)?
            {
                bail!("Dc 2608 Convert Dc string to WASM failed: {err_msg}");
            }
            return Ok(Some(output));
        }
        return run_graph_stager_dcs_routine_with_quota(
            dc2608,
            call_tokens,
            resolver,
            shared_quota,
        );
    }

    let boot_res = pre_dc_2608_bootstrap_syntax_resolver()?;
    let mut input_doc = DcMstring::new();
    for &tok in call_tokens {
        input_doc.push_char(tok);
    }
    // Reason for fallback: Direct un-metered host calls allocate a bounded
    // routine-step quota sufficient for frozen `Dc 2608` bootstrap execution.
    let active_quota = shared_quota.unwrap_or_else(|| {
        SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(
                    BOOTSTRAP_DC_2608_MAX_INSTRUCTIONS,
                )
                .with_max_memory_pages(BOOTSTRAP_DC_2608_MAX_MEMORY_PAGES)
                .with_max_step_output_bytes(
                    BOOTSTRAP_DC_2608_MAX_STEP_OUTPUT_BYTES,
                )
                .with_max_session_output_bytes(
                    BOOTSTRAP_DC_2608_MAX_SESSION_OUTPUT_BYTES,
                )
                .with_max_capability_payload_bytes(
                    BOOTSTRAP_DC_2608_MAX_STEP_OUTPUT_BYTES,
                ),
        )
    });
    let mut limits = active_quota.snapshot()?.active_limits;
    limits.max_capability_payload_bytes = limits
        .max_capability_payload_bytes
        .max(limits.max_step_output_bytes);
    let mut session = instantiate_graph_stager_dcs_routine_session_with_limits(
        ctb_formats_dcdata::dc::DC_CONVERT_DC_STRING_TO_WASM,
        &input_doc,
        boot_res.as_ref(),
        limits,
    )?
    .context("Missing Dc 2608 routine at PRE_DC_2608_BOOTSTRAP_PIN_NODE_ID")?;
    session.set_shared_task_quota(active_quota.clone())?;
    let output = super::run_wasm_session_pure_with_graph_capabilities(
        &mut session,
        resolver,
        Some(active_quota),
    )?;
    if let Some(err_msg) =
        decode_dc_error_record_if_present(&output, boot_res.as_ref())?
    {
        bail!("Dc 2608 Convert Dc string to WASM failed: {err_msg}");
    }
    Ok(Some(output))
}

/// Lowers and assembles the uninstrumented canonical `.wasm` bytes for a
/// discovered [`ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget`].
///
/// # Errors
/// Returns an error if `resolver` lacks a `SeedGraphIndex` or lowering/assembling
/// `target` fails.
pub fn compile_system_substitute_target_wasm_bytes(
    target: &ctb_formats_dcdata::seed_graph::SystemWasmSubstituteTarget,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    use ctb_formats_dcdata::seed_graph::{
        ActiveConverterBody, SystemWasmSubstituteTargetKind,
    };
    use ctb_storage_minimal::shorthand::DcShorthand;

    let sg = resolver
        .seed_graph()
        .context("Active SyntaxRuleResolver has no SeedGraphIndex")?;
    let target_dc = DcChar::from_u128(target.global_id);
    let wasm_bytes = match &target.kind {
        SystemWasmSubstituteTargetKind::SupervisorKernel => {
            let resolved = sg
                .resolve_trusted_system_supervisor_bootstrap_tokens(&[
                    target.subject,
                ])?;
            let mut sup_doc = DcMstring::new();
            for tok in &resolved.definition_tokens {
                sup_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
            }
            dcmstring_to_wasm_with_resolver(&sup_doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StandaloneWasm => {
            let (_, tokens) = sg
                .resolve_wasm_helper_shorthand(target.subject)?
                .with_context(|| {
                    format!(
                        "Target {} ({}) missing active standalone WASM decomposition",
                        target.subject, target.chunk_prefix
                    )
                })?;
            let doc =
                expand_graph_wasm_shorthands_to_dcmstring(tokens, resolver)?;
            dcmstring_to_wasm_with_resolver(&doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StandaloneWasmValueNode { node_id } => {
            let node = sg.get_active_node(*node_id).with_context(|| {
                format!(
                    "Standalone WASM value node l{node_id} ({}) missing from snapshot",
                    target.chunk_prefix
                )
            })?;
            let doc = expand_graph_wasm_shorthands_to_dcmstring(
                &node.tokens,
                resolver,
            )?;
            let default_res;
            let asm_res: &dyn SyntaxRuleResolver =
                if resolver.resolve_named_type("Routine").is_some() {
                    resolver
                } else {
                    default_res =
                        ctb_formats_dcdata::syntax::default_syntax_resolver();
                    default_res.as_ref()
                };
            dcmstring_to_wasm_with_resolver(&doc, asm_res)
        }
        SystemWasmSubstituteTargetKind::WasmConverter { src, dst } => {
            let steps = sg.list_all_active_converter_steps()?;
            let step = steps
                .into_iter()
                .find(|s| s.subject == target.subject)
                .with_context(|| {
                    format!(
                        "WASM converter {} ({} -> {}, {}) missing from System graph",
                        target.subject, src, dst, target.chunk_prefix
                    )
                })?;
            let ActiveConverterBody::Wasm(tokens) = step.body else {
                bail!(
                    "Converter {} ({}) is not a .WASM implementation",
                    target.subject,
                    target.chunk_prefix
                );
            };
            let doc =
                expand_graph_wasm_shorthands_to_dcmstring(tokens, resolver)?;
            dcmstring_to_wasm_with_resolver(&doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StageLConverter { .. }
        | SystemWasmSubstituteTargetKind::StageLRoutineBytes => {
            let stagel_src_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_MODULE.to_u128(),
            );
            let wasm_dst_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
            let bundled = cached_bundle_stagel_converter_entry_for_wasm(
                target_dc, sg, resolver,
            )?;
            let Some((_, stagel_to_wasm_tokens)) = sg
                .resolve_active_converter_routine(stagel_src_sh, wasm_dst_sh)?
            else {
                bail!(
                    "Missing active StageL -> WASM converter routine f1680 in System graph"
                );
            };
            let raw_wasm_doc = run_graph_wasm_tokens_on_dc_slice_with_quota(
                stagel_to_wasm_tokens,
                &bundled,
                resolver,
                Some(default_substitute_compiler_quota()),
            )?;
            assemble_compiled_wasm_doc(&raw_wasm_doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StageRConverter { .. }
        | SystemWasmSubstituteTargetKind::StageRRoutineBytes => {
            let stager_src_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
            );
            let wasm_dst_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
            let chain = sg
                .resolve_active_converter_chain(stager_src_sh, wasm_dst_sh)?
                .context(
                    "Missing active StageR 3 -> WASM converter chain in System graph",
                )?;
            let bundled_entry = bundle_routine_entry_in_graph(
                target_dc,
                Some(ctb_formats_dcdata::dc::DC_STAGEL_LIST_TYPE),
                sg,
                resolver,
            )?;
            let raw_wasm_doc =
                run_graph_converter_chain_on_prebundled_dc_slice_with_quota(
                    &chain,
                    &bundled_entry,
                    sg,
                    resolver,
                    None,
                )?;
            assemble_compiled_wasm_doc(&raw_wasm_doc, resolver)
        }
        SystemWasmSubstituteTargetKind::StageLRoutineDcs
        | SystemWasmSubstituteTargetKind::StageRRoutineDcs => {
            let compiled =
                compile_and_cache_graph_stager_dcs_routine_to_wasm_bytes(
                    target_dc,
                    sg,
                    resolver,
                )?
                .with_context(|| {
                    format!(
                        "Routine {} ({}) missing active decomposition in System graph",
                        target.subject, target.chunk_prefix
                    )
                })?;
            Ok(compiled.as_ref().clone())
        }
        SystemWasmSubstituteTargetKind::ComputableDcDocument => {
            let (_, doc_chars) = sg
                .resolve_computable_dc_document_decomposition_tokens(
                    target.subject,
                )?
                .with_context(|| {
                    format!(
                        "Computable Dc document {} ({}) missing active decomposition in System graph",
                        target.subject, target.chunk_prefix
                    )
                })?;
            let f1682_dc =
                DcChar::from_u128(DcShorthand::Format(1682).to_global_id()?);
            let sr3_mstr = run_graph_stager_dcs_routine_with_quota(
                f1682_dc,
                &doc_chars,
                resolver,
                None,
            )?
            .context(
                "Missing active f1682 (Dc string to StageR 3 Dcs) routine in System graph",
            )?;
            let sr3_chars: Vec<DcChar> =
                sr3_mstr.to_dc_string()?.chars().collect();
            let stager_src_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_STAGER_MODULE.to_u128(),
            );
            let wasm_dst_sh = DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
            let chain = sg
                .resolve_active_converter_chain(stager_src_sh, wasm_dst_sh)?
                .context(
                    "Missing active StageR 3 -> WASM converter chain in System graph",
                )?;
            let raw_wasm_doc = run_graph_converter_chain_on_dc_slice_with_quota(
                &chain,
                &sr3_chars,
                sg,
                resolver,
                None,
            )?;
            assemble_compiled_wasm_doc(&raw_wasm_doc, resolver)
        }
    }?;
    #[cfg(any(test, feature = "wasm-substitutes"))]
    if let Ok(Some(desc)) = lookup_graph_target_substitute_any_backend(sg, target)
    {
        let wasm_sha256: [u8; 32] = Sha256::digest(&wasm_bytes).into();
        ctb_wasm_substitute_rt::register_substitute_wasm_sha256_alias(
            desc,
            wasm_sha256,
        );
    }
    Ok(wasm_bytes)
}

/// Lowers and assembles the uninstrumented canonical `.wasm` bytes for a
/// discovered [`ctb_formats_dcdata::seed_graph::GraphWasmSubstituteSnapshot`]
/// reconstructed at `snapshot.pin_node_id` from an ordered `LedgerNode` slice.
///
/// If `snapshot.is_head` is `false` and a superseded/retracted historical draft
/// fails compilation, logs a warning and returns `Ok(None)` rather than failing
/// the entire substitute bundle.
///
/// # Errors
/// Returns an error if `snapshot.is_head` fails compilation or if reconstructing
/// the base resolver fails.
pub fn compile_graph_substitute_snapshot_wasm_bytes(
    ordered_nodes: &[ctb_formats_dcdata::graph_ledger::LedgerNode],
    snapshot: &ctb_formats_dcdata::seed_graph::GraphWasmSubstituteSnapshot,
) -> Result<Option<Vec<u8>>> {
    let mut cache = std::collections::BTreeMap::new();
    compile_graph_substitute_snapshot_wasm_bytes_with_cache(
        ordered_nodes,
        snapshot,
        &mut cache,
    )
}

/// Like [`compile_graph_substitute_snapshot_wasm_bytes`], reusing reconstructed
/// `SeedGraphIndex` + `DatasetRuleResolver` snapshots across calls that share `pin_node_id`.
///
/// # Errors
/// Returns an error if `snapshot.is_head` fails compilation or if reconstructing
/// the base resolver fails.
pub fn compile_graph_substitute_snapshot_wasm_bytes_with_cache(
    ordered_nodes: &[ctb_formats_dcdata::graph_ledger::LedgerNode],
    snapshot: &ctb_formats_dcdata::seed_graph::GraphWasmSubstituteSnapshot,
    resolver_cache: &mut std::collections::BTreeMap<
        u128,
        Option<std::sync::Arc<ctb_formats_dcdata::syntax::DatasetRuleResolver>>,
    >,
) -> Result<Option<Vec<u8>>> {
    use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
    use ctb_formats_dcdata::syntax::DatasetRuleResolver;
    use ctb_storage_minimal::global_graph_layout::{
        SYSTEM_REGION_END, SYSTEM_REGION_START,
    };

    let resolver_arc = if let Some(cached) =
        resolver_cache.get(&snapshot.pin_node_id)
    {
        match cached {
            Some(r) => std::sync::Arc::clone(r),
            None => return Ok(None),
        }
    } else if ordered_nodes.last().map(|n| n.id) == Some(snapshot.pin_node_id)
        && let Ok(shared_sg) = SeedGraphIndex::shared()
        && shared_sg.system_block_most_recent_node_id()
            == Some(snapshot.pin_node_id)
        && let Ok(shared_res) = DatasetRuleResolver::load_from_seed_graph()
    {
        let arc = std::sync::Arc::new(shared_res);
        resolver_cache
            .insert(snapshot.pin_node_id, Some(std::sync::Arc::clone(&arc)));
        arc
    } else {
        let prefix_end =
            ordered_nodes.partition_point(|n| n.id <= snapshot.pin_node_id);
        let prefix = ordered_nodes
            .get(..prefix_end)
            .context("Snapshot pin_node_id partition_point out of bounds")?
            .to_vec();
        let sg = if (SYSTEM_REGION_START..=SYSTEM_REGION_END)
            .contains(&snapshot.pin_node_id)
        {
            SeedGraphIndex::from_bundled_nodes_at_most_recent(
                prefix,
                snapshot.pin_node_id,
            )
        } else {
            SeedGraphIndex::from_nodes_at_most_recent(
                prefix,
                snapshot.pin_node_id,
            )
        };
        let sg_arc = std::sync::Arc::new(sg);
        let wasm_begin_sh =
            ctb_storage_minimal::shorthand::DcShorthand::from_global_id(
                ctb_formats_dcdata::dc::DC_BEGIN_WASM_PROGRAM.to_u128(),
            );
        let resolver_res: Result<DatasetRuleResolver> =
            match sg_arc.decode_syntax_rule_for_subject(wasm_begin_sh) {
                Ok(Some(_)) => DatasetRuleResolver::from_seed_graph_arc(
                    std::sync::Arc::clone(&sg_arc),
                ),
                Ok(None) => {
                    let mut base = DatasetRuleResolver::load_from_seed_graph()?;
                    base.set_seed_graph(std::sync::Arc::clone(&sg_arc));
                    Ok(base)
                }
                Err(err) => Err(err),
            };
        match resolver_res {
            Ok(r) => {
                const MAX_LIVE_CACHED_RESOLVERS: usize =
                    if cfg!(target_pointer_width = "32") {
                        1
                    } else {
                        2
                    };
                while resolver_cache.values().filter(|v| v.is_some()).count()
                    >= MAX_LIVE_CACHED_RESOLVERS
                {
                    let evict_key = resolver_cache
                        .iter()
                        .filter(|&(&k, v)| {
                            v.is_some() && k != snapshot.pin_node_id
                        })
                        .max_by_key(|&(&k, _)| k.abs_diff(snapshot.pin_node_id))
                        .map(|(&k, _)| k);
                    let Some(key) = evict_key else {
                        break;
                    };
                    resolver_cache.remove(&key);
                }
                let arc = std::sync::Arc::new(r);
                resolver_cache.insert(
                    snapshot.pin_node_id,
                    Some(std::sync::Arc::clone(&arc)),
                );
                arc
            }
            Err(err) if !snapshot.is_head => {
                warn_fmt!(
                    "Skipping historical substitute snapshot {} at l{} ({}): resolver build failed: {err:#}",
                    snapshot.target.subject,
                    snapshot.pin_node_id,
                    snapshot.target.chunk_prefix
                );
                resolver_cache.insert(snapshot.pin_node_id, None);
                return Ok(None);
            }
            Err(err) => return Err(err),
        }
    };
    match compile_system_substitute_target_wasm_bytes(
        &snapshot.target,
        resolver_arc.as_ref(),
    ) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if !snapshot.is_head => {
            warn_fmt!(
                "Skipping historical substitute snapshot {} at l{} ({}): {err:#}",
                snapshot.target.subject,
                snapshot.pin_node_id,
                snapshot.target.chunk_prefix
            );
            Ok(None)
        }
        Err(err) => Err(err),
    }
}

/// Lowers and assembles the uninstrumented canonical `.wasm` bytes for a
/// System-graph substitute target identified by its [`ctb_storage_minimal::shorthand::DcShorthand`].
///
/// # Errors
/// Returns an error if `subject` is not a discovered runnable target in `resolver`,
/// `resolver` lacks a `SeedGraphIndex`, or lowering/assembling the target fails.
pub fn compile_system_subject_wasm_bytes(
    subject: ctb_storage_minimal::shorthand::DcShorthand,
    resolver: &dyn SyntaxRuleResolver,
) -> Result<Vec<u8>> {
    let sg = resolver
        .seed_graph()
        .context("Active SyntaxRuleResolver has no SeedGraphIndex")?;
    let matched = sg
        .discover_system_wasm_substitute_target_for_subject(subject)?
        .with_context(|| {
            format!("Unknown System WASM substitute subject {subject}")
        })?;
    compile_system_substitute_target_wasm_bytes(&matched, resolver)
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

    fn i32_type_dc() -> DcChar {
        DcChar::from_u128(FormatId::I32.dc_id().unwrap())
    }

    fn wasm_try_table_doc(catches: &[Vec<i64>]) -> Result<DcMstring> {
        let mut doc = DcMstring::new();
        for token in [678, 316, 310, 275] {
            doc.push_char(DcChar::from_short(token));
        }
        for (position, fields) in catches.iter().enumerate() {
            if position != 0 {
                doc.push_char(DcChar::from_short(312));
            }
            doc.push_char(DcChar::from_short(310));
            doc.push_char(DcChar::from_short(275));
            for (field_position, field) in fields.iter().enumerate() {
                if field_position != 0 {
                    doc.push_char(DcChar::from_short(312));
                }
                field.encode_dc_mixed(&mut doc)?;
            }
            doc.push_char(DcChar::from_short(311));
        }
        for token in [311, 648, 658] {
            doc.push_char(DcChar::from_short(token));
        }
        Ok(doc)
    }

    #[crate::ctb_test]
    fn test_wasm_try_table_catch_records() -> Result<()> {
        let resolver = default_syntax_resolver();
        let doc = wasm_try_table_doc(&[
            vec![0, 128, 300],
            vec![1, 2, 3],
            vec![2, 4],
            vec![3, 5],
        ])?;
        DcDocumentNavigator::from_mstr(&doc).validate_document_strict()?;
        assert_eq!(
            assemble_wasm_instructions(&doc, resolver.as_ref())?,
            vec![
                0x1f, 0x40, 4, 0, 0x80, 1, 0xac, 2, 1, 2, 3, 2, 4, 3, 5, 1,
                0x0b
            ]
        );
        assert_eq!(
            assemble_wasm_instructions(
                &wasm_try_table_doc(&[])?,
                resolver.as_ref()
            )?,
            vec![0x1f, 0x40, 0, 1, 0x0b]
        );
        for fields in [
            vec![],
            vec![4, 0],
            vec![0, 1],
            vec![1, 1, 2, 3],
            vec![2, 1, 2],
            vec![3],
            vec![0, -1, 0],
            vec![2, 4_294_967_296],
        ] {
            let malformed = wasm_try_table_doc(&[fields])?;
            assert!(
                DcDocumentNavigator::from_mstr(&malformed)
                    .validate_document_strict()
                    .is_err()
            );
            assert!(
                assemble_wasm_instructions(&malformed, resolver.as_ref())
                    .is_err()
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_wasm_instruction_operand_grammar() -> Result<()> {
        let resolver = default_syntax_resolver();
        for opener in [649, 650, 651, 1927] {
            for operand_count in 0..=2 {
                let mut doc = DcMstring::new();
                doc.push_char(DcChar::from_short(opener));
                if opener != 1927 {
                    doc.push_char(DcChar::from_short(316));
                }
                doc.push_char(DcChar::from_short(679));
                for _ in 0..operand_count {
                    0u32.encode_dc_mixed(&mut doc)?;
                }
                let closer = if opener == 1927 { 1928 } else { 658 };
                doc.push_char(DcChar::from_short(closer));
                assert_eq!(
                    DcDocumentNavigator::from_mstr(&doc)
                        .validate_document_strict()
                        .is_ok(),
                    operand_count == 1,
                    "opener {opener}, operand count {operand_count}"
                );
            }
        }
        for sequence in [
            vec![653],
            vec![1158],
            vec![652],
            vec![649, 316, 652, 658],
            vec![650, 316, 652, 658],
            vec![651, 316, 652, 652, 658],
        ] {
            let mut doc = DcMstring::new();
            for token in sequence {
                doc.push_char(DcChar::from_short(token));
            }
            assert!(
                assemble_wasm_instructions(&doc, resolver.as_ref()).is_err()
            );
        }
        let mut valid_if = DcMstring::new();
        for token in [651, 316, 648, 652, 648, 658] {
            valid_if.push_char(DcChar::from_short(token));
        }
        DcDocumentNavigator::from_mstr(&valid_if).validate_document_strict()?;
        assert_eq!(
            assemble_wasm_instructions(&valid_if, resolver.as_ref())?,
            vec![4, 0x40, 1, 5, 1, 0x0b]
        );
        assert!(
            resolver
                .matches_script(".WASM GC", DcChar::from_short(903).to_u128())
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_wasm_blocktype_indices() -> Result<()> {
        let resolver = default_syntax_resolver();
        for (index, expected) in [
            (0u32, vec![0x00]),
            (63, vec![0x3f]),
            (64, vec![0xc0, 0x00]),
            (127, vec![0xff, 0x00]),
            (u32::MAX, vec![0xff, 0xff, 0xff, 0xff, 0x0f]),
        ] {
            let mut doc = DcMstring::new();
            index.encode_dc_mixed(&mut doc)?;
            let dc_string = doc.to_dc_string_with_policy_and_resolver(
                &DcProjectionPolicy::strict(),
                resolver.as_ref(),
            )?;
            let tokens: Vec<_> = dc_string.chars().collect();
            let mut cursor = TokenCursor::new(&tokens, resolver.as_ref());
            let mut encoded = Vec::new();
            cursor.emit_blocktype(&mut encoded)?;
            assert_eq!(encoded, expected);
            assert!(cursor.is_eof());
            for (opener, opcode) in [(649, 2), (650, 3), (651, 4)] {
                let mut block = DcMstring::new();
                block.push_char(DcChar::from_short(opener));
                index.encode_dc_mixed(&mut block)?;
                block.push_char(DcChar::from_short(658));
                DcDocumentNavigator::from_mstr(&block)
                    .validate_document_strict()?;
                let mut expected_block = vec![opcode];
                expected_block.extend_from_slice(&expected);
                expected_block.push(0x0b);
                assert_eq!(
                    assemble_wasm_instructions(&block, resolver.as_ref())?,
                    expected_block
                );
            }
        }
        for index in [-1i64, 4_294_967_296] {
            let mut doc = DcMstring::new();
            index.encode_dc_mixed(&mut doc)?;
            let dc_string = doc.to_dc_string_with_policy_and_resolver(
                &DcProjectionPolicy::strict(),
                resolver.as_ref(),
            )?;
            let tokens: Vec<_> = dc_string.chars().collect();
            let mut cursor = TokenCursor::new(&tokens, resolver.as_ref());
            assert!(cursor.emit_blocktype(&mut Vec::new()).is_err());
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_zero_table_opcode_arithmetic_across_all_five_pages() -> Result<()> {
        let resolver = default_syntax_resolver();

        // Page 0: Dc 647 (0x00 unreachable) .. Dc 753 (0x6A i32.add)
        assert_eq!(
            decode_wasm_opcode(DcChar::from_short(647), resolver.as_ref()),
            Some((None, 0x00))
        );
        assert_eq!(
            decode_wasm_opcode(DcChar::from_short(753), resolver.as_ref()),
            Some((None, 0x6A))
        );

        // 0xFB page: Dc 903 (0xFB 0x00 struct.new)
        assert_eq!(
            decode_wasm_opcode(DcChar::from_short(903), resolver.as_ref()),
            Some((Some(0xFB), 0x00))
        );

        // 0xFC page: Dc 1159 (0xFC 0x00 i32.trunc_sat_f32_s)
        assert_eq!(
            decode_wasm_opcode(DcChar::from_short(1159), resolver.as_ref()),
            Some((Some(0xFC), 0x00))
        );

        // 0xFD page 0: Dc 1415 (0xFD 0x00 v128.load)
        assert_eq!(
            decode_wasm_opcode(DcChar::from_short(1415), resolver.as_ref()),
            Some((Some(0xFD), 0x00))
        );

        // 0xFD page 1: Dc 1671 (0xFD 0x100 i8x16.relaxed_swizzle)
        assert_eq!(
            decode_wasm_opcode(DcChar::from_short(1671), resolver.as_ref()),
            Some((Some(0xFD), 0x100))
        );

        // Non-WASM Dc returns None
        assert_eq!(
            decode_wasm_opcode(DcChar::from_short(1927), resolver.as_ref()),
            None
        );
        Ok(())
    }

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
    fn test_dc_wasm_session_pure_conversion_and_stage1_evaluator() -> Result<()>
    {
        use crate::{
            DcExpressionEvaluator, DefaultDcExpressionEvaluator,
            SyntaxRuntimeResolver, ValueRequirement,
        };
        use ctb_storage_minimal::shorthand::DcShorthand;

        let i32_dc = i32_type_dc();

        // Build a standalone `wasm_routine` `() -> i32` that performs a zero-copy slice:
        // skips the first 4-byte short Dc token at `input_ptr` (`0..4`):
        //   output_ptr (addr 8) = i32.load(0) + 4
        //   output_len (addr 12) = i32.load(4) - 4
        //   return 0 (WasmStepStatus::Complete)
        let mut routine_doc = DcMstring::new();
        routine_doc.push_char(DcChar::from_short(260)); // Begin literal value
        routine_doc.push_char(DcChar::from_short(262)); // Begin type definition
        routine_doc.push_char(DcChar::from_short(280)); // Routine
        routine_doc.push_char(i32_dc); // returnType = i32
        routine_doc.push_char(DcChar::from_short(263)); // End type definition

        // addr 8 = i32.load(0) + 4
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 8
        i32::encode_dc_mixed(&8, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687)); // i32.load (memidx=0, align=2, offset=0)
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 4
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(753)); // i32.add
        routine_doc.push_char(DcChar::from_short(701)); // i32.store (memidx=0, align=2, offset=0)
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        // addr 12 = i32.load(4) - 4
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 12
        i32::encode_dc_mixed(&12, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 4
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687)); // i32.load
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 4
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(754)); // i32.sub
        routine_doc.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        // return 0 (Complete)
        routine_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(261)); // End literal value

        // Input: [Dc 256,Dc 517] -> stripping the first 2-byte short Dc (256) yields [Dc 517]
        let mut input = DcMstring::new();
        input.push_char(DcChar::from_short(256));
        input.push_char(DcChar::from_short(517));

        let output = run_dc_wasm_pure_conversion(&routine_doc, &input)?;
        let out_str = output.to_dc_string()?;
        let out_chars: Vec<DcChar> = out_str.chars().collect();
        assert_eq!(out_chars, vec![DcChar::from_short(517)]);

        // Register this `.WASM` routine on a custom token in `SyntaxRuntimeResolver` and verify
        // Stage 1 evaluation in `DefaultDcExpressionEvaluator`.
        let mut resolver =
            SyntaxRuntimeResolver::new(default_syntax_resolver().clone());
        let routine_shorthands: Vec<DcShorthand> = routine_doc
            .to_dc_string()?
            .chars()
            .map(|ch| DcShorthand::from_global_id(ch.to_u128()))
            .collect();
        let custom_op = DcChar::from_short(3916);
        resolver.register_wasm_definition(
            custom_op.to_u128(),
            routine_shorthands.clone(),
        );

        let evaluator = DefaultDcExpressionEvaluator;
        let call_tokens = vec![custom_op, DcChar::from_short(517)];
        let spliced = evaluator
            .eval_stream_splice(&call_tokens, &resolver)?
            .expect("Expected WASM splice evaluation");
        assert_eq!(spliced, vec![DcChar::from_short(517)]);
        assert!(resolver.is_splice_trigger_token(custom_op.to_u128()));

        let say = DcChar::from_short(256);
        let say_alias = DcChar::from_short(3917);
        resolver.register_equivalence(say_alias.to_u128(), say.to_u128());
        resolver.register_wasm_definition(say.to_u128(), routine_shorthands);
        for token in [say, say_alias] {
            assert!(resolver.is_splice_trigger_token(token.to_u128()));
            let call = [token, DcChar::from_short(517)];
            assert_eq!(
                evaluator
                    .eval_stream_splice(&call, &resolver)?
                    .context("Missing graph-defined output")?,
                vec![DcChar::from_short(517)]
            );
            let result = evaluator
                .eval_expression_for_requirement(
                    &call,
                    &ValueRequirement::NamedConstruct {
                        name: "boolean",
                        subtype: None,
                    },
                    &resolver,
                )?
                .context("Missing graph-defined result")?;
            let crate::DcEvaluatedValue::Document(document) = result else {
                bail!("Expected an evaluated document result");
            };
            assert_eq!(
                document.to_dc_string()?.chars().collect::<Vec<_>>(),
                vec![DcChar::from_short(517)]
            );
        }

        let eval_val = evaluator
            .eval_expression_for_requirement(
                &call_tokens,
                &ValueRequirement::NamedConstruct {
                    name: "boolean",
                    subtype: None,
                },
                &resolver,
            )?
            .expect("Expected WASM requirement evaluation");
        let crate::DcEvaluatedValue::Document(doc) = eval_val else {
            bail!("Expected DcEvaluatedValue::Document");
        };
        assert_eq!(
            doc.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_short(517)]
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_dc_wasm_session_yield_frame_and_capability_rejection() -> Result<()>
    {
        let i32_dc = i32_type_dc();

        // Build a routine that checks a counter at address 64:
        // - If mem[64] == 0: sets mem[64] = 1, points output at input_ptr..input_ptr+input_len, returns 1 (YieldFrame)
        // - Else: points output at input_ptr..input_ptr+input_len, returns 0 (Complete)
        let mut routine_doc = DcMstring::new();
        routine_doc.push_char(DcChar::from_short(260));
        routine_doc.push_char(DcChar::from_short(262));
        routine_doc.push_char(DcChar::from_short(280));
        routine_doc.push_char(i32_dc);
        routine_doc.push_char(DcChar::from_short(263));

        // Copy input_ptr (0) -> output_ptr (8) and input_len (4) -> output_len (12)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;

        // Check mem[64] == 0 (`i32.eqz` = Dc 716 = 647 + 0x45)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(716)); // i32.eqz
        routine_doc.push_char(DcChar::from_short(651)); // WASM if (result i32)
        routine_doc.push_char(i32_dc);
        // then: mem[64] = 1; return 1 (YieldFrame)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(652)); // WASM else
        // else: return 0 (Complete)
        routine_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_doc)?;
        routine_doc.push_char(DcChar::from_short(658)); // WASM end
        routine_doc.push_char(DcChar::from_short(261));

        let mut input = DcMstring::new();
        input.push_char(DcChar::from_short(517));

        // Pure conversion concatenates the yielded frame and final Complete output: [517, 517]
        let combined = run_dc_wasm_pure_conversion(&routine_doc, &input)?;
        let chars: Vec<DcChar> = combined.to_dc_string()?.chars().collect();
        assert_eq!(
            chars,
            vec![DcChar::from_short(517), DcChar::from_short(517)]
        );

        // Capability request (status = 2) must be rejected by pure conversion
        let mut cap_routine = DcMstring::new();
        cap_routine.push_char(DcChar::from_short(260));
        cap_routine.push_char(DcChar::from_short(262));
        cap_routine.push_char(DcChar::from_short(280));
        cap_routine.push_char(i32_dc);
        cap_routine.push_char(DcChar::from_short(263));
        cap_routine.push_char(DcChar::from_short(712)); // i32.const 2 (RequestCapability)
        i32::encode_dc_mixed(&2, &mut cap_routine)?;
        cap_routine.push_char(DcChar::from_short(261));

        assert!(run_dc_wasm_pure_conversion(&cap_routine, &input).is_err());
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate1_wasm_transitive_snapshot_isolation_and_supersedence()
    -> Result<()> {
        use ctb_formats_dcdata::ctbnbdl::LedgerNode;
        use ctb_formats_dcdata::seed_graph::SeedGraphIndex;
        use ctb_storage_minimal::shorthand::DcShorthand;
        use std::sync::Arc;

        let i32_dc = i32_type_dc();
        // Build two WASM routines for `run_graph_wasm_tokens_on_dc_slice`:
        // - `routine_v1` sets `output_ptr = mem[0]` and `output_len = 0` (emits empty output), returning 0 (`Complete`).
        // - `routine_v2_doc` copies `input_ptr (mem[0]) -> output_ptr (mem[8])` and `input_len (mem[4]) -> output_len (mem[12])`
        //   (echoing the input slice `[518]`), returning 0 (`Complete`).
        let mut routine_v1 = DcMstring::new();
        routine_v1.push_char(DcChar::from_short(260));
        routine_v1.push_char(DcChar::from_short(262));
        routine_v1.push_char(DcChar::from_short(280));
        routine_v1.push_char(i32_dc);
        routine_v1.push_char(DcChar::from_short(263));
        // mem[8] = mem[0]
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        u32::encode_dc_mixed(&2, &mut routine_v1)?;
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        u32::encode_dc_mixed(&2, &mut routine_v1)?;
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        // mem[12] = 0
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        u32::encode_dc_mixed(&2, &mut routine_v1)?;
        u32::encode_dc_mixed(&0, &mut routine_v1)?;
        // return 0 (Complete)
        routine_v1.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v1)?;
        routine_v1.push_char(DcChar::from_short(261));

        let v1_shorthands: Vec<DcShorthand> = routine_v1
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let mut routine_v2_doc = DcMstring::new();
        routine_v2_doc.push_char(DcChar::from_short(260));
        routine_v2_doc.push_char(DcChar::from_short(262));
        routine_v2_doc.push_char(DcChar::from_short(280));
        routine_v2_doc.push_char(i32_dc);
        routine_v2_doc.push_char(DcChar::from_short(263));
        // mem[8] = mem[0]
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        // mem[12] = mem[4]
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&2, &mut routine_v2_doc)?;
        u32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        // return 0 (Complete)
        routine_v2_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut routine_v2_doc)?;
        routine_v2_doc.push_char(DcChar::from_short(261));

        let v2_shorthands: Vec<DcShorthand> = routine_v2_doc
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        // System node IDs:
        // - `node_c_v1` (8_589_934_600): routine v1 (emits 517)
        // - `node_b` (8_589_934_601): transitive wrapper pointing to `Long(node_c_v1)`
        // - `node_a` (8_589_934_602): outer wrapper pointing to `Long(node_b)`
        // - `node_c_v2` (8_589_934_603): routine v2 (emits 518)
        // - `node_supersede_v1` (8_589_934_604): `591 l<node_c_v2> l<node_c_v1>` (`Supersedes`)
        // - `node_retracted` (8_589_934_605): routine v1
        // - `pin_id` (8_589_934_606): `592 615 l<node_retracted>` (`Retracts`)
        // - `node_c_v3` (8_589_934_607): routine v1 AFTER `pin_id`
        // - `node_supersede_v2` (8_589_934_608): `591 l<node_c_v3> l<node_c_v2>` AFTER `pin_id`
        let node_c_v1 = 8_589_934_600_u128;
        let node_b = 8_589_934_601_u128;
        let node_a = 8_589_934_602_u128;
        let node_c_v2 = 8_589_934_603_u128;
        let node_supersede_v1 = 8_589_934_604_u128;
        let node_retracted = 8_589_934_605_u128;
        let pin_id = 8_589_934_606_u128;
        let node_c_v3 = 8_589_934_607_u128;
        let node_supersede_v2 = 8_589_934_608_u128;

        let nodes = vec![
            LedgerNode {
                id: node_c_v1,
                tokens: v1_shorthands.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: node_b,
                tokens: vec![DcShorthand::Long(node_c_v1)],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: node_a,
                tokens: vec![DcShorthand::Long(node_b)],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: node_c_v2,
                tokens: v2_shorthands,
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: node_supersede_v1,
                tokens: vec![
                    DcShorthand::Short(591),
                    DcShorthand::Long(node_c_v2),
                    DcShorthand::Long(node_c_v1),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: node_retracted,
                tokens: v1_shorthands.clone(),
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: pin_id,
                tokens: vec![
                    DcShorthand::Short(592),
                    DcShorthand::Short(615),
                    DcShorthand::Long(node_retracted),
                ],
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: node_c_v3,
                tokens: v1_shorthands,
                comment: String::new(),
                created_ns: None,
            },
            LedgerNode {
                id: node_supersede_v2,
                tokens: vec![
                    DcShorthand::Short(591),
                    DcShorthand::Long(node_c_v3),
                    DcShorthand::Long(node_c_v2),
                ],
                comment: String::new(),
                created_ns: None,
            },
        ];

        let sg_pinned =
            Arc::new(SeedGraphIndex::from_nodes_at_most_recent(nodes, pin_id));
        let mut res_pinned =
            (**ctb_formats_dcdata::syntax::default_syntax_resolver()).clone();
        res_pinned.set_seed_graph(sg_pinned);

        // 1. Transitive expansion `node_a -> node_b -> node_c_v1` resolves `node_c_v1`
        //    through `Dc 591 "Supersedes"` to `node_c_v2` (emitting 518) while ignoring
        //    `node_c_v3 > pin_id`.
        let input_slice = [DcChar::from_short(518)];
        let out = run_graph_wasm_tokens_on_dc_slice(
            &[DcShorthand::Long(node_a)],
            &input_slice,
            &res_pinned,
        )?;
        let out_chars: Vec<DcChar> = out.to_dc_string()?.chars().collect();
        assert_eq!(out_chars, vec![DcChar::from_short(518)]);

        // 2. Referencing `node_c_v3` (`> pin_id`) fails with an explicit snapshot error.
        let err_future = run_graph_wasm_tokens_on_dc_slice(
            &[DcShorthand::Long(node_c_v3)],
            &[],
            &res_pinned,
        )
        .expect_err("Reference to node newer than pin must fail");
        assert!(
            err_future.to_string().contains(&format!("l{node_c_v3}"))
                && err_future.to_string().contains(&format!("l{pin_id}")),
            "Unexpected error for out-of-snapshot node: {err_future}"
        );

        // 3. Referencing `node_retracted` (retracted at `pin_id`) fails with an explicit error.
        let err_retracted = run_graph_wasm_tokens_on_dc_slice(
            &[DcShorthand::Long(node_retracted)],
            &[],
            &res_pinned,
        )
        .expect_err("Reference to retracted node must fail");
        assert!(
            err_retracted
                .to_string()
                .contains(&format!("l{node_retracted}")),
            "Unexpected error for retracted node: {err_retracted}"
        );

        // 4. Referencing unsupported graph blocks fails with an explicit unsupported-block error.
        for bad_block_id in [4_294_967_296_u128, 12_884_901_888_u128] {
            let err_block = run_graph_wasm_tokens_on_dc_slice(
                &[DcShorthand::Long(bad_block_id)],
                &[],
                &res_pinned,
            )
            .expect_err("Reference to unsupported block must fail");
            assert!(
                err_block.to_string().contains("unsupported graph block"),
                "Unexpected error for unsupported block {bad_block_id}: {err_block}"
            );
        }

        let chain_start =
            ctb_storage_minimal::global_graph_layout::SYSTEM_REGION_START;
        let mut chain_nodes = Vec::new();
        for index in 0..4096_u128 {
            chain_nodes.push(LedgerNode {
                id: chain_start.saturating_add(index),
                tokens: if index == 4095 {
                    vec![DcShorthand::Unicode(65)]
                } else {
                    vec![DcShorthand::Long(
                        chain_start.saturating_add(index).saturating_add(1),
                    )]
                },
                comment: String::new(),
                created_ns: None,
            });
        }
        let mut chain_resolver = res_pinned.clone();
        chain_resolver
            .set_seed_graph(Arc::new(SeedGraphIndex::from_nodes(chain_nodes)));
        let mut chain_output = DcMstring::new();
        expand_graph_wasm_shorthands(
            &[DcShorthand::Long(chain_start)],
            &chain_resolver,
            &mut chain_output,
        )?;
        assert_eq!(
            chain_output.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(65)],
        );
        assert!(
            expand_graph_wasm_shorthands(
                &[DcShorthand::Short(255)],
                &chain_resolver,
                &mut DcMstring::new(),
            )
            .is_err()
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_wasm_intra_step_instruction_compute_quota_stops_tight_loop()
    -> Result<()> {
        let looping_start = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01,
            0x60, 0x00, 0x00, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00,
            0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y',
            0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x08, 0x01,
            0x00, 0x0a, 0x09, 0x01, 0x07, 0x00, 0x03, 0x40, 0x0c, 0x00, 0x0b,
            0x0b,
        ];
        let start_error = DcWasmSession::from_wasm_bytes_with_limits(
            &looping_start,
            &DcMstring::new(),
            None,
            DcWasmResourceLimits::default().with_max_instructions_per_step(400),
        )
        .err()
        .expect("Looping start function must exhaust bootstrap compute_quota");
        assert_eq!(
            start_error.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                limit: 400
            }),
        );
        let i32_dc = i32_type_dc();
        // Build a tight infinite loop inside a single `step()` call:
        // `loop (empty blocktype: Dc 316 = 0x40) br 0 end i32.const 0`
        let mut loop_doc = DcMstring::new();
        loop_doc.push_char(DcChar::from_short(260));
        loop_doc.push_char(DcChar::from_short(262));
        loop_doc.push_char(DcChar::from_short(280));
        loop_doc.push_char(i32_dc);
        loop_doc.push_char(DcChar::from_short(263));
        loop_doc.push_char(DcChar::from_short(650)); // WASM loop (0x03)
        loop_doc.push_char(DcChar::from_short(316)); // empty blocktype (Dc 316 -> 0x40)
        loop_doc.push_char(DcChar::from_short(659)); // WASM br (0x0C)
        u32::encode_dc_mixed(&0, &mut loop_doc)?;
        loop_doc.push_char(DcChar::from_short(658)); // WASM end (0x0B)
        loop_doc.push_char(DcChar::from_short(712)); // WASM i32.const 0
        i32::encode_dc_mixed(&0, &mut loop_doc)?;
        loop_doc.push_char(DcChar::from_short(261));

        let input = DcMstring::new();
        let limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(400);
        let mut session = DcWasmSession::from_dc_wasm(&loop_doc, &input, None)?
            .with_resource_limits(limits);

        let err = session
            .step()
            .expect_err("Tight infinite WASM loop must exhaust compute quota");
        let interruption = err
            .downcast_ref::<WasmResourceInterruption>()
            .expect("Error must downcast to WasmResourceInterruption");
        assert_eq!(
            interruption,
            &WasmResourceInterruption::ComputeQuotaExhausted { limit: 400 }
        );
        assert_eq!(
            session.last_resource_interruption(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                limit: 400
            })
        );
        assert_eq!(session.last_step_instructions(), 400);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_wasm_start_section_runs_once_without_export_conventions()
    -> Result<()> {
        for has_start in [false, true] {
            let mut wasm = vec![
                0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08,
                0x02, 0x60, 0x00, 0x00, 0x60, 0x00, 0x01, 0x7f, 0x03, 0x03,
                0x02, 0x00, 0x01, 0x05, 0x03, 0x01, 0x00, 0x01, 0x06, 0x06,
                0x01, 0x7f, 0x01, 0x41, 0x00, 0x0b, 0x07, 0x1a, 0x03, 0x06,
                b'm', b'e', b'm', b'o', b'r', b'y', 0x02, 0x00, 0x04, b'm',
                b'a', b'i', b'n', 0x00, 0x01, 0x06, b'_', b's', b't', b'a',
                b'r', b't', 0x00, 0x00,
            ];
            if has_start {
                wasm.extend_from_slice(&[0x08, 0x01, 0x00]);
            }
            wasm.extend_from_slice(&[
                0x0a, 0x19, 0x02, 0x09, 0x00, 0x23, 0x00, 0x41, 0x01, 0x6a,
                0x24, 0x00, 0x0b, 0x0d, 0x00, 0x23, 0x00, 0x41,
            ]);
            wasm.push(u8::from(has_start));
            wasm.extend_from_slice(&[
                0x47, 0x04, 0x40, 0x00, 0x0b, 0x41, 0x00, 0x0b,
            ]);
            let mut session =
                DcWasmSession::from_wasm_bytes(&wasm, &DcMstring::new(), None)?;
            assert!(matches!(session.step()?, WasmStepOutcome::Complete(_)));
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_wasm_memory_page_cap_on_provide_input_and_memory_grow()
    -> Result<()> {
        let i32_dc = i32_type_dc();
        // Routine that calls `memory.grow(4)` (Dc 711 = 0x40 `memory.grow 0x00`), stores the
        // returned page count (`-1` when capped) into `mem[64]`, and returns `0` (`Complete`).
        let mut grow_doc = DcMstring::new();
        grow_doc.push_char(DcChar::from_short(260));
        grow_doc.push_char(DcChar::from_short(262));
        grow_doc.push_char(DcChar::from_short(280));
        grow_doc.push_char(i32_dc);
        grow_doc.push_char(DcChar::from_short(263));
        // i32.const 64 (destination address for memory.grow result)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut grow_doc)?;
        // i32.const 4 (request 4 additional pages)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut grow_doc)?;
        // memory.grow 0 (Dc 711 = 647 + 0x40)
        grow_doc.push_char(DcChar::from_short(711));
        u8::encode_dc_mixed(&0, &mut grow_doc)?;
        // i32.store mem[64] = grow_result
        grow_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        u32::encode_dc_mixed(&2, &mut grow_doc)?;
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        // Check that mem[64] == -1; if not, trap via unreachable (Dc 647)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        u32::encode_dc_mixed(&2, &mut grow_doc)?;
        u32::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&-1, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(718)); // i32.ne (647 + 0x47)
        grow_doc.push_char(DcChar::from_short(651)); // if (empty blocktype: Dc 316 -> 0x40)
        grow_doc.push_char(DcChar::from_short(316));
        grow_doc.push_char(DcChar::from_short(647)); // unreachable
        grow_doc.push_char(DcChar::from_short(658)); // end
        // return 0 (Complete)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(261));

        let input = DcMstring::new();
        let limits = DcWasmResourceLimits::default().with_max_memory_pages(2);
        let mut session = DcWasmSession::from_dc_wasm(&grow_doc, &input, None)?
            .with_resource_limits(limits);

        // 1. WASM `memory.grow(4)` is denied (returns -1) when max_memory_pages == 2
        let outcome = session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(session.current_memory_pages()?, 1);

        // 2. `provide_input` with an input requiring > 2 pages (128 KiB) fails with `MemoryLimitExceeded`
        let mut large_input = DcMstring::new();
        large_input.push_str(&"A".repeat(60_000));
        let err = session
            .provide_input(&large_input)
            .expect_err("Input exceeding max_memory_pages must be rejected");
        let interruption = err
            .downcast_ref::<WasmResourceInterruption>()
            .expect("Must downcast to WasmResourceInterruption");
        assert!(matches!(
            interruption,
            WasmResourceInterruption::MemoryLimitExceeded { max_pages: 2, .. }
        ));
        session.set_resource_limits(limits.with_max_memory_pages(0));
        let err = session.step().expect_err(
            "Lowering the cap must reject existing over-budget memory",
        );
        assert!(matches!(
            err.downcast_ref::<WasmResourceInterruption>(),
            Some(WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: 1,
                max_pages: 0,
            })
        ));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_wasm_step_output_slice_and_cumulative_session_output_budgets()
    -> Result<()> {
        let i32_dc = i32_type_dc();
        // Routine that echoes its input mailbox (0..8) to output mailbox (8..16) and returns 1 (`YieldFrame`).
        let mut yield_echo_doc = DcMstring::new();
        yield_echo_doc.push_char(DcChar::from_short(260));
        yield_echo_doc.push_char(DcChar::from_short(262));
        yield_echo_doc.push_char(DcChar::from_short(280));
        yield_echo_doc.push_char(i32_dc);
        yield_echo_doc.push_char(DcChar::from_short(263));
        // mem[8] = mem[0]
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        // mem[12] = mem[4]
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut yield_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut yield_echo_doc)?;
        // return 1 (YieldFrame)
        yield_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut yield_echo_doc)?;
        yield_echo_doc.push_char(DcChar::from_short(261));

        let mut payload = DcMstring::new();
        payload.push_str("0123456789"); // 10 bytes of DcTF payload

        // 1. Single-step output slice limit (`max_step_output_bytes = 5`)
        let step_limits =
            DcWasmResourceLimits::default().with_max_step_output_bytes(5);
        let mut step_session =
            DcWasmSession::from_dc_wasm(&yield_echo_doc, &payload, None)?
                .with_resource_limits(step_limits);
        let step_err = step_session.step().expect_err(
            "Step output exceeding max_step_output_bytes must fail",
        );
        assert_eq!(
            step_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::StepOutputSliceTooLarge {
                output_bytes: 10,
                max_step_output_bytes: 5,
            })
        );

        // 2. Cumulative session output budget (`max_step_output_bytes = 16`, `max_session_output_bytes = 25`)
        let session_limits = DcWasmResourceLimits::default()
            .with_max_step_output_bytes(16)
            .with_max_session_output_bytes(25);
        let mut cum_session =
            DcWasmSession::from_dc_wasm(&yield_echo_doc, &payload, None)?
                .with_resource_limits(session_limits);
        assert!(matches!(
            cum_session.step()?,
            WasmStepOutcome::YieldFrame(_)
        ));
        assert_eq!(cum_session.cumulative_output_bytes(), 10);
        assert!(matches!(
            cum_session.step()?,
            WasmStepOutcome::YieldFrame(_)
        ));
        assert_eq!(cum_session.cumulative_output_bytes(), 20);
        let cum_err = cum_session.step().expect_err(
            "3rd 10-byte step exceeding 25-byte cumulative session limit must fail",
        );
        assert_eq!(
            cum_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::SessionOutputBudgetExceeded {
                cumulative_output_bytes: 30,
                max_session_output_bytes: 25,
            })
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_bootstrap_kernel_version_selection_and_validation()
    -> Result<()> {
        use crate::navigator::{
            BootstrapKernelVersion, DcDocumentNavigator, DcProjectionPolicy,
        };

        assert_eq!(BootstrapKernelVersion::CURRENT, BootstrapKernelVersion::V1);
        assert_eq!(BootstrapKernelVersion::V1.as_u32(), 1);
        assert_eq!(
            BootstrapKernelVersion::try_from_u32(1)?,
            BootstrapKernelVersion::V1
        );
        assert!(BootstrapKernelVersion::try_from_u32(0).is_err());
        assert!(BootstrapKernelVersion::try_from_u32(2).is_err());

        let policy =
            DcProjectionPolicy::strict().try_with_kernel_version_number(1)?;
        assert_eq!(policy.kernel_version, BootstrapKernelVersion::V1);
        assert!(
            DcProjectionPolicy::strict()
                .try_with_kernel_version_number(99)
                .is_err()
        );

        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(517));
        assert!(
            DcDocumentNavigator::try_from_mstr_with_kernel_version_number(
                &doc, 0
            )
            .is_err()
        );
        assert!(
            DcDocumentNavigator::try_from_mstr_with_kernel_version_number(
                &doc, 2
            )
            .is_err()
        );
        let mut nav =
            DcDocumentNavigator::try_from_mstr_with_kernel_version_number(
                &doc, 1,
            )?;
        assert_eq!(nav.kernel_version(), BootstrapKernelVersion::V1);
        assert_eq!(
            nav.select_bootstrap_kernel_version(1)?,
            BootstrapKernelVersion::V1
        );
        assert!(nav.select_bootstrap_kernel_version(2).is_err());

        let dc_str = doc.to_dc_string()?;
        assert!(
            DcDocumentNavigator::try_from_dc_str_with_kernel_version_number(
                &dc_str, 99
            )
            .is_err()
        );
        let nav_str =
            DcDocumentNavigator::try_from_dc_str_with_kernel_version_number(
                &dc_str, 1,
            )?;
        assert_eq!(nav_str.kernel_version(), BootstrapKernelVersion::V1);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_zero_filled_static_data_segment_not_overwritten_by_mailbox_input()
    -> Result<()> {
        // Build a Dc-WASM program (`Dc 1927`..`Dc 1928`) with a 512-byte ALL-ZERO static data
        // segment (`zero_buf`) at offset 32..544, and a `step` routine that verifies
        // `mem[32]` and `mem[540]` are still `0` before echoing the input mailbox to output.
        let i32_dc = i32_type_dc();
        let mut prog = DcMstring::new();
        prog.push_char(DcChar::from_short(1927)); // Begin WASM program
        prog.push_char(DcChar::from_short(559)); // Begin key-value map
        prog.push_char(DcChar::from_short(275)); // keyType = *
        prog.push_char(DcChar::from_short(275)); // valType = *

        // Pair 1: `zero_buf` -> 512-byte all-zero binary data segment (placed at 32..544)
        prog.push_char(DcChar::from_short(514));
        prog.push_char(DcChar::from_short(270));
        prog.push_str("zero_buf");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        crate::BinaryPayload(vec![0u8; 512]).encode_dc_mixed(&mut prog)?;
        prog.push_char(DcChar::from_short(515));

        // Pair 2: `step` -> verifies mem[32] == 0 and mem[540] == 0, then echoes input -> output
        prog.push_char(DcChar::from_short(514));
        prog.push_char(DcChar::from_short(270));
        prog.push_str("step");
        prog.push_char(DcChar::from_short(271));
        prog.push_char(DcChar::from_short(312));
        prog.push_char(DcChar::from_short(260));
        prog.push_char(DcChar::from_short(262));
        prog.push_char(DcChar::from_short(280));
        prog.push_char(i32_dc);
        prog.push_char(DcChar::from_short(263));
        // If mem[32] != 0, trap (`unreachable`)
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&32, &mut prog)?;
        prog.push_char(DcChar::from_short(687)); // i32.load
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(651)); // if (empty blocktype Dc 316)
        prog.push_char(DcChar::from_short(316));
        prog.push_char(DcChar::from_short(647)); // unreachable
        prog.push_char(DcChar::from_short(658));
        // If mem[540] != 0, trap (`unreachable`)
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&540, &mut prog)?;
        prog.push_char(DcChar::from_short(687)); // i32.load
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(651));
        prog.push_char(DcChar::from_short(316));
        prog.push_char(DcChar::from_short(647));
        prog.push_char(DcChar::from_short(658));
        // Echo input mailbox (0..8) -> output mailbox (8..16)
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut prog)?;
        prog.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut prog)?;
        u32::encode_dc_mixed(&2, &mut prog)?;
        u32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut prog)?;
        prog.push_char(DcChar::from_short(261));
        prog.push_char(DcChar::from_short(515));

        prog.push_char(DcChar::from_short(560)); // End key-value map
        prog.push_char(DcChar::from_short(1928)); // End WASM program

        let mut input = DcMstring::new();
        input.push_str("NONZERO_INPUT_PAYLOAD_KEEP_ZERO_BSS_INTACT");

        let mut session = DcWasmSession::from_dc_wasm(&prog, &input, None)?;
        assert!(
            session.base_io_offset() >= 544,
            "base_io_offset ({}) must place input mailbox above zero-filled static data segment (32..544)",
            session.base_io_offset()
        );
        let outcome = session.step()?;
        assert_eq!(outcome, WasmStepOutcome::Complete(input));
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_table_element_cap_and_multi_memory_aggregate_cap()
    -> Result<()> {
        // 1. Module with a funcref table of initial size 8, calling `table.grow(10)` in `main`
        //    and returning `table.grow` result (which must be -1 when `max_table_elements == 8`).
        let wasm_with_table_grow = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: () -> i32
            0x01, 0x05, 0x01, 0x60, 0x00, 0x01, 0x7f,
            // Function section: 1 func of type 0
            0x03, 0x02, 0x01, 0x00,
            // Table section: 1 table (funcref 0x70, initial 8, no max)
            0x04, 0x04, 0x01, 0x70, 0x00, 0x08,
            // Memory section: 1 memory of 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" + "main"
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00,
            // Code section: ref.null funcref (0xd0 0x70), i32.const 10 (0x41 0x0a),
            // table.grow 0 (0xfc 0x0f 0x00), i32.const -1 (0x41 0x7f), i32.ne (0x47),
            // if (0x04 0x40) unreachable (0x00) end (0x0b), i32.const 0 (0x41 0x00), end (0x0b)
            0x0a, 0x14, 0x01, 0x12, 0x00, 0xd0, 0x70, 0x41, 0x0a, 0xfc, 0x0f,
            0x00, 0x41, 0x7f, 0x47, 0x04, 0x40, 0x00, 0x0b, 0x41, 0x00, 0x0b,
        ];
        let input = DcMstring::new();

        // Initial table size 8 > max_table_elements 4 -> fails with TableLimitExceeded
        let init_err = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_with_table_grow,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_table_elements(4),
        )
        .expect_err("Initial table size 8 must exceed max_table_elements = 4");
        assert_eq!(
            init_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::TableLimitExceeded {
                requested_elements: 8,
                max_elements: 4,
            })
        );

        // With max_table_elements = 12, initial table (8) succeeds, and `table.grow(10)`
        // is denied (`-1`) so `current_table_elements()` remains 8.
        let mut tbl_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_with_table_grow,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_table_elements(12),
        )?;
        assert_eq!(tbl_session.current_table_elements(), 8);
        let outcome = tbl_session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(tbl_session.current_table_elements(), 8);

        // 2. Module with two linear memories (1 page each = 2 pages total in store):
        //    - Rejected when `max_memory_pages == 1`
        //    - Accepted when `max_memory_pages == 2`, and `memory.grow(1)` on memory 0 returns `-1`
        let wasm_two_memories = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00,
            // Memory section: 2 memories, each 1 initial page
            0x05, 0x05, 0x02, 0x00, 0x01, 0x00, 0x01, 0x07, 0x11, 0x02, 0x06,
            b'm', b'e', b'm', b'o', b'r', b'y', 0x02, 0x00, 0x04, b'm', b'a',
            b'i', b'n', 0x00, 0x00,
            // Code section: i32.const 1, memory.grow 0 (0x40 0x00), i32.const -1, i32.ne,
            // if unreachable end, i32.const 0, end
            0x0a, 0x11, 0x01, 0x0f, 0x00, 0x41, 0x01, 0x40, 0x00, 0x41, 0x7f,
            0x47, 0x04, 0x40, 0x00, 0x0b, 0x41, 0x00, 0x0b,
        ];
        let mem_init_err = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_two_memories,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_memory_pages(1),
        )
        .expect_err(
            "2 memories of 1 page each must exceed store cap of 1 page",
        );
        assert_eq!(
            mem_init_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: 2,
                max_pages: 1,
            })
        );

        let mut two_mem_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_two_memories,
            &input,
            None,
            DcWasmResourceLimits::default().with_max_memory_pages(2),
        )?;
        assert_eq!(two_mem_session.current_memory_pages()?, 2);
        let outcome = two_mem_session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(two_mem_session.current_memory_pages()?, 2);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_bootstrap_kernel_v1_conformance_suite() -> Result<()> {
        use ctb_formats_dcdata::graph_ledger::LedgerNode;
        use ctb_formats_dcdata::seed_graph::{
            SeedGraphIndex, compute_effective_inactive_ids,
        };
        use ctb_formats_dcdata::shorthand::DcShorthand;

        // 1. DcTF (`f641`) 1..7-byte and `0xFF` 8..23-byte (`k = 0..=15`) canonical boundaries
        //    plus overlong/truncated rejection.
        let boundary_cases: &[(u128, usize)] = &[
            (0x0, 1),
            (0x7F, 1),
            (0x80, 2),
            (0x7FF, 2),
            (0x800, 3),
            (0xFFFF, 3),
            (0x1_0000, 4),
            (0x1F_FFFF, 4),
            (0x20_0000, 5),
            (0x3FF_FFFF, 5),
            (0x400_0000, 6),
            (0x7FFF_FFFF, 6),
            (0x8000_0000, 7),
            (0xF_FFFF_FFFF, 7),
            (0x10_0000_0000, 8), // 0xFF tier k = 0 (8 bytes total)
            (u128::MAX, 23),     // 0xFF tier k = 15 (23 bytes total)
        ];
        for &(val, expected_len) in boundary_cases {
            let mut buf = [0u8; ctb_formats_dctf::MAX_DCTF_LEN];
            let written = ctb_formats_dctf::encode_dctf_buf(&mut buf, val);
            assert_eq!(
                written, expected_len,
                "Canonical DcTF byte length mismatch for {val:#x}"
            );
            crate::validate_dctf(&buf[..written])?;
            let (decoded, consumed) =
                ctb_formats_dctf::decode_dctf_buf(&buf[..written])
                    .with_context(|| {
                        format!("decode_dctf_buf failed for {val:#x}")
                    })?;
            assert_eq!(decoded, val);
            assert_eq!(consumed, written);
            // Truncating the last byte must fail decoding
            assert!(
                ctb_formats_dctf::decode_dctf_buf(&buf[..written - 1])
                    .is_none(),
                "Truncated DcTF sequence for {val:#x} must be rejected"
            );
            if written > 1 {
                assert!(
                    crate::validate_dctf(&buf[..written - 1]).is_err(),
                    "Truncated multi-byte DcTF sequence for {val:#x} must fail validate_dctf"
                );
            }
        }
        // Overlong encodings must be rejected:
        // - `0x7F` encoded in 2 bytes (`[0xC1, 0xBF]`)
        assert!(ctb_formats_dctf::decode_dctf_buf(&[0xC1, 0xBF]).is_none());
        assert!(crate::validate_dctf(&[0xC1, 0xBF]).is_err());
        // - `0xFF` tier `k = 0` carrying all-zero payload bits (`<= 0xF_FFFF_FFFF`)
        assert!(
            ctb_formats_dctf::decode_dctf_buf(&[
                0xFF, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x81
            ])
            .is_none()
        );
        assert!(
            crate::validate_dctf(&[
                0xFF, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x81
            ])
            .is_err()
        );

        // 2. `.dcmm` (`DcMixed2` `f643`) binary encapsulation (`type 0`, `type 2`, `type 3`)
        let mut doc_inline = DcMstring::new();
        crate::BinaryPayload(vec![0xAA; 16])
            .encode_dc_mixed(&mut doc_inline)?;
        crate::validate_dcmst(doc_inline.as_bytes())?;

        let mut doc_type3 = DcMstring::new();
        crate::BinaryPayload(vec![0x55; 64]).encode_dc_mixed(&mut doc_type3)?;
        crate::validate_dcmst(doc_type3.as_bytes())?;
        // Corrupting the digest of a type 3 frame must fail validation
        let mut corrupted_type3 = doc_type3.as_bytes().to_vec();
        let last_idx = corrupted_type3.len() - 1;
        corrupted_type3[last_idx] ^= 0xFF;
        assert!(
            crate::validate_dcmst(&corrupted_type3).is_err(),
            "Corrupted digest in .dcmm type 3 binary frame must fail"
        );

        // 3. `SeedGraphIndex` active triple lifecycle (`Dc 584`, `Dc 610`, `Dc 591`, `Dc 592`)
        //    including retracted retractions and retracted supersessions.
        let base_id = 8_589_934_592_u128;
        let n0 = LedgerNode {
            id: base_id,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(517),
                DcShorthand::Short(572),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n1_old_val = LedgerNode {
            id: base_id + 1,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(base_id),
                DcShorthand::Short(518),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n2_new_val = LedgerNode {
            id: base_id + 2,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(base_id),
                DcShorthand::Short(517),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n3_supersede = LedgerNode {
            id: base_id + 3,
            tokens: vec![
                DcShorthand::Short(591),
                DcShorthand::Long(base_id + 2),
                DcShorthand::Long(base_id + 1),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n4_retract_supersede = LedgerNode {
            id: base_id + 4,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(base_id + 3),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n5_retract_n0 = LedgerNode {
            id: base_id + 5,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(base_id),
            ],
            comment: String::new(),
            created_ns: None,
        };
        let n6_retract_n5 = LedgerNode {
            id: base_id + 6,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(base_id + 5),
            ],
            comment: String::new(),
            created_ns: None,
        };

        // Snapshot at n3: n1 is superseded by n2
        let (inactive_at_n3, sup_at_n3, _) = compute_effective_inactive_ids(&[
            n0.clone(),
            n1_old_val.clone(),
            n2_new_val.clone(),
            n3_supersede.clone(),
        ]);
        assert!(inactive_at_n3.contains(&(base_id + 1)));
        assert_eq!(sup_at_n3.get(&(base_id + 1)), Some(&(base_id + 2)));

        // Snapshot at n4: n3 (supersession) is retracted by n4 -> n1 is active again!
        let (inactive_at_n4, sup_at_n4, _) = compute_effective_inactive_ids(&[
            n0.clone(),
            n1_old_val.clone(),
            n2_new_val.clone(),
            n3_supersede.clone(),
            n4_retract_supersede.clone(),
        ]);
        assert!(
            !inactive_at_n4.contains(&(base_id + 1)),
            "Retracting a Supersedes statement must restore the superseded statement"
        );
        assert!(!sup_at_n4.contains_key(&(base_id + 1)));

        // Snapshot at n6: n5 retracted n0, and n6 retracted n5 -> n0 is active again!
        let (inactive_at_n6, _, _) = compute_effective_inactive_ids(&[
            n0.clone(),
            n1_old_val.clone(),
            n2_new_val.clone(),
            n3_supersede.clone(),
            n4_retract_supersede.clone(),
            n5_retract_n0.clone(),
            n6_retract_n5.clone(),
        ]);
        assert!(
            !inactive_at_n6.contains(&base_id),
            "Retracting a Retracts statement must restore the retracted statement"
        );
        let index_at_n6 = SeedGraphIndex::from_nodes(vec![
            n0,
            n1_old_val,
            n2_new_val,
            n3_supersede,
            n4_retract_supersede,
            n5_retract_n0,
            n6_retract_n5,
        ]);
        assert_eq!(index_at_n6.resolve_latest_node_id(base_id), Some(base_id));

        // 4. Dc-WASM numeric/trap semantics (`i32.div_s` divide-by-zero and `i32::MIN / -1` overflow)
        let i32_dc = i32_type_dc();
        for (lhs, rhs) in [(10_i32, 0_i32), (i32::MIN, -1_i32)] {
            let mut trap_doc = DcMstring::new();
            trap_doc.push_char(DcChar::from_short(260));
            trap_doc.push_char(DcChar::from_short(262));
            trap_doc.push_char(DcChar::from_short(280));
            trap_doc.push_char(i32_dc);
            trap_doc.push_char(DcChar::from_short(263));
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&lhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&rhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(756)); // i32.div_s (647 + 0x6D)
            trap_doc.push_char(DcChar::from_short(261));
            let mut trap_session = DcWasmSession::from_dc_wasm(
                &trap_doc,
                &DcMstring::new(),
                None,
            )?;
            assert!(
                trap_session.step().is_err(),
                "i32.div_s({lhs}, {rhs}) must trap deterministically"
            );
        }

        // 5. Active graph `<equiv>` (`Dc 597`) resolution and leading `Dc 641` pin discovery
        //    under `BootstrapKernelVersion::V1`.
        let resolver = default_syntax_resolver();
        // `Dc 296` ("Logical NOT") and Unicode `!` (`U+0021`) or `<equiv>` pairs resolve via `is_equivalent_to`:
        let canon_517 =
            resolver.canonical_token(DcChar::from_short(517).to_u128());
        assert!(
            resolver
                .is_equivalent_to(DcChar::from_short(517).to_u128(), canon_517)
        );
        let head_pin = SeedGraphIndex::shared()?
            .system_block_most_recent_node_id()
            .unwrap();
        let mut pinned_nav_doc = DcMstring::new();
        pinned_nav_doc.push_char(DcChar::from_short(641));
        pinned_nav_doc.push_char(DcChar::from_u128(head_pin));
        pinned_nav_doc.push_char(DcChar::from_short(517));
        let nav = crate::DcDocumentNavigator::from_mstr_with_policy(
            &pinned_nav_doc,
            &crate::DcProjectionPolicy::strict()
                .with_kernel_version(crate::BootstrapKernelVersion::V1),
        );
        assert_eq!(nav.kernel_version(), crate::BootstrapKernelVersion::V1);
        assert_eq!(nav.document_most_recent_node_id(), Some(head_pin));

        // 6. `.Semantic:Pattern` operators (`parse_dc_syntax` / `SyntaxPattern`):
        //    - Choice and backtracking (`|` / `Dc 601 "Pattern alternative"`)
        //    - Capture scope (`(...)` / `Dc 603`..`Dc 604` + `=>` / `Dc 608`)
        //    - Recursive references (`[expr]`)
        //    - Range arity (`{min,max}` / `Dc 605`..`Dc 607` and `a..z` / `Dc 614`)
        //    - Malformed pattern diagnostics
        let choice_rule = ctb_formats_dcdata::syntax::parse_dc_syntax(
            ":~ ([number] 517 | [number] 518)",
        )
        .expect("Valid choice pattern must parse");
        assert!(matches!(
            choice_rule.pattern,
            ctb_formats_dcdata::syntax::SyntaxPattern::Sequence(_)
        ));
        let range_rule = ctb_formats_dcdata::syntax::parse_dc_syntax(
            ":~ [u61..u7a]{2,4} [string $x] : lang.say($x)",
        )
        .expect("Valid character range + bounded quantifier + capture replacement must parse");
        assert!(range_rule.action.is_some());
        if let ctb_formats_dcdata::syntax::SyntaxPattern::Sequence(elems) =
            &range_rule.pattern
        {
            assert_eq!(elems.len(), 3);
            assert_eq!(
                elems[1].quantifier,
                ctb_formats_dcdata::syntax::Quantifier::Range {
                    min: 2,
                    max: Some(4),
                }
            );
            assert!(matches!(
                &elems[2].term,
                ctb_formats_dcdata::syntax::SyntaxTerm::NamedConstruct {
                    capture_var: Some(c),
                    ..
                } if c == "x"
            ));
        } else {
            bail!("Expected sequence pattern for range_rule");
        }
        assert!(
            ctb_formats_dcdata::syntax::parse_dc_syntax(":~ (517").is_err(),
            "Unclosed capture group must be rejected as malformed pattern"
        );

        // 7. `BootstrapKernelVersion::V1` opcode gating:
        //    Rejects `0xFB` GC (`Dc 903`..`Dc 1158`), exception-handling (`Dc 655` `throw`,
        //    `Dc 657` `throw_ref`, `Dc 678` `try_table`), and `0xFD` Relaxed SIMD (`Dc 1671`..`Dc 1926`)
        //    in both Dc-WASM lowering and raw WASM instrumentation.
        for gated_dc in [
            DcChar::from_short(655),  // WASM throw (0x08)
            DcChar::from_short(657),  // WASM throw_ref (0x0A)
            DcChar::from_short(678),  // WASM try_table (0x1F)
            DcChar::from_short(903),  // WASM struct.new (0xFB 0x00)
            DcChar::from_short(1158), // WASM Reserved 0xFB 0xFF 0x01
            DcChar::from_short(1671), // WASM i8x16.relaxed_swizzle (0xFD 0x100)
            DcChar::from_short(1926), // WASM Reserved 0xFD 0xFF 0x03
        ] {
            let mut gated_doc = DcMstring::new();
            gated_doc.push_char(DcChar::from_short(260));
            gated_doc.push_char(DcChar::from_short(262));
            gated_doc.push_char(DcChar::from_short(280));
            gated_doc.push_char(i32_dc);
            gated_doc.push_char(DcChar::from_short(263));
            gated_doc.push_char(gated_dc);
            gated_doc.push_char(DcChar::from_short(261));
            assert!(
                dcmstring_to_wasm_with_resolver(&gated_doc, resolver.as_ref())
                    .is_err(),
                "Gated opcode {gated_dc} must be rejected under BootstrapKernelVersion::V1"
            );
        }
        // Raw WASM binary with `0xFD 0x80 0x02` (`i8x16.relaxed_swizzle`, subopcode 256)
        // must also be rejected by `instrument_wasm_module_bytes`:
        let raw_relaxed_simd_wasm = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01,
            0x00, 0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r',
            b'y', 0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x0a,
            0x08, 0x01, 0x06, 0x00, 0xfd, 0x80, 0x02, 0x41, 0x00, 0x0b,
        ];
        assert!(
            super::super::wasm_quota::instrument_wasm_module_bytes(
                &raw_relaxed_simd_wasm
            )
            .is_err(),
            "Raw 0xFD Relaxed SIMD must be rejected by BootstrapKernelVersion::V1"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_portable_compute_quota_boundaries_and_resumption()
    -> Result<()> {
        // Hand-crafted standard WASM module exercising:
        // - helper function calls (`call 0`)
        // - loops and conditional branches (`loop`, `br_if`)
        // - linear-memory side effects (`i32.load`, `i32.store` at mem[32])
        // - bulk memory (`memory.fill` of 16 bytes at mem[48..64])
        // - `memory.grow(1)`
        // Func 0 (`helper(x: i32) -> i32`): returns `x + 1`
        // Func 1 (`main() -> i32`):
        //   loops 5 times incrementing `mem[32]` via `helper(mem[32])`,
        //   then runs `memory.fill(48, 0x5A, 16)`,
        //   then runs `memory.grow(1)` and stores old pages at `mem[36]`,
        //   then returns `0` (`Complete`).
        let wasm: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: 2 types: (i32) -> i32, () -> i32
            0x01, 0x0a, 0x02, 0x60, 0x01, 0x7f, 0x01, 0x7f, 0x60, 0x00, 0x01,
            0x7f,
            // Function section: func 0 -> type 0, func 1 -> type 1
            0x03, 0x03, 0x02, 0x00, 0x01,
            // Memory section: 1 memory, min 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" (mem 0), "main" (func 1)
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x01,
            // Code section: 1 + 8 + 53 = 62 bytes (0x3e)
            0x0a, 0x3e, 0x02,
            // Body 0 (helper): local.get 0, i32.const 1, i32.add, end (7 bytes)
            0x07, 0x00, 0x20, 0x00, 0x41, 0x01, 0x6a, 0x0b,
            // Body 1 (main): 1 local i32 (counter) (52 bytes = 0x34)
            0x34, 0x01, 0x01, 0x7f, 0x03, 0x40, // loop
            0x41, 0x20, // i32.const 32
            0x41, 0x20, // i32.const 32
            0x28, 0x02, 0x00, // i32.load align=2 offset=0
            0x10, 0x00, // call 0 (helper)
            0x36, 0x02, 0x00, // i32.store align=2 offset=0
            0x20, 0x00, // local.get 0
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x22, 0x00, // local.tee 0
            0x41, 0x05, // i32.const 5
            0x49, // i32.lt_u
            0x0d, 0x00, // br_if 0
            0x0b, // end loop
            // memory.fill(48, 0x5A, 16) (cost = 1 + 16 = 17)
            0x41, 0x30, // i32.const 48
            0x41, 0xda, 0x00, // i32.const 0x5A
            0x41, 0x10, // i32.const 16
            0xfc, 0x0b, 0x00, // memory.fill 0
            // mem[36] = memory.grow(1) (cost = 1 + 64 = 65)
            0x41, 0x24, // i32.const 36
            0x41, 0x01, // i32.const 1
            0x40, 0x00, // memory.grow 0
            0x36, 0x02, 0x00, // i32.store
            0x41, 0x00, // i32.const 0
            0x0b, // end
        ];

        let mut compatibility_cases = Vec::new();
        for (quota, interrupted_op, required_cost, consumed, remaining) in [
            (0_u64, Some(1_u64), Some(1_u64), 0_u64, 0_u64),
            (1, Some(2), Some(1), 1, 0),
            (5, Some(6), Some(1), 5, 0),
            (11, Some(12), Some(17), 11, 0),
            (20, Some(12), Some(17), 11, 9),
            (35, Some(13), Some(65), 28, 7),
            (100, None, None, 93, 7),
        ] {
            let limits = DcWasmResourceLimits::default()
                .with_max_instructions_per_step(quota)
                .with_max_memory_pages(4);
            let mut session = DcWasmSession::from_wasm_bytes_with_limits(
                &wasm,
                &DcMstring::new(),
                None,
                limits,
            )?;
            let instrumented_bytes = session.instrumented_wasm_bytes().to_vec();
            let result = session.step();
            let exhausted = interrupted_op.is_some();
            if exhausted {
                let err = result.expect_err("Quota must interrupt this step");
                assert_eq!(
                    err.downcast_ref::<WasmResourceInterruption>(),
                    Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                        limit: quota,
                    })
                );
            } else {
                assert!(matches!(result?, WasmStepOutcome::Complete(_)));
                assert_eq!(session.read_memory(32, 4)?, 5_i32.to_le_bytes());
                assert_eq!(session.read_memory(36, 4)?, 1_i32.to_le_bytes());
                assert_eq!(session.read_memory(48, 16)?, vec![0x5a; 16]);
            }
            assert_eq!(
                (
                    session.last_interrupted_op_ordinal(),
                    session.last_interrupted_op_required_cost(),
                    session.last_step_instructions(),
                    session.remaining_compute_quota(),
                ),
                (interrupted_op, required_cost, consumed, remaining),
                "Compute quota {quota} must stop before the expected operation"
            );
            compatibility_cases.push(serde_json::json!({
                "kind": "quota_boundary",
                "quota": quota,
                "wasm": instrumented_bytes,
                "max_mem_pages": 4,
                "max_table_elems": 1024,
                "state": {
                    "trapped": false,
                    "exhausted": exhausted,
                    "interrupted_op": interrupted_op.map(|value| value.to_string()),
                    "required_cost": required_cost.map(|value| value.to_string()),
                    "consumed": consumed.to_string(),
                    "remaining": remaining.to_string(),
                    "result": if exhausted { None } else { Some(0_i32) },
                    "memory": session.read_memory(32, 32)?,
                    "pages": session.current_memory_pages()?,
                },
            }));
        }

        // 2. Trap fixtures (`i32.div_s` divide-by-zero `10 / 0` and overflow `i32::MIN / -1` after storing `7` at `mem[32]`):
        for (label, lhs, rhs) in [
            ("trap_div_zero", 10_i32, 0_i32),
            ("trap_div_overflow", i32::MIN, -1_i32),
        ] {
            let mut trap_doc = DcMstring::new();
            trap_doc.push_char(DcChar::from_short(260));
            trap_doc.push_char(DcChar::from_short(262));
            trap_doc.push_char(DcChar::from_short(280));
            trap_doc.push_char(i32_type_dc());
            trap_doc.push_char(DcChar::from_short(263));
            trap_doc.push_char(DcChar::from_short(712)); // i32.const 32
            i32::encode_dc_mixed(&32, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712)); // i32.const 7
            i32::encode_dc_mixed(&7, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(701)); // i32.store
            u32::encode_dc_mixed(&0, &mut trap_doc)?;
            u32::encode_dc_mixed(&2, &mut trap_doc)?;
            u32::encode_dc_mixed(&0, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&lhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(712));
            i32::encode_dc_mixed(&rhs, &mut trap_doc)?;
            trap_doc.push_char(DcChar::from_short(756)); // i32.div_s
            trap_doc.push_char(DcChar::from_short(261));

            let limits = DcWasmResourceLimits::default()
                .with_max_instructions_per_step(20)
                .with_max_memory_pages(4);
            let mut trap_session = DcWasmSession::from_dc_wasm(
                &trap_doc,
                &DcMstring::new(),
                None,
            )?
            .with_resource_limits(limits);
            let instrumented_bytes =
                trap_session.instrumented_wasm_bytes().to_vec();
            let err = trap_session
                .step()
                .expect_err("Division trap fixture must trap");
            assert!(
                err.downcast_ref::<WasmResourceInterruption>().is_none(),
                "Non-resource division trap must not report WasmResourceInterruption"
            );
            assert_eq!(trap_session.read_memory(32, 4)?, 7_i32.to_le_bytes());
            compatibility_cases.push(serde_json::json!({
                "kind": label,
                "quota": 20_u64,
                "wasm": instrumented_bytes,
                "max_mem_pages": 4,
                "max_table_elems": 1024,
                "state": {
                    "trapped": true,
                    "exhausted": false,
                    "interrupted_op": None::<String>,
                    "required_cost": None::<String>,
                    "consumed": trap_session.last_step_instructions().to_string(),
                    "remaining": trap_session.remaining_compute_quota().to_string(),
                    "result": None::<i32>,
                    "memory": trap_session.read_memory(32, 32)?,
                    "pages": trap_session.current_memory_pages()?,
                },
            }));
        }

        // 3. Table growth & `call_indirect` fixture:
        //    Func 0 (`(i32) -> i32`): returns `local.get 0 + 42`
        //    Func 1 (`main () -> i32`):
        //      grows table 0 by 2 with `ref.func 0` (`cost = 1 + 2 * 8 = 17`),
        //      stores old table size at `mem[36]`,
        //      calls `call_indirect (type 0)` on table slot 1 with arg `10` -> `52`,
        //      stores `52` at `mem[32]`, returns `0`.
        let table_indirect_wasm: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: type 0 = (i32) -> i32, type 1 = () -> i32
            0x01, 0x0a, 0x02, 0x60, 0x01, 0x7f, 0x01, 0x7f, 0x60, 0x00, 0x01,
            0x7f,
            // Function section: func 0 -> type 0, func 1 -> type 1
            0x03, 0x03, 0x02, 0x00, 0x01,
            // Table section: 1 funcref table, min 1
            0x04, 0x04, 0x01, 0x70, 0x00, 0x01,
            // Memory section: 1 memory, min 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" (mem 0), "main" (func 1)
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x01,
            // Element section: active segment on table 0 at offset 0 with [func 0]
            0x09, 0x07, 0x01, 0x00, 0x41, 0x00, 0x0b, 0x01, 0x00,
            // Code section:
            0x0a, 0x26, 0x02,
            // Body 0 (7 bytes): local.get 0, i32.const 42, i32.add, end
            0x07, 0x00, 0x20, 0x00, 0x41, 0x2a, 0x6a, 0x0b,
            // Body 1 (28 bytes = 0x1c):
            0x1c, 0x00, 0x41, 0x24, // i32.const 36
            0xd2, 0x00, // ref.func 0
            0x41, 0x02, // i32.const 2
            0xfc, 0x0f, 0x00, // table.grow 0
            0x36, 0x02, 0x00, // i32.store (mem[36] = old table size = 1)
            0x41, 0x20, // i32.const 32
            0x41, 0x0a, // i32.const 10 (arg)
            0x41,
            0x01, // i32.const 1 (table index 1, populated by table.grow)
            0x11, 0x00, 0x00, // call_indirect type 0, table 0
            0x36, 0x02, 0x00, // i32.store (mem[32] = 52)
            0x41, 0x00, // i32.const 0
            0x0b,
        ];
        for quota in [5_u64, 100_u64] {
            let limits = DcWasmResourceLimits::default()
                .with_max_instructions_per_step(quota)
                .with_max_memory_pages(4)
                .with_max_table_elements(16);
            let mut tbl_s = DcWasmSession::from_wasm_bytes_with_limits(
                &table_indirect_wasm,
                &DcMstring::new(),
                None,
                limits,
            )?;
            let instrumented_bytes = tbl_s.instrumented_wasm_bytes().to_vec();
            let res = tbl_s.step();
            let exhausted = res.is_err();
            if !exhausted {
                assert_eq!(tbl_s.read_memory(32, 4)?, 52_i32.to_le_bytes());
                assert_eq!(tbl_s.read_memory(36, 4)?, 1_i32.to_le_bytes());
            }
            compatibility_cases.push(serde_json::json!({
                "kind": "table_indirect",
                "quota": quota,
                "wasm": instrumented_bytes,
                "max_mem_pages": 4,
                "max_table_elems": 16,
                "init_table_elems": 1,
                "state": {
                    "trapped": false,
                    "exhausted": exhausted,
                    "interrupted_op": tbl_s.last_interrupted_op_ordinal().map(|v| v.to_string()),
                    "required_cost": tbl_s.last_interrupted_op_required_cost().map(|v| v.to_string()),
                    "consumed": tbl_s.last_step_instructions().to_string(),
                    "remaining": tbl_s.remaining_compute_quota().to_string(),
                    "result": if exhausted { None } else { Some(0_i32) },
                    "memory": tbl_s.read_memory(32, 32)?,
                    "pages": tbl_s.current_memory_pages()?,
                },
            }));
        }

        // 4. Deterministic integer numeric edge cases (`i64.rotl`, `i64.rotr`, `i32.clz`, `i32.popcnt`):
        //    Stores:
        //      mem[32] = i32.wrap_i64(i64.rotl(0x8000_0000_0000_0001, 1)) == 3
        //      mem[36] = i32.wrap_i64(i64.rotr(0x8000_0000_0000_0002, 1)) == 1
        //      mem[40] = i32.clz(0) == 32
        //      mem[44] = i32.popcnt(-1) == 32
        let mut num_doc = DcMstring::new();
        num_doc.push_char(DcChar::from_short(260));
        num_doc.push_char(DcChar::from_short(262));
        num_doc.push_char(DcChar::from_short(280));
        num_doc.push_char(i32_type_dc());
        num_doc.push_char(DcChar::from_short(263));
        // mem[32] = i32.wrap_i64(i64.rotl(0x8000_0000_0000_0001_u64, 1)) == 3
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&32, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const
        i64::encode_dc_mixed(
            &i64::from_le_bytes(0x8000_0000_0000_0001_u64.to_le_bytes()),
            &mut num_doc,
        )?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const 1
        i64::encode_dc_mixed(&1, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(784)); // i64.rotl (647 + 0x89 = 784)
        num_doc.push_char(DcChar::from_short(814)); // i32.wrap_i64 (647 + 0xA7 = 814)
        num_doc.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        // mem[36] = i32.wrap_i64(i64.rotr(0x8000_0000_0000_0002_u64, 1)) == 1
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&36, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const
        i64::encode_dc_mixed(
            &i64::from_le_bytes(0x8000_0000_0000_0002_u64.to_le_bytes()),
            &mut num_doc,
        )?;
        num_doc.push_char(DcChar::from_short(713)); // i64.const 1
        i64::encode_dc_mixed(&1, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(785)); // i64.rotr (647 + 0x8A = 785)
        num_doc.push_char(DcChar::from_short(814)); // i32.wrap_i64
        num_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        // mem[40] = i32.clz(0) -> 32 (Dc 750 = 647 + 0x67)
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&40, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(750)); // i32.clz
        num_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        // mem[44] = i32.popcnt(-1) -> 32 (Dc 752 = 647 + 0x69)
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&44, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&-1, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(752)); // i32.popcnt
        num_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        u32::encode_dc_mixed(&2, &mut num_doc)?;
        u32::encode_dc_mixed(&0, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut num_doc)?;
        num_doc.push_char(DcChar::from_short(261));

        let mut num_session =
            DcWasmSession::from_dc_wasm(&num_doc, &DcMstring::new(), None)?
                .with_resource_limits(
                    DcWasmResourceLimits::default()
                        .with_max_instructions_per_step(50)
                        .with_max_memory_pages(4),
                );
        let num_instrumented = num_session.instrumented_wasm_bytes().to_vec();
        assert!(matches!(num_session.step()?, WasmStepOutcome::Complete(_)));
        assert_eq!(num_session.read_memory(32, 4)?, 3_i32.to_le_bytes());
        assert_eq!(num_session.read_memory(36, 4)?, 1_i32.to_le_bytes());
        assert_eq!(num_session.read_memory(40, 4)?, 32_i32.to_le_bytes());
        assert_eq!(num_session.read_memory(44, 4)?, 32_i32.to_le_bytes());
        compatibility_cases.push(serde_json::json!({
            "kind": "numeric_edge",
            "quota": 50_u64,
            "wasm": num_instrumented,
            "max_mem_pages": 4,
            "max_table_elems": 1024,
            "state": {
                "trapped": false,
                "exhausted": false,
                "interrupted_op": None::<String>,
                "required_cost": None::<String>,
                "consumed": num_session.last_step_instructions().to_string(),
                "remaining": num_session.remaining_compute_quota().to_string(),
                "result": Some(0_i32),
                "memory": num_session.read_memory(32, 32)?,
                "pages": num_session.current_memory_pages()?,
            },
        }));

        // 5. Multi-quantum continuation resumption (`5 -> +15 (20) -> +80 (100)`) on a single
        //    live `DcWasmSession`, verifying every intermediate and final checkpoint matches V8!
        let limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(5)
            .with_max_memory_pages(4);
        let mut session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm,
            &DcMstring::new(),
            None,
            limits,
        )?;
        let resume_wasm_bytes = session.instrumented_wasm_bytes().to_vec();
        // Quantum 1 (limit 5): pauses at checkpoint 6 (cost 1)
        let err1 = session
            .step()
            .expect_err("Quota 5 must pause mid-execution");
        assert_eq!(
            err1.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 5 })
        );
        assert_eq!(session.last_interrupted_op_ordinal(), Some(6));
        assert_eq!(session.last_interrupted_op_required_cost(), Some(1));
        assert_eq!(session.total_instructions_executed(), 5);
        assert_eq!(session.remaining_compute_quota(), 0);

        // Quantum 2 (+15 => limit 20): resumes in place and pauses right before `memory.fill` at checkpoint 12 (cost 17)
        session.increase_compute_quota(15);
        let err2 = session
            .step()
            .expect_err("Quota 20 must pause before memory.fill (cost 17)");
        assert_eq!(
            err2.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted {
                limit: 20
            })
        );
        assert_eq!(session.last_interrupted_op_ordinal(), Some(12));
        assert_eq!(session.last_interrupted_op_required_cost(), Some(17));
        assert_eq!(session.total_instructions_executed(), 11);
        assert_eq!(session.remaining_compute_quota(), 9);
        assert_eq!(session.read_memory(32, 4)?, 5_i32.to_le_bytes());

        // Quantum 3 (+80 => limit 100): resumes in place at `memory.fill`, runs `memory.grow(1)`, and completes!
        session.increase_compute_quota(80);
        let outcome = session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(session.total_instructions_executed(), 93);
        assert_eq!(session.remaining_compute_quota(), 7);
        assert_eq!(session.current_memory_pages()?, 2);
        assert_eq!(session.read_memory(32, 4)?, 5_i32.to_le_bytes());
        assert_eq!(session.read_memory(36, 4)?, 1_i32.to_le_bytes());
        assert_eq!(session.read_memory(48, 16)?, vec![0x5a; 16]);
        compatibility_cases.push(serde_json::json!({
            "kind": "resumed_completion",
            "quota": 100_u64,
            "wasm": resume_wasm_bytes,
            "max_mem_pages": 4,
            "max_table_elems": 1024,
            "state": {
                "trapped": false,
                "exhausted": false,
                "interrupted_op": None::<String>,
                "required_cost": None::<String>,
                "consumed": session.total_instructions_executed().to_string(),
                "remaining": session.remaining_compute_quota().to_string(),
                "result": Some(0_i32),
                "memory": session.read_memory(32, 32)?,
                "pages": session.current_memory_pages()?,
            },
        }));

        // 14. Mutual tail-call (`return_call`, opcode 0x12) parity with V8 across 2,000 frames
        //     (> `tinywasm`'s 1,024-frame non-tail call stack limit) with dead stack values unwound.
        let tail_wat = r#"
            (module
              (func $ping (param $n i32) (param $acc i32) (result i32)
                (if (result i32) (i32.le_s (local.get $n) (i32.const 0))
                  (then (local.get $acc))
                  (else
                    (block (result i32)
                      (i32.const 777)
                      (return_call $pong
                        (i32.sub (local.get $n) (i32.const 1))
                        (i32.add (local.get $acc) (i32.const 3)))))))
              (func $pong (param $n i32) (param $acc i32) (result i32)
                (if (result i32) (i32.le_s (local.get $n) (i32.const 0))
                  (then (local.get $acc))
                  (else
                    (return_call $ping
                      (i32.sub (local.get $n) (i32.const 1))
                      (i32.add (local.get $acc) (i32.const 1))))))
              (func (export "main") (result i32)
                (i32.store (i32.const 32) (call $ping (i32.const 2000) (i32.const 0)))
                (i32.store (i32.const 8) (i32.load (i32.const 0)))
                (i32.store (i32.const 12) (i32.load (i32.const 4)))
                (i32.const 0)))
        "#;
        let tail_wasm = crate::converters::wat::wat_to_wasm(tail_wat)?;
        let tail_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(50_000)
            .with_max_memory_pages(4);
        let mut tail_session = DcWasmSession::from_wasm_bytes_with_limits(
            &tail_wasm,
            &DcMstring::new(),
            None,
            tail_limits,
        )?;
        let tail_instrumented = tail_session.instrumented_wasm_bytes().to_vec();
        let tail_outcome = tail_session.step()?;
        assert!(matches!(tail_outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(tail_session.read_memory(32, 4)?, 4_000_i32.to_le_bytes());
        compatibility_cases.push(serde_json::json!({
            "kind": "mutual_return_call_completion",
            "quota": 50_000_u64,
            "wasm": tail_instrumented,
            "max_mem_pages": 4,
            "max_table_elems": 1024,
            "state": {
                "trapped": false,
                "exhausted": false,
                "interrupted_op": None::<String>,
                "required_cost": None::<String>,
                "consumed": tail_session.total_instructions_executed().to_string(),
                "remaining": tail_session.remaining_compute_quota().to_string(),
                "result": Some(0_i32),
                "memory": tail_session.read_memory(32, 32)?,
                "pages": tail_session.current_memory_pages()?,
            },
        }));

        println!(
            "CTB_WASM_COMPAT {}",
            serde_json::to_string(&compatibility_cases)?
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_physical_allocation_failure_below_logical_quota_and_shared_task_quota()
    -> Result<()> {
        let i32_dc = i32_type_dc();
        // Routine that calls `memory.grow(2)` and returns 0.
        let mut grow_doc = DcMstring::new();
        grow_doc.push_char(DcChar::from_short(260));
        grow_doc.push_char(DcChar::from_short(262));
        grow_doc.push_char(DcChar::from_short(280));
        grow_doc.push_char(i32_dc);
        grow_doc.push_char(DcChar::from_short(263));
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(711)); // memory.grow 0
        u8::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(673)); // drop (647 + 0x1A)
        grow_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut grow_doc)?;
        grow_doc.push_char(DcChar::from_short(261));

        // Logical cap is 8 pages (so 1 + 2 = 3 pages is logically permitted),
        // but physical cap is 2 pages (simulating physical allocator exhaustion below logical quota).
        let limits = DcWasmResourceLimits::default()
            .with_max_memory_pages(8)
            .with_physical_max_memory_pages(2);
        let mut session =
            DcWasmSession::from_dc_wasm(&grow_doc, &DcMstring::new(), None)?
                .with_resource_limits(limits);
        let err = session
            .step()
            .expect_err("Physical allocation failure below logical quota must interrupt externally");
        assert_eq!(
            err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::MemoryLimitExceeded {
                requested_pages: 3,
                max_pages: 2,
            })
        );

        // Verify shared task quota across multiple sessions (`SharedWasmTaskQuota`):
        // Under V2 structural checkpoints, `grow_doc` costs 130 compute units (1 entry + 129 for `memory.grow(2)`).
        // Two sessions sharing a 200-unit task quota allow the first session (130 units, 70 remaining)
        // and exhaust the quota on the second session.
        let shared = super::super::wasm_quota::SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default().with_max_instructions_per_step(200),
        );
        let mut s1 =
            DcWasmSession::from_dc_wasm(&grow_doc, &DcMstring::new(), None)?
                .with_shared_task_quota(shared.clone())?;
        assert!(matches!(s1.step()?, WasmStepOutcome::Complete(_)));
        let remaining_after_s1 = s1.remaining_compute_quota();
        assert_eq!(remaining_after_s1, 70);

        let mut s2 =
            DcWasmSession::from_dc_wasm(&grow_doc, &DcMstring::new(), None)?
                .with_shared_task_quota(shared)?;
        let err2 = s2
            .step()
            .expect_err("Second session sharing the same task quota must exhaust remaining allowance");
        assert!(matches!(
            err2.downcast_ref::<WasmResourceInterruption>(),
            Some(WasmResourceInterruption::ComputeQuotaExhausted { .. })
        ));

        // Verify modules exporting reserved `__ctb_*` names are rejected during instrumentation.
        let reserved_export_wasm = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01,
            0x00, 0x01, 0x07, 0x16, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r',
            b'y', 0x02, 0x00, 0x0b, b'_', b'_', b'c', b't', b'b', b'_', b's',
            b'p', b'o', b'o', b'f', 0x00, 0x00, 0x0a, 0x06, 0x01, 0x04, 0x00,
            0x41, 0x00, 0x0b,
        ];
        assert!(
            DcWasmSession::from_wasm_bytes(
                &reserved_export_wasm,
                &DcMstring::new(),
                None,
            )
            .is_err(),
            "Module exporting reserved __ctb_* symbol must be rejected"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_basic_block_batching_watchdog_capability_and_child_task_quotas()
    -> Result<()> {
        let i32_dc = i32_type_dc();

        // 1. V2 structural checkpoints with mid-block trap safety and straight-line stride splitting:
        // Routine executes 5 pure ops, then `i32.const 0`, then `i32.div_s` (traps), plus trailing ops.
        // Under V2 checkpoints:
        // - checkpoint 1: function entry (`quota = 0` stops BEFORE entry with 0 consumed)
        // - `quota = 20`: `i32.div_s` traps consuming only 1 checkpoint unit (no pre-deduct past trap).
        // Additionally, a straight-line 300-`nop` routine tests the V2_MAX_STRAIGHT_LINE_OPS (256)
        // stride checkpoint (checkpoint 1 at entry, checkpoint 2 after 256 ordinary ops).
        let mut div_trap_doc = DcMstring::new();
        div_trap_doc.push_char(DcChar::from_short(260));
        div_trap_doc.push_char(DcChar::from_short(262));
        div_trap_doc.push_char(DcChar::from_short(280));
        div_trap_doc.push_char(i32_dc);
        div_trap_doc.push_char(DcChar::from_short(263));
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 10
        i32::encode_dc_mixed(&10, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 20
        i32::encode_dc_mixed(&20, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(753)); // i32.add
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 5
        i32::encode_dc_mixed(&5, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(754)); // i32.sub
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(756)); // i32.div_s (traps on / 0!)
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 99
        i32::encode_dc_mixed(&99, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(753)); // i32.add
        div_trap_doc.push_char(DcChar::from_short(673)); // drop
        div_trap_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut div_trap_doc)?;
        div_trap_doc.push_char(DcChar::from_short(261));

        let mut s0 = DcWasmSession::from_dc_wasm(
            &div_trap_doc,
            &DcMstring::new(),
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default().with_max_instructions_per_step(0),
        );
        let err0 = s0.step().expect_err(
            "Quota 0 must exhaust at function entry before i32.div_s",
        );
        assert_eq!(
            err0.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 0 })
        );
        assert_eq!(s0.last_interrupted_op_ordinal(), Some(1));
        assert_eq!(s0.last_interrupted_op_required_cost(), Some(1));
        assert_eq!(s0.last_step_instructions(), 0);
        assert_eq!(s0.remaining_compute_quota(), 0);

        // With quota = 20, `i32.div_s` traps with division by zero after consuming 1 V2 checkpoint.
        let mut trap_s = DcWasmSession::from_dc_wasm(
            &div_trap_doc,
            &DcMstring::new(),
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default().with_max_instructions_per_step(20),
        );
        let trap_err = trap_s.step().expect_err("i32.div_s by zero must trap");
        assert!(
            trap_err
                .downcast_ref::<WasmResourceInterruption>()
                .is_none()
        );
        assert_eq!(trap_s.last_step_instructions(), 1);
        assert_eq!(trap_s.remaining_compute_quota(), 19);

        // Verify straight-line > V2_MAX_STRAIGHT_LINE_OPS (256) inserts deterministic stride checkpoint 2.
        let mut stride_doc = DcMstring::new();
        stride_doc.push_char(DcChar::from_short(260));
        stride_doc.push_char(DcChar::from_short(262));
        stride_doc.push_char(DcChar::from_short(280));
        stride_doc.push_char(i32_dc);
        stride_doc.push_char(DcChar::from_short(263));
        for _ in 0..300 {
            stride_doc.push_char(DcChar::from_short(648)); // nop
        }
        stride_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut stride_doc)?;
        stride_doc.push_char(DcChar::from_short(261));

        let mut stride_pause =
            DcWasmSession::from_dc_wasm(&stride_doc, &DcMstring::new(), None)?
                .with_resource_limits(
                    DcWasmResourceLimits::default()
                        .with_max_instructions_per_step(1),
                );
        let stride_err = stride_pause
            .step()
            .expect_err("300-nop straight-line routine must pause at stride checkpoint 2 under quota 1");
        assert_eq!(
            stride_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 1 })
        );
        assert_eq!(stride_pause.last_interrupted_op_ordinal(), Some(2));
        assert_eq!(stride_pause.last_interrupted_op_required_cost(), Some(1));
        assert_eq!(stride_pause.last_step_instructions(), 1);
        assert_eq!(stride_pause.remaining_compute_quota(), 0);
        stride_pause.increase_compute_quota(1);
        assert!(matches!(stride_pause.step()?, WasmStepOutcome::Complete(_)));
        assert_eq!(stride_pause.total_instructions_executed(), 2);

        // 2. Canonical config byte round-trip and watchdog bounds clamping:
        let watchdog = DcWasmWatchdogLimits::default()
            .with_physical_max_memory_pages(4)
            .with_physical_max_table_elements(32)
            .with_hard_max_instructions_per_step(50_000)
            .with_hard_max_session_output_bytes(8192);
        let logical = DcWasmResourceLimits::default()
            .with_max_memory_pages(16)
            .with_max_table_elements(128)
            .with_max_instructions_per_step(100_000)
            .with_max_session_output_bytes(65_536)
            .with_max_capability_payload_bytes(64)
            .with_max_trace_bytes(2048);
        let effective = logical.apply_watchdog_bounds(watchdog);
        assert_eq!(effective.max_memory_pages, 16);
        assert_eq!(effective.physical_max_memory_pages, 4);
        assert_eq!(effective.max_table_elements, 128);
        assert_eq!(effective.physical_max_table_elements, 32);
        assert_eq!(effective.max_instructions_per_step, 50_000);
        assert_eq!(effective.max_session_output_bytes, 8192);
        let encoded_cfg = effective.encode_canonical_config_bytes();
        let decoded_cfg =
            DcWasmResourceLimits::decode_canonical_config_bytes(&encoded_cfg)?;
        assert_eq!(decoded_cfg, effective);

        // 3. Separate capability request/response payload allowance (`max_capability_payload_bytes`):
        // Routine that copies input mailbox (0..8) -> output mailbox (8..16) and returns 2 (`RequestCapability`).
        let mut cap_echo_doc = DcMstring::new();
        cap_echo_doc.push_char(DcChar::from_short(260));
        cap_echo_doc.push_char(DcChar::from_short(262));
        cap_echo_doc.push_char(DcChar::from_short(280));
        cap_echo_doc.push_char(i32_dc);
        cap_echo_doc.push_char(DcChar::from_short(263));
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&4, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(687));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(701));
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        u32::encode_dc_mixed(&0, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&2, &mut cap_echo_doc)?;
        cap_echo_doc.push_char(DcChar::from_short(261));

        let mut ten_byte_payload = DcMstring::new();
        ten_byte_payload.push_str("0123456789");

        // When `max_capability_payload_bytes == 5`, the 10-byte capability request is rejected
        // before publication with `CapabilityPayloadTooLarge`.
        let mut cap_fail_session = DcWasmSession::from_dc_wasm(
            &cap_echo_doc,
            &ten_byte_payload,
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default()
                .with_max_capability_payload_bytes(5),
        );
        let cap_req_err = cap_fail_session
            .step()
            .expect_err("Oversized capability request must fail");
        assert_eq!(
            cap_req_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::CapabilityPayloadTooLarge {
                payload_bytes: 10,
                max_capability_payload_bytes: 5,
            })
        );

        // When `max_capability_payload_bytes == 12`, the 10-byte capability request succeeds and
        // does NOT consume `cumulative_output_bytes` (which remains 0), while a 20-byte capability
        // response is rejected by `provide_capability_response`.
        let mut cap_ok_session = DcWasmSession::from_dc_wasm(
            &cap_echo_doc,
            &ten_byte_payload,
            None,
        )?
        .with_resource_limits(
            DcWasmResourceLimits::default()
                .with_max_capability_payload_bytes(12),
        );
        assert!(matches!(
            cap_ok_session.step()?,
            WasmStepOutcome::RequestCapability(_)
        ));
        assert_eq!(cap_ok_session.cumulative_output_bytes(), 0);
        let mut twenty_byte_resp = DcMstring::new();
        twenty_byte_resp.push_str("01234567890123456789");
        let resp_err = cap_ok_session
            .provide_capability_response(&twenty_byte_resp)
            .expect_err("Oversized capability response must fail");
        assert_eq!(
            resp_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::CapabilityPayloadTooLarge {
                payload_bytes: 20,
                max_capability_payload_bytes: 12,
            })
        );

        // 4. Staged boundary limit updates and deterministic child-task quota allocation/reclamation:
        let parent_quota = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(500)
                .with_max_session_output_bytes(100),
        );
        parent_quota.stage_boundary_limits(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(400)
                .with_max_session_output_bytes(80),
        )?;
        // Staged limits do not alter `remaining_compute_quota` until `apply_staged_boundary_limits`
        assert_eq!(parent_quota.snapshot()?.remaining_compute_quota, 500);
        let (_, epoch_after_stage) = parent_quota
            .apply_staged_boundary_limits()?
            .expect("Expected staged limits");
        assert_eq!(epoch_after_stage, 1);
        assert_eq!(parent_quota.snapshot()?.remaining_compute_quota, 400);

        let (child_quota, epoch_alloc) =
            parent_quota.allocate_child_task_quota(150, 30)?;
        assert_eq!(epoch_alloc, 2);
        assert_eq!(parent_quota.snapshot()?.remaining_compute_quota, 250);
        assert_eq!(child_quota.snapshot()?.remaining_compute_quota, 150);

        // Simulate child consuming 60 compute units and 12 output bytes:
        child_quota.with_lock(|st| {
            st.remaining_compute_quota = 90;
            st.total_instructions_executed = 60;
            st.cumulative_output_bytes = 12;
        })?;
        let epoch_reclaim =
            parent_quota.reclaim_child_task_quota(&child_quota)?;
        assert_eq!(epoch_reclaim, 3);
        let parent_snap = parent_quota.snapshot()?;
        assert_eq!(parent_snap.remaining_compute_quota, 340); // 250 + 90 unused returned
        assert_eq!(parent_snap.total_instructions_executed, 60);
        assert_eq!(parent_snap.cumulative_output_bytes, 12);
        assert_eq!(child_quota.snapshot()?.remaining_compute_quota, 0);

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate1_transitive_short_and_long_wasm_helper_expansion_and_direct_lowering()
    -> Result<()> {
        use ctb_formats_dcdata::ctbnbdl::LedgerNode;
        use ctb_storage_minimal::shorthand::DcShorthand;

        let i32_dc = i32_type_dc();
        let pin_id: u128 = 8_589_999_950;

        // Build a leaf WASM routine node `l<leaf_node_id>` that writes 'Z' (90) at linear memory 64,
        // sets out_ptr = 64, out_len = 1, and returns 0 (Complete).
        let mut leaf_mstr = DcMstring::new();
        leaf_mstr.push_char(DcChar::from_short(260));
        leaf_mstr.push_char(DcChar::from_short(262));
        leaf_mstr.push_char(DcChar::from_short(280));
        leaf_mstr.push_char(i32_dc);
        leaf_mstr.push_char(DcChar::from_short(263));
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&90, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(705)); // i32.store8
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&8, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&64, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&2, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&12, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&1, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(701)); // i32.store
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&2, &mut leaf_mstr)?;
        u32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(712));
        i32::encode_dc_mixed(&0, &mut leaf_mstr)?;
        leaf_mstr.push_char(DcChar::from_short(261));

        let leaf_tokens: Vec<DcShorthand> = leaf_mstr
            .to_dc_string()?
            .chars()
            .map(|c| DcShorthand::from_global_id(c.to_u128()))
            .collect();

        let leaf_node_id = 8_589_999_941_u128;
        let mid_node_id = 8_589_999_944_u128;
        let retracted_node_id = 8_589_999_947_u128;

        let mut nodes =
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::shared()?
                .nodes()
                .to_vec();
        // 1. Leaf node `l<leaf_node_id>` (wasm_routine literal)
        nodes.push(LedgerNode {
            id: leaf_node_id,
            tokens: leaf_tokens.clone(),
            comment: String::new(),
            created_ns: None,
        });
        // 2. Short(3930) has Dc 611 "Canonical decomposition" -> l<leaf_node_id>
        nodes.push(LedgerNode {
            id: 8_589_999_942,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3930),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_943,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(8_589_999_942),
                DcShorthand::Long(leaf_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        // 3. Mid node `l<mid_node_id>` wraps `1927 Short(3930) 1928`, and Short(3931) has Dc 611 -> l<mid_node_id>
        nodes.push(LedgerNode {
            id: mid_node_id,
            tokens: vec![
                DcShorthand::Short(1927),
                DcShorthand::Short(3930),
                DcShorthand::Short(1928),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_945,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3931),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_946,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(8_589_999_945),
                DcShorthand::Long(mid_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        // 4. Short(3932) had Dc 611 -> l<retracted_node_id>, which was retracted via Dc 592 "Retracts"
        nodes.push(LedgerNode {
            id: retracted_node_id,
            tokens: leaf_tokens,
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_948,
            tokens: vec![
                DcShorthand::Short(584),
                DcShorthand::Short(3932),
                DcShorthand::Short(611),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: 8_589_999_949,
            tokens: vec![
                DcShorthand::Short(610),
                DcShorthand::Long(8_589_999_948),
                DcShorthand::Long(retracted_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });
        nodes.push(LedgerNode {
            id: pin_id,
            tokens: vec![
                DcShorthand::Short(592),
                DcShorthand::Short(615),
                DcShorthand::Long(retracted_node_id),
            ],
            comment: String::new(),
            created_ns: None,
        });

        let sg = std::sync::Arc::new(
            ctb_formats_dcdata::seed_graph::SeedGraphIndex::from_nodes(nodes),
        );
        let mut resolver = (**default_syntax_resolver()).clone();
        resolver.set_seed_graph(sg);
        let resolver_arc = std::sync::Arc::new(resolver);
        ctb_formats_dcdata::syntax::register_historical_syntax_resolver(
            pin_id,
            std::sync::Arc::clone(&resolver_arc),
        );

        // A. Transitive expansion via `run_graph_wasm_tokens_on_dc_slice_with_quota`:
        // `Short(3931)` -> `l<mid_node_id>` (`1927 Short(3930) 1928`) -> `Short(3930)` -> `l<leaf_node_id>`!
        let out_mstr = run_graph_wasm_tokens_on_dc_slice_with_quota(
            &[DcShorthand::Short(3931)],
            &[],
            resolver_arc.as_ref(),
            None,
        )?;
        assert_eq!(
            out_mstr.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(90)]
        );

        // B. Calling `dcmstring_to_wasm_with_resolver` directly on a Dc-WASM document referencing
        //    both `Long(leaf_node_id)` and transitive `Short(3931)` (with and without leading `641 l<pin_id>`):
        let mut direct_long_doc = DcMstring::new();
        direct_long_doc.push_char(DcChar::from_short(1927));
        direct_long_doc.push_char(DcChar::from_long(leaf_node_id));
        direct_long_doc.push_char(DcChar::from_short(1928));
        let wasm_bytes_long = dcmstring_to_wasm_with_resolver(
            &direct_long_doc,
            resolver_arc.as_ref(),
        )?;
        let WasmStepOutcome::Complete(out_long) =
            DcWasmSession::from_wasm_bytes(
                &wasm_bytes_long,
                &DcMstring::new(),
                None,
            )?
            .step()?
        else {
            bail!("Expected Complete outcome from wasm_bytes_long");
        };
        assert_eq!(
            out_long.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(90)]
        );

        let mut pinned_short_doc = DcMstring::new();
        pinned_short_doc.push_char(DcChar::from_short(641));
        pinned_short_doc.push_char(DcChar::from_long(pin_id));
        pinned_short_doc.push_char(DcChar::from_short(1927));
        pinned_short_doc.push_char(DcChar::from_short(3931));
        pinned_short_doc.push_char(DcChar::from_short(1928));
        let wasm_bytes_short = dcmstring_to_wasm_with_resolver(
            &pinned_short_doc,
            default_syntax_resolver().as_ref(),
        )?;
        let WasmStepOutcome::Complete(out_short) =
            DcWasmSession::from_wasm_bytes(
                &wasm_bytes_short,
                &DcMstring::new(),
                None,
            )?
            .step()?
        else {
            bail!("Expected Complete outcome from wasm_bytes_short");
        };
        assert_eq!(
            out_short.to_dc_string()?.chars().collect::<Vec<_>>(),
            vec![DcChar::from_u128(90)]
        );

        // C. Retracted Short-Dc WASM helper `Short(3932)` must fail expansion with a retraction error:
        let mut retracted_doc = DcMstring::new();
        retracted_doc.push_char(DcChar::from_short(1927));
        retracted_doc.push_char(DcChar::from_short(3932));
        retracted_doc.push_char(DcChar::from_short(1928));
        let retracted_err = dcmstring_to_wasm_with_resolver(
            &retracted_doc,
            resolver_arc.as_ref(),
        )
        .expect_err("Retracted Short-Dc WASM helper must be rejected");
        assert!(
            retracted_err.to_string().contains("retracted"),
            "Unexpected error for retracted Short-Dc WASM helper: {retracted_err}"
        );

        Ok(())
    }

    #[crate::ctb_test]
    fn test_gate2_mid_step_continuation_preserves_shared_task_quota_and_start_trap()
    -> Result<()> {
        // 1. Module with a `start` function (`func 0`) that increments `mem[40]` by 1
        //    and a `main` function (`func 1`) that increments `mem[32]` 5 times in a loop.
        //    If mid-step resumption ever re-instantiated the module or re-ran the step prefix,
        //    `mem[40]` would become > 1 or `mem[32]` would exceed 5!
        //    Furthermore, while the parent session is paused mid-step on `ComputeQuotaExhausted`,
        //    we allocate a child `SharedWasmTaskQuota` from the parent task quota, run a child
        //    session consuming 6 compute units, reclaim the child task quota into the parent,
        //    grant additional quota to the parent, and resume the parent's mid-step continuation!
        let wasm_with_start_and_loop: Vec<u8> = vec![
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00,
            // Type section: type 0 = () -> (), type 1 = () -> i32
            0x01, 0x08, 0x02, 0x60, 0x00, 0x00, 0x60, 0x00, 0x01, 0x7f,
            // Function section: func 0 -> type 0 (start), func 1 -> type 1 (main)
            0x03, 0x03, 0x02, 0x00, 0x01,
            // Memory section: 1 memory, min 1 page
            0x05, 0x03, 0x01, 0x00, 0x01,
            // Export section: "memory" (mem 0), "main" (func 1)
            0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y', 0x02,
            0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x01,
            // Start section: func 0
            0x08, 0x01, 0x00,
            // Code section: 1 + 16 + 35 = 52 bytes (0x34)
            0x0a, 0x34, 0x02,
            // Body 0 (start, 15 bytes = 0x0f): mem[40] = mem[40] + 1
            0x0f, 0x00, 0x41, 0x28, // i32.const 40
            0x41, 0x28, // i32.const 40
            0x28, 0x02, 0x00, // i32.load
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x36, 0x02, 0x00, // i32.store
            0x0b,
            // Body 1 (main, 34 bytes = 0x22): 1 local i32 (counter); loop 5x incrementing mem[32]
            0x22, 0x01, 0x01, 0x7f, 0x03, 0x40, // loop
            0x41, 0x20, // i32.const 32
            0x41, 0x20, // i32.const 32
            0x28, 0x02, 0x00, // i32.load
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x36, 0x02, 0x00, // i32.store
            0x20, 0x00, // local.get 0
            0x41, 0x01, // i32.const 1
            0x6a, // i32.add
            0x22, 0x00, // local.tee 0
            0x41, 0x05, // i32.const 5
            0x49, // i32.lt_u
            0x0d, 0x00, // br_if 0
            0x0b, // end loop
            0x41, 0x00, // i32.const 0
            0x0b,
        ];

        // Start with parent shared task quota = 4 V2 checkpoint units:
        // - `start` consumes 1 unit (`remaining == 3`)
        // - `main` entry consumes 1 unit (`remaining == 2`)
        // - loop runs 2 iterations (1 unit each, `mem[32] == 2`) and pauses on iteration 3
        //   (`remaining == 0`, checkpoint 5).
        let parent_limits =
            DcWasmResourceLimits::default().with_max_instructions_per_step(4);
        let shared_parent = SharedWasmTaskQuota::new(parent_limits);
        let mut parent_session = DcWasmSession::from_wasm_bytes_with_limits(
            &wasm_with_start_and_loop,
            &DcMstring::new(),
            None,
            parent_limits,
        )?
        .with_shared_task_quota(shared_parent.clone())?;
        assert_eq!(parent_session.read_memory(40, 4)?, 1_i32.to_le_bytes());

        let pause_err = parent_session
            .step()
            .expect_err("Parent session must pause mid-step at quota 4");
        assert_eq!(
            pause_err.downcast_ref::<WasmResourceInterruption>(),
            Some(&WasmResourceInterruption::ComputeQuotaExhausted { limit: 4 })
        );
        // Verify partial loop progress (`mem[32] == 2`) is live in memory while suspended:
        assert_eq!(parent_session.read_memory(32, 4)?, 2_i32.to_le_bytes());

        // Grant +100 units to the shared parent quota, then while the parent is STILL paused
        // mid-step, allocate a 20-unit child task quota, run a small child helper session
        // (consuming 1 checkpoint unit), and reclaim the unused 19 units back into `shared_parent`!
        shared_parent.increase_compute_quota(100)?;
        let (child_quota, _) =
            shared_parent.allocate_child_task_quota(20, 64)?;
        let mut child_doc = DcMstring::new();
        child_doc.push_char(DcChar::from_short(260));
        child_doc.push_char(DcChar::from_short(262));
        child_doc.push_char(DcChar::from_short(280));
        child_doc.push_char(i32_type_dc());
        child_doc.push_char(DcChar::from_short(263));
        child_doc.push_char(DcChar::from_short(712)); // i32.const 0
        i32::encode_dc_mixed(&0, &mut child_doc)?;
        child_doc.push_char(DcChar::from_short(261));
        let mut child_session =
            DcWasmSession::from_dc_wasm(&child_doc, &DcMstring::new(), None)?
                .with_shared_task_quota(child_quota.clone())?;
        assert!(matches!(
            child_session.step()?,
            WasmStepOutcome::Complete(_)
        ));
        let child_used = child_session.total_instructions_executed();
        assert_eq!(child_used, 1);
        shared_parent.reclaim_child_task_quota(&child_quota)?;
        assert_eq!(
            shared_parent.snapshot()?.total_instructions_executed,
            4 + child_used
        );

        // Now resume the paused parent session (`parent_session.step()`):
        // It must resume its live suspended continuation without re-running `start` (`mem[40] == 1`)
        // or repeating the first 2 loop iterations (`mem[32] == 5`), and preserve the child's
        // 3 consumed units in `shared_parent.snapshot()?.total_instructions_executed`!
        let outcome = parent_session.step()?;
        assert!(matches!(outcome, WasmStepOutcome::Complete(_)));
        assert_eq!(
            parent_session.read_memory(40, 4)?,
            1_i32.to_le_bytes(),
            "start section must NOT re-execute on mid-step continuation resume"
        );
        assert_eq!(
            parent_session.read_memory(32, 4)?,
            5_i32.to_le_bytes(),
            "loop prefix must NOT re-execute on mid-step continuation resume"
        );
        let final_parent_snap = shared_parent.snapshot()?;
        assert_eq!(
            final_parent_snap.total_instructions_executed,
            parent_session.total_instructions_executed() + child_used
        );

        // 2. Module whose `start` section traps with `unreachable` (`0x00`) returns `WasmStartSectionTrap`:
        let start_trap_wasm = [
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01,
            0x60, 0x00, 0x00, 0x03, 0x02, 0x01, 0x00, 0x05, 0x03, 0x01, 0x00,
            0x01, 0x07, 0x11, 0x02, 0x06, b'm', b'e', b'm', b'o', b'r', b'y',
            0x02, 0x00, 0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x08, 0x01,
            0x00, 0x0a, 0x05, 0x01, 0x03, 0x00, 0x00, 0x0b,
        ];
        let start_err = DcWasmSession::from_wasm_bytes(
            &start_trap_wasm,
            &DcMstring::new(),
            None,
        )
        .expect_err(
            "Non-resource trap in start section must fail instantiation",
        );
        assert!(
            start_err.downcast_ref::<WasmStartSectionTrap>().is_some(),
            "Expected WasmStartSectionTrap, got {start_err:#}"
        );
        Ok(())
    }

    fn build_lang_say_wasm_shorthands() -> Result<Vec<DcShorthand>> {
        let i32_dc = i32_type_dc();
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(1927));
        doc.push_char(DcChar::from_short(260));
        doc.push_char(DcChar::from_short(262));
        doc.push_char(DcChar::from_short(280));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(263));

        // 7 i32 locals: 0=pos, 1=body_end, 2=dst, 3=out_start, 4=b0, 5=tok_len, 6=last_is_lf
        doc.push_char(DcChar::from_short(310));
        doc.push_char(DcChar::from_short(565));
        for idx in 0..7 {
            if idx > 0 {
                doc.push_char(DcChar::from_short(312));
            }
            doc.push_char(i32_dc);
        }
        doc.push_char(DcChar::from_short(311));

        let emit_op = |out: &mut DcMstring, op: u32| {
            out.push_char(DcChar::from_short(op));
        };
        let emit_u32 = |out: &mut DcMstring, op: u32, val: u32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_i32 = |out: &mut DcMstring, op: u32, val: i32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_mem = |out: &mut DcMstring,
                        op: u32,
                        align: u32,
                        offset: u32|
         -> Result<()> {
            out.push_char(DcChar::from_short(op));
            0u32.encode_dc_mixed(out)?;
            align.encode_dc_mixed(out)?;
            offset.encode_dc_mixed(out)
        };
        let emit_trap_if = |out: &mut DcMstring| {
            out.push_char(DcChar::from_short(651));
            out.push_char(DcChar::from_short(316));
            out.push_char(DcChar::from_short(647));
            out.push_char(DcChar::from_short(658));
        };
        let emit_dctf_len_at_pos = |out: &mut DcMstring| -> Result<()> {
            emit_u32(out, 679, 0)?; // local.get 0 (pos)
            emit_mem(out, 692, 0, 0)?; // i32.load8_u
            emit_u32(out, 681, 4)?; // local.tee 4 (b0)
            emit_i32(out, 712, 128)?;
            emit_op(out, 720); // i32.lt_u
            emit_op(out, 651); // if (result i32)
            out.push_char(i32_dc);
            emit_i32(out, 712, 1)?;
            emit_op(out, 652); // else
            emit_u32(out, 679, 4)?; // local.get 4 (b0)
            emit_i32(out, 712, 255)?;
            emit_op(out, 720); // i32.lt_u
            emit_op(out, 651); // if (result i32)
            out.push_char(i32_dc);
            emit_i32(out, 712, 255)?;
            emit_u32(out, 679, 4)?;
            emit_op(out, 754); // i32.sub
            emit_i32(out, 712, 24)?;
            emit_op(out, 763); // i32.shl
            emit_op(out, 750); // i32.clz
            emit_op(out, 652); // else
            emit_i32(out, 712, 8)?;
            emit_u32(out, 679, 0)?; // local.get 0 (pos)
            emit_mem(out, 692, 0, 1)?; // i32.load8_u offset=1
            emit_i32(out, 712, 2)?;
            emit_op(out, 765); // i32.shr_u
            emit_i32(out, 712, 15)?;
            emit_op(out, 760); // i32.and
            emit_op(out, 753); // i32.add
            emit_op(out, 658); // end inner if
            emit_op(out, 658); // end outer if
            emit_u32(out, 680, 5) // local.set 5 (tok_len)
        };

        // 1. Check in_len >= 29
        emit_i32(&mut doc, 712, 4)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_u32(&mut doc, 681, 1)?; // local.tee 1 (in_len)
        emit_i32(&mut doc, 712, 29)?;
        emit_op(&mut doc, 720); // i32.lt_u
        emit_trap_if(&mut doc);

        // 2. pos = in_ptr, out_start = dst = in_ptr + in_len, body_end = out_start - 8, mem[8] = out_start
        emit_i32(&mut doc, 712, 0)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_u32(&mut doc, 681, 0)?; // local.tee 0 (pos)
        emit_u32(&mut doc, 679, 1)?; // local.get 1 (in_len)
        emit_op(&mut doc, 753); // i32.add
        emit_u32(&mut doc, 681, 3)?; // local.tee 3 (out_start)
        emit_u32(&mut doc, 680, 2)?; // local.set 2 (dst)
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 8)?;
        emit_op(&mut doc, 754); // i32.sub
        emit_u32(&mut doc, 680, 1)?; // local.set 1 (body_end)
        emit_i32(&mut doc, 712, 8)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_mem(&mut doc, 701, 2, 0)?; // mem[8] = out_start

        // 3. Skip token 0 (routine identifier)
        emit_dctf_len_at_pos(&mut doc)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 5)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;

        // 4. Verify pos + 20 <=_u body_end
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 20)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);

        let dctf_i32 = |short_id: u32| -> Result<i32> {
            let mut s = DcMstring::new();
            s.push_char(DcChar::from_short(short_id));
            let dc_str = s.to_dc_string()?;
            let bytes: [u8; 4] =
                dc_str.as_bytes().try_into().map_err(|_| {
                    anyhow!("Expected 4-byte DcTF for short Dc {short_id}")
                })?;
            Ok(i32::from_le_bytes(bytes))
        };

        // 5. Verify header tokens 258, 260, 262, 264, 263 at pos + 0..16
        for (offset, short_id) in
            [(0u32, 258u32), (4, 260), (8, 262), (12, 264), (16, 263)]
        {
            emit_u32(&mut doc, 679, 0)?;
            emit_mem(&mut doc, 687, 0, offset)?;
            emit_i32(&mut doc, 712, dctf_i32(short_id)?)?;
            emit_op(&mut doc, 718); // i32.ne
            emit_trap_if(&mut doc);
        }

        // 6. Verify closing tokens 261, 259 at body_end + 0..4
        for (offset, short_id) in [(0u32, 261u32), (4, 259)] {
            emit_u32(&mut doc, 679, 1)?;
            emit_mem(&mut doc, 687, 0, offset)?;
            emit_i32(&mut doc, 712, dctf_i32(short_id)?)?;
            emit_op(&mut doc, 718); // i32.ne
            emit_trap_if(&mut doc);
        }

        // 7. pos += 20
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 20)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;

        // 8. Payload loop: block { loop { ... } }
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 717); // i32.eq
        emit_u32(&mut doc, 660, 1)?; // br_if 1

        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);

        // If pos + 4 <=_u body_end: check premature 261 and escape 255
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 4)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 724); // i32.le_u
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 687, 0, 0)?;
        emit_i32(&mut doc, 712, dctf_i32(261)?)?; // 261
        emit_op(&mut doc, 717);
        emit_trap_if(&mut doc);

        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 687, 0, 0)?;
        emit_i32(&mut doc, 712, dctf_i32(255)?)?; // 255
        emit_op(&mut doc, 717);
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 4)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 681, 0)?; // pos += 4
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 726); // i32.ge_u
        emit_trap_if(&mut doc);
        emit_op(&mut doc, 658); // end if 255

        emit_op(&mut doc, 658); // end if pos + 4 <= body_end

        // Decode tok_len of payload token at pos
        emit_dctf_len_at_pos(&mut doc)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 5)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);

        // Update last_is_lf = (tok_len == 1 && b0 == 10) || (tok_len == 4 && i32.load(pos) == Dc 120)
        emit_u32(&mut doc, 679, 5)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 679, 4)?;
        emit_i32(&mut doc, 712, 10)?;
        emit_op(&mut doc, 717);
        emit_op(&mut doc, 760); // i32.and
        emit_u32(&mut doc, 679, 5)?;
        emit_i32(&mut doc, 712, 4)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 687, 0, 0)?;
        emit_i32(&mut doc, 712, dctf_i32(120)?)?; // Dc 120 ("LF")
        emit_op(&mut doc, 717);
        emit_op(&mut doc, 760); // i32.and
        emit_op(&mut doc, 761); // i32.or
        emit_u32(&mut doc, 680, 6)?; // local.set 6 (last_is_lf)

        // Copy tok_len bytes from pos to dst
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 5)?;
        emit_op(&mut doc, 716); // i32.eqz
        emit_u32(&mut doc, 660, 1)?; // br_if 1
        emit_u32(&mut doc, 679, 2)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 692, 0, 0)?;
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_u32(&mut doc, 679, 5)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 754);
        emit_u32(&mut doc, 680, 5)?;
        emit_u32(&mut doc, 659, 0)?; // br 0
        emit_op(&mut doc, 658); // end inner loop
        emit_op(&mut doc, 658); // end inner block

        emit_u32(&mut doc, 659, 0)?; // br 0 (outer payload loop)
        emit_op(&mut doc, 658); // end outer loop
        emit_op(&mut doc, 658); // end outer block

        // 9. Append '\n' if last_is_lf == 0
        emit_u32(&mut doc, 679, 6)?;
        emit_op(&mut doc, 716); // i32.eqz
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 10)?;
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_op(&mut doc, 658);

        // 10. mem[12] = dst - out_start; return 0
        emit_i32(&mut doc, 712, 12)?;
        emit_u32(&mut doc, 679, 2)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_op(&mut doc, 754);
        emit_mem(&mut doc, 701, 2, 0)?;
        emit_i32(&mut doc, 712, 0)?;

        doc.push_char(DcChar::from_short(261));
        doc.push_char(DcChar::from_short(1928));

        Ok(doc
            .to_dc_string()?
            .chars()
            .map(|ch| DcShorthand::from_global_id(ch.to_u128()))
            .collect())
    }

    fn build_supervisor_wasm_shorthands() -> Result<Vec<DcShorthand>> {
        let i32_dc = i32_type_dc();
        let mut doc = DcMstring::new();
        doc.push_char(DcChar::from_short(1927));
        doc.push_char(DcChar::from_short(260));
        doc.push_char(DcChar::from_short(262));
        doc.push_char(DcChar::from_short(280));
        doc.push_char(i32_dc);
        doc.push_char(DcChar::from_short(263));

        // 5 i32 locals: 0=pos, 1=in_end, 2=idx, 3=b0, 4=dst
        doc.push_char(DcChar::from_short(310));
        doc.push_char(DcChar::from_short(565));
        for idx in 0..5 {
            if idx > 0 {
                doc.push_char(DcChar::from_short(312));
            }
            doc.push_char(i32_dc);
        }
        doc.push_char(DcChar::from_short(311));

        let emit_op = |out: &mut DcMstring, op: u32| {
            out.push_char(DcChar::from_short(op));
        };
        let emit_u32 = |out: &mut DcMstring, op: u32, val: u32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_i32 = |out: &mut DcMstring, op: u32, val: i32| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_i64 = |out: &mut DcMstring, op: u32, val: i64| -> Result<()> {
            out.push_char(DcChar::from_short(op));
            val.encode_dc_mixed(out)
        };
        let emit_mem = |out: &mut DcMstring,
                        op: u32,
                        align: u32,
                        offset: u32|
         -> Result<()> {
            out.push_char(DcChar::from_short(op));
            0u32.encode_dc_mixed(out)?;
            align.encode_dc_mixed(out)?;
            offset.encode_dc_mixed(out)
        };
        let emit_trap_if = |out: &mut DcMstring| {
            out.push_char(DcChar::from_short(651));
            out.push_char(DcChar::from_short(316));
            out.push_char(DcChar::from_short(647));
            out.push_char(DcChar::from_short(658));
        };

        // 1. pos = in_ptr, in_end = dst = in_ptr + in_len, mem[8] = dst
        emit_i32(&mut doc, 712, 0)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_u32(&mut doc, 681, 0)?; // local.tee 0 (pos)
        emit_i32(&mut doc, 712, 4)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_op(&mut doc, 753); // i32.add
        emit_u32(&mut doc, 681, 1)?; // local.tee 1 (in_end)
        emit_u32(&mut doc, 680, 4)?; // local.set 4 (dst)
        emit_i32(&mut doc, 712, 8)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_mem(&mut doc, 701, 2, 0)?; // mem[8] = dst

        // 2. If in_len == 0 (pos == in_end): synthesize default 76-byte config at mem[64..140]
        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 717); // i32.eq
        emit_op(&mut doc, 651); // if
        doc.push_char(DcChar::from_short(316));

        emit_i32(&mut doc, 712, 64)?;
        emit_i32(&mut doc, 712, 3)?;
        emit_mem(&mut doc, 701, 2, 0)?; // accounting_version = 3
        for (addr, val) in [
            (68i32, 10_000_000_i64),
            (76, 256),
            (84, -1),
            (92, 65_536),
            (100, -1),
            (108, 4_194_304),
            (116, 16_777_216),
            (124, 1_048_576),
            (132, 16_777_216),
        ] {
            emit_i32(&mut doc, 712, addr)?;
            emit_i64(&mut doc, 713, val)?;
            emit_mem(&mut doc, 702, 0, 0)?;
        }

        emit_op(&mut doc, 652); // else: decode UTF-8 bytes from pos..in_end into mem[64..140]
        emit_i32(&mut doc, 712, 0)?;
        emit_u32(&mut doc, 680, 2)?; // idx = 0
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 0)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 660, 1)?; // br_if 1

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 76)?;
        emit_op(&mut doc, 726); // i32.ge_u
        emit_trap_if(&mut doc);

        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 692, 0, 0)?;
        emit_u32(&mut doc, 681, 3)?; // b0
        emit_i32(&mut doc, 712, 128)?;
        emit_op(&mut doc, 720); // i32.lt_u
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;
        emit_op(&mut doc, 652); // else: 2-byte UTF-8
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 2)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 722); // i32.gt_u
        emit_trap_if(&mut doc);
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 254)?;
        emit_op(&mut doc, 760);
        emit_i32(&mut doc, 712, 194)?;
        emit_op(&mut doc, 718); // i32.ne
        emit_trap_if(&mut doc);
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 3)?;
        emit_op(&mut doc, 760);
        emit_i32(&mut doc, 712, 6)?;
        emit_op(&mut doc, 763);
        emit_u32(&mut doc, 679, 0)?;
        emit_mem(&mut doc, 692, 0, 1)?;
        emit_i32(&mut doc, 712, 63)?;
        emit_op(&mut doc, 760);
        emit_op(&mut doc, 761);
        emit_u32(&mut doc, 680, 3)?;
        emit_u32(&mut doc, 679, 0)?;
        emit_i32(&mut doc, 712, 2)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 0)?;
        emit_op(&mut doc, 658); // end if b0 < 128

        emit_u32(&mut doc, 679, 2)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_mem(&mut doc, 705, 0, 64)?; // mem[64 + idx] = byte
        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_u32(&mut doc, 659, 0)?; // br 0
        emit_op(&mut doc, 658); // end loop
        emit_op(&mut doc, 658); // end block

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 76)?;
        emit_op(&mut doc, 718); // i32.ne
        emit_trap_if(&mut doc);

        emit_op(&mut doc, 658); // end if in_len == 0

        // 3. Validate accounting_version == 3, max_instructions_per_step > 0, max_memory_pages > 0
        emit_i32(&mut doc, 712, 64)?;
        emit_mem(&mut doc, 687, 2, 0)?;
        emit_i32(&mut doc, 712, 3)?;
        emit_op(&mut doc, 718);
        emit_trap_if(&mut doc);

        emit_i32(&mut doc, 712, 68)?;
        emit_mem(&mut doc, 688, 0, 0)?;
        emit_op(&mut doc, 727); // i64.eqz
        emit_trap_if(&mut doc);

        emit_i32(&mut doc, 712, 76)?;
        emit_mem(&mut doc, 688, 0, 0)?;
        emit_op(&mut doc, 727); // i64.eqz
        emit_trap_if(&mut doc);

        // 4. Encode mem[64..140] as 76 UTF-8 characters into dst
        emit_i32(&mut doc, 712, 0)?;
        emit_u32(&mut doc, 680, 2)?; // idx = 0
        emit_op(&mut doc, 649);
        doc.push_char(DcChar::from_short(316));
        emit_op(&mut doc, 650);
        doc.push_char(DcChar::from_short(316));

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 76)?;
        emit_op(&mut doc, 717);
        emit_u32(&mut doc, 660, 1)?; // br_if 1

        emit_u32(&mut doc, 679, 2)?;
        emit_mem(&mut doc, 692, 0, 64)?;
        emit_u32(&mut doc, 681, 3)?; // b0
        emit_i32(&mut doc, 712, 128)?;
        emit_op(&mut doc, 720); // i32.lt_u
        emit_op(&mut doc, 651);
        doc.push_char(DcChar::from_short(316));
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 4)?;
        emit_op(&mut doc, 652); // else: 2-byte UTF-8
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 6)?;
        emit_op(&mut doc, 765);
        emit_i32(&mut doc, 712, 192)?;
        emit_op(&mut doc, 761);
        emit_mem(&mut doc, 705, 0, 0)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 3)?;
        emit_i32(&mut doc, 712, 63)?;
        emit_op(&mut doc, 760);
        emit_i32(&mut doc, 712, 128)?;
        emit_op(&mut doc, 761);
        emit_mem(&mut doc, 705, 0, 1)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_i32(&mut doc, 712, 2)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 4)?;
        emit_op(&mut doc, 658);

        emit_u32(&mut doc, 679, 2)?;
        emit_i32(&mut doc, 712, 1)?;
        emit_op(&mut doc, 753);
        emit_u32(&mut doc, 680, 2)?;
        emit_u32(&mut doc, 659, 0)?; // br 0
        emit_op(&mut doc, 658); // end loop
        emit_op(&mut doc, 658); // end block

        // 5. mem[12] = dst - in_end; return 0
        emit_i32(&mut doc, 712, 12)?;
        emit_u32(&mut doc, 679, 4)?;
        emit_u32(&mut doc, 679, 1)?;
        emit_op(&mut doc, 754);
        emit_mem(&mut doc, 701, 2, 0)?;
        emit_i32(&mut doc, 712, 0)?;

        doc.push_char(DcChar::from_short(261));
        doc.push_char(DcChar::from_short(1928));

        Ok(doc
            .to_dc_string()?
            .chars()
            .map(|ch| DcShorthand::from_global_id(ch.to_u128()))
            .collect())
    }

    #[crate::ctb_test]
    fn test_builtin_graph_wasm_routines() -> Result<()> {
        let resolver = default_syntax_resolver();
        let lang_say_shorthands = build_lang_say_wasm_shorthands()?;
        let sup_shorthands = build_supervisor_wasm_shorthands()?;

        // 1. Verify lang.say .WASM routine across all cases:
        for (payload, expected) in [
            (Vec::new(), vec![DcChar::from('\n')]),
            (
                vec![DcChar::from('A')],
                vec![DcChar::from('A'), DcChar::from('\n')],
            ),
            (
                vec![DcChar::from('A'), DcChar::from('\n')],
                vec![DcChar::from('A'), DcChar::from('\n')],
            ),
            (
                vec![DcChar::from('\r'), DcChar::from('\n')],
                vec![DcChar::from('\r'), DcChar::from('\n')],
            ),
            (
                vec![DcChar::from('\r')],
                vec![DcChar::from('\r'), DcChar::from('\n')],
            ),
            (vec![DcChar::from_short(120)], vec![DcChar::from_short(120)]),
            (
                vec![DcChar::from_short(255), DcChar::from_short(261)],
                vec![
                    DcChar::from_short(255),
                    DcChar::from_short(261),
                    DcChar::from('\n'),
                ],
            ),
        ] {
            let mut call = DcMstring::new();
            call.push_char(DcChar::from_short(256));
            call.push_char(DcChar::from_short(258));
            let text: DcMstring = payload.into_iter().collect();
            text.encode_dc_mixed(&mut call)?;
            call.push_char(DcChar::from_short(259));
            let call_tokens: Vec<DcChar> =
                call.to_dc_string()?.chars().collect();
            let out_doc = run_graph_wasm_tokens_on_dc_slice_with_quota(
                &lang_say_shorthands,
                &call_tokens,
                resolver.as_ref(),
                None,
            )?;
            let actual: Vec<DcChar> = out_doc.to_dc_string()?.chars().collect();
            assert_eq!(actual, expected);

            // Missing trailing 259 must trap:
            assert!(
                run_graph_wasm_tokens_on_dc_slice_with_quota(
                    &lang_say_shorthands,
                    &call_tokens[..call_tokens.len() - 1],
                    resolver.as_ref(),
                    None,
                )
                .is_err()
            );
        }

        // Non-string literal type (280) must trap:
        let non_string_tokens = [
            DcChar::from_short(256),
            DcChar::from_short(258),
            DcChar::from_short(260),
            DcChar::from_short(262),
            DcChar::from_short(280),
            DcChar::from_short(263),
            DcChar::from('A'),
            DcChar::from_short(261),
            DcChar::from_short(259),
        ];
        assert!(
            run_graph_wasm_tokens_on_dc_slice_with_quota(
                &lang_say_shorthands,
                &non_string_tokens,
                resolver.as_ref(),
                None,
            )
            .is_err()
        );

        // 2. Verify supervisor .WASM routine (empty input -> default limits; valid config -> roundtrip; invalid -> trap):
        let empty_out = run_graph_wasm_tokens_on_dc_slice_with_quota(
            &sup_shorthands,
            &[],
            resolver.as_ref(),
            None,
        )?;
        let empty_bytes: Vec<u8> = empty_out
            .to_dc_string()?
            .chars()
            .map(|c| u8::try_from(c.to_unicode().unwrap()).unwrap())
            .collect();
        assert_eq!(
            DcWasmResourceLimits::decode_canonical_config_bytes(&empty_bytes)?,
            DcWasmResourceLimits::default()
        );

        let custom_limits = DcWasmResourceLimits::default()
            .with_max_instructions_per_step(5_000)
            .with_max_memory_pages(32);
        let custom_tokens: Vec<DcChar> = custom_limits
            .encode_canonical_config_bytes()
            .into_iter()
            .map(|b| DcChar::from_unicode(u32::from(b)).unwrap())
            .collect();
        let custom_out = run_graph_wasm_tokens_on_dc_slice_with_quota(
            &sup_shorthands,
            &custom_tokens,
            resolver.as_ref(),
            None,
        )?;
        let custom_out_bytes: Vec<u8> = custom_out
            .to_dc_string()?
            .chars()
            .map(|c| u8::try_from(c.to_unicode().unwrap()).unwrap())
            .collect();
        assert_eq!(
            DcWasmResourceLimits::decode_canonical_config_bytes(
                &custom_out_bytes
            )?,
            custom_limits
        );

        for invalid in [
            DcWasmResourceLimits {
                accounting_version: 1,
                ..DcWasmResourceLimits::default()
            },
            DcWasmResourceLimits {
                accounting_version: 4,
                ..DcWasmResourceLimits::default()
            },
            DcWasmResourceLimits::default().with_max_instructions_per_step(0),
            DcWasmResourceLimits::default().with_max_memory_pages(0),
        ] {
            let bad_tokens: Vec<DcChar> = invalid
                .encode_canonical_config_bytes()
                .into_iter()
                .map(|b| DcChar::from_unicode(u32::from(b)).unwrap())
                .collect();
            assert!(
                run_graph_wasm_tokens_on_dc_slice_with_quota(
                    &sup_shorthands,
                    &bad_tokens,
                    resolver.as_ref(),
                    None,
                )
                .is_err()
            );
        }

        // Dc 256 (lang.say) belongs to Stage 2 (impls/) in the VSO language, so it has no Stage 0 .wat definition yet.
        assert_eq!(
            resolver.resolve_wasm_definition_tokens(
                DcChar::from_short(256).to_u128()
            ),
            None,
            "Dc 256 (lang.say) belongs in Stage 2 (impls/), not Stage 0 (.wat)"
        );
        let sg = resolver
            .seed_graph()
            .expect("Default syntax resolver must expose SeedGraphIndex");
        assert_eq!(
            resolver
                .resolve_wasm_definition_tokens(
                    DcChar::from_short(1936).to_u128()
                )
                .map(|tokens| sg.expand_interned_string_nodes(tokens))
                .as_deref(),
            Some(sup_shorthands.as_slice()),
            "Dc 1936 (Dc document execution kernel) expanded graph .WASM definition must match build_supervisor_wasm_shorthands()"
        );
        assert_eq!(
            resolver
                .resolve_wasm_definition_tokens(
                    DcChar::from_short(1937).to_u128()
                )
                .map(|tokens| sg.expand_interned_string_nodes(tokens))
                .as_deref(),
            Some(sup_shorthands.as_slice()),
            "Dc 1937 (Collective Toolbox Workspace) expanded graph .WASM definition must match build_supervisor_wasm_shorthands()"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_all_stage_0_wat_builtins_assemble_and_resolve_in_system_graph()
    -> Result<()> {
        use ctb_formats_dcdata::support::wat::{
            ImplStage, load_staged_dc_impls,
        };

        let data_src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../dcdata/data-src");
        let (staged, _) = load_staged_dc_impls(&data_src_dir)?;
        let resolver = default_syntax_resolver();

        let mut stage0_count = 0usize;
        for item in &staged {
            if item.stage != ImplStage::Stage0 {
                continue;
            }
            stage0_count = stage0_count.saturating_add(1);

            let resolved = if item.context_tokens.is_empty() {
                resolver
                    .resolve_wasm_definition_tokens(item.target.to_global_id()?)
            } else {
                resolver.resolve_wasm_definition_tokens_in_context(
                    item.target.to_global_id()?,
                    &item.context_tokens,
                )
            }
            .with_context(|| {
                format!(
                    "Missing System graph .WASM entry for {} (target={}, ctx={:?})",
                    item.rel_path, item.target, item.context_tokens
                )
            })?;

            let mut raw_doc = DcMstring::new();
            for tok in &item.tokens {
                raw_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
            }
            let raw_wasm_bytes = dcmstring_to_wasm_with_resolver(
                &raw_doc,
                resolver.as_ref(),
            )
            .with_context(|| {
                format!(
                    "Failed to assemble raw Stage 0 .wat entry {} (ctx={:?})",
                    item.rel_path, item.context_tokens
                )
            })?;

            let mut graph_doc = DcMstring::new();
            for tok in resolved {
                graph_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
            }
            let wasm_bytes = dcmstring_to_wasm_with_resolver(
                &graph_doc,
                resolver.as_ref(),
            )
            .with_context(|| {
                format!(
                    "Failed to assemble System graph .WASM entry {} (ctx={:?})",
                    item.rel_path, item.context_tokens
                )
            })?;
            assert_eq!(
                wasm_bytes, raw_wasm_bytes,
                "Assembled .wasm mismatch between System graph and raw .wat for {} (ctx={:?})",
                item.rel_path, item.context_tokens
            );
            let _ =
                crate::converters::wasm_quota::instrument_wasm_module_bytes(
                    &wasm_bytes,
                )
                .with_context(|| {
                    format!(
                        "Quota instrumentation failed for {} (ctx={:?})",
                        item.rel_path, item.context_tokens
                    )
                })?;
            let _ =
                ctb_formats_dcdata::tinywasm::Module::parse_bytes(&wasm_bytes)
                    .map_err(|e| {
                        anyhow!(
                            "tinywasm parse failed for {} (ctx={:?}): {e:?}",
                            item.rel_path,
                            item.context_tokens
                        )
                    })?;
        }
        assert!(
            stage0_count >= 170,
            "Expected >= 170 Stage 0 .wat entries across all 40 files, got {stage0_count}"
        );

        // Verify wildcard prefix resolution (`275` `*`) for polymorphic sequence/nested-list ops.
        let len_l_u8 = resolver.resolve_wasm_definition_tokens_in_context(
            DcChar::from_short(2543).to_u128(),
            &[
                DcShorthand::Short(2576),
                DcShorthand::parse(FormatId::U8.shorthand())?,
            ],
        );
        assert!(
            len_l_u8.is_some(),
            "Dc 2543 (len) must resolve `2576 f203` via `2576 275` wildcard"
        );
        let get_nested_list = resolver
            .resolve_wasm_definition_tokens_in_context(
                DcChar::from_short(2544).to_u128(),
                &[
                    DcShorthand::Short(2576),
                    DcShorthand::Short(2576),
                    DcShorthand::parse(FormatId::I32.shorthand())?,
                ],
            );
        assert!(
            get_nested_list.is_some(),
            "Dc 2544 (get) must resolve `2576 2576 f208` via `2576 2576 275` wildcard"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_dcmstring_to_wasm_rejects_stagel_types_in_wasm_valtype()
    -> Result<()> {
        // Routine `1927 260 262 280 262 2576 f208 263 263 712 6 f199 127 7 261 1928`
        // attempts to use StageL list type `2576` (`l/i32`) as a `.WASM` return type.
        // `.WASM` lowering must not depend on StageL Dcs (`2576`/`2577`).
        let resolver = default_syntax_resolver();
        for stagel_ty_short in [2576u32, 2577u32] {
            let shorthands = [
                DcShorthand::Short(1927),
                DcShorthand::Short(260),
                DcShorthand::Short(262),
                DcShorthand::Short(280),
                DcShorthand::Short(262),
                DcShorthand::Short(stagel_ty_short),
                DcShorthand::parse(FormatId::I32.shorthand())?,
                DcShorthand::Short(263),
                DcShorthand::Short(263),
                DcShorthand::Short(712),
                DcShorthand::Short(6),
                DcShorthand::parse(FormatId::Integer.shorthand())?,
                DcShorthand::Short(127),
                DcShorthand::Short(7),
                DcShorthand::Short(261),
                DcShorthand::Short(1928),
            ];
            let mut mstr = DcMstring::new();
            for sh in shorthands {
                mstr.push_char(DcChar::from_u128(sh.to_global_id()?));
            }
            assert!(
                dcmstring_to_wasm_with_resolver(&mstr, resolver.as_ref())
                    .is_err(),
                "dcmstring_to_wasm must reject StageL Dc {stagel_ty_short} inside .WASM valtype"
            );
        }
        Ok(())
    }

    #[crate::ctb_test]
    fn test_option_b_mid_step_capability_yield_preserves_live_heap_and_quota()
    -> Result<()> {
        let mk_dcmst = |s: &str| -> DcMstring {
            let mut m = DcMstring::new();
            for ch in s.chars() {
                m.push_char(DcChar::from_char(ch));
            }
            m
        };

        // Module with exported `__heap_ptr` and `__ctb_capability_yield`:
        // - Preserves live locals + heap data across two consecutive mid-step yields.
        // - Returns concatenation of (first half of initial input) + resp1 + resp2.
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (global $__heap_ptr (export "__heap_ptr") (mut i32) (i32.const 256))
              (func $__ctb_capability_yield (export "__ctb_capability_yield"))
              (func (export "step") (result i32)
                (local $in_ptr i32)
                (local $in_len i32)
                (local $half i32)
                (local $heap_buf i32)
                (local $req1_ptr i32)
                (local $req2_ptr i32)
                (local $r1_ptr i32)
                (local $r1_len i32)
                (local $r2_ptr i32)
                (local $r2_len i32)
                (local $out_ptr i32)
                (local $out_total i32)

                (local.set $in_ptr (i32.load (i32.const 0)))
                (local.set $in_len (i32.load (i32.const 4)))
                (local.set $half (i32.div_u (local.get $in_len) (i32.const 2)))
                ;; Ensure heap starts strictly above initial input slice (base_io_offset + in_len).
                (local.set $heap_buf (i32.add (local.get $in_ptr) (local.get $in_len)))
                (local.set $heap_buf (i32.and (i32.add (local.get $heap_buf) (i32.const 7)) (i32.const -8)))
                ;; Copy full initial input to $heap_buf as long-lived heap data across yields.
                (memory.copy (local.get $heap_buf) (local.get $in_ptr) (local.get $in_len))
                (local.set $req1_ptr (local.get $heap_buf))
                (local.set $req2_ptr (i32.add (local.get $heap_buf) (local.get $half)))
                (global.set $__heap_ptr (i32.add (local.get $heap_buf) (i32.const 64)))

                ;; Yield 1: send first half of input.
                (i32.store (i32.const 8) (local.get $req1_ptr))
                (i32.store (i32.const 12) (local.get $half))
                (call $__ctb_capability_yield)

                ;; After Resume 1: resp1 must be placed >= old $__heap_ptr ($heap_buf + 64).
                (local.set $r1_ptr (i32.load (i32.const 0)))
                (local.set $r1_len (i32.load (i32.const 4)))
                (if (i32.lt_u (local.get $r1_ptr) (i32.add (local.get $heap_buf) (i32.const 64)))
                  (then (unreachable)))

                ;; Yield 2: send second half from preserved heap buffer.
                (i32.store (i32.const 8) (local.get $req2_ptr))
                (i32.store (i32.const 12) (i32.sub (local.get $in_len) (local.get $half)))
                (call $__ctb_capability_yield)

                ;; After Resume 2: resp2 must not overwrite $heap_buf or $r1_ptr.
                (local.set $r2_ptr (i32.load (i32.const 0)))
                (local.set $r2_len (i32.load (i32.const 4)))
                (if (i32.lt_u (local.get $r2_ptr) (i32.add (local.get $r1_ptr) (local.get $r1_len)))
                  (then (unreachable)))

                ;; Write combined output above $__heap_ptr: [req1][r1][r2].
                (local.set $out_ptr (global.get $__heap_ptr))
                (memory.copy (local.get $out_ptr) (local.get $req1_ptr) (local.get $half))
                (memory.copy (i32.add (local.get $out_ptr) (local.get $half)) (local.get $r1_ptr) (local.get $r1_len))
                (memory.copy
                  (i32.add (local.get $out_ptr) (i32.add (local.get $half) (local.get $r1_len)))
                  (local.get $r2_ptr)
                  (local.get $r2_len))
                (local.set $out_total
                  (i32.add (local.get $half) (i32.add (local.get $r1_len) (local.get $r2_len))))
                (i32.store (i32.const 8) (local.get $out_ptr))
                (i32.store (i32.const 12) (local.get $out_total))
                (i32.const 0)))
        "#;
        let wasm_bytes = crate::converters::wat::wat_to_wasm(wat)?;
        let shared = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(50_000),
        );
        let init_doc = mk_dcmst("AABB");
        let mut session =
            DcWasmSession::from_wasm_bytes(&wasm_bytes, &init_doc, None)?
                .with_shared_task_quota(shared.clone())?;

        let WasmStepOutcome::RequestCapability(req1) = session.step()? else {
            bail!("Expected first mid-step capability request");
        };
        assert_eq!(req1, mk_dcmst("AA"));
        session.provide_capability_response(&mk_dcmst("R1"))?;

        let WasmStepOutcome::RequestCapability(req2) = session.step()? else {
            bail!("Expected second mid-step capability request");
        };
        assert_eq!(req2, mk_dcmst("BB"));
        session.provide_capability_response(&mk_dcmst("R2"))?;

        let WasmStepOutcome::Complete(final_doc) = session.step()? else {
            bail!("Expected completion after two capability resumes");
        };
        assert_eq!(final_doc, mk_dcmst("AAR1R2"));
        let snap = shared.snapshot()?;
        assert!(snap.total_instructions_executed > 0);
        assert_eq!(
            snap.total_instructions_executed,
            session.total_instructions_executed()
        );

        // Reserved `__ctb_capability_yield` with wrong signature must be rejected.
        let bad_wat = r#"
            (module
              (func (export "__ctb_capability_yield") (param i32) (result i32)
                (local.get 0))
              (func (export "main") (result i32) (i32.const 0)))
        "#;
        let bad_wasm = crate::converters::wat::wat_to_wasm(bad_wat)?;
        assert!(
            instrument_wasm_module_bytes(&bad_wasm).is_err(),
            "__ctb_capability_yield with non-() signature must fail instrumentation"
        );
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

    #[crate::ctb_test]
    fn test_pure_wasm_memoization_quota_fidelity_and_routine_profiler()
    -> Result<()> {
        let wat = r#"
            (module
              (memory (export "memory") 1)
              (func (export "step") (result i32)
                (local $i i32)
                (loop $l
                  (local.set $i (i32.add (local.get $i) (i32.const 1)))
                  (br_if $l (i32.lt_u (local.get $i) (i32.const 8))))
                (i32.store8 (i32.const 512) (i32.const 0x20))
                (i32.store8 (i32.const 513) (i32.const 0x41))
                (i32.store (i32.const 8) (i32.const 512))
                (i32.store (i32.const 12) (i32.const 2))
                (i32.const 0)))
        "#;
        let wasm_bytes = crate::converters::wat::wat_to_wasm(wat)?;
        let mut input = DcMstring::new();
        input.push_char(DcChar::from_unicode(u32::from(b'x'))?);

        let q1 = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(10_000),
        );
        let out1 = run_wasm_bytes_pure_conversion_with_quota(
            &wasm_bytes,
            &input,
            None,
            Some(q1.clone()),
        )?;
        let snap1 = q1.snapshot()?;
        assert!(snap1.total_instructions_executed > 1);

        // Second call hits PURE_WASM_CONVERSION_CACHE and charges identical compute/output units.
        let q2 = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default()
                .with_max_instructions_per_step(10_000),
        );
        let out2 = run_wasm_bytes_pure_conversion_with_quota(
            &wasm_bytes,
            &input,
            None,
            Some(q2.clone()),
        )?;
        let snap2 = q2.snapshot()?;
        assert_eq!(out1, out2);
        assert_eq!(
            snap1.total_instructions_executed,
            snap2.total_instructions_executed
        );
        assert_eq!(
            snap1.cumulative_output_bytes,
            snap2.cumulative_output_bytes
        );

        // Tighter quota than cached cost falls through to VM execution and exhausts cleanly.
        let q_tight = SharedWasmTaskQuota::new(
            DcWasmResourceLimits::default().with_max_instructions_per_step(2),
        );
        assert!(
            run_wasm_bytes_pure_conversion_with_quota(
                &wasm_bytes,
                &input,
                None,
                Some(q_tight),
            )
            .is_err()
        );

        // Verify opt-in Dc routine invocation profiler aggregation.
        let _ = take_dc_routine_profile_snapshot();
        set_dc_routine_profiling_enabled(true);
        let routine_dc = DcChar::from_short(2608);
        let params = vec![DcChar::from_unicode(u32::from(b'a'))?];
        let ret = vec![DcChar::from_unicode(u32::from(b'A'))?];
        record_dc_routine_invocation_profile(
            routine_dc,
            Some(8_589_934_592),
            &params,
            &ret,
            1_500,
            42,
        );
        record_dc_routine_invocation_profile(
            routine_dc,
            Some(8_589_934_592),
            &params,
            &ret,
            2_500,
            42,
        );
        set_dc_routine_profiling_enabled(false);
        let entries = take_dc_routine_profile_snapshot();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].call_count, 2);
        assert_eq!(entries[0].total_duration_ns, 4_000);
        assert_eq!(entries[0].executed_instructions, 42);
        Ok(())
    }

    #[crate::ctb_test]
    fn test_compile_system_dc_2608_head_and_earliest_stager_pin() -> Result<()>
    {
        use ctb_storage_minimal::shorthand::DcShorthand;

        let head_res = ctb_formats_dcdata::syntax::default_syntax_resolver();
        let head_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Short(2608),
            head_res.as_ref(),
        )?;
        assert!(
            head_wasm.starts_with(b"\0asm"),
            "Expected valid WASM header for HEAD Dc 2608"
        );

        let early_res =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                8_589_993_361,
            )?;
        let early_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Short(2608),
            early_res.as_ref(),
        )?;
        assert!(
            early_wasm.starts_with(b"\0asm"),
            "Expected valid WASM header for earliest StageR Dc 2608 (l8589993361)"
        );

        // Commits `0c62a50a4`..`8853f856e` (`2026-11-21`, superseded in
        // `fe9d129bf` at `l8589997484`) left `dc:260` unclosed, authentically
        // failing `Dc 2608` compilation at `l8589995915`.
        let broken_res =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                8_589_995_915,
            )?;
        assert!(
            compile_system_subject_wasm_bytes(
                DcShorthand::Short(2608),
                broken_res.as_ref(),
            )
            .is_err(),
            "Expected authentic historic failure for StageR Dc 2608 at l8589995915"
        );

        let repaired_res =
            ctb_formats_dcdata::syntax::syntax_resolver_at_most_recent(
                8_589_997_484,
            )?;
        let repaired_wasm = compile_system_subject_wasm_bytes(
            DcShorthand::Short(2608),
            repaired_res.as_ref(),
        )?;
        assert!(
            repaired_wasm.starts_with(b"\0asm"),
            "Expected valid WASM header for StageR Dc 2608 at l8589997484 (fe9d129bf)"
        );
        Ok(())
    }

    #[crate::ctb_test]
    fn test_deterministic_wasm_allowlist_and_lowered_document_repertoire_filter()
    -> Result<()> {
        use ctb_formats_dcdata::dc::{
            DC_BEGIN_LITERAL, DC_BEGIN_TYPE_DEF, DC_BEGIN_WASM_PROGRAM,
            DC_END_LITERAL, DC_END_TYPE_DEF, DC_END_WASM_PROGRAM, DC_LANG_SAY,
            DC_REQUEST_HOST_CAPABILITY_OP, DC_TYPE_ROUTINE, DC_WASM_I32_CONST,
            DC_WASM_NOP,
        };

        let resolver = default_syntax_resolver();
        let i32_dc = i32_type_dc();

        // 1. Deterministic `.WASM*` ops + `Dc 2616` (`RequestHostCapabilityOp` shorthand expansion) succeed:
        let mut ok_doc = DcMstring::new();
        ok_doc.push_char(DC_BEGIN_LITERAL);
        ok_doc.push_char(DC_BEGIN_TYPE_DEF);
        ok_doc.push_char(DC_TYPE_ROUTINE);
        ok_doc.push_char(i32_dc);
        ok_doc.push_char(DC_END_TYPE_DEF);
        ok_doc.push_char(DC_WASM_NOP);
        ok_doc.push_char(DC_WASM_I32_CONST);
        i32::encode_dc_mixed(&7, &mut ok_doc)?;
        ok_doc.push_char(DC_END_LITERAL);
        assert!(
            dcmstring_to_wasm_with_resolver(&ok_doc, resolver.as_ref())?
                .starts_with(b"\0asm")
        );

        for allowed_cap_dc in [
            ctb_formats_dcdata::dc::DC_MINIMAL_SYSTEM_GRAPH_QUERY,
            ctb_formats_dcdata::dc::DC_EXECUTE_PURE_WASM_PROGRAM,
            DC_REQUEST_HOST_CAPABILITY_OP,
        ] {
            assert!(
                resolver.token_fills_role(
                    allowed_cap_dc.to_u128(),
                    DcRole::AllowedWasmDocumentToken
                ),
                "Host capability Dc {allowed_cap_dc} must be permitted in AllowedWasmDocumentToken"
            );
        }
        let cap_tokens = resolver
            .resolve_wasm_definition_tokens_in_context(
                DC_REQUEST_HOST_CAPABILITY_OP.to_u128(),
                &[
                    ctb_storage_minimal::shorthand::DcShorthand::Short(2576),
                    ctb_storage_minimal::shorthand::DcShorthand::parse(
                        FormatId::U8.shorthand(),
                    )?,
                ],
            )
            .context(
                "Missing System graph .WASM definition for Dc 2616 in context (2576, f203)",
            )?;
        let mut cap_doc = DcMstring::new();
        for tok in cap_tokens {
            cap_doc.push_char(DcChar::from_u128(tok.to_global_id()?));
        }
        assert!(
            dcmstring_to_wasm_with_resolver(&cap_doc, resolver.as_ref())?
                .starts_with(b"\0asm"),
            "Dc 2616 (RequestHostCapabilityOp) in-graph .WASM target must pass the lowered WASM document repertoire filter"
        );

        // 2. Non-deterministic `.WASM*` instructions (float ops, trunc_sat_f*, float SIMD, relaxed SIMD)
        //    and reserved/untagged WASM Dcs are rejected fail-closed:
        for nondet_short in [
            689_u32, // f32.load
            690,     // f64.load
            703,     // f32.store
            704,     // f64.store
            714,     // f32.const
            715,     // f64.const
            738,     // f32.eq
            786,     // f32.abs
            805,     // f64.sqrt
            815,     // i32.trunc_f32_s
            825,     // f32.convert_i32_s
            835,     // i32.reinterpret_f32
            1159,    // i32.trunc_sat_f32_s (0xFC 0x00)
            1161,    // i32.trunc_sat_f64_s (0xFC 0x02)
            1434,    // f32x4.splat (0xFD)
            1480,    // f32x4.eq (0xFD)
            1644,    // f32x4.add (0xFD)
            1654,    // f64x2.sqrt (0xFD)
            1671,    // i8x16.relaxed_swizzle (0xFD 0x100)
            653,     // WASM Reserved 0x06
        ] {
            let mut bad = DcMstring::new();
            bad.push_char(DC_BEGIN_WASM_PROGRAM);
            bad.push_char(DcChar::from_short(nondet_short));
            bad.push_char(DC_END_WASM_PROGRAM);
            assert!(
                dcmstring_to_wasm_with_resolver(&bad, resolver.as_ref())
                    .is_err(),
                "Non-deterministic/untagged WASM Dc {nondet_short} must be rejected"
            );
        }

        // 3. Non-deterministic float Format Dcs (`Float` `f213`, `FloatIeee754` `f348`) are rejected as valtypes:
        for float_fmt in [FormatId::Float, FormatId::FloatIeee754] {
            let fmt_dc = DcChar::from_u128(float_fmt.dc_id().unwrap());
            let mut bad_sig = DcMstring::new();
            bad_sig.push_char(DC_BEGIN_LITERAL);
            bad_sig.push_char(DC_BEGIN_TYPE_DEF);
            bad_sig.push_char(DC_TYPE_ROUTINE);
            bad_sig.push_char(fmt_dc);
            bad_sig.push_char(DC_END_TYPE_DEF);
            bad_sig.push_char(DC_WASM_NOP);
            bad_sig.push_char(DC_END_LITERAL);
            assert!(
                dcmstring_to_wasm_with_resolver(&bad_sig, resolver.as_ref())
                    .is_err(),
                "Float format {:?} must be rejected in WASM signature",
                float_fmt
            );
        }

        // 4. Disallowed non-WASM Dcs (e.g. `Dc 256` `LangSay`) in a lowered WASM document are rejected:
        let mut non_wasm_doc = DcMstring::new();
        non_wasm_doc.push_char(DC_BEGIN_WASM_PROGRAM);
        non_wasm_doc.push_char(DC_LANG_SAY);
        non_wasm_doc.push_char(DC_END_WASM_PROGRAM);
        let non_wasm_err =
            dcmstring_to_wasm_with_resolver(&non_wasm_doc, resolver.as_ref())
                .unwrap_err();
        assert!(
            non_wasm_err.to_string().contains("WASM-lowered document"),
            "Unexpected error for disallowed non-WASM Dc: {non_wasm_err}"
        );

        // 5. Both WAT -> Dc-WASM lowering and raw `.wasm` binaries using `f32`/`f64` opcodes,
        //    `trunc_sat_f*`, or `f32`/`f64` types/locals/globals/blocktypes are rejected:
        for bad_wat in [
            r#"(module (func (export "main") (result i32) (f32.const 1.0) (drop) (i32.const 0)))"#,
            r#"(module (func (export "main") (result i32) (i32.trunc_sat_f64_s (f64.const 0.0))))"#,
            r#"(module (func (export "main") (result i32) (local f32) (i32.const 0)))"#,
            r#"(module (global f64 (f64.const 0.0)) (func (export "main") (result i32) (i32.const 0)))"#,
            r#"(module (func $h (param f32)) (func (export "main") (result i32) (i32.const 0)))"#,
        ] {
            assert!(
                crate::converters::wat::wat_to_wasm(bad_wat).is_err(),
                "WAT module with floating-point type/op must be rejected during Dc-WASM lowering: {bad_wat}"
            );
        }

        // Raw `\0asm` binary cases exercising `instrument_wasm_module_bytes` directly:
        // (a) `f32.const 0.0; drop; i32.const 0` (`0x43 00 00 00 00 1A 41 00 0B`)
        let raw_f32_const_wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07, 0x08, 0x01,
            0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x0a, 0x0c, 0x01, 0x0a,
            0x00, 0x43, 0x00, 0x00, 0x00, 0x00, 0x1a, 0x41, 0x00, 0x0b,
        ];
        // (b) `(local f32); i32.const 0` (`0x01 0x01 0x7D 0x41 0x00 0x0B`)
        let raw_f32_local_wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7f, 0x03, 0x02, 0x01, 0x00, 0x07, 0x08, 0x01,
            0x04, b'm', b'a', b'i', b'n', 0x00, 0x00, 0x0a, 0x08, 0x01, 0x06,
            0x01, 0x01, 0x7d, 0x41, 0x00, 0x0b,
        ];
        // (c) `(func (result f64) ...)` (`0x60 0x00 0x01 0x7C` in Type section)
        let raw_f64_sig_wasm: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x05, 0x01,
            0x60, 0x00, 0x01, 0x7c, 0x03, 0x02, 0x01, 0x00, 0x0a, 0x0d, 0x01,
            0x0b, 0x00, 0x44, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
            0x0b,
        ];
        for (label, raw_wasm) in [
            ("f32.const", raw_f32_const_wasm),
            ("f32 local", raw_f32_local_wasm),
            ("f64 signature", raw_f64_sig_wasm),
        ] {
            assert!(
                super::super::wasm_quota::instrument_wasm_module_bytes(raw_wasm)
                    .is_err(),
                "Raw WASM module ({label}) must be rejected by instrument_wasm_module_bytes"
            );
        }
        Ok(())
    }
}
