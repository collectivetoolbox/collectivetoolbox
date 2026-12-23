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

//! Pure WebAssembly binary immediate readers and V2 structural-checkpoint planner
//! used by the offline `wasm_to_rust` Stage 0 `.wat` substitute transpiler
//! (extracted from the retired host `wasm_quota.rs` module).

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use ctb_formats_dcdata::tinywasm::types::{
    ConstInstruction, DataKind, Global, TinyWasmModule,
};

pub(super) const WASM_HEADER: [u8; 8] =
    [0x00, 0x61, 0x73, 0x6D, 0x01, 0x00, 0x00, 0x00];

pub(super) const SEC_CODE: u8 = 10;

/// Maximum straight-line non-loop/non-bulk/non-grow WASM operations permitted
/// in V2 structural-checkpoint metering before inserting a stride checkpoint.
const V2_MAX_STRAIGHT_LINE_OPS: u32 = 256;

/// Decoded WebAssembly structured control-flow `blocktype` immediate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum WasmBlockType {
    Empty,
    ValType(u8),
    TypeIdx(u32),
}

pub(super) fn read_byte(bytes: &[u8], pos: &mut usize) -> Result<u8> {
    let b = *bytes
        .get(*pos)
        .context("Unexpected EOF while reading WASM binary")?;
    *pos = pos.saturating_add(1);
    Ok(b)
}

pub(super) fn read_uleb_u32(bytes: &[u8], pos: &mut usize) -> Result<u32> {
    let mut result = 0u32;
    let mut shift = 0u32;
    loop {
        let byte = read_byte(bytes, pos)?;
        let low = u32::from(byte & 0x7F);
        let shifted = low
            .checked_shl(shift)
            .context("ULEB128 shift overflow in WASM binary")?;
        result |= shifted;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift = shift.saturating_add(7);
        ensure!(shift < 35, "Invalid u32 LEB128 encoding in WASM binary");
    }
}

pub(super) fn read_sleb_i32(bytes: &[u8], pos: &mut usize) -> Result<i32> {
    let mut result = 0u32;
    let mut shift = 0u32;
    for _ in 0..5 {
        let byte = read_byte(bytes, pos)?;
        result |= u32::from(byte & 0x7F).wrapping_shl(shift);
        shift = shift.saturating_add(7);
        if (byte & 0x80) == 0 {
            if shift < 32 && (byte & 0x40) != 0 {
                result |= (!0u32).wrapping_shl(shift);
            }
            return Ok(i32::from_le_bytes(result.to_le_bytes()));
        }
    }
    bail!("Overlong s32 LEB128 immediate in WASM binary")
}

pub(super) fn read_sleb_i64(bytes: &[u8], pos: &mut usize) -> Result<i64> {
    let mut result = 0u64;
    let mut shift = 0u32;
    for _ in 0..10 {
        let byte = read_byte(bytes, pos)?;
        result |= u64::from(byte & 0x7F).wrapping_shl(shift);
        shift = shift.saturating_add(7);
        if (byte & 0x80) == 0 {
            if shift < 64 && (byte & 0x40) != 0 {
                result |= (!0u64).wrapping_shl(shift);
            }
            return Ok(i64::from_le_bytes(result.to_le_bytes()));
        }
    }
    bail!("Overlong s64 LEB128 immediate in WASM binary")
}

pub(super) fn read_blocktype(
    bytes: &[u8],
    pos: &mut usize,
) -> Result<WasmBlockType> {
    let first = *bytes
        .get(*pos)
        .context("Unexpected EOF while reading WASM blocktype")?;
    if first == 0x63 || first == 0x64 {
        bail!(
            "Typed reference blocktype {first:#04x} is not supported in substitutes"
        );
    }
    let mut result = 0u64;
    let mut shift = 0u32;
    for _ in 0..5 {
        let byte = read_byte(bytes, pos)?;
        result |= u64::from(byte & 0x7F).wrapping_shl(shift);
        shift = shift.saturating_add(7);
        if (byte & 0x80) == 0 {
            if shift < 64 && (byte & 0x40) != 0 {
                result |= (!0u64).wrapping_shl(shift);
            }
            let signed = i64::from_le_bytes(result.to_le_bytes());
            if signed < 0 {
                let code = match signed {
                    -64 => return Ok(WasmBlockType::Empty),
                    -1 => 0x7F,
                    -2 => 0x7E,
                    -3 => 0x7D,
                    -4 => 0x7C,
                    -5 => 0x7B,
                    -16 => 0x70,
                    -17 => 0x6F,
                    other => bail!(
                        "Unsupported negative blocktype {other} in WASM binary"
                    ),
                };
                return Ok(WasmBlockType::ValType(code));
            }
            let idx = u32::try_from(signed)
                .context("WASM blocktype index exceeds u32 range")?;
            return Ok(WasmBlockType::TypeIdx(idx));
        }
    }
    bail!("Overlong s33 blocktype immediate in WASM binary")
}

pub(super) fn read_memarg(
    bytes: &[u8],
    pos: &mut usize,
) -> Result<(u32, u32)> {
    let align_flags = read_uleb_u32(bytes, pos)?;
    let mem_idx = if (align_flags & 0x40) != 0 {
        read_uleb_u32(bytes, pos)?
    } else {
        0
    };
    let offset = read_uleb_u32(bytes, pos)?;
    Ok((mem_idx, offset))
}

pub(super) fn eval_const_offset(
    instr: &ConstInstruction,
    globals: &[Global],
) -> Option<usize> {
    match instr {
        ConstInstruction::I32Const(v) => {
            usize::try_from(u32::from_le_bytes(v.to_le_bytes())).ok()
        }
        ConstInstruction::I64Const(v) => {
            usize::try_from(u64::from_le_bytes(v.to_le_bytes())).ok()
        }
        ConstInstruction::GlobalGet(idx) => {
            let g_idx = usize::try_from(*idx).ok()?;
            let g = globals.get(g_idx)?;
            eval_const_offset(&g.init, globals)
        }
        _ => None,
    }
}

pub(super) fn compute_static_data_end(parsed: &TinyWasmModule) -> usize {
    let mut max_end = 0usize;
    for seg in &parsed.data {
        if let DataKind::Active { mem: 0, offset } = &seg.kind
            && !seg.data.is_empty()
            && let Some(start) = eval_const_offset(offset, &parsed.globals)
        {
            let end = start.saturating_add(seg.data.len());
            max_end = max_end.max(end);
        }
    }
    max_end
}

#[derive(Debug, Clone, Copy)]
enum V2ControlFrame {
    BlockOrIf {
        saved_ops: u32,
        then_end_ops: Option<u32>,
    },
    Loop,
}

/// Deterministic single-pass V2 checkpoint placement state machine matching
/// `stage_1_impls/std/runtime/wasm_quota_v2.sl3` for Stage 0 `.wat` substitute transpilation.
#[derive(Debug, Clone)]
pub(super) struct V2CheckpointPlanner {
    ops_since_checkpoint: u32,
    stack: Vec<V2ControlFrame>,
}

impl V2CheckpointPlanner {
    pub(super) fn new() -> Self {
        Self {
            ops_since_checkpoint: 0,
            stack: Vec::new(),
        }
    }

    pub(super) fn on_loop_header(&mut self) {
        self.stack.push(V2ControlFrame::Loop);
        self.ops_since_checkpoint = 0;
    }

    pub(super) fn before_block_or_if(&mut self) -> bool {
        let emit = self.before_ordinary_op();
        self.stack.push(V2ControlFrame::BlockOrIf {
            saved_ops: self.ops_since_checkpoint,
            then_end_ops: None,
        });
        emit
    }

    pub(super) fn on_else(&mut self) {
        if let Some(V2ControlFrame::BlockOrIf {
            saved_ops,
            then_end_ops,
        }) = self.stack.last_mut()
        {
            *then_end_ops = Some(self.ops_since_checkpoint);
            self.ops_since_checkpoint = *saved_ops;
        }
    }

    pub(super) fn on_end(&mut self) {
        match self.stack.pop() {
            Some(V2ControlFrame::Loop) => {
                self.ops_since_checkpoint = 0;
            }
            Some(V2ControlFrame::BlockOrIf {
                saved_ops,
                then_end_ops,
            }) => {
                let alt_ops = if let Some(then_ops) = then_end_ops {
                    then_ops
                } else {
                    saved_ops
                };
                self.ops_since_checkpoint =
                    self.ops_since_checkpoint.max(alt_ops);
            }
            None => {}
        }
    }

    pub(super) fn before_bulk_or_grow_op(&mut self) {
        self.ops_since_checkpoint = 0;
    }

    pub(super) fn before_ordinary_op(&mut self) -> bool {
        if self.ops_since_checkpoint >= V2_MAX_STRAIGHT_LINE_OPS {
            self.ops_since_checkpoint = 1;
            true
        } else {
            self.ops_since_checkpoint =
                self.ops_since_checkpoint.saturating_add(1);
            false
        }
    }
}
