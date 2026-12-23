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

//! IA-32 Mach-O section layout, symbol/stub synthesis, and chunk relocation emission.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

#[expect(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "Single-pass layout and relocation pipeline keeps section/stub/pointer invariants together"
)]
pub(crate) fn build_executable(
    config: &LinkerConfig,
    objects: &[ParsedObject],
    defined_globals: &HashMap<Vec<u8>, GlobalDef>,
    resolved_entry_sym: &[u8],
    dylib_stubs: &[DylibStub],
    used_dylib_indices: &[usize],
    raw_to_canonical_ext: &HashMap<Vec<u8>, Vec<u8>>,
    ext_imports_map: &mut BTreeMap<Vec<u8>, ExternalImport>,
) -> Result<Vec<u8>> {
    // 1. Scan all relocations and input pointer sections to discover needed
    //    function stubs (`__TEXT, __symbol_stub`) and non-lazy symbol pointers
    //    (`__DATA, __nl_symbol_ptr`).
    let mut stub_ext_names: Vec<Vec<u8>> = Vec::new();
    let mut stub_index_by_ext: HashMap<Vec<u8>, usize> = HashMap::new();

    // Pointer slots in `(__DATA, __nl_symbol_ptr)`:
    // - First `stub_ext_names.len()` slots back the 6-byte `jmp *ptr` stubs 1-to-1
    //   (reused if the same external symbol is also referenced via `__pointers`).
    // - Additional slots hold external data pointers and local/internal pointers
    //   originating from input `(__IMPORT, __pointers)` sections.
    let mut nl_slots: Vec<NlPointerSource> = Vec::new();
    let mut ext_nl_slot_by_name: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut internal_global_nl_slot: HashMap<Vec<u8>, usize> = HashMap::new();
    let mut obj_ptr_slot_map: HashMap<(usize, usize, u32), usize> =
        HashMap::new();

    // First collect all external symbols needing a function stub.
    for (obj_idx, obj) in objects.iter().enumerate() {
        for sect in &obj.sections {
            if sect.is_debug()
                || sect.is_pointer_section()
                || sect.is_zerofill()
            {
                continue;
            }
            let out_seg =
                normalize_output_segname(&sect.segname, &sect.sectname);
            for rel in &sect.relocs {
                if rel.r_scattered(LittleEndian, macho::CPU_TYPE_X86) {
                    continue;
                }
                let info = rel.info(LittleEndian);
                if !info.r_extern {
                    continue;
                }
                let sym_idx = usize::try_from(info.r_symbolnum)
                    .context("reloc symbol index overflow")?;
                let sym = obj.symbols.get(sym_idx).with_context(|| {
                    format!(
                        "invalid reloc symbol index {sym_idx} in object #{}",
                        obj_idx
                    )
                })?;
                if defined_globals.contains_key(&sym.name) {
                    continue;
                }
                if info.r_pcrel || out_seg == "__TEXT" {
                    let canonical = raw_to_canonical_ext
                        .get(&sym.name)
                        .with_context(|| {
                            format!(
                                "missing external import mapping for '{}'",
                                String::from_utf8_lossy(&sym.name)
                            )
                        })?;
                    if !stub_index_by_ext.contains_key(canonical) {
                        let s_idx = stub_ext_names.len();
                        stub_ext_names.push(canonical.clone());
                        stub_index_by_ext.insert(canonical.clone(), s_idx);
                    }
                }
            }
        }
    }

    for ext_name in &stub_ext_names {
        let slot_idx = nl_slots.len();
        nl_slots.push(NlPointerSource::External(ext_name.clone()));
        ext_nl_slot_by_name.insert(ext_name.clone(), slot_idx);
    }

    // Map all input `(__IMPORT, __pointers)` / `S_NON_LAZY_SYMBOL_POINTERS` slots.
    // Local slot target VAs will be patched once section VAs are assigned.
    let mut deferred_local_ptr_slots: Vec<(usize, usize, u32)> = Vec::new();
    for (obj_idx, obj) in objects.iter().enumerate() {
        for (sect_idx, sect) in obj.sections.iter().enumerate() {
            if !sect.is_pointer_section() {
                continue;
            }
            let entry_count = usize::try_from(sect.size >> 2)
                .context("pointer section count overflow")?;
            let ind_base = usize::try_from(sect.reserved1)
                .context("indirect symbol base overflow")?;

            for entry_i in 0..entry_count {
                let byte_off_usize = entry_i
                    .checked_mul(4)
                    .context("pointer slot offset overflow")?;
                let byte_off_u32 = u32::try_from(byte_off_usize)
                    .context("pointer slot u32 overflow")?;
                let ind_idx = ind_base
                    .checked_add(entry_i)
                    .context("indirect symbol index overflow")?;
                let ind_val =
                    *obj.indirect_symbols.get(ind_idx).with_context(|| {
                        format!(
                            "missing indirect symbol #{ind_idx} in '{}'",
                            obj.label
                        )
                    })?;

                let ind_sym = macho::IndirectSymbol(ind_val);
                let slot_idx = if ind_sym.is_abs() && ind_sym.is_local() {
                    let raw_val = read_u32_le(&sect.data, byte_off_usize)?;
                    let idx = nl_slots.len();
                    nl_slots.push(NlPointerSource::AbsValue(raw_val));
                    idx
                } else if ind_sym.is_local() {
                    let orig_ptr = read_u32_le(&sect.data, byte_off_usize)?;
                    let idx = nl_slots.len();
                    nl_slots.push(NlPointerSource::LocalVa(0));
                    deferred_local_ptr_slots.push((idx, obj_idx, orig_ptr));
                    idx
                } else {
                    let sym_idx = usize::try_from(ind_val)
                        .context("indirect sym_idx overflow")?;
                    let sym = obj.symbols.get(sym_idx).with_context(|| {
                        format!(
                            "invalid indirect sym #{sym_idx} in '{}'",
                            obj.label
                        )
                    })?;
                    if defined_globals.contains_key(&sym.name) {
                        if let Some(&existing) =
                            internal_global_nl_slot.get(&sym.name)
                        {
                            existing
                        } else {
                            let idx = nl_slots.len();
                            nl_slots.push(NlPointerSource::LocalVa(0));
                            internal_global_nl_slot
                                .insert(sym.name.clone(), idx);
                            idx
                        }
                    } else {
                        let canonical = raw_to_canonical_ext
                            .get(&sym.name)
                            .with_context(|| {
                                format!(
                                    "missing external import for pointer '{}'",
                                    String::from_utf8_lossy(&sym.name)
                                )
                            })?;
                        if let Some(&existing) =
                            ext_nl_slot_by_name.get(canonical)
                        {
                            existing
                        } else {
                            let idx = nl_slots.len();
                            nl_slots.push(NlPointerSource::External(
                                canonical.clone(),
                            ));
                            ext_nl_slot_by_name.insert(canonical.clone(), idx);
                            idx
                        }
                    }
                };

                obj_ptr_slot_map
                    .insert((obj_idx, sect_idx, byte_off_u32), slot_idx);
            }
        }
    }

    // 2. Group and merge sections into ordered `__TEXT` and `__DATA` output sections.
    let mut text_sections: Vec<OutputSection> = Vec::new();
    let mut data_regular_sections: Vec<OutputSection> = Vec::new();
    let mut data_zerofill_sections: Vec<OutputSection> = Vec::new();
    let mut text_key_map: HashMap<OutputSectionKey, usize> = HashMap::new();
    let mut data_reg_key_map: HashMap<OutputSectionKey, usize> = HashMap::new();
    let mut data_zf_key_map: HashMap<OutputSectionKey, usize> = HashMap::new();

    // Ensure `(__TEXT, __text)` comes first in `__TEXT` if any code exists.
    ensure_output_section(
        &mut text_sections,
        &mut text_key_map,
        "__TEXT",
        "__text",
        macho::S_REGULAR
            | macho::S_ATTR_PURE_INSTRUCTIONS
            | macho::S_ATTR_SOME_INSTRUCTIONS,
        4,
    );

    if !stub_ext_names.is_empty() {
        let stub_bytes_len = u32::try_from(stub_ext_names.len())
            .context("stub count overflow")?
            .checked_mul(STUB_ENTRY_SIZE)
            .context("stub size overflow")?;
        let stub_usize =
            usize::try_from(stub_bytes_len).context("stub usize overflow")?;
        text_sections.push(OutputSection {
            segname: String::from("__TEXT"),
            sectname: String::from("__symbol_stub"),
            flags: macho::S_SYMBOL_STUBS
                | macho::S_ATTR_PURE_INSTRUCTIONS
                | macho::S_ATTR_SOME_INSTRUCTIONS,
            align_pow2: 2,
            reserved1: 0,
            reserved2: STUB_ENTRY_SIZE,
            va: 0,
            size: stub_bytes_len,
            file_offset: 0,
            data: vec![0u8; stub_usize],
            chunks: Vec::new(),
        });
    }

    if !nl_slots.is_empty() {
        let nl_bytes_len = u32::try_from(nl_slots.len())
            .context("nl_slots count overflow")?
            .checked_mul(PTR_ENTRY_SIZE)
            .context("nl_slots size overflow")?;
        let nl_usize =
            usize::try_from(nl_bytes_len).context("nl_slots usize overflow")?;
        let stub_count_u32 = u32::try_from(stub_ext_names.len())
            .context("stub count u32 overflow")?;
        data_regular_sections.push(OutputSection {
            segname: String::from("__DATA"),
            sectname: String::from("__nl_symbol_ptr"),
            flags: macho::SectionFlags::from(macho::S_NON_LAZY_SYMBOL_POINTERS),
            align_pow2: 2,
            reserved1: stub_count_u32,
            reserved2: 0,
            va: 0,
            size: nl_bytes_len,
            file_offset: 0,
            data: vec![0u8; nl_usize],
            chunks: Vec::new(),
        });
    }

    let mut eh_frame_chunks: Vec<PlacedChunk> = Vec::new();
    let mut eh_frame_data: Vec<u8> = Vec::new();
    let mut eh_frame_align: u32 = 2;

    for (obj_idx, obj) in objects.iter().enumerate() {
        for (sect_idx, sect) in obj.sections.iter().enumerate() {
            if sect.is_debug() || sect.is_pointer_section() {
                continue;
            }
            let out_seg =
                normalize_output_segname(&sect.segname, &sect.sectname);
            let out_sect = normalize_output_sectname(out_seg, &sect.sectname);

            if out_seg == "__TEXT" && out_sect == "__eh_frame" {
                let trimmed = trim_eh_frame_terminator(&sect.data);
                if trimmed.is_empty() {
                    continue;
                }
                eh_frame_align = eh_frame_align.max(sect.align_pow2);
                let align_bytes = pow2_u32(sect.align_pow2)?;
                let cur_len = u32::try_from(eh_frame_data.len())
                    .context("__eh_frame size overflow")?;
                let aligned_off = align_up_u32(cur_len, align_bytes)?;
                let pad_len =
                    usize::try_from(aligned_off.saturating_sub(cur_len))
                        .context("pad usize overflow")?;
                eh_frame_data
                    .resize(eh_frame_data.len().saturating_add(pad_len), 0);
                let trimmed_len = u32::try_from(trimmed.len())
                    .context("trimmed __eh_frame overflow")?;
                eh_frame_data.extend_from_slice(trimmed);
                eh_frame_chunks.push(PlacedChunk {
                    obj_idx,
                    sect_idx,
                    offset_in_out_sect: aligned_off,
                    trimmed_size: trimmed_len,
                });
                continue;
            }

            if sect.is_zerofill() {
                let out_idx = ensure_output_section(
                    &mut data_zerofill_sections,
                    &mut data_zf_key_map,
                    "__DATA",
                    out_sect,
                    macho::SectionFlags::from(macho::S_ZEROFILL),
                    sect.align_pow2,
                );
                let out_s = data_zerofill_sections
                    .get_mut(out_idx)
                    .context("missing zerofill section")?;
                out_s.align_pow2 = out_s.align_pow2.max(sect.align_pow2);
                let align_bytes = pow2_u32(sect.align_pow2)?;
                let aligned_off = align_up_u32(out_s.size, align_bytes)?;
                out_s.size = aligned_off
                    .checked_add(sect.size)
                    .context("zerofill section size overflow")?;
                out_s.chunks.push(PlacedChunk {
                    obj_idx,
                    sect_idx,
                    offset_in_out_sect: aligned_off,
                    trimmed_size: sect.size,
                });
            } else if out_seg == "__TEXT" {
                let clean_flags = clean_output_section_flags(sect.flags);
                let out_idx = ensure_output_section(
                    &mut text_sections,
                    &mut text_key_map,
                    "__TEXT",
                    out_sect,
                    clean_flags,
                    sect.align_pow2,
                );
                append_regular_chunk(
                    text_sections
                        .get_mut(out_idx)
                        .context("missing __TEXT output section")?,
                    obj_idx,
                    sect_idx,
                    sect,
                )?;
            } else {
                let clean_flags = clean_output_section_flags(sect.flags);
                let out_idx = ensure_output_section(
                    &mut data_regular_sections,
                    &mut data_reg_key_map,
                    out_seg,
                    out_sect,
                    clean_flags,
                    sect.align_pow2,
                );
                append_regular_chunk(
                    data_regular_sections
                        .get_mut(out_idx)
                        .context("missing __DATA output section")?,
                    obj_idx,
                    sect_idx,
                    sect,
                )?;
            }
        }
    }

    if !eh_frame_data.is_empty() {
        // Append final 4-byte zero terminator so Darwin 8 _Unwind_Find_FDE stops cleanly.
        eh_frame_data.extend_from_slice(&0u32.to_le_bytes());
        let eh_size = u32::try_from(eh_frame_data.len())
            .context("__eh_frame total size overflow")?;
        text_sections.push(OutputSection {
            segname: String::from("__TEXT"),
            sectname: String::from("__eh_frame"),
            flags: macho::S_COALESCED
                | macho::S_ATTR_NO_TOC
                | macho::S_ATTR_STRIP_STATIC_SYMS
                | macho::S_ATTR_LIVE_SUPPORT,
            align_pow2: eh_frame_align,
            reserved1: 0,
            reserved2: 0,
            va: 0,
            size: eh_size,
            file_offset: 0,
            data: eh_frame_data,
            chunks: eh_frame_chunks,
        });
    }

    // Allocate common tentative definitions in `(__DATA, __common)`.
    let mut common_offsets: HashMap<Vec<u8>, u32> = HashMap::new();
    let mut sorted_commons: Vec<(&Vec<u8>, u32, u32)> = Vec::new();
    for (name, def) in defined_globals {
        if let GlobalDef::Common { size, align_pow2 } = *def {
            sorted_commons.push((name, size, align_pow2));
        }
    }
    sorted_commons.sort_by(|a, b| a.0.cmp(b.0));

    let mut common_out_sect_idx: Option<usize> = None;
    if !sorted_commons.is_empty() {
        let idx = ensure_output_section(
            &mut data_zerofill_sections,
            &mut data_zf_key_map,
            "__DATA",
            "__common",
            macho::SectionFlags::from(macho::S_ZEROFILL),
            2,
        );
        common_out_sect_idx = Some(idx);
        let common_sect = data_zerofill_sections
            .get_mut(idx)
            .context("missing __common section")?;
        for (name, size, align_pow2) in sorted_commons {
            let eff_align = if align_pow2 == 0 {
                natural_align_pow2(size)
            } else {
                align_pow2.min(12)
            };
            common_sect.align_pow2 = common_sect.align_pow2.max(eff_align);
            let align_bytes = pow2_u32(eff_align)?;
            let off = align_up_u32(common_sect.size, align_bytes)?;
            common_sect.size = off
                .checked_add(size)
                .context("__common section size overflow")?;
            common_offsets.insert(name.clone(), off);
        }
    }

    // Drop completely empty synthetic `__TEXT,__text` only if somehow 0 bytes
    // (keep if non-empty).
    text_sections.retain(|s| s.size > 0 || !s.chunks.is_empty());

    // 3. Compute exact load command sizes so `__TEXT` section file offsets and VAs
    //    begin right after `MachHeader32 + load_commands + headerpad`.
    let n_text_sects = u32::try_from(text_sections.len())
        .context("text section count overflow")?;
    let n_data_sects = u32::try_from(
        data_regular_sections
            .len()
            .saturating_add(data_zerofill_sections.len()),
    )
    .context("data section count overflow")?;
    let has_data_seg = n_data_sects > 0;

    let seg_cmd_hdr_size =
        u32::try_from(size_of::<macho::SegmentCommand32<LittleEndian>>())
            .context("seg_cmd_hdr_size")?;
    let sect_hdr_size =
        u32::try_from(size_of::<macho::Section32<LittleEndian>>())
            .context("sect_hdr_size")?;

    let text_base_va = if config.dylib { 0 } else { TEXT_BASE_VA };
    let pagezero_cmd_size = if config.dylib { 0 } else { seg_cmd_hdr_size };
    let text_cmd_size = seg_cmd_hdr_size
        .checked_add(
            n_text_sects
                .checked_mul(sect_hdr_size)
                .context("text sects cmd size")?,
        )
        .context("text cmd size")?;
    let data_cmd_size = if has_data_seg {
        seg_cmd_hdr_size
            .checked_add(
                n_data_sects
                    .checked_mul(sect_hdr_size)
                    .context("data sects cmd size")?,
            )
            .context("data cmd size")?
    } else {
        0
    };
    let linkedit_cmd_size = seg_cmd_hdr_size;
    let dylinker_cmd_bytes = if config.dylib {
        Vec::new()
    } else {
        encode_dylinker_command("/usr/lib/dyld")?
    };
    let id_dylib_bytes = if config.dylib {
        let install_name = config.install_name.clone().unwrap_or_else(|| {
            let fname = config
                .output
                .file_name()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| String::from("libout.dylib"));
            format!("@rpath/{fname}")
        });
        encode_id_dylib_command(&install_name)?
    } else {
        Vec::new()
    };
    let id_dylib_cmd_size =
        u32::try_from(id_dylib_bytes.len()).context("id_dylib cmd len")?;
    let unixthread_cmd_size: u32 = if config.dylib { 0 } else { 80 };
    let vermin_cmd_size: u32 = 16;
    let symtab_cmd_size: u32 = 24;
    let dysymtab_cmd_size: u32 = 80;

    let mut dylib_cmd_blobs: Vec<Vec<u8>> =
        Vec::with_capacity(used_dylib_indices.len());
    let mut total_dylib_cmds_size: u32 = 0;
    for &d_idx in used_dylib_indices {
        let stub = dylib_stubs.get(d_idx).context("missing dylib stub")?;
        let blob = encode_dylib_command(stub)?;
        let blob_len = u32::try_from(blob.len()).context("dylib cmd len")?;
        total_dylib_cmds_size = total_dylib_cmds_size
            .checked_add(blob_len)
            .context("dylib cmds size overflow")?;
        dylib_cmd_blobs.push(blob);
    }

    let dylinker_cmd_size =
        u32::try_from(dylinker_cmd_bytes.len()).context("dylinker cmd len")?;
    let sizeofcmds = pagezero_cmd_size
        .checked_add(text_cmd_size)
        .and_then(|s| s.checked_add(data_cmd_size))
        .and_then(|s| s.checked_add(linkedit_cmd_size))
        .and_then(|s| s.checked_add(dylinker_cmd_size))
        .and_then(|s| s.checked_add(id_dylib_cmd_size))
        .and_then(|s| s.checked_add(unixthread_cmd_size))
        .and_then(|s| s.checked_add(vermin_cmd_size))
        .and_then(|s| s.checked_add(symtab_cmd_size))
        .and_then(|s| s.checked_add(dysymtab_cmd_size))
        .and_then(|s| s.checked_add(total_dylib_cmds_size))
        .context("sizeofcmds overflow")?;

    let header_and_cmds =
        u32::try_from(size_of::<macho::MachHeader32<LittleEndian>>())
            .context("mach_header size")?
            .checked_add(sizeofcmds)
            .and_then(|s| s.checked_add(config.headerpad))
            .context("header + sizeofcmds overflow")?;

    ensure!(
        header_and_cmds < PAGE_SIZE || !text_sections.is_empty(),
        "load commands exceed __TEXT layout"
    );

    // 4. Assign file offsets, virtual addresses, and 1-based output section ordinals.
    let mut cur_file_off = header_and_cmds;
    let mut out_sect_ordinal: u8 = 0;
    let mut chunk_va_map: HashMap<(usize, usize), (u32, u8)> = HashMap::new();
    let mut stub_sect_va: u32 = 0;
    let mut nl_ptr_sect_va: u32 = 0;

    for sect in &mut text_sections {
        out_sect_ordinal = out_sect_ordinal
            .checked_add(1)
            .context("exceeded 255 Mach-O output sections")?;
        let align = pow2_u32(sect.align_pow2)?;
        cur_file_off = align_up_u32(cur_file_off, align)?;
        sect.file_offset = cur_file_off;
        sect.va = text_base_va
            .checked_add(cur_file_off)
            .context("__TEXT VA overflow")?;
        if sect.sectname == "__symbol_stub" {
            stub_sect_va = sect.va;
        }
        for ch in &sect.chunks {
            let ch_va = sect
                .va
                .checked_add(ch.offset_in_out_sect)
                .context("chunk VA overflow")?;
            chunk_va_map
                .insert((ch.obj_idx, ch.sect_idx), (ch_va, out_sect_ordinal));
        }
        cur_file_off = cur_file_off
            .checked_add(sect.size)
            .context("__TEXT file size overflow")?;
    }

    let text_seg_filesize = align_up_u32(cur_file_off.max(1), PAGE_SIZE)?;
    let text_seg_vmsize = text_seg_filesize;

    let data_seg_fileoff = text_seg_filesize;
    let data_seg_vmaddr = text_base_va
        .checked_add(text_seg_vmsize)
        .context("__DATA vmaddr overflow")?;

    let mut cur_data_off: u32 = 0;
    for sect in &mut data_regular_sections {
        out_sect_ordinal = out_sect_ordinal
            .checked_add(1)
            .context("exceeded 255 Mach-O output sections")?;
        let align = pow2_u32(sect.align_pow2)?;
        cur_data_off = align_up_u32(cur_data_off, align)?;
        sect.file_offset = data_seg_fileoff
            .checked_add(cur_data_off)
            .context("__DATA file_offset overflow")?;
        sect.va = data_seg_vmaddr
            .checked_add(cur_data_off)
            .context("__DATA VA overflow")?;
        if sect.sectname == "__nl_symbol_ptr" {
            nl_ptr_sect_va = sect.va;
        }
        for ch in &sect.chunks {
            let ch_va = sect
                .va
                .checked_add(ch.offset_in_out_sect)
                .context("chunk VA overflow")?;
            chunk_va_map
                .insert((ch.obj_idx, ch.sect_idx), (ch_va, out_sect_ordinal));
        }
        cur_data_off = cur_data_off
            .checked_add(sect.size)
            .context("__DATA regular size overflow")?;
    }

    let data_seg_filesize = if has_data_seg && cur_data_off > 0 {
        align_up_u32(cur_data_off, PAGE_SIZE)?
    } else {
        0
    };

    let mut cur_data_vm_off = cur_data_off;
    let mut common_sect_va_and_ord: Option<(u32, u8)> = None;
    for (zf_i, sect) in data_zerofill_sections.iter_mut().enumerate() {
        out_sect_ordinal = out_sect_ordinal
            .checked_add(1)
            .context("exceeded 255 Mach-O output sections")?;
        let align = pow2_u32(sect.align_pow2)?;
        cur_data_vm_off = align_up_u32(cur_data_vm_off, align)?;
        sect.file_offset = 0;
        sect.va = data_seg_vmaddr
            .checked_add(cur_data_vm_off)
            .context("__DATA zerofill VA overflow")?;
        if common_out_sect_idx == Some(zf_i) {
            common_sect_va_and_ord = Some((sect.va, out_sect_ordinal));
        }
        for ch in &sect.chunks {
            let ch_va = sect
                .va
                .checked_add(ch.offset_in_out_sect)
                .context("zerofill chunk VA overflow")?;
            chunk_va_map
                .insert((ch.obj_idx, ch.sect_idx), (ch_va, out_sect_ordinal));
        }
        cur_data_vm_off = cur_data_vm_off
            .checked_add(sect.size)
            .context("__DATA vmsize overflow")?;
    }

    let data_seg_vmsize = if has_data_seg {
        align_up_u32(cur_data_vm_off.max(1), PAGE_SIZE)?
    } else {
        0
    };

    // Build per-object section spans for address mapping.
    let mut per_obj_spans: Vec<Vec<ObjectSectionSpan>> =
        Vec::with_capacity(objects.len());
    for (obj_idx, obj) in objects.iter().enumerate() {
        let mut spans = Vec::new();
        for (sect_idx, sect) in obj.sections.iter().enumerate() {
            if let Some(&(new_va, _)) = chunk_va_map.get(&(obj_idx, sect_idx)) {
                spans.push(ObjectSectionSpan {
                    orig_addr: sect.orig_addr,
                    size: sect.size,
                    new_va,
                });
            }
        }
        per_obj_spans.push(spans);
    }

    // Resolve all defined global symbol VAs and output section ordinals.
    let mut resolved_globals: HashMap<
        Vec<u8>,
        (u32, u8, bool /* pext */, bool /* weak */),
    > = HashMap::with_capacity(defined_globals.len());
    for (name, def) in defined_globals {
        match *def {
            GlobalDef::Section {
                obj_idx,
                sect_idx,
                offset_in_sect,
                weak,
                pext,
            } => {
                let &(base_va, ord) = chunk_va_map
                    .get(&(obj_idx, sect_idx))
                    .with_context(|| {
                        format!(
                            "defined global '{}' lies in unplaced section",
                            String::from_utf8_lossy(name)
                        )
                    })?;
                let va = base_va
                    .checked_add(offset_in_sect)
                    .context("global symbol VA overflow")?;
                resolved_globals.insert(name.clone(), (va, ord, pext, weak));
            }
            GlobalDef::Absolute { value, weak, pext } => {
                resolved_globals
                    .insert(name.clone(), (value, macho::NO_SECT, pext, weak));
            }
            GlobalDef::Common { .. } => {
                let (common_base, common_ord) = common_sect_va_and_ord
                    .context("missing __common section placement")?;
                let off = *common_offsets
                    .get(name)
                    .context("missing common symbol offset")?;
                let va = common_base
                    .checked_add(off)
                    .context("common symbol VA overflow")?;
                resolved_globals
                    .insert(name.clone(), (va, common_ord, false, false));
            }
        }
    }

    let entry_va = if config.dylib {
        0
    } else {
        resolved_globals
            .get(resolved_entry_sym)
            .map(|&(va, _, _, _)| va)
            .context("entry symbol missing from resolved globals")?
    };

    // Finalize deferred local/internal pointer slots in `nl_slots`.
    for (slot_idx, obj_idx, orig_ptr) in deferred_local_ptr_slots {
        let va = map_object_orig_addr(
            obj_idx,
            orig_ptr,
            objects,
            &per_obj_spans,
            &obj_ptr_slot_map,
            nl_ptr_sect_va,
        )?;
        if let Some(slot) = nl_slots.get_mut(slot_idx) {
            *slot = NlPointerSource::LocalVa(va);
        }
    }
    for (sym_name, slot_idx) in &internal_global_nl_slot {
        let &(va, _, _, _) = resolved_globals
            .get(sym_name)
            .context("missing internal global for pointer slot")?;
        if let Some(slot) = nl_slots.get_mut(*slot_idx) {
            *slot = NlPointerSource::LocalVa(va);
        }
    }

    // 5. Build sorted output symbol table (`[local, extdef, undef]`) so external
    //    relocation symbol indices and indirect symbol table indices are known.
    let mut local_syms: Vec<(Vec<u8>, u8, u8, u16, u32)> = Vec::new();
    let mut extdef_syms: Vec<(Vec<u8>, u8, u8, u16, u32)> = Vec::new();

    for (name, &(va, ord, pext, weak)) in &resolved_globals {
        if ord == macho::NO_SECT {
            if pext {
                local_syms.push((
                    name.clone(),
                    macho::N_ABS.0,
                    macho::NO_SECT,
                    0,
                    va,
                ));
            } else if (name.as_slice() == b"__mh_execute_header"
                || name.as_slice() == b"__mh_dylib_header")
                && !text_sections.is_empty()
            {
                extdef_syms.push((
                    name.clone(),
                    macho::N_SECT.0 | macho::N_EXT.0,
                    1,
                    macho::REFERENCED_DYNAMICALLY.0,
                    va,
                ));
            } else {
                let desc = if weak { macho::N_WEAK_DEF.0 } else { 0 };
                extdef_syms.push((
                    name.clone(),
                    macho::N_ABS.0 | macho::N_EXT.0,
                    macho::NO_SECT,
                    desc,
                    va,
                ));
            }
        } else if pext {
            local_syms.push((name.clone(), macho::N_SECT.0, ord, 0, va));
        } else {
            let desc = if weak { macho::N_WEAK_DEF.0 } else { 0 };
            extdef_syms.push((
                name.clone(),
                macho::N_SECT.0 | macho::N_EXT.0,
                ord,
                desc,
                va,
            ));
        }
    }
    local_syms.sort_by(|a, b| a.0.cmp(&b.0));
    extdef_syms.sort_by(|a, b| a.0.cmp(&b.0));

    let ilocalsym: u32 = 0;
    let nlocalsym =
        u32::try_from(local_syms.len()).context("nlocalsym overflow")?;
    let iextdefsym = nlocalsym;
    let nextdefsym =
        u32::try_from(extdef_syms.len()).context("nextdefsym overflow")?;
    let iundefsym = iextdefsym
        .checked_add(nextdefsym)
        .context("iundefsym overflow")?;
    let nundefsym =
        u32::try_from(ext_imports_map.len()).context("nundefsym overflow")?;

    let mut undef_syms: Vec<(Vec<u8>, u8, u8, u16, u32)> =
        Vec::with_capacity(ext_imports_map.len());
    let mut has_weak_binds = false;
    for (u_i, imp) in ext_imports_map.values_mut().enumerate() {
        let u_idx = iundefsym
            .checked_add(u32::try_from(u_i).context("undef idx")?)
            .context("output_sym_idx overflow")?;
        imp.output_sym_idx = u_idx;
        let mut desc = u16::from(imp.dylib_ordinal) << 8;
        if imp.weak_ref {
            desc |= macho::N_WEAK_REF.0;
            has_weak_binds = true;
        }
        undef_syms.push((
            imp.canonical_name.clone(),
            macho::N_UNDF.0 | macho::N_EXT.0,
            macho::NO_SECT,
            desc,
            0,
        ));
    }

    // Populate `__TEXT, __symbol_stub` 6-byte `jmp *ptr` instructions and
    // `__DATA, __nl_symbol_ptr` initial 4-byte values + indirect symbol table.
    let mut indirect_sym_entries: Vec<u32> =
        Vec::with_capacity(stub_ext_names.len().saturating_add(nl_slots.len()));

    if let Some(stub_sect) = text_sections
        .iter_mut()
        .find(|s| s.sectname == "__symbol_stub")
    {
        for (s_i, ext_name) in stub_ext_names.iter().enumerate() {
            let nl_idx = *ext_nl_slot_by_name
                .get(ext_name)
                .context("missing nl slot for stub")?;
            let ptr_va = nl_ptr_sect_va
                .checked_add(
                    u32::try_from(nl_idx)
                        .context("nl_idx")?
                        .checked_mul(PTR_ENTRY_SIZE)
                        .context("nl offset")?,
                )
                .context("ptr_va overflow")?;
            let off = s_i.checked_mul(6).context("stub byte offset")?;
            let slice = stub_sect
                .data
                .get_mut(off..off.saturating_add(6))
                .context("stub slice out of bounds")?;
            let [b0, b1, b2, b3] = ptr_va.to_le_bytes();
            slice.copy_from_slice(&[0xff, 0x25, b0, b1, b2, b3]);

            let imp = ext_imports_map
                .get(ext_name)
                .context("missing ExternalImport for stub")?;
            indirect_sym_entries.push(imp.output_sym_idx);
        }
    }

    if let Some(nl_sect) = data_regular_sections
        .iter_mut()
        .find(|s| s.sectname == "__nl_symbol_ptr")
    {
        for (slot_i, src) in nl_slots.iter().enumerate() {
            let off = slot_i.checked_mul(4).context("nl byte offset")?;
            match src {
                NlPointerSource::LocalVa(va) => {
                    write_u32_le(&mut nl_sect.data, off, *va)?;
                    indirect_sym_entries.push(macho::INDIRECT_SYMBOL_LOCAL.0);
                }
                NlPointerSource::AbsValue(val) => {
                    write_u32_le(&mut nl_sect.data, off, *val)?;
                    indirect_sym_entries.push(
                        (macho::INDIRECT_SYMBOL_LOCAL
                            | macho::INDIRECT_SYMBOL_ABS)
                            .0,
                    );
                }
                NlPointerSource::External(ext_name) => {
                    write_u32_le(&mut nl_sect.data, off, 0)?;
                    let imp = ext_imports_map
                        .get(ext_name)
                        .context("missing ExternalImport for nl_symbol_ptr")?;
                    indirect_sym_entries.push(imp.output_sym_idx);
                }
            }
        }
    }

    // 6. Apply all section relocations across `__TEXT` and `__DATA` chunks, and
    //    relocate implicit PC-relative FDE fields in `__TEXT, __eh_frame`.
    let mut external_dyn_relocs: Vec<macho::Relocation<LittleEndian>> =
        Vec::new();

    for is_text in [true, false] {
        let sections = if is_text {
            &mut text_sections
        } else {
            &mut data_regular_sections
        };
        for out_sect in sections.iter_mut() {
            let is_eh_frame = out_sect.segname == "__TEXT"
                && out_sect.sectname == "__eh_frame";
            for ch in &out_sect.chunks {
                let obj =
                    objects.get(ch.obj_idx).context("invalid chunk obj_idx")?;
                let in_sect = obj
                    .sections
                    .get(ch.sect_idx)
                    .context("invalid chunk sect_idx")?;
                let chunk_start = usize::try_from(ch.offset_in_out_sect)
                    .context("chunk start usize")?;
                let chunk_len = usize::try_from(ch.trimmed_size)
                    .context("chunk len usize")?;
                let chunk_end = chunk_start
                    .checked_add(chunk_len)
                    .context("chunk end usize")?;
                let chunk_va = out_sect
                    .va
                    .checked_add(ch.offset_in_out_sect)
                    .context("chunk VA")?;

                let mut explicit_eh_reloc_offsets: HashSet<u32> =
                    HashSet::new();
                let chunk_bytes = out_sect
                    .data
                    .get_mut(chunk_start..chunk_end)
                    .context("chunk slice out of bounds")?;

                apply_chunk_relocations(
                    chunk_bytes,
                    ch.obj_idx,
                    in_sect,
                    chunk_va,
                    is_text,
                    is_eh_frame,
                    objects,
                    &per_obj_spans,
                    &chunk_va_map,
                    &obj_ptr_slot_map,
                    nl_ptr_sect_va,
                    stub_sect_va,
                    &stub_index_by_ext,
                    &resolved_globals,
                    raw_to_canonical_ext,
                    ext_imports_map,
                    &mut explicit_eh_reloc_offsets,
                    &mut external_dyn_relocs,
                )?;

                if is_eh_frame {
                    let spans = per_obj_spans
                        .get(ch.obj_idx)
                        .context("missing object spans for __eh_frame")?;
                    relocate_object_eh_frame(
                        chunk_bytes,
                        in_sect.orig_addr,
                        chunk_va,
                        &explicit_eh_reloc_offsets,
                        spans,
                    )?;
                }
            }
        }
    }

    // 7. Build `__LINKEDIT` tables (`extrel`, `symtab`, `indirectsyms`, `strtab`).
    let linkedit_fileoff = data_seg_fileoff
        .checked_add(data_seg_filesize)
        .context("linkedit fileoff overflow")?;
    let linkedit_vmaddr = data_seg_vmaddr
        .checked_add(data_seg_vmsize)
        .context("linkedit vmaddr overflow")?;

    let mut linkedit_buf: Vec<u8> = Vec::new();

    let nextrel =
        u32::try_from(external_dyn_relocs.len()).context("nextrel overflow")?;
    let extreloff = if nextrel > 0 {
        let off = linkedit_fileoff;
        for rel in &external_dyn_relocs {
            linkedit_buf.extend_from_slice(bytes_of(rel));
        }
        off
    } else {
        0
    };

    // Build string table (byte 0 is ' ' or '\0'; start with "\0" + leading space so
    // empty names map to 0 and non-empty names have strx >= 2).
    let mut strtab: Vec<u8> = vec![0, b' ', 0];
    let mut all_nlists: Vec<macho::Nlist32<LittleEndian>> = Vec::with_capacity(
        local_syms
            .len()
            .saturating_add(extdef_syms.len())
            .saturating_add(undef_syms.len()),
    );

    for group in [&local_syms, &extdef_syms, &undef_syms] {
        for (name, n_type, n_sect, n_desc, n_value) in group {
            let n_strx = u32::try_from(strtab.len())
                .context("Mach-O string table exceeded 4 GiB")?;
            strtab.extend_from_slice(name);
            strtab.push(0);
            all_nlists.push(macho::Nlist32 {
                n_strx: U32::new(LittleEndian, n_strx),
                n_type: macho::SymbolFlags(*n_type),
                n_sect: *n_sect,
                n_desc: U16::new(LittleEndian, macho::SymbolDesc(*n_desc)),
                n_value: U32::new(LittleEndian, *n_value),
            });
        }
    }
    while (strtab.len() & 3) != 0 {
        strtab.push(0);
    }

    let nsyms = u32::try_from(all_nlists.len()).context("nsyms overflow")?;
    let symoff = if nsyms > 0 {
        let cur = u32::try_from(linkedit_buf.len()).context("linkedit off")?;
        let off = linkedit_fileoff.checked_add(cur).context("symoff")?;
        for nl in &all_nlists {
            linkedit_buf.extend_from_slice(bytes_of(nl));
        }
        off
    } else {
        0
    };

    let nindirectsyms = u32::try_from(indirect_sym_entries.len())
        .context("nindirectsyms overflow")?;
    let indirectsymoff = if nindirectsyms > 0 {
        let cur = u32::try_from(linkedit_buf.len()).context("linkedit off")?;
        let off = linkedit_fileoff
            .checked_add(cur)
            .context("indirectsymoff")?;
        for &entry in &indirect_sym_entries {
            linkedit_buf.extend_from_slice(&entry.to_le_bytes());
        }
        off
    } else {
        0
    };

    let stroff = {
        let cur = u32::try_from(linkedit_buf.len()).context("linkedit off")?;
        linkedit_fileoff.checked_add(cur).context("stroff")?
    };
    let strsize = u32::try_from(strtab.len()).context("strsize overflow")?;
    linkedit_buf.extend_from_slice(&strtab);

    let linkedit_filesize =
        u32::try_from(linkedit_buf.len()).context("linkedit filesize")?;
    let linkedit_vmsize = align_up_u32(linkedit_filesize.max(1), PAGE_SIZE)?;

    // 8. Assemble final Mach-O executable image!
    let total_file_len = usize::try_from(
        linkedit_fileoff
            .checked_add(linkedit_filesize)
            .context("total file size overflow")?,
    )
    .context("total file usize overflow")?;
    let mut out_file = vec![0u8; total_file_len];

    // TEXT, LINKEDIT, VERMIN, SYMTAB, DYSYMTAB + (ID_DYLIB for dylib | PAGEZERO+DYLINKER+UNIXTHREAD for execute)
    let mut ncmds: u32 = if config.dylib { 6 } else { 8 };
    if has_data_seg {
        ncmds = ncmds.checked_add(1).context("ncmds")?;
    }
    ncmds = ncmds
        .checked_add(
            u32::try_from(dylib_cmd_blobs.len()).context("dylib ncmds")?,
        )
        .context("ncmds overflow")?;

    let mut mh_flags =
        macho::MH_NOUNDEFS | macho::MH_DYLDLINK | macho::MH_TWOLEVEL;
    if resolved_globals
        .values()
        .any(|&(_, _, pext, weak)| !pext && weak)
    {
        mh_flags |= macho::MH_WEAK_DEFINES;
    }
    if has_weak_binds {
        mh_flags |= macho::MH_BINDS_TO_WEAK;
        mh_flags |= macho::MH_WEAK_DEFINES;
    }

    let filetype = if config.dylib {
        macho::MH_DYLIB
    } else {
        macho::MH_EXECUTE
    };
    let mach_hdr = macho::MachHeader32 {
        magic: U32::new(BigEndian, macho::MH_CIGAM),
        cputype: U32::new(LittleEndian, macho::CPU_TYPE_X86),
        cpusubtype: U32::new(
            LittleEndian,
            macho::CpuSubtype::from(macho::CPU_SUBTYPE_I386_ALL),
        ),
        filetype: U32::new(LittleEndian, filetype),
        ncmds: U32::new(LittleEndian, ncmds),
        sizeofcmds: U32::new(LittleEndian, sizeofcmds),
        flags: U32::new(LittleEndian, mh_flags),
    };

    let mut hdr_cursor: usize = 0;
    write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&mach_hdr))?;

    // LC_SEGMENT __PAGEZERO (executables only)
    if !config.dylib {
        let pagezero_cmd = macho::SegmentCommand32 {
            cmd: U32::new(LittleEndian, macho::LC_SEGMENT),
            cmdsize: U32::new(LittleEndian, pagezero_cmd_size),
            segname: pad_name_16("__PAGEZERO"),
            vmaddr: U32::new(LittleEndian, 0),
            vmsize: U32::new(LittleEndian, PAGE_SIZE),
            fileoff: U32::new(LittleEndian, 0),
            filesize: U32::new(LittleEndian, 0),
            maxprot: U32::new(LittleEndian, macho::VmProt(0)),
            initprot: U32::new(LittleEndian, macho::VmProt(0)),
            nsects: U32::new(LittleEndian, 0),
            flags: U32::new(LittleEndian, macho::SegmentFlags(0)),
        };
        write_slice_at(
            &mut out_file,
            &mut hdr_cursor,
            bytes_of(&pagezero_cmd),
        )?;
    }

    // LC_SEGMENT __TEXT + sections
    let text_cmd = macho::SegmentCommand32 {
        cmd: U32::new(LittleEndian, macho::LC_SEGMENT),
        cmdsize: U32::new(LittleEndian, text_cmd_size),
        segname: pad_name_16("__TEXT"),
        vmaddr: U32::new(LittleEndian, text_base_va),
        vmsize: U32::new(LittleEndian, text_seg_vmsize),
        fileoff: U32::new(LittleEndian, 0),
        filesize: U32::new(LittleEndian, text_seg_filesize),
        maxprot: U32::new(
            LittleEndian,
            macho::VM_PROT_READ | macho::VM_PROT_WRITE | macho::VM_PROT_EXECUTE,
        ),
        initprot: U32::new(
            LittleEndian,
            macho::VM_PROT_READ | macho::VM_PROT_EXECUTE,
        ),
        nsects: U32::new(LittleEndian, n_text_sects),
        flags: U32::new(LittleEndian, macho::SegmentFlags(0)),
    };
    write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&text_cmd))?;
    for sect in &text_sections {
        let sh = encode_section32(sect);
        write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&sh))?;
    }

    // LC_SEGMENT __DATA + sections
    if has_data_seg {
        let data_cmd = macho::SegmentCommand32 {
            cmd: U32::new(LittleEndian, macho::LC_SEGMENT),
            cmdsize: U32::new(LittleEndian, data_cmd_size),
            segname: pad_name_16("__DATA"),
            vmaddr: U32::new(LittleEndian, data_seg_vmaddr),
            vmsize: U32::new(LittleEndian, data_seg_vmsize),
            fileoff: U32::new(LittleEndian, data_seg_fileoff),
            filesize: U32::new(LittleEndian, data_seg_filesize),
            maxprot: U32::new(
                LittleEndian,
                macho::VM_PROT_READ
                    | macho::VM_PROT_WRITE
                    | macho::VM_PROT_EXECUTE,
            ),
            initprot: U32::new(
                LittleEndian,
                macho::VM_PROT_READ | macho::VM_PROT_WRITE,
            ),
            nsects: U32::new(LittleEndian, n_data_sects),
            flags: U32::new(LittleEndian, macho::SegmentFlags(0)),
        };
        write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&data_cmd))?;
        for sect in &data_regular_sections {
            let sh = encode_section32(sect);
            write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&sh))?;
        }
        for sect in &data_zerofill_sections {
            let sh = encode_section32(sect);
            write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&sh))?;
        }
    }

    // LC_SEGMENT __LINKEDIT
    let linkedit_cmd = macho::SegmentCommand32 {
        cmd: U32::new(LittleEndian, macho::LC_SEGMENT),
        cmdsize: U32::new(LittleEndian, linkedit_cmd_size),
        segname: pad_name_16("__LINKEDIT"),
        vmaddr: U32::new(LittleEndian, linkedit_vmaddr),
        vmsize: U32::new(LittleEndian, linkedit_vmsize),
        fileoff: U32::new(LittleEndian, linkedit_fileoff),
        filesize: U32::new(LittleEndian, linkedit_filesize),
        maxprot: U32::new(
            LittleEndian,
            macho::VM_PROT_READ | macho::VM_PROT_WRITE | macho::VM_PROT_EXECUTE,
        ),
        initprot: U32::new(LittleEndian, macho::VM_PROT_READ),
        nsects: U32::new(LittleEndian, 0),
        flags: U32::new(LittleEndian, macho::SegmentFlags(0)),
    };
    write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&linkedit_cmd))?;

    if config.dylib {
        // LC_ID_DYLIB
        write_slice_at(&mut out_file, &mut hdr_cursor, &id_dylib_bytes)?;
    } else {
        // LC_LOAD_DYLINKER
        write_slice_at(&mut out_file, &mut hdr_cursor, &dylinker_cmd_bytes)?;

        // LC_UNIXTHREAD (i386_thread_state_t: eip at register index 10)
        let thread_flavor = if config.tiger_dtk_thread_state {
            TIGER_DTK_THREAD_STATE_FLAVOR
        } else {
            X86_THREAD_STATE32_FLAVOR
        };
        let thread_hdr = macho::ThreadCommand {
            cmd: U32::new(LittleEndian, macho::LC_UNIXTHREAD),
            cmdsize: U32::new(LittleEndian, unixthread_cmd_size),
        };
        write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&thread_hdr))?;
        write_slice_at(
            &mut out_file,
            &mut hdr_cursor,
            &thread_flavor.to_le_bytes(),
        )?;
        write_slice_at(
            &mut out_file,
            &mut hdr_cursor,
            &X86_THREAD_STATE32_COUNT.to_le_bytes(),
        )?;
        // i386_thread_state_t layout: eax(0), ebx(1), ecx(2), edx(3), edi(4),
        // esi(5), ebp(6), esp(7), ss(8), eflags(9), eip(10), cs(11), ds(12),
        // es(13), fs(14), gs(15).
        let regs: [u32; 16] = [
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            USER_DATA_SELECTOR,
            0,
            entry_va,
            USER_CODE_SELECTOR,
            USER_DATA_SELECTOR,
            USER_DATA_SELECTOR,
            0,
            0,
        ];
        for reg in regs {
            write_slice_at(&mut out_file, &mut hdr_cursor, &reg.to_le_bytes())?;
        }
    }

    // LC_VERSION_MIN_MACOSX (10.4.0)
    let ver_10_4 = pack_macho_version(10, 4, 0);
    let vermin_cmd = macho::VersionMinCommand {
        cmd: U32::new(LittleEndian, macho::LC_VERSION_MIN_MACOSX),
        cmdsize: U32::new(LittleEndian, vermin_cmd_size),
        version: U32::new(LittleEndian, macho::Version(ver_10_4)),
        sdk: U32::new(LittleEndian, macho::Version(ver_10_4)),
    };
    write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&vermin_cmd))?;

    // LC_SYMTAB
    let symtab_cmd = macho::SymtabCommand {
        cmd: U32::new(LittleEndian, macho::LC_SYMTAB),
        cmdsize: U32::new(LittleEndian, symtab_cmd_size),
        symoff: U32::new(LittleEndian, symoff),
        nsyms: U32::new(LittleEndian, nsyms),
        stroff: U32::new(LittleEndian, stroff),
        strsize: U32::new(LittleEndian, strsize),
    };
    write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&symtab_cmd))?;

    // LC_DYSYMTAB
    let dysymtab_cmd = macho::DysymtabCommand {
        cmd: U32::new(LittleEndian, macho::LC_DYSYMTAB),
        cmdsize: U32::new(LittleEndian, dysymtab_cmd_size),
        ilocalsym: U32::new(LittleEndian, ilocalsym),
        nlocalsym: U32::new(LittleEndian, nlocalsym),
        iextdefsym: U32::new(LittleEndian, iextdefsym),
        nextdefsym: U32::new(LittleEndian, nextdefsym),
        iundefsym: U32::new(LittleEndian, iundefsym),
        nundefsym: U32::new(LittleEndian, nundefsym),
        tocoff: U32::new(LittleEndian, 0),
        ntoc: U32::new(LittleEndian, 0),
        modtaboff: U32::new(LittleEndian, 0),
        nmodtab: U32::new(LittleEndian, 0),
        extrefsymoff: U32::new(LittleEndian, 0),
        nextrefsyms: U32::new(LittleEndian, 0),
        indirectsymoff: U32::new(LittleEndian, indirectsymoff),
        nindirectsyms: U32::new(LittleEndian, nindirectsyms),
        extreloff: U32::new(LittleEndian, extreloff),
        nextrel: U32::new(LittleEndian, nextrel),
        locreloff: U32::new(LittleEndian, 0),
        nlocrel: U32::new(LittleEndian, 0),
    };
    write_slice_at(&mut out_file, &mut hdr_cursor, bytes_of(&dysymtab_cmd))?;

    // LC_LOAD_DYLIB commands
    for blob in &dylib_cmd_blobs {
        write_slice_at(&mut out_file, &mut hdr_cursor, blob)?;
    }

    // Copy `__TEXT`, `__DATA`, and `__LINKEDIT` payloads at their file offsets.
    for sect in text_sections.iter().chain(data_regular_sections.iter()) {
        let mut pos =
            usize::try_from(sect.file_offset).context("sect file_offset")?;
        write_slice_at(&mut out_file, &mut pos, &sect.data)?;
    }
    let mut le_pos =
        usize::try_from(linkedit_fileoff).context("linkedit fileoff usize")?;
    write_slice_at(&mut out_file, &mut le_pos, &linkedit_buf)?;

    Ok(out_file)
}

#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "Applies plain and scattered IA-32 Mach-O relocations in one pass over a chunk"
)]
pub(crate) fn apply_chunk_relocations(
    chunk_bytes: &mut [u8],
    obj_idx: usize,
    in_sect: &ParsedSection,
    chunk_va: u32,
    is_text: bool,
    is_eh_frame: bool,
    objects: &[ParsedObject],
    per_obj_spans: &[Vec<ObjectSectionSpan>],
    chunk_va_map: &HashMap<(usize, usize), (u32, u8)>,
    obj_ptr_slot_map: &HashMap<(usize, usize, u32), usize>,
    nl_ptr_sect_va: u32,
    stub_sect_va: u32,
    stub_index_by_ext: &HashMap<Vec<u8>, usize>,
    resolved_globals: &HashMap<Vec<u8>, (u32, u8, bool, bool)>,
    raw_to_canonical_ext: &HashMap<Vec<u8>, Vec<u8>>,
    ext_imports_map: &BTreeMap<Vec<u8>, ExternalImport>,
    explicit_eh_reloc_offsets: &mut HashSet<u32>,
    external_dyn_relocs: &mut Vec<macho::Relocation<LittleEndian>>,
) -> Result<()> {
    let obj = objects.get(obj_idx).context("invalid obj_idx")?;
    let mut r_idx: usize = 0;

    while let Some(rel) = in_sect.relocs.get(r_idx) {
        r_idx = r_idx.checked_add(1).context("reloc index overflow")?;

        if rel.r_scattered(LittleEndian, macho::CPU_TYPE_X86) {
            let scat = rel.scattered_info(LittleEndian);
            let off_usize =
                usize::try_from(scat.r_address).context("scat r_address")?;
            if off_usize >= chunk_bytes.len() {
                continue;
            }
            if is_eh_frame {
                explicit_eh_reloc_offsets.insert(scat.r_address);
            }
            ensure!(
                scat.r_length == 2,
                "unsupported scattered relocation length {} in '{}'",
                scat.r_length,
                obj.label
            );
            let orig_word = read_u32_le(chunk_bytes, off_usize)?;
            let orig_site = in_sect.orig_addr.wrapping_add(scat.r_address);
            let new_site = chunk_va.wrapping_add(scat.r_address);

            if scat.r_type == macho::GENERIC_RELOC_VANILLA {
                let base_va = map_object_orig_addr(
                    obj_idx,
                    scat.r_value,
                    objects,
                    per_obj_spans,
                    obj_ptr_slot_map,
                    nl_ptr_sect_va,
                )?;
                let new_word = if scat.r_pcrel {
                    let orig_next_pc = orig_site.wrapping_add(4);
                    let new_next_pc = new_site.wrapping_add(4);
                    let addend = orig_word
                        .wrapping_add(orig_next_pc)
                        .wrapping_sub(scat.r_value);
                    base_va.wrapping_add(addend).wrapping_sub(new_next_pc)
                } else {
                    let addend = orig_word.wrapping_sub(scat.r_value);
                    base_va.wrapping_add(addend)
                };
                write_u32_le(chunk_bytes, off_usize, new_word)?;
            } else if scat.r_type == macho::GENERIC_RELOC_SECTDIFF
                || scat.r_type == macho::GENERIC_RELOC_LOCAL_SECTDIFF
            {
                let pair_rel =
                    in_sect.relocs.get(r_idx).with_context(|| {
                        format!(
                            "SECTDIFF missing PAIR relocation in '{}'",
                            obj.label
                        )
                    })?;
                r_idx = r_idx.checked_add(1).context("reloc index overflow")?;
                ensure!(
                    pair_rel.r_scattered(LittleEndian, macho::CPU_TYPE_X86),
                    "SECTDIFF PAIR must be scattered in '{}'",
                    obj.label
                );
                let pair = pair_rel.scattered_info(LittleEndian);
                ensure!(
                    pair.r_type == macho::GENERIC_RELOC_PAIR,
                    "expected GENERIC_RELOC_PAIR after SECTDIFF in '{}'",
                    obj.label
                );
                let a_va = map_object_orig_addr(
                    obj_idx,
                    scat.r_value,
                    objects,
                    per_obj_spans,
                    obj_ptr_slot_map,
                    nl_ptr_sect_va,
                )?;
                let b_va = map_object_orig_addr(
                    obj_idx,
                    pair.r_value,
                    objects,
                    per_obj_spans,
                    obj_ptr_slot_map,
                    nl_ptr_sect_va,
                )?;
                let orig_diff = scat.r_value.wrapping_sub(pair.r_value);
                let addend = orig_word.wrapping_sub(orig_diff);
                let new_word = a_va.wrapping_sub(b_va).wrapping_add(addend);
                write_u32_le(chunk_bytes, off_usize, new_word)?;
            } else {
                bail!(
                    "unsupported scattered relocation type {:?} in '{}'",
                    scat.r_type,
                    obj.label
                );
            }
            continue;
        }

        let info = rel.info(LittleEndian);
        let off_usize =
            usize::try_from(info.r_address).context("info.r_address")?;
        if off_usize >= chunk_bytes.len() {
            continue;
        }
        if is_eh_frame {
            explicit_eh_reloc_offsets.insert(info.r_address);
        }
        ensure!(
            info.r_type == macho::GENERIC_RELOC_VANILLA,
            "unsupported plain relocation type {:?} in '{}'",
            info.r_type,
            obj.label
        );
        ensure!(
            info.r_length == 2,
            "unsupported plain relocation length {} in '{}'",
            info.r_length,
            obj.label
        );

        let orig_word = read_u32_le(chunk_bytes, off_usize)?;
        let orig_site = in_sect.orig_addr.wrapping_add(info.r_address);
        let new_site = chunk_va.wrapping_add(info.r_address);
        let orig_next_pc = orig_site.wrapping_add(4);
        let new_next_pc = new_site.wrapping_add(4);

        if info.r_extern {
            let sym_idx =
                usize::try_from(info.r_symbolnum).context("r_symbolnum")?;
            let sym = obj.symbols.get(sym_idx).with_context(|| {
                format!(
                    "relocation references invalid symbol #{sym_idx} in '{}'",
                    obj.label
                )
            })?;

            if let Some(&(target_va, _, _, _)) = resolved_globals.get(&sym.name)
            {
                let new_word = if info.r_pcrel {
                    let addend = orig_word.wrapping_add(orig_next_pc);
                    target_va.wrapping_add(addend).wrapping_sub(new_next_pc)
                } else {
                    target_va.wrapping_add(orig_word)
                };
                write_u32_le(chunk_bytes, off_usize, new_word)?;
            } else {
                let canonical = raw_to_canonical_ext
                    .get(&sym.name)
                    .context("missing canonical external symbol")?;
                if info.r_pcrel || is_text {
                    let s_idx = *stub_index_by_ext
                        .get(canonical)
                        .context("missing stub for external call")?;
                    let stub_va = stub_sect_va
                        .checked_add(
                            u32::try_from(s_idx)
                                .context("s_idx")?
                                .checked_mul(STUB_ENTRY_SIZE)
                                .context("stub offset")?,
                        )
                        .context("stub_va overflow")?;
                    let new_word = if info.r_pcrel {
                        let addend = orig_word.wrapping_add(orig_next_pc);
                        stub_va.wrapping_add(addend).wrapping_sub(new_next_pc)
                    } else {
                        stub_va.wrapping_add(orig_word)
                    };
                    write_u32_le(chunk_bytes, off_usize, new_word)?;
                } else {
                    // External data pointer relocation in `__DATA`; dyld binds it at launch.
                    let imp = ext_imports_map
                        .get(canonical)
                        .context("missing ExternalImport for data reloc")?;
                    let dyn_rel = macho::RelocationInfo {
                        r_address: new_site,
                        r_symbolnum: imp.output_sym_idx,
                        r_pcrel: false,
                        r_length: 2,
                        r_extern: true,
                        r_type: macho::GENERIC_RELOC_VANILLA,
                    };
                    external_dyn_relocs.push(dyn_rel.relocation(LittleEndian));
                }
            }
        } else {
            if info.r_symbolnum == macho::R_ABS {
                continue;
            }
            let target_sect_idx = usize::try_from(info.r_symbolnum)
                .context("r_symbolnum")?
                .checked_sub(1)
                .context("0 section ordinal in local relocation")?;
            let target_in_sect = obj
                .sections
                .get(target_sect_idx)
                .context("local reloc references invalid section")?;

            let orig_target = if info.r_pcrel {
                orig_word.wrapping_add(orig_next_pc)
            } else {
                orig_word
            };
            let offset_in_target =
                orig_target.wrapping_sub(target_in_sect.orig_addr);

            let new_target_va = if target_in_sect.is_pointer_section() {
                let nl_slot = *obj_ptr_slot_map
                    .get(&(obj_idx, target_sect_idx, offset_in_target))
                    .with_context(|| {
                        format!(
                            "missing pointer slot mapping at offset {offset_in_target:#x} in '{}'",
                            obj.label
                        )
                    })?;
                nl_ptr_sect_va
                    .checked_add(
                        u32::try_from(nl_slot)
                            .context("nl_slot")?
                            .checked_mul(PTR_ENTRY_SIZE)
                            .context("nl_slot offset")?,
                    )
                    .context("nl_slot VA overflow")?
            } else {
                let &(target_base_va, _) = chunk_va_map
                    .get(&(obj_idx, target_sect_idx))
                    .with_context(|| {
                        format!(
                            "local reloc references unplaced section #{target_sect_idx} in '{}'",
                            obj.label
                        )
                    })?;
                target_base_va.wrapping_add(offset_in_target)
            };

            let new_word = if info.r_pcrel {
                new_target_va.wrapping_sub(new_next_pc)
            } else {
                new_target_va
            };
            write_u32_le(chunk_bytes, off_usize, new_word)?;
        }
    }

    Ok(())
}

pub(crate) fn map_object_orig_addr(
    obj_idx: usize,
    orig_addr: u32,
    objects: &[ParsedObject],
    per_obj_spans: &[Vec<ObjectSectionSpan>],
    obj_ptr_slot_map: &HashMap<(usize, usize, u32), usize>,
    nl_ptr_sect_va: u32,
) -> Result<u32> {
    let obj = objects.get(obj_idx).context("invalid obj_idx")?;
    for (sect_idx, sect) in obj.sections.iter().enumerate() {
        if !sect.is_pointer_section() || sect.size == 0 {
            continue;
        }
        let end = sect.orig_addr.saturating_add(sect.size);
        if orig_addr >= sect.orig_addr && orig_addr < end {
            let off = orig_addr.wrapping_sub(sect.orig_addr);
            let slot_off = off & !3;
            let rem = off & 3;
            let nl_slot = *obj_ptr_slot_map
                .get(&(obj_idx, sect_idx, slot_off))
                .with_context(|| {
                    format!(
                        "scattered pointer slot {slot_off:#x} not found in '{}'",
                        obj.label
                    )
                })?;
            let slot_va = nl_ptr_sect_va
                .checked_add(
                    u32::try_from(nl_slot)
                        .context("nl_slot")?
                        .checked_mul(PTR_ENTRY_SIZE)
                        .context("nl_slot off")?,
                )
                .context("slot_va overflow")?;
            return Ok(slot_va.wrapping_add(rem));
        }
    }

    let spans = per_obj_spans
        .get(obj_idx)
        .context("missing spans for object")?;
    for span in spans {
        if span.size == 0 {
            continue;
        }
        let end = span.orig_addr.saturating_add(span.size);
        if orig_addr >= span.orig_addr && orig_addr < end {
            let delta = orig_addr.wrapping_sub(span.orig_addr);
            return Ok(span.new_va.wrapping_add(delta));
        }
    }
    for span in spans {
        let end = span.orig_addr.saturating_add(span.size);
        if orig_addr == end {
            let delta = orig_addr.wrapping_sub(span.orig_addr);
            return Ok(span.new_va.wrapping_add(delta));
        }
    }

    bail!(
        "address {orig_addr:#x} in '{}' does not map to any section",
        obj.label
    )
}
