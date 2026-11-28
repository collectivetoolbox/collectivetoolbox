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

//! DWARF `(__TEXT, __eh_frame)` CIE/FDE relocation for 32-bit Mach-O objects.
//!
//! In Mach-O `.o` files, LLVM omits Mach-O relocation records for PC-relative
//! `pc_begin` and `lsda` fields in FDE headers, encoding them relative to the
//! object file's local section addresses. When sections are merged into an
//! executable, those relative offsets must be recomputed against the final
//! virtual addresses of `__text` and `__gcc_except_tab`.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{HashMap, HashSet};

/// Mapping of one section within a single input `.o` file from its object-local
/// address range to its final virtual address in the output executable.
#[derive(Debug, Clone, Copy)]
pub struct ObjectSectionSpan {
    /// Original `Section32::addr` in the `.o` file.
    pub orig_addr: u32,
    /// Section byte length in the `.o` file.
    pub size: u32,
    /// Relocated virtual address in the output executable.
    pub new_va: u32,
}

#[derive(Debug, Clone, Copy)]
struct CieLayout {
    has_z_augmentation: bool,
    fde_ptr_encoding: u8,
    lsda_ptr_encoding: Option<u8>,
}

/// Strips any trailing zero-length terminator from an individual object's
/// `__eh_frame` bytes so merged records remain contiguous until the final
/// executable terminator.
#[must_use]
pub fn trim_eh_frame_terminator(bytes: &[u8]) -> &[u8] {
    let mut pos: usize = 0;
    while let Some(len_bytes) = bytes.get(pos..pos.saturating_add(4)) {
        let Ok(arr) = <[u8; 4]>::try_from(len_bytes) else {
            break;
        };
        let rec_len = u32::from_le_bytes(arr);
        if rec_len == 0 {
            return bytes.get(..pos).unwrap_or(bytes);
        }
        let Ok(rec_len_usize) = usize::try_from(rec_len) else {
            break;
        };
        let Some(next_pos) = pos
            .checked_add(4)
            .and_then(|p| p.checked_add(rec_len_usize))
        else {
            break;
        };
        if next_pos > bytes.len() {
            break;
        }
        pos = next_pos;
    }
    bytes
}

/// Relocates implicit PC-relative `pc_begin` and `lsda` fields across all FDE
/// records in a single object file's `__eh_frame` slice.
///
/// # Errors
/// Returns an error if a CIE/FDE header is truncated or references an unmapped
/// target address.
pub fn relocate_object_eh_frame(
    eh_bytes: &mut [u8],
    orig_eh_addr: u32,
    new_eh_va: u32,
    explicit_reloc_offsets: &HashSet<u32>,
    object_sections: &[ObjectSectionSpan],
) -> Result<()> {
    let mut cies: HashMap<usize, CieLayout> = HashMap::new();
    let mut pos: usize = 0;

    while pos < eh_bytes.len() {
        let Some(header_end) = pos.checked_add(4) else {
            bail!("__eh_frame offset overflow");
        };
        if header_end > eh_bytes.len() {
            break;
        }
        let rec_len = read_u32_le(eh_bytes, pos)?;
        if rec_len == 0 {
            break;
        }
        let rec_len_usize = usize::try_from(rec_len)
            .context("__eh_frame record length exceeds usize")?;
        let rec_end = header_end
            .checked_add(rec_len_usize)
            .context("__eh_frame record end overflow")?;
        ensure!(
            rec_end <= eh_bytes.len(),
            "truncated __eh_frame record at offset {pos:#x} (end {rec_end:#x} > len {:#x})",
            eh_bytes.len()
        );

        let cie_id = read_u32_le(eh_bytes, header_end)?;
        if cie_id == 0 {
            let layout = parse_cie_record(eh_bytes, pos, rec_end)?;
            cies.insert(pos, layout);
        } else {
            let cie_id_usize = usize::try_from(cie_id)
                .context("__eh_frame CIE pointer exceeds usize")?;
            let cie_pos = header_end.checked_sub(cie_id_usize).with_context(|| {
                format!(
                    "invalid __eh_frame FDE CIE pointer {cie_id:#x} at {header_end:#x}"
                )
            })?;
            let cie = cies.get(&cie_pos).copied().with_context(|| {
                format!(
                    "__eh_frame FDE at {pos:#x} references unknown CIE at {cie_pos:#x}"
                )
            })?;
            relocate_fde_record(
                eh_bytes,
                pos,
                rec_end,
                cie,
                orig_eh_addr,
                new_eh_va,
                explicit_reloc_offsets,
                object_sections,
            )?;
        }

        pos = rec_end;
    }

    Ok(())
}

fn parse_cie_record(
    eh_bytes: &[u8],
    cie_start: usize,
    cie_end: usize,
) -> Result<CieLayout> {
    let mut cursor = cie_start
        .checked_add(8)
        .context("CIE header offset overflow")?;
    let version =
        *eh_bytes.get(cursor).context("truncated CIE version byte")?;
    cursor = cursor.checked_add(1).context("CIE cursor overflow")?;

    let aug_start = cursor;
    while cursor < cie_end {
        let b = *eh_bytes.get(cursor).context("truncated CIE augmentation")?;
        cursor = cursor.checked_add(1).context("CIE cursor overflow")?;
        if b == 0 {
            break;
        }
    }
    let aug_end_excl = cursor.saturating_sub(1);
    let aug_bytes = eh_bytes
        .get(aug_start..aug_end_excl)
        .context("invalid CIE augmentation slice")?;
    let aug_str = std::str::from_utf8(aug_bytes)
        .context("non-UTF-8 CIE augmentation string")?
        .to_owned();

    // Skip code_alignment_factor (ULEB128) and data_alignment_factor (SLEB128).
    let _code_align = read_uleb128(eh_bytes, &mut cursor, cie_end)?;
    let _data_align = read_sleb128(eh_bytes, &mut cursor, cie_end)?;

    if version == 1 {
        ensure!(cursor < cie_end, "truncated CIE return_address_register");
        cursor = cursor.checked_add(1).context("CIE cursor overflow")?;
    } else {
        let _ret_reg = read_uleb128(eh_bytes, &mut cursor, cie_end)?;
    }

    let mut fde_ptr_encoding: u8 = 0x00;
    let mut lsda_ptr_encoding: Option<u8> = None;
    let has_z_augmentation = aug_str.starts_with('z');

    if let Some(rest_aug) = aug_str.strip_prefix('z') {
        let aug_len_u64 = read_uleb128(eh_bytes, &mut cursor, cie_end)?;
        let aug_len =
            usize::try_from(aug_len_u64).context("CIE aug length overflow")?;
        let aug_data_end = cursor
            .checked_add(aug_len)
            .context("CIE aug_data_end overflow")?;
        ensure!(
            aug_data_end <= cie_end,
            "CIE augmentation data exceeds CIE record"
        );

        for ch in rest_aug.chars() {
            match ch {
                'L' => {
                    let enc = *eh_bytes
                        .get(cursor)
                        .context("truncated CIE 'L' encoding")?;
                    cursor =
                        cursor.checked_add(1).context("CIE cursor overflow")?;
                    lsda_ptr_encoding = Some(enc);
                }
                'P' => {
                    let p_enc = *eh_bytes
                        .get(cursor)
                        .context("truncated CIE 'P' encoding")?;
                    cursor =
                        cursor.checked_add(1).context("CIE cursor overflow")?;
                    let p_width = encoded_ptr_byte_size(p_enc)?;
                    cursor = cursor
                        .checked_add(p_width)
                        .context("CIE personality pointer overflow")?;
                }
                'R' => {
                    let enc = *eh_bytes
                        .get(cursor)
                        .context("truncated CIE 'R' encoding")?;
                    cursor =
                        cursor.checked_add(1).context("CIE cursor overflow")?;
                    fde_ptr_encoding = enc;
                }
                'S' | 'B' | 'G' => {}
                _ => {
                    // Stop parsing unknown trailing augmentation specifiers; we
                    // remain bounded by `aug_data_end`.
                    break;
                }
            }
        }
    }

    Ok(CieLayout {
        has_z_augmentation,
        fde_ptr_encoding,
        lsda_ptr_encoding,
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "FDE relocation requires record bounds, CIE encoding, and section address tables"
)]
fn relocate_fde_record(
    eh_bytes: &mut [u8],
    fde_start: usize,
    fde_end: usize,
    cie: CieLayout,
    orig_eh_addr: u32,
    new_eh_va: u32,
    explicit_reloc_offsets: &HashSet<u32>,
    object_sections: &[ObjectSectionSpan],
) -> Result<()> {
    let mut cursor = fde_start
        .checked_add(8)
        .context("FDE header offset overflow")?;
    let ptr_size = encoded_ptr_byte_size(cie.fde_ptr_encoding)?;

    if is_pcrel_32(cie.fde_ptr_encoding, ptr_size) {
        let field_off_u32 =
            u32::try_from(cursor).context("FDE pc_begin offset > u32")?;
        if !explicit_reloc_offsets.contains(&field_off_u32) {
            let raw_rel = read_u32_le(eh_bytes, cursor)?;
            let orig_field = orig_eh_addr.wrapping_add(field_off_u32);
            let orig_target = orig_field.wrapping_add(raw_rel);
            let new_target = map_orig_addr_to_va(orig_target, object_sections)
                .with_context(|| {
                    format!(
                        "FDE at {fde_start:#x} pc_begin target {orig_target:#x} not in any section"
                    )
                })?;
            let new_field = new_eh_va.wrapping_add(field_off_u32);
            write_u32_le(eh_bytes, cursor, new_target.wrapping_sub(new_field))?;
        }
    }

    // Advance past pc_begin and pc_range.
    cursor = cursor
        .checked_add(ptr_size)
        .and_then(|c| c.checked_add(ptr_size))
        .context("FDE range cursor overflow")?;
    ensure!(cursor <= fde_end, "truncated FDE header");

    if cie.has_z_augmentation {
        let aug_len_u64 = read_uleb128(eh_bytes, &mut cursor, fde_end)?;
        let aug_len =
            usize::try_from(aug_len_u64).context("FDE aug length overflow")?;
        if aug_len > 0 {
            if let Some(lsda_enc) = cie.lsda_ptr_encoding {
                if lsda_enc != 0xff {
                    let lsda_size = encoded_ptr_byte_size(lsda_enc)?;
                    if is_pcrel_32(lsda_enc, lsda_size) {
                        let field_off_u32 = u32::try_from(cursor)
                            .context("FDE lsda offset > u32")?;
                        if !explicit_reloc_offsets.contains(&field_off_u32) {
                            let raw_lsda = read_u32_le(eh_bytes, cursor)?;
                            if raw_lsda != 0 {
                                let orig_field =
                                    orig_eh_addr.wrapping_add(field_off_u32);
                                let orig_target =
                                    orig_field.wrapping_add(raw_lsda);
                                if let Some(new_target) = map_orig_addr_to_va(
                                    orig_target,
                                    object_sections,
                                ) {
                                    let new_field =
                                        new_eh_va.wrapping_add(field_off_u32);
                                    write_u32_le(
                                        eh_bytes,
                                        cursor,
                                        new_target.wrapping_sub(new_field),
                                    )?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn is_pcrel_32(enc: u8, byte_width: usize) -> bool {
    (enc & 0x70) == 0x10 && byte_width == 4
}

fn encoded_ptr_byte_size(enc: u8) -> Result<usize> {
    if enc == 0xff {
        return Ok(0);
    }
    match enc & 0x0f {
        0x00 => Ok(4), // DW_EH_PE_absptr on 32-bit
        0x02 | 0x0a => Ok(2),
        0x03 | 0x0b => Ok(4),
        0x04 | 0x0c => Ok(8),
        other => bail!("unsupported DWARF pointer encoding format {other:#x}"),
    }
}

fn map_orig_addr_to_va(
    orig_addr: u32,
    spans: &[ObjectSectionSpan],
) -> Option<u32> {
    for span in spans {
        if span.size == 0 {
            continue;
        }
        let end = span.orig_addr.saturating_add(span.size);
        if orig_addr >= span.orig_addr && orig_addr < end {
            let delta = orig_addr.wrapping_sub(span.orig_addr);
            return Some(span.new_va.wrapping_add(delta));
        }
    }
    for span in spans {
        if orig_addr == span.orig_addr {
            return Some(span.new_va);
        }
    }
    None
}

fn read_u32_le(buf: &[u8], offset: usize) -> Result<u32> {
    let slice = buf
        .get(offset..offset.saturating_add(4))
        .context("out-of-bounds u32 read in __eh_frame")?;
    let arr = <[u8; 4]>::try_from(slice).context("short u32 slice")?;
    Ok(u32::from_le_bytes(arr))
}

fn write_u32_le(buf: &mut [u8], offset: usize, value: u32) -> Result<()> {
    let dst = buf
        .get_mut(offset..offset.saturating_add(4))
        .context("out-of-bounds u32 write in __eh_frame")?;
    dst.copy_from_slice(&value.to_le_bytes());
    Ok(())
}

fn read_uleb128(buf: &[u8], cursor: &mut usize, limit: usize) -> Result<u64> {
    let mut result: u64 = 0;
    let mut shift: u32 = 0;
    loop {
        ensure!(*cursor < limit, "truncated ULEB128 in __eh_frame");
        let byte = *buf.get(*cursor).context("ULEB128 out of bounds")?;
        *cursor = cursor.checked_add(1).context("ULEB128 cursor overflow")?;
        let low = u64::from(byte & 0x7f);
        if shift < 64 {
            result |= low << shift;
        }
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift = shift.saturating_add(7);
    }
}

fn read_sleb128(buf: &[u8], cursor: &mut usize, limit: usize) -> Result<i64> {
    let mut result: i64 = 0;
    let mut shift: u32 = 0;
    let mut byte: u8;
    loop {
        ensure!(*cursor < limit, "truncated SLEB128 in __eh_frame");
        byte = *buf.get(*cursor).context("SLEB128 out of bounds")?;
        *cursor = cursor.checked_add(1).context("SLEB128 cursor overflow")?;
        let low = i64::from(byte & 0x7f);
        if shift < 64 {
            result |= low << shift;
        }
        shift = shift.saturating_add(7);
        if (byte & 0x80) == 0 {
            break;
        }
    }
    if shift < 64 && (byte & 0x40) != 0 {
        result |= (-1_i64) << shift;
    }
    Ok(result)
}
