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

mod bootstrap_bundler;
mod converter_chain;
mod graph_eval;
mod inline_sub;
mod limits;
mod module_encoder;
mod quota_state;
mod session;
mod stager_and_substitutes;
mod worker;

pub(crate) use inline_sub::{
    run_substitute_descriptor_inline_with_capability_fn,
    try_lookup_stager_dcs_routine_substitute,
};
pub(crate) use worker::decode_output_bytes_to_dcmstring as worker_decode_output_bytes;

pub use quota_state::{
    CTB_CAPABILITY_YIELD_EXPORT, CTB_EXHAUSTED_EXPORT,
    CTB_HOST_CAPABILITY_IMPORT_NAME, CTB_HOST_IMPORT_MODULE,
    CTB_HOST_PREEMPT_IMPORT_NAME, CTB_HOST_SUSPEND_IMPORT_NAME,
    CTB_INTERRUPTED_OP_EXPORT, CTB_MAX_MEM_PAGES_EXPORT,
    CTB_MAX_TABLE_ELEMS_EXPORT, CTB_OP_ORDINAL_EXPORT,
    CTB_PHYS_MAX_MEM_PAGES_EXPORT, CTB_PHYS_MAX_TABLE_ELEMS_EXPORT,
    CTB_PREEMPT_TARGET_OP_EXPORT, CTB_QUOTA_CONSUMED_EXPORT,
    CTB_QUOTA_REMAINING_EXPORT, CTB_REQUIRED_COST_EXPORT,
    CTB_RESUME_TARGET_OP_EXPORT, CTB_SUSPEND_YIELD_EXPORT,
    CTB_TOTAL_MEM_PAGES_EXPORT, CTB_TOTAL_TABLE_ELEMS_EXPORT,
    CTB_V3_DEDUCT_1_EXPORT, CTB_V3_DEDUCT_EXPORT, CTB_WASM_START_EXPORT,
    InstrumentedWasmModule, SharedWasmTaskQuota, SharedWasmTaskQuotaState,
    instrument_wasm_module_bytes, instrument_wasm_module_bytes_with_resolver,
};

pub use super::wasm_capabilities::run_wasm_session_pure_with_graph_capabilities;
pub use bootstrap_bundler::*;
pub use converter_chain::*;
pub use graph_eval::*;
pub use limits::*;
pub use module_encoder::*;
pub use session::*;
pub use stager_and_substitutes::*;
pub(crate) use worker::*;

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
        let gid = ch.to_u128();
        role.matches_canonical(gid) || self.resolver.token_fills_role(gid, role)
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

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    reason = "FormatId::I32 always has an assigned Dc ID in tests"
)]
pub(crate) fn i32_type_dc() -> DcChar {
    DcChar::from_u128(FormatId::I32.dc_id().unwrap())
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
}
