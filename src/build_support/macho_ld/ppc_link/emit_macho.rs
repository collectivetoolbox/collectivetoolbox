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

//! Big-endian 32-bit PowerPC `MH_EXECUTE` segment, symbol table, dynamic relocation, and load-command emitter.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "Assembles big-endian PowerPC MH_EXECUTE segments, symbol tables, dynamic relocations, and load commands from Pass 2 ELF"
)]
pub(super) fn emit_ppc_macho_from_pass2_elf(
    config: &LinkerConfig,
    pass2_elf_path: &Path,
    first_text_va: u32,
    header_reserve: u32,
    seg_hdr_sz: u32,
    sect_hdr_sz: u32,
    mach_hdr_sz: u32,
    unixthread_cmd_sz: u32,
    vermin_cmd_sz: u32,
    symtab_cmd_sz: u32,
    dysymtab_cmd_sz: u32,
    dylibs_total_sz: u32,
    dylinker_cmd_bytes: &[u8],
    dylib_cmd_blobs: &[Vec<u8>],
    use_dynamic_imports: bool,
    used_dylib_indices: &[usize],
    dylib_stubs: &[DylibStub],
    nl_slot_canonicals: &[Vec<u8>],
    canonical_to_nl_slot_idx: &HashMap<Vec<u8>, u32>,
    elf_undef_to_canonical: &BTreeMap<Vec<u8>, (Vec<u8>, bool)>,
    ext_imports_map: &mut BTreeMap<Vec<u8>, ExternalPpcImport>,
) -> Result<()> {
    // 7. Parse `pass2.elf` and assemble `__TEXT`, `__DATA`, and `__LINKEDIT`!
    let pass2_bytes = fs::read(&pass2_elf_path)
        .context("failed to read Pass 2 ELF output")?;
    let pass2_elf = ElfFile32::<BigEndian>::parse(pass2_bytes.as_slice())
        .context("failed to parse Pass 2 ELF32 output")?;

    let entry_va =
        u32::try_from(pass2_elf.entry()).context("entry_va overflow")?;
    ensure!(
        entry_va >= first_text_va,
        "ctb-macho-ld (-arch ppc): invalid entry address 0x{entry_va:x} (< 0x{first_text_va:x})"
    );

    // Fail-closed check that `ld.lld` did not emit any unanticipated orphan
    // `SHF_ALLOC` section outside our mapped Mach-O segments / metadata tables.
    const KNOWN_ALLOC_SECTIONS: &[&str] = &[
        ".text",
        ".rodata",
        ".eh_frame_hdr",
        ".eh_frame",
        ".ctb_nl_ptrs",
        ".ctb_ext_ptrs",
        ".dyld_data",
        ".data",
        ".bss",
        ".dynsym",
        ".dynstr",
        ".gnu.hash",
        ".hash",
        ".gnu.version",
        ".gnu.version_r",
        ".rela.dyn",
        ".rela.plt",
        ".dynamic",
    ];
    for sec in pass2_elf.sections() {
        if sec.size() == 0 {
            continue;
        }
        let object::SectionFlags::Elf { sh_flags, .. } = sec.flags() else {
            continue;
        };
        if (sh_flags.0 & u64::from(elf::SHF_ALLOC.0)) != 0 {
            let sname = sec.name().unwrap_or("<non-utf8>");
            ensure!(
                KNOWN_ALLOC_SECTIONS.contains(&sname),
                "ctb-macho-ld (-arch ppc): unmapped orphan SHF_ALLOC ELF section '{sname}' at 0x{:x} ({} bytes, flags 0x{:x})",
                sec.address(),
                sec.size(),
                sh_flags.0,
            );
        }
    }

    let text_specs: [(&str, &str, u32); 4] = [
        (
            ".text",
            "__text",
            (macho::S_REGULAR
                | macho::S_ATTR_PURE_INSTRUCTIONS
                | macho::S_ATTR_SOME_INSTRUCTIONS)
                .0,
        ),
        (".rodata", "__const", u32::from(macho::S_REGULAR.0)),
        (
            ".eh_frame_hdr",
            "__eh_frame_hdr",
            u32::from(macho::S_REGULAR.0),
        ),
        (".eh_frame", "__eh_frame", u32::from(macho::S_REGULAR.0)),
    ];

    let mut text_end_va = first_text_va;
    let mut found_text_sects: Vec<(
        ElfSection32<'_, '_, BigEndian>,
        &'static str,
        u32,
    )> = Vec::new();
    for (elf_sname, macho_sname, flags) in text_specs {
        if let Some(sec) = pass2_elf.section_by_name(elf_sname) {
            let sz = u32::try_from(sec.size()).context("section size")?;
            if sz > 0 {
                let addr = u32::try_from(sec.address()).context("sec addr")?;
                let end = addr.checked_add(sz).context("sec end")?;
                text_end_va = text_end_va.max(end);
                found_text_sects.push((sec, macho_sname, flags));
            }
        }
    }
    let text_seg_vmsize = align_up_u32(
        text_end_va
            .checked_sub(TEXT_BASE_VA)
            .context("text_end_va < TEXT_BASE_VA")?,
        PAGE_SIZE,
    )?;
    let text_seg_filesize = text_seg_vmsize;
    let mut text_segment_bytes = vec![
        0u8;
        usize::try_from(text_seg_filesize)
            .context("text_seg_filesize")?
    ];

    let mut macho_text_sects: Vec<OutSectionData> =
        Vec::with_capacity(found_text_sects.len());
    for (sec, macho_sname, flags) in &found_text_sects {
        let addr = u32::try_from(sec.address()).context("sec addr")?;
        let sz = u32::try_from(sec.size()).context("sec size")?;
        let file_off = addr
            .checked_sub(TEXT_BASE_VA)
            .context("text sec addr < TEXT_BASE_VA")?;
        let data = sec.data().context("failed to read ELF text section")?;
        let start_u = usize::try_from(file_off).context("start_u")?;
        let end_u = start_u.checked_add(data.len()).context("end_u")?;
        let dst = text_segment_bytes
            .get_mut(start_u..end_u)
            .context("text section out of segment bounds")?;
        dst.copy_from_slice(data);
        let align_pow2 = compute_align_pow2(sec.align());
        macho_text_sects.push(OutSectionData {
            sectname: macho_sname,
            segname: "__TEXT",
            addr,
            size: sz,
            offset: file_off,
            align_pow2,
            flags: *flags,
            reserved1: 0,
            reserved2: 0,
        });
    }

    // Collect `__DATA` sections: `.ctb_nl_ptrs`, `.dyld_data`, `.data`, `.bss`.
    let data_seg_vmaddr = TEXT_BASE_VA
        .checked_add(text_seg_vmsize)
        .context("data_seg_vmaddr")?;
    let data_seg_fileoff = text_seg_filesize;

    let data_progbits_specs: [(&str, &str, u32); 4] = [
        (
            ".ctb_nl_ptrs",
            "__nl_symbol_ptr",
            u32::from(macho::S_NON_LAZY_SYMBOL_POINTERS.0),
        ),
        (".ctb_ext_ptrs", "__ext_sym_ptr", u32::from(macho::S_REGULAR.0)),
        (".dyld_data", "__dyld", u32::from(macho::S_REGULAR.0)),
        (".data", "__data", u32::from(macho::S_REGULAR.0)),
    ];

    let mut data_file_end_va = data_seg_vmaddr;
    let mut found_data_sects: Vec<(
        ElfSection32<'_, '_, BigEndian>,
        &'static str,
        u32,
    )> = Vec::new();
    for (elf_sname, macho_sname, flags) in data_progbits_specs {
        if let Some(sec) = pass2_elf.section_by_name(elf_sname) {
            let sz = u32::try_from(sec.size()).context("data sec size")?;
            if sz > 0 {
                let addr = u32::try_from(sec.address()).context("data addr")?;
                ensure!(
                    addr >= data_seg_vmaddr,
                    "DATA section '{elf_sname}' at 0x{addr:x} precedes data_seg_vmaddr 0x{data_seg_vmaddr:x}"
                );
                let end = addr.checked_add(sz).context("data end")?;
                data_file_end_va = data_file_end_va.max(end);
                found_data_sects.push((sec, macho_sname, flags));
            }
        }
    }

    let bss_sec_opt =
        pass2_elf.section_by_name(".bss").filter(|s| s.size() > 0);
    let mut data_mem_end_va = data_file_end_va;
    if let Some(bss_sec) = &bss_sec_opt {
        let b_addr = u32::try_from(bss_sec.address()).context("bss addr")?;
        let b_sz = u32::try_from(bss_sec.size()).context("bss size")?;
        let b_end = b_addr.checked_add(b_sz).context("bss end")?;
        data_mem_end_va = data_mem_end_va.max(b_end);
    }

    let has_data_seg = !found_data_sects.is_empty() || bss_sec_opt.is_some();
    let data_raw_filesz = data_file_end_va
        .checked_sub(data_seg_vmaddr)
        .context("data_raw_filesz")?;
    let data_seg_filesize = if data_raw_filesz > 0 {
        align_up_u32(data_raw_filesz, PAGE_SIZE)?
    } else {
        0
    };
    let data_raw_memsz = data_mem_end_va
        .checked_sub(data_seg_vmaddr)
        .context("data_raw_memsz")?;
    let data_seg_vmsize = if has_data_seg {
        align_up_u32(data_raw_memsz.max(1), PAGE_SIZE)?.max(data_seg_filesize)
    } else {
        0
    };

    let mut data_segment_bytes = vec![
        0u8;
        usize::try_from(data_seg_filesize)
            .context("data_seg_filesize")?
    ];

    let mut macho_data_sects: Vec<OutSectionData> = Vec::new();
    for (sec, macho_sname, flags) in &found_data_sects {
        let addr = u32::try_from(sec.address()).context("data addr")?;
        let sz = u32::try_from(sec.size()).context("data size")?;
        let rel_off =
            addr.checked_sub(data_seg_vmaddr).context("data rel_off")?;
        let file_off = data_seg_fileoff
            .checked_add(rel_off)
            .context("data file_off")?;
        let data = sec.data().context("failed to read ELF data section")?;
        let start_u = usize::try_from(rel_off).context("start_u")?;
        let end_u = start_u.checked_add(data.len()).context("end_u")?;
        let dst = data_segment_bytes
            .get_mut(start_u..end_u)
            .context("data section out of segment bounds")?;
        dst.copy_from_slice(data);
        let align_pow2 = compute_align_pow2(sec.align());
        macho_data_sects.push(OutSectionData {
            sectname: macho_sname,
            segname: "__DATA",
            addr,
            size: sz,
            offset: file_off,
            align_pow2,
            flags: *flags,
            reserved1: 0,
            reserved2: 0,
        });
    }

    if let Some(bss_sec) = &bss_sec_opt {
        let b_addr = u32::try_from(bss_sec.address()).context("bss addr")?;
        let b_sz = u32::try_from(bss_sec.size()).context("bss size")?;
        macho_data_sects.push(OutSectionData {
            sectname: "__bss",
            segname: "__DATA",
            addr: b_addr,
            size: b_sz,
            offset: 0,
            align_pow2: compute_align_pow2(bss_sec.align()),
            flags: u32::from(macho::S_ZEROFILL.0),
            reserved1: 0,
            reserved2: 0,
        });
    }

    // 8. Build Mach-O symbol table (`local`, `extdef`, `undef`) so every
    //    `ExternalPpcImport` has its final `output_sym_idx`.
    let local_syms: Vec<(Vec<u8>, u8, u8, u16, u32)> = Vec::new();
    let mut extdef_syms: Vec<(Vec<u8>, u8, u8, u16, u32)> = vec![
        (
            b"__mh_execute_header".to_vec(),
            (macho::N_SECT | macho::N_EXT).0,
            1,
            macho::REFERENCED_DYNAMICALLY.0,
            TEXT_BASE_VA,
        ),
        (
            b"start".to_vec(),
            (macho::N_SECT | macho::N_EXT).0,
            1,
            0,
            entry_va,
        ),
    ];

    // Export classic Darwin crt1 globals (`_NXArgc`, `_NXArgv`, `_environ`,
    // `___progname`, `__dyld_func_lookup`) so Darwin 7/8 `libSystem` can
    // resolve them dynamically from the main executable's symbol table.
    let all_macho_sects: Vec<(u32, u32)> = macho_text_sects
        .iter()
        .chain(macho_data_sects.iter())
        .map(|s| (s.addr, s.size))
        .collect();
    for (elf_name, macho_name) in [
        ("NXArgc", b"_NXArgc".as_slice()),
        ("NXArgv", b"_NXArgv".as_slice()),
        ("environ", b"_environ".as_slice()),
        ("__progname", b"___progname".as_slice()),
        ("_dyld_func_lookup", b"__dyld_func_lookup".as_slice()),
    ] {
        if let Some(sym) = pass2_elf.symbols().find(|s| {
            s.section_index().is_some()
                && s.name().ok() == Some(elf_name)
        }) {
            let va = u32::try_from(sym.address())
                .context("crt1 export symbol VA overflow")?;
            let sect_ord = all_macho_sects
                .iter()
                .enumerate()
                .find_map(|(idx, &(s_addr, s_sz))| {
                    let s_end = s_addr.saturating_add(s_sz);
                    if va >= s_addr && va < s_end {
                        u8::try_from(idx.saturating_add(1)).ok()
                    } else {
                        None
                    }
                });
            if let Some(ord) = sect_ord {
                extdef_syms.push((
                    macho_name.to_vec(),
                    (macho::N_SECT | macho::N_EXT).0,
                    ord,
                    macho::REFERENCED_DYNAMICALLY.0,
                    va,
                ));
            }
        }
    }
    // Classic Darwin dyld performs binary search over the `extdef` symbol
    // table, so `extdef_syms` MUST be sorted lexicographically by name.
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

    let mut undef_syms: Vec<(Vec<u8>, u8, u8, u16, u32)> = Vec::new();
    let mut indirect_sym_entries: Vec<u32> = Vec::new();
    let mut has_weak_binds = false;

    if use_dynamic_imports {
        for (b_i, &(_, boot_macho_sym)) in
            BOOTSTRAP_PPC_SYMS.iter().enumerate()
        {
            let u_idx = iundefsym
                .checked_add(u32::try_from(b_i).context("b_i overflow")?)
                .context("output_sym_idx overflow")?;
            let desc = u16::from(1u8) << 8;
            undef_syms.push((
                boot_macho_sym.to_vec(),
                (macho::N_UNDF | macho::N_EXT).0,
                macho::NO_SECT,
                desc,
                0,
            ));
            indirect_sym_entries.push(u_idx);
        }
    } else {
        for (u_i, imp) in ext_imports_map.values_mut().enumerate() {
            let u_idx = iundefsym
                .checked_add(u32::try_from(u_i).context("u_i overflow")?)
                .context("output_sym_idx overflow")?;
            imp.output_sym_idx = u_idx;
            let mut desc = u16::from(imp.dylib_ordinal) << 8;
            if imp.weak_ref {
                desc |= macho::N_WEAK_REF.0;
                has_weak_binds = true;
            }
            undef_syms.push((
                imp.canonical_name.clone(),
                (macho::N_UNDF | macho::N_EXT).0,
                macho::NO_SECT,
                desc,
                0,
            ));
        }
        for canon in nl_slot_canonicals {
            let imp = ext_imports_map
                .get(canon)
                .context("missing ExternalPpcImport for nl_symbol_ptr")?;
            indirect_sym_entries.push(imp.output_sym_idx);
        }
    }
    let nundefsym =
        u32::try_from(undef_syms.len()).context("nundefsym overflow")?;
    ensure!(
        undef_syms.windows(2).all(|pair| {
            matches!((pair.first(), pair.get(1)), (Some(a), Some(b)) if a.0 < b.0)
        }),
        "ctb-macho-ld (-arch ppc): internal error: undef_syms must be strictly sorted for classic dyld binary search"
    );

    let ext_ptrs_sec_name = if use_dynamic_imports {
        ".ctb_ext_ptrs"
    } else {
        ".ctb_nl_ptrs"
    };
    let ext_ptrs_base_va = pass2_elf
        .section_by_name(ext_ptrs_sec_name)
        .map_or(Ok(data_seg_vmaddr), |s| {
            u32::try_from(s.address()).context("ext_ptrs_base_va overflow")
        })?;

    // 9. Process `.rela.dyn` (and verify `.rela.plt` is empty) to emit
    //    big-endian 8-byte `PPC_RELOC_VANILLA` entries for external data!
    if let Some(rela_plt) = pass2_elf.section_by_name(".rela.plt") {
        ensure!(
            rela_plt.size() == 0,
            "ctb-macho-ld (-arch ppc): unexpected non-empty .rela.plt ({} bytes)",
            rela_plt.size()
        );
    }

    let mut data_fixups: Vec<(u32, u32, u32)> = Vec::new();
    if let Some(dyn_relocs) = pass2_elf.dynamic_relocations() {
        let dyn_syms: Vec<_> = pass2_elf.dynamic_symbols().collect();
        for (rel_off_u64, rel) in dyn_relocs {
            let r_offset =
                u32::try_from(rel_off_u64).context("reloc r_offset")?;
            let object::RelocationFlags::Elf { r_type } = rel.flags() else {
                bail!("unexpected non-ELF relocation flags in .rela.dyn");
            };
            if r_type == elf::R_PPC_NONE {
                continue;
            }
            ensure!(
                r_offset >= data_seg_vmaddr && r_offset < data_file_end_va,
                "ctb-macho-ld (-arch ppc): dynamic relocation (type {r_type}) at 0x{r_offset:x} lies outside writable __DATA (0x{data_seg_vmaddr:x}..0x{data_file_end_va:x})"
            );
            let data_rel = usize::try_from(
                r_offset
                    .checked_sub(data_seg_vmaddr)
                    .context("data_rel underflow")?,
            )
            .context("data_rel usize")?;
            let data_end = data_rel.checked_add(4).context("data_end")?;
            let slot_bytes = data_segment_bytes
                .get_mut(data_rel..data_end)
                .context("dynamic relocation slot out of __DATA bounds")?;
            #[allow(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "32-bit PowerPC ELF addends wrap modulo 2^32"
            )]
            let addend_u32 = u32::from_be_bytes(
                i32::try_from(rel.addend())
                    .context("32-bit PPC reloc addend out of i32 range")?
                    .to_be_bytes(),
            );

            match r_type {
                elf::R_PPC_RELATIVE => {
                    slot_bytes.copy_from_slice(&addend_u32.to_be_bytes());
                }
                elf::R_PPC_ADDR32 => {
                    let RelocationTarget::Symbol(sym_idx) = rel.target() else {
                        bail!(
                            "R_PPC_ADDR32 without symbol target at 0x{r_offset:x}"
                        );
                    };
                    let dsym = dyn_syms
                        .iter()
                        .find(|s| s.index() == sym_idx)
                        .context(
                        "R_PPC_ADDR32 references unknown dynsym",
                    )?;
                    let dname = dsym.name_bytes()?;
                    let (canon, _) = elf_undef_to_canonical
                        .get(dname)
                        .with_context(|| {
                            format!(
                                "R_PPC_ADDR32 references unexpected symbol '{}'",
                                String::from_utf8_lossy(dname)
                            )
                        })?;
                    let nl_slot_idx = *canonical_to_nl_slot_idx
                        .get(canon)
                        .context(
                            "missing nl_slot_idx for R_PPC_ADDR32 external data symbol",
                        )?;
                    let nl_ptr_va = ext_ptrs_base_va
                        .checked_add(
                            nl_slot_idx
                                .checked_mul(4)
                                .context("nl_ptr_va mul overflow")?,
                        )
                        .context("nl_ptr_va add overflow")?;
                    slot_bytes.copy_from_slice(&addend_u32.to_be_bytes());
                    data_fixups.push((r_offset, nl_ptr_va, addend_u32));
                }
                other => {
                    bail!(
                        "ctb-macho-ld (-arch ppc): unsupported dynamic ELF relocation type {other} at 0x{r_offset:x}"
                    );
                }
            }
        }
    }

    // 10. Build `__LINKEDIT` (`extrel`, `symtab`, `indirectsyms`, `strtab`).
    let linkedit_fileoff = data_seg_fileoff
        .checked_add(data_seg_filesize)
        .context("linkedit_fileoff")?;
    let linkedit_vmaddr = data_seg_vmaddr
        .checked_add(data_seg_vmsize)
        .context("linkedit_vmaddr")?;

    let mut linkedit_buf: Vec<u8> = Vec::new();
    let nextrel: u32 = 0;
    let extreloff: u32 = 0;

    let mut patch_u32_sym = |sym_name: &str, val: u32| -> Result<()> {
        let sym = pass2_elf
            .symbols()
            .find(|s| {
                s.section_index().is_some() && s.name().ok() == Some(sym_name)
            })
            .with_context(|| {
                format!(
                    "ctb-macho-ld (-arch ppc): missing {sym_name} in crt1_runtime_ppc.o"
                )
            })?;
        let va = u32::try_from(sym.address())
            .context("data fixup header VA overflow")?;
        let rel = va
            .checked_sub(data_seg_vmaddr)
            .context("data fixup header VA < data_seg_vmaddr")?;
        let off_u = usize::try_from(rel).context("off_u")?;
        let end_u = off_u.checked_add(4).context("end_u")?;
        let dst = data_segment_bytes
            .get_mut(off_u..end_u)
            .context("data fixup header outside data_segment_bytes")?;
        dst.copy_from_slice(&val.to_be_bytes());
        Ok(())
    };

    if !data_fixups.is_empty() {
        let fixups_va = linkedit_vmaddr;
        let fixups_count =
            u32::try_from(data_fixups.len()).context("data_fixups count")?;
        for &(target_va, nl_ptr_va, addend) in &data_fixups {
            linkedit_buf.extend_from_slice(&target_va.to_be_bytes());
            linkedit_buf.extend_from_slice(&nl_ptr_va.to_be_bytes());
            linkedit_buf.extend_from_slice(&addend.to_be_bytes());
        }
        patch_u32_sym("__ctb_data_fixups_va", fixups_va)?;
        patch_u32_sym("__ctb_data_fixups_count", fixups_count)?;
    }

    if use_dynamic_imports {
        let mut dylib_str_vas: Vec<u32> =
            Vec::with_capacity(used_dylib_indices.len());
        for &d_idx in used_dylib_indices {
            let stub =
                dylib_stubs.get(d_idx).context("invalid dylib stub index")?;
            let rname = runtime_install_name_for_stub(stub);
            let str_va = linkedit_vmaddr
                .checked_add(
                    u32::try_from(linkedit_buf.len())
                        .context("linkedit dylib str off")?,
                )
                .context("linkedit dylib str va")?;
            linkedit_buf.extend_from_slice(rname.as_bytes());
            linkedit_buf.push(0);
            dylib_str_vas.push(str_va);
        }

        let mut sym_str_vas: Vec<u32> =
            Vec::with_capacity(nl_slot_canonicals.len());
        for canon in nl_slot_canonicals {
            let str_va = linkedit_vmaddr
                .checked_add(
                    u32::try_from(linkedit_buf.len())
                        .context("linkedit sym str off")?,
                )
                .context("linkedit sym str va")?;
            linkedit_buf.extend_from_slice(canon);
            linkedit_buf.push(0);
            sym_str_vas.push(str_va);
        }
        while (linkedit_buf.len() & 3) != 0 {
            linkedit_buf.push(0);
        }

        let dylibs_va = linkedit_vmaddr
            .checked_add(
                u32::try_from(linkedit_buf.len()).context("dylibs_va off")?,
            )
            .context("dylibs_va")?;
        let dylibs_count =
            u32::try_from(dylib_str_vas.len()).context("dylibs_count")?;
        for &s_va in &dylib_str_vas {
            linkedit_buf.extend_from_slice(&s_va.to_be_bytes());
        }
        patch_u32_sym("__ctb_ppc_dylibs_va", dylibs_va)?;
        patch_u32_sym("__ctb_ppc_dylibs_count", dylibs_count)?;

        if !nl_slot_canonicals.is_empty() {
            let imports_va = linkedit_vmaddr
                .checked_add(
                    u32::try_from(linkedit_buf.len())
                        .context("imports_va off")?,
                )
                .context("imports_va")?;
            let imports_count = u32::try_from(nl_slot_canonicals.len())
                .context("imports_count")?;
            for (slot_idx, canon) in nl_slot_canonicals.iter().enumerate() {
                let slot_idx_u32 =
                    u32::try_from(slot_idx).context("slot_idx_u32")?;
                let slot_va = ext_ptrs_base_va
                    .checked_add(
                        slot_idx_u32
                            .checked_mul(4)
                            .context("slot_va mul")?,
                    )
                    .context("slot_va add")?;
                let imp = ext_imports_map
                    .get(canon)
                    .context("missing ExternalPpcImport")?;
                let dylib_idx_0 = u32::from(
                    imp.dylib_ordinal
                        .checked_sub(1)
                        .context("dylib_ordinal must be >= 1")?,
                );
                let mut flags: u32 = 0;
                if matches!(imp.spec, PpcSymbolSpec::Data) {
                    flags |= 1;
                }
                if imp.weak_ref {
                    flags |= 2;
                }
                let meta = (dylib_idx_0 << 16) | flags;
                let sym_va = *sym_str_vas
                    .get(slot_idx)
                    .context("missing sym_str_va")?;
                linkedit_buf.extend_from_slice(&slot_va.to_be_bytes());
                linkedit_buf.extend_from_slice(&meta.to_be_bytes());
                linkedit_buf.extend_from_slice(&sym_va.to_be_bytes());
            }
            patch_u32_sym("__ctb_ppc_imports_va", imports_va)?;
            patch_u32_sym("__ctb_ppc_imports_count", imports_count)?;
        }
    }

    let mut strtab: Vec<u8> = vec![0, b' ', 0];
    let mut all_nlists: Vec<macho::Nlist32<BigEndian>> = Vec::with_capacity(
        local_syms
            .len()
            .saturating_add(extdef_syms.len())
            .saturating_add(undef_syms.len()),
    );
    for group in [&local_syms, &extdef_syms, &undef_syms] {
        for (name, n_type, n_sect, n_desc, n_value) in group {
            let n_strx =
                u32::try_from(strtab.len()).context("strtab > 4GiB")?;
            strtab.extend_from_slice(name);
            strtab.push(0);
            all_nlists.push(macho::Nlist32 {
                n_strx: U32::new(BigEndian, n_strx),
                n_type: macho::SymbolFlags(*n_type),
                n_sect: *n_sect,
                n_desc: U16::new(BigEndian, macho::SymbolDesc(*n_desc)),
                n_value: U32::new(BigEndian, *n_value),
            });
        }
    }
    while (strtab.len() & 3) != 0 {
        strtab.push(0);
    }

    let nsyms = u32::try_from(all_nlists.len()).context("nsyms")?;
    let symoff = if nsyms > 0 {
        let cur = u32::try_from(linkedit_buf.len()).context("cur")?;
        let off = linkedit_fileoff.checked_add(cur).context("symoff")?;
        for nl in &all_nlists {
            linkedit_buf.extend_from_slice(bytes_of(nl));
        }
        off
    } else {
        0
    };

    let nindirectsyms =
        u32::try_from(indirect_sym_entries.len()).context("nindirectsyms")?;
    let indirectsymoff = if nindirectsyms > 0 {
        let cur = u32::try_from(linkedit_buf.len()).context("cur")?;
        let off = linkedit_fileoff
            .checked_add(cur)
            .context("indirectsymoff")?;
        for &entry in &indirect_sym_entries {
            linkedit_buf.extend_from_slice(&entry.to_be_bytes());
        }
        off
    } else {
        0
    };

    let stroff = {
        let cur = u32::try_from(linkedit_buf.len()).context("cur")?;
        linkedit_fileoff.checked_add(cur).context("stroff")?
    };
    let strsize = u32::try_from(strtab.len()).context("strsize")?;
    linkedit_buf.extend_from_slice(&strtab);

    let linkedit_filesize =
        u32::try_from(linkedit_buf.len()).context("linkedit_filesize")?;
    let linkedit_vmsize = align_up_u32(linkedit_filesize.max(1), PAGE_SIZE)?;

    // 11. Assemble final big-endian Mach-O executable image!
    let n_text_sects =
        u32::try_from(macho_text_sects.len()).context("n_text_sects")?;
    let n_data_sects =
        u32::try_from(macho_data_sects.len()).context("n_data_sects")?;
    let text_cmd_sz = seg_hdr_sz
        .checked_add(sect_hdr_sz.checked_mul(n_text_sects).context("text*s")?)
        .context("text_cmd_sz")?;
    let data_cmd_sz = if has_data_seg {
        seg_hdr_sz
            .checked_add(
                sect_hdr_sz.checked_mul(n_data_sects).context("data*s")?,
            )
            .context("data_cmd_sz")?
    } else {
        0
    };

    let sizeofcmds = seg_hdr_sz // __PAGEZERO
        .checked_add(text_cmd_sz)
        .context("+text")?
        .checked_add(data_cmd_sz)
        .context("+data")?
        .checked_add(seg_hdr_sz) // __LINKEDIT
        .context("+linkedit")?
        .checked_add(
            u32::try_from(dylinker_cmd_bytes.len()).context("dylinker")?,
        )
        .context("+dylinker")?
        .checked_add(unixthread_cmd_sz)
        .context("+unixthread")?
        .checked_add(vermin_cmd_sz)
        .context("+vermin")?
        .checked_add(symtab_cmd_sz)
        .context("+symtab")?
        .checked_add(dysymtab_cmd_sz)
        .context("+dysymtab")?
        .checked_add(dylibs_total_sz)
        .context("+dylibs")?;

    ensure!(
        mach_hdr_sz.checked_add(sizeofcmds).context("hdr+cmds")?
            <= header_reserve,
        "Mach-O load commands exceeded reserved header space"
    );

    let mut ncmds: u32 = 8; // PAGEZERO, TEXT, LINKEDIT, DYLINKER, UNIXTHREAD, VERMIN, SYMTAB, DYSYMTAB
    if has_data_seg {
        ncmds = ncmds.checked_add(1).context("ncmds+1")?;
    }
    ncmds = ncmds
        .checked_add(
            u32::try_from(dylib_cmd_blobs.len()).context("dylib count")?,
        )
        .context("ncmds+dylibs")?;

    let mut mh_flags =
        macho::MH_NOUNDEFS | macho::MH_DYLDLINK | macho::MH_TWOLEVEL;
    if has_weak_binds {
        mh_flags |= macho::MH_BINDS_TO_WEAK | macho::MH_WEAK_DEFINES;
    }

    let total_file_len = usize::try_from(
        linkedit_fileoff
            .checked_add(linkedit_filesize)
            .context("total_file_len")?,
    )
    .context("total_file_len usize")?;
    let mut out_file = vec![0u8; total_file_len];

    // Copy `__TEXT` (starting at file offset 0), `__DATA`, and `__LINKEDIT` payloads first,
    // then write the Mach-O header and load commands into `0..28+sizeofcmds`.
    {
        let text_dst = out_file
            .get_mut(..text_segment_bytes.len())
            .context("text segment slice")?;
        text_dst.copy_from_slice(&text_segment_bytes);
    }
    if data_seg_filesize > 0 {
        let d_start =
            usize::try_from(data_seg_fileoff).context("data_seg_fileoff")?;
        let d_end = d_start
            .checked_add(data_segment_bytes.len())
            .context("d_end")?;
        let data_dst = out_file
            .get_mut(d_start..d_end)
            .context("data segment slice")?;
        data_dst.copy_from_slice(&data_segment_bytes);
    }
    if linkedit_filesize > 0 {
        let l_start =
            usize::try_from(linkedit_fileoff).context("linkedit_fileoff")?;
        let l_end = l_start.checked_add(linkedit_buf.len()).context("l_end")?;
        let le_dst = out_file
            .get_mut(l_start..l_end)
            .context("linkedit segment slice")?;
        le_dst.copy_from_slice(&linkedit_buf);
    }

    let mach_hdr = macho::MachHeader32 {
        magic: U32::new(BigEndian, macho::MH_MAGIC),
        cputype: U32::new(BigEndian, macho::CPU_TYPE_POWERPC),
        cpusubtype: U32::new(
            BigEndian,
            macho::CpuSubtype::from(macho::CPU_SUBTYPE_POWERPC_ALL),
        ),
        filetype: U32::new(BigEndian, macho::MH_EXECUTE),
        ncmds: U32::new(BigEndian, ncmds),
        sizeofcmds: U32::new(BigEndian, sizeofcmds),
        flags: U32::new(BigEndian, mh_flags),
    };

    let mut cursor: usize = 0;
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&mach_hdr))?;

    // LC_SEGMENT __PAGEZERO
    let pagezero_cmd = macho::SegmentCommand32 {
        cmd: U32::new(BigEndian, macho::LC_SEGMENT),
        cmdsize: U32::new(BigEndian, seg_hdr_sz),
        segname: pad_name_16("__PAGEZERO"),
        vmaddr: U32::new(BigEndian, 0),
        vmsize: U32::new(BigEndian, PAGE_SIZE),
        fileoff: U32::new(BigEndian, 0),
        filesize: U32::new(BigEndian, 0),
        maxprot: U32::new(BigEndian, macho::VmProt(0)),
        initprot: U32::new(BigEndian, macho::VmProt(0)),
        nsects: U32::new(BigEndian, 0),
        flags: U32::new(BigEndian, macho::SegmentFlags(0)),
    };
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&pagezero_cmd))?;

    // LC_SEGMENT __TEXT
    let text_cmd = macho::SegmentCommand32 {
        cmd: U32::new(BigEndian, macho::LC_SEGMENT),
        cmdsize: U32::new(BigEndian, text_cmd_sz),
        segname: pad_name_16("__TEXT"),
        vmaddr: U32::new(BigEndian, TEXT_BASE_VA),
        vmsize: U32::new(BigEndian, text_seg_vmsize),
        fileoff: U32::new(BigEndian, 0),
        filesize: U32::new(BigEndian, text_seg_filesize),
        maxprot: U32::new(
            BigEndian,
            macho::VM_PROT_READ | macho::VM_PROT_WRITE | macho::VM_PROT_EXECUTE,
        ),
        initprot: U32::new(
            BigEndian,
            macho::VM_PROT_READ | macho::VM_PROT_EXECUTE,
        ),
        nsects: U32::new(BigEndian, n_text_sects),
        flags: U32::new(BigEndian, macho::SegmentFlags(0)),
    };
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&text_cmd))?;
    for s in &macho_text_sects {
        let sh = encode_section32_be(s);
        write_slice_at(&mut out_file, &mut cursor, bytes_of(&sh))?;
    }

    // LC_SEGMENT __DATA
    if has_data_seg {
        let data_cmd = macho::SegmentCommand32 {
            cmd: U32::new(BigEndian, macho::LC_SEGMENT),
            cmdsize: U32::new(BigEndian, data_cmd_sz),
            segname: pad_name_16("__DATA"),
            vmaddr: U32::new(BigEndian, data_seg_vmaddr),
            vmsize: U32::new(BigEndian, data_seg_vmsize),
            fileoff: U32::new(BigEndian, data_seg_fileoff),
            filesize: U32::new(BigEndian, data_seg_filesize),
            maxprot: U32::new(
                BigEndian,
                macho::VM_PROT_READ
                    | macho::VM_PROT_WRITE
                    | macho::VM_PROT_EXECUTE,
            ),
            initprot: U32::new(
                BigEndian,
                macho::VM_PROT_READ | macho::VM_PROT_WRITE,
            ),
            nsects: U32::new(BigEndian, n_data_sects),
            flags: U32::new(BigEndian, macho::SegmentFlags(0)),
        };
        write_slice_at(&mut out_file, &mut cursor, bytes_of(&data_cmd))?;
        for s in &macho_data_sects {
            let sh = encode_section32_be(s);
            write_slice_at(&mut out_file, &mut cursor, bytes_of(&sh))?;
        }
    }

    // LC_SEGMENT __LINKEDIT
    let linkedit_cmd = macho::SegmentCommand32 {
        cmd: U32::new(BigEndian, macho::LC_SEGMENT),
        cmdsize: U32::new(BigEndian, seg_hdr_sz),
        segname: pad_name_16("__LINKEDIT"),
        vmaddr: U32::new(BigEndian, linkedit_vmaddr),
        vmsize: U32::new(BigEndian, linkedit_vmsize),
        fileoff: U32::new(BigEndian, linkedit_fileoff),
        filesize: U32::new(BigEndian, linkedit_filesize),
        maxprot: U32::new(
            BigEndian,
            macho::VM_PROT_READ | macho::VM_PROT_WRITE | macho::VM_PROT_EXECUTE,
        ),
        initprot: U32::new(BigEndian, macho::VM_PROT_READ),
        nsects: U32::new(BigEndian, 0),
        flags: U32::new(BigEndian, macho::SegmentFlags(0)),
    };
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&linkedit_cmd))?;

    // LC_LOAD_DYLINKER
    write_slice_at(&mut out_file, &mut cursor, &dylinker_cmd_bytes)?;

    // LC_UNIXTHREAD (`ppc_thread_state_t`: `srr0` at word 0, 39 zero words)
    let thread_hdr = macho::ThreadCommand {
        cmd: U32::new(BigEndian, macho::LC_UNIXTHREAD),
        cmdsize: U32::new(BigEndian, unixthread_cmd_sz),
    };
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&thread_hdr))?;
    write_slice_at(
        &mut out_file,
        &mut cursor,
        &PPC_THREAD_STATE_FLAVOR.to_be_bytes(),
    )?;
    write_slice_at(
        &mut out_file,
        &mut cursor,
        &PPC_THREAD_STATE_COUNT.to_be_bytes(),
    )?;
    write_slice_at(&mut out_file, &mut cursor, &entry_va.to_be_bytes())?;
    for _ in 1..PPC_THREAD_STATE_COUNT {
        write_slice_at(&mut out_file, &mut cursor, &0u32.to_be_bytes())?;
    }

    // LC_VERSION_MIN_MACOSX (10.4.0)
    let ver_10_4 = pack_macho_version(10, 4, 0);
    let vermin_cmd = macho::VersionMinCommand {
        cmd: U32::new(BigEndian, macho::LC_VERSION_MIN_MACOSX),
        cmdsize: U32::new(BigEndian, vermin_cmd_sz),
        version: U32::new(BigEndian, macho::Version(ver_10_4)),
        sdk: U32::new(BigEndian, macho::Version(ver_10_4)),
    };
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&vermin_cmd))?;

    // LC_SYMTAB
    let symtab_cmd = macho::SymtabCommand {
        cmd: U32::new(BigEndian, macho::LC_SYMTAB),
        cmdsize: U32::new(BigEndian, symtab_cmd_sz),
        symoff: U32::new(BigEndian, symoff),
        nsyms: U32::new(BigEndian, nsyms),
        stroff: U32::new(BigEndian, stroff),
        strsize: U32::new(BigEndian, strsize),
    };
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&symtab_cmd))?;

    // LC_DYSYMTAB
    let dysymtab_cmd = macho::DysymtabCommand {
        cmd: U32::new(BigEndian, macho::LC_DYSYMTAB),
        cmdsize: U32::new(BigEndian, dysymtab_cmd_sz),
        ilocalsym: U32::new(BigEndian, ilocalsym),
        nlocalsym: U32::new(BigEndian, nlocalsym),
        iextdefsym: U32::new(BigEndian, iextdefsym),
        nextdefsym: U32::new(BigEndian, nextdefsym),
        iundefsym: U32::new(BigEndian, iundefsym),
        nundefsym: U32::new(BigEndian, nundefsym),
        tocoff: U32::new(BigEndian, 0),
        ntoc: U32::new(BigEndian, 0),
        modtaboff: U32::new(BigEndian, 0),
        nmodtab: U32::new(BigEndian, 0),
        extrefsymoff: U32::new(BigEndian, 0),
        nextrefsyms: U32::new(BigEndian, 0),
        indirectsymoff: U32::new(BigEndian, indirectsymoff),
        nindirectsyms: U32::new(BigEndian, nindirectsyms),
        extreloff: U32::new(BigEndian, extreloff),
        nextrel: U32::new(BigEndian, nextrel),
        locreloff: U32::new(BigEndian, 0),
        nlocrel: U32::new(BigEndian, 0),
    };
    write_slice_at(&mut out_file, &mut cursor, bytes_of(&dysymtab_cmd))?;

    for blob in dylib_cmd_blobs {
        write_slice_at(&mut out_file, &mut cursor, blob)?;
    }

    if let Some(parent) = config.output.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).with_context(|| {
            format!("failed to create output directory '{}'", parent.display())
        })?;
    }
    fs::write(&config.output, &out_file).with_context(|| {
        format!(
            "failed to write PowerPC Mach-O output '{}'",
            config.output.display()
        )
    })?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let mut perms = fs::metadata(&config.output)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&config.output, perms)?;
    }

    Ok(())
}

pub(crate) fn compute_align_pow2(align_bytes: u64) -> u32 {
    if align_bytes <= 1 {
        0
    } else {
        align_bytes.trailing_zeros()
    }
}

pub(crate) fn encode_section32_be(s: &OutSectionData) -> macho::Section32<BigEndian> {
    macho::Section32 {
        sectname: pad_name_16(s.sectname),
        segname: pad_name_16(s.segname),
        addr: U32::new(BigEndian, s.addr),
        size: U32::new(BigEndian, s.size),
        offset: U32::new(BigEndian, s.offset),
        align: U32::new(BigEndian, s.align_pow2),
        reloff: U32::new(BigEndian, 0),
        nreloc: U32::new(BigEndian, 0),
        flags: U32::new(BigEndian, macho::SectionFlags(s.flags)),
        reserved1: U32::new(BigEndian, s.reserved1),
        reserved2: U32::new(BigEndian, s.reserved2),
    }
}

pub(crate) fn write_slice_at(
    buf: &mut [u8],
    cursor: &mut usize,
    src: &[u8],
) -> Result<()> {
    let end = cursor
        .checked_add(src.len())
        .context("Mach-O write cursor overflow")?;
    let dst = buf
        .get_mut(*cursor..end)
        .context("Mach-O write exceeded preallocated buffer")?;
    dst.copy_from_slice(src);
    *cursor = end;
    Ok(())
}
