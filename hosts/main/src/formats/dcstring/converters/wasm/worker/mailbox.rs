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

//! Linear-memory mailbox read, write, capability-response, and push-event helpers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;
use super::*;

pub(crate) fn align_up_8(val: usize) -> Result<usize> {
    let rem = val & 7;
    if rem == 0 {
        Ok(val)
    } else {
        val.checked_add(8usize.saturating_sub(rem))
            .context("Linear memory offset overflow during 8-byte alignment")
    }
}

pub(crate) fn decode_output_bytes_to_dcmstring(
    out_bytes: &[u8],
) -> Result<DcMstring> {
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

pub(in crate::converters::wasm) trait HostLinearMemory {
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

pub(in crate::converters::wasm) fn read_output_mailbox_header_from_mem<
    M: HostLinearMemory,
>(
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
pub(in crate::converters::wasm) fn write_input_on_memory<M: HostLinearMemory>(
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

pub(in crate::converters::wasm) fn apply_capability_response_on_memory<
    M: HostLinearMemory,
>(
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

pub(in crate::converters::wasm) fn apply_push_event_on_memory<
    M: HostLinearMemory,
>(
    mem: &mut M,
    base_io_offset: usize,
    push_bytes: &[u8],
    heap_ptr: usize,
    total_store_pages: usize,
    max_allowed_pages: usize,
) -> std::result::Result<(Option<usize>, u32, u32, usize), Option<u64>> {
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
    let push_ptr = align_up_8(
        base_io_offset
            .max(prev_in_end)
            .max(prev_out_end)
            .max(heap_ptr),
    )
    .map_err(|_| None)?;
    let push_len = push_bytes.len();
    let required_bytes = push_ptr.checked_add(push_len).ok_or(None)?;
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
    if !push_bytes.is_empty() {
        mem.mem_store(push_ptr, push_bytes).map_err(|_| None)?;
    }
    let push_ptr_u32 = u32::try_from(push_ptr).map_err(|_| None)?;
    let push_len_u32 = u32::try_from(push_len).map_err(|_| None)?;
    let mut next_in_hdr = [0u8; 8];
    next_in_hdr[0..4].copy_from_slice(&push_ptr_u32.to_le_bytes());
    next_in_hdr[4..8].copy_from_slice(&push_len_u32.to_le_bytes());
    mem.mem_store(0, &next_in_hdr).map_err(|_| None)?;
    let aligned_end = align_up_8(required_bytes).map_err(|_| None)?;
    Ok((updated_total, push_ptr_u32, push_len_u32, aligned_end))
}

pub(super) fn reset_output_mailbox_on_mem<M: HostLinearMemory>(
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

pub(in crate::converters::wasm) fn last_nonzero_memory_end_on_slice(
    slice: &[u8],
) -> usize {
    // Reason for fallback: an all-zero initial memory has 0 nonzero bytes written.
    slice
        .iter()
        .rposition(|&b| b != 0)
        .map_or(0, |idx| idx.saturating_add(1))
}

pub(in crate::converters::wasm) fn map_start_section_error(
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
