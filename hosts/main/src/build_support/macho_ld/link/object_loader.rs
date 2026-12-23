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

//! Mach-O object/archive input loading, global symbol merging, and load-command encoding helpers.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use super::*;

pub(crate) fn load_path_input(
    path: &Path,
    weak: bool,
    active_objects: &mut Vec<ParsedObject>,
    archive_members: &mut Vec<ArchiveMemberCandidate>,
    dylib_stubs: &mut Vec<DylibStub>,
    seen_dylib_names: &mut HashSet<String>,
) -> Result<()> {
    let bytes = fs::read(path).with_context(|| {
        format!("ctb-macho-ld: failed to read input '{}'", path.display())
    })?;

    if bytes.starts_with(b"!<arch>\n") {
        let archive =
            ArchiveFile::parse(bytes.as_slice()).with_context(|| {
                format!("failed to parse archive '{}'", path.display())
            })?;
        for member_res in archive.members() {
            let member = member_res.with_context(|| {
                format!("corrupt archive member in '{}'", path.display())
            })?;
            let mname = member.name();
            if mname.ends_with(b".rmeta") || mname.starts_with(b"__.SYMDEF") {
                continue;
            }
            let mdata = member.data(bytes.as_slice()).with_context(|| {
                format!("failed to read member data in '{}'", path.display())
            })?;
            if mdata.get(0..4) != Some(&[0xce, 0xfa, 0xed, 0xfe]) {
                continue;
            }
            let label = format!(
                "{}({})",
                path.display(),
                String::from_utf8_lossy(mname)
            );
            let parsed = parse_macho_object(mdata, &label)?;
            let defined_symbols = collect_object_defined_symbols(&parsed);
            archive_members.push(ArchiveMemberCandidate {
                object: parsed,
                defined_symbols,
                loaded: false,
            });
        }
        return Ok(());
    }

    if bytes.starts_with(b"--- !tapi-tbd") {
        let stub = DylibStub::parse_bytes(&bytes, path, weak)?;
        if seen_dylib_names.insert(stub.install_name.clone()) {
            dylib_stubs.push(stub);
        }
        return Ok(());
    }

    if bytes.get(0..4) == Some(&[0xce, 0xfa, 0xed, 0xfe]) {
        let ftype_slice = bytes
            .get(12..16)
            .context("truncated 32-bit Mach-O header")?;
        let ftype = u32::from_le_bytes(
            <[u8; 4]>::try_from(ftype_slice).context("ftype slice")?,
        );
        if ftype == macho::MH_OBJECT.0 {
            let parsed =
                parse_macho_object(&bytes, &path.display().to_string())?;
            active_objects.push(parsed);
            return Ok(());
        }
        if ftype == macho::MH_DYLIB.0 || ftype == macho::MH_DYLIB_STUB.0 {
            let stub = DylibStub::parse_bytes(&bytes, path, weak)?;
            if seen_dylib_names.insert(stub.install_name.clone()) {
                dylib_stubs.push(stub);
            }
            return Ok(());
        }
    }

    if bytes.get(0..4) == Some(&[0xcf, 0xfa, 0xed, 0xfe]) {
        let stub = DylibStub::parse_bytes(&bytes, path, weak)?;
        if seen_dylib_names.insert(stub.install_name.clone()) {
            dylib_stubs.push(stub);
        }
        return Ok(());
    }

    bail!(
        "ctb-macho-ld: unrecognized file format for '{}'",
        path.display()
    )
}

pub(crate) fn parse_macho_object(data: &[u8], label: &str) -> Result<ParsedObject> {
    use object::ObjectSection;

    let file = MachOFile32::<LittleEndian>::parse(data)
        .with_context(|| format!("invalid 32-bit Mach-O object '{label}'"))?;
    let endian = file.endian();
    let hdr = file.macho_header();
    ensure!(
        hdr.cputype(endian) == macho::CPU_TYPE_X86,
        "object '{label}' has CPU type {:?}, expected CPU_TYPE_X86",
        hdr.cputype(endian)
    );
    ensure!(
        hdr.filetype(endian) == macho::MH_OBJECT,
        "object '{label}' is not MH_OBJECT"
    );

    let mut indirect_symbols: Vec<u32> = Vec::new();
    let mut cmds = file
        .macho_load_commands()
        .context("failed to iterate object load commands")?;
    while let Some(cmd) = cmds.next().context("corrupt load command")? {
        if let Some(dysym) = cmd.dysymtab().context("corrupt LC_DYSYMTAB")? {
            let ind_off = usize::try_from(dysym.indirectsymoff.get(endian))
                .context("indirectsymoff usize")?;
            let ind_cnt = usize::try_from(dysym.nindirectsyms.get(endian))
                .context("nindirectsyms usize")?;
            let byte_len =
                ind_cnt.checked_mul(4).context("indirectsyms byte len")?;
            if byte_len > 0 {
                let raw_ind = data
                    .get(ind_off..ind_off.saturating_add(byte_len))
                    .with_context(|| {
                        format!("truncated indirect symbol table in '{label}'")
                    })?;
                indirect_symbols.reserve(ind_cnt);
                for chunk in raw_ind.chunks_exact(4) {
                    let arr =
                        <[u8; 4]>::try_from(chunk).context("chunk size")?;
                    indirect_symbols.push(u32::from_le_bytes(arr));
                }
            }
        }
    }

    let mut sections = Vec::new();
    let mut sect_iter = object::Object::sections(&file);
    while let Some(sect) = sect_iter.next() {
        let raw_s = sect.macho_section();
        let segname = std::str::from_utf8(trim_nul(&raw_s.segname))
            .context("non-UTF-8 segname")?
            .to_owned();
        let sectname = std::str::from_utf8(trim_nul(&raw_s.sectname))
            .context("non-UTF-8 sectname")?
            .to_owned();
        let flags = raw_s.flags.get(endian);
        let is_zf = flags.typ() == macho::S_ZEROFILL
            || flags.typ() == macho::S_GB_ZEROFILL;
        let bytes_vec = if is_zf {
            Vec::new()
        } else {
            sect.data()
                .with_context(|| {
                    format!(
                        "failed to read section {segname},{sectname} in '{label}'"
                    )
                })?
                .to_vec()
        };
        let relocs = sect
            .macho_relocations()
            .with_context(|| {
                format!("failed to read relocations in '{label}'")
            })?
            .to_vec();

        sections.push(ParsedSection {
            segname,
            sectname,
            orig_addr: raw_s.addr.get(endian),
            size: raw_s.size.get(endian),
            align_pow2: raw_s.align.get(endian),
            flags,
            reserved1: raw_s.reserved1.get(endian),
            data: bytes_vec,
            relocs,
        });
    }

    let symtab = file.macho_symbol_table();
    let mut symbols = Vec::with_capacity(symtab.len());
    for nl in symtab.symbols() {
        let name = symtab
            .symbol_name(endian, nl)
            .with_context(|| format!("invalid symbol name in '{label}'"))?
            .to_vec();
        symbols.push(ParsedSymbol {
            name,
            n_type: nl.n_type(),
            n_sect: nl.n_sect(),
            n_desc: nl.n_desc(endian),
            n_value: nl.n_value(endian),
        });
    }

    Ok(ParsedObject {
        label: label.to_owned(),
        sections,
        symbols,
        indirect_symbols,
    })
}

pub(crate) fn collect_object_defined_symbols(obj: &ParsedObject) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    for sym in &obj.symbols {
        if sym.n_type.is_stab() || !sym.n_type.is_ext() || sym.name.is_empty() {
            continue;
        }
        let typ = sym.n_type.typ();
        if typ == macho::N_SECT
            || typ == macho::N_ABS
            || (typ == macho::N_UNDF && sym.n_value > 0)
        {
            out.push(sym.name.clone());
        }
    }
    out
}

pub(crate) fn register_object_symbols(
    obj_idx: usize,
    objects: &[ParsedObject],
    defined_globals: &mut HashMap<Vec<u8>, GlobalDef>,
    undefined_globals: &mut BTreeMap<Vec<u8>, bool>,
) -> Result<()> {
    let obj = objects.get(obj_idx).context("invalid obj_idx")?;
    for sym in &obj.symbols {
        if sym.n_type.is_stab() || !sym.n_type.is_ext() || sym.name.is_empty() {
            continue;
        }
        let typ = sym.n_type.typ();
        let pext = sym.n_type.is_pext();
        let weak_desc = sym.n_desc.contains(macho::N_WEAK_DEF);

        if typ == macho::N_SECT {
            let sect_idx =
                usize::from(sym.n_sect).checked_sub(1).with_context(|| {
                    format!(
                        "N_SECT symbol '{}' has n_sect=0 in '{}'",
                        String::from_utf8_lossy(&sym.name),
                        obj.label
                    )
                })?;
            let sect = obj.sections.get(sect_idx).with_context(|| {
                format!(
                    "symbol '{}' has out-of-range n_sect={} in '{}'",
                    String::from_utf8_lossy(&sym.name),
                    sym.n_sect,
                    obj.label
                )
            })?;
            let is_weak =
                weak_desc || sect.section_type() == macho::S_COALESCED;
            let offset_in_sect = sym.n_value.wrapping_sub(sect.orig_addr);
            let candidate = GlobalDef::Section {
                obj_idx,
                sect_idx,
                offset_in_sect,
                weak: is_weak,
                pext,
            };
            merge_global_def(
                &sym.name,
                candidate,
                &obj.label,
                defined_globals,
            )?;
            undefined_globals.remove(&sym.name);
        } else if typ == macho::N_ABS {
            let candidate = GlobalDef::Absolute {
                value: sym.n_value,
                weak: weak_desc,
                pext,
            };
            merge_global_def(
                &sym.name,
                candidate,
                &obj.label,
                defined_globals,
            )?;
            undefined_globals.remove(&sym.name);
        } else if typ == macho::N_UNDF && sym.n_value > 0 {
            let candidate = GlobalDef::Common {
                size: sym.n_value,
                align_pow2: u32::from(sym.n_desc.common_alignment()),
            };
            merge_global_def(
                &sym.name,
                candidate,
                &obj.label,
                defined_globals,
            )?;
            undefined_globals.remove(&sym.name);
        } else if typ == macho::N_UNDF {
            if !defined_globals.contains_key(&sym.name) {
                let is_weak_ref = sym.n_desc.contains(macho::N_WEAK_REF);
                if let Some(existing_weak) =
                    undefined_globals.get_mut(&sym.name)
                {
                    if !is_weak_ref {
                        *existing_weak = false;
                    }
                } else {
                    undefined_globals.insert(sym.name.clone(), is_weak_ref);
                }
            }
        }
    }
    Ok(())
}

pub(crate) fn merge_global_def(
    name: &[u8],
    new_def: GlobalDef,
    obj_label: &str,
    defined_globals: &mut HashMap<Vec<u8>, GlobalDef>,
) -> Result<()> {
    let Some(&existing) = defined_globals.get(name) else {
        defined_globals.insert(name.to_vec(), new_def);
        return Ok(());
    };

    match (existing, new_def) {
        (
            GlobalDef::Common {
                size: s1,
                align_pow2: a1,
            },
            GlobalDef::Common {
                size: s2,
                align_pow2: a2,
            },
        ) => {
            defined_globals.insert(
                name.to_vec(),
                GlobalDef::Common {
                    size: s1.max(s2),
                    align_pow2: a1.max(a2),
                },
            );
            Ok(())
        }
        (GlobalDef::Common { .. }, _) => {
            defined_globals.insert(name.to_vec(), new_def);
            Ok(())
        }
        (_, GlobalDef::Common { .. }) => Ok(()),
        (
            GlobalDef::Section { weak: true, .. }
            | GlobalDef::Absolute { weak: true, .. },
            GlobalDef::Section { weak: false, .. }
            | GlobalDef::Absolute { weak: false, .. },
        ) => {
            defined_globals.insert(name.to_vec(), new_def);
            Ok(())
        }
        (
            GlobalDef::Section { weak: true, .. }
            | GlobalDef::Absolute { weak: true, .. },
            GlobalDef::Section { weak: true, .. }
            | GlobalDef::Absolute { weak: true, .. },
        )
        | (
            GlobalDef::Section { weak: false, .. }
            | GlobalDef::Absolute { weak: false, .. },
            GlobalDef::Section { weak: true, .. }
            | GlobalDef::Absolute { weak: true, .. },
        ) => Ok(()),
        _ => {
            bail!(
                "ctb-macho-ld: duplicate symbol '{}' (redefined in '{}')",
                String::from_utf8_lossy(name),
                obj_label
            )
        }
    }
}

pub(crate) fn resolve_library_path(name: &str, lib_dirs: &[PathBuf]) -> Option<PathBuf> {
    for dir in lib_dirs {
        for candidate in [
            dir.join(format!("lib{name}.tbd")),
            dir.join(format!("lib{name}.dylib")),
            dir.join(format!("lib{name}.a")),
            dir.join(name),
        ] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub(crate) fn resolve_framework_path(
    name: &str,
    framework_dirs: &[PathBuf],
) -> Option<PathBuf> {
    for dir in framework_dirs {
        let fw_root = dir.join(format!("{name}.framework"));
        for candidate in
            [fw_root.join(format!("{name}.tbd")), fw_root.join(name)]
        {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

pub(crate) fn entry_symbol_candidates(entry: &str) -> Vec<Vec<u8>> {
    if let Some(stripped) = entry.strip_prefix('_') {
        vec![entry.as_bytes().to_vec(), stripped.as_bytes().to_vec()]
    } else {
        vec![format!("_{entry}").into_bytes(), entry.as_bytes().to_vec()]
    }
}

/// Strips Darwin 9+ ABI-compatible symbol variant suffixes (`$UNIX2003`,
/// `$NOCANCEL`, `$1050`, `$DARWIN_EXTSN`) when resolving against Mac OS X 10.4
/// dynamic libraries.
#[must_use]
pub fn strip_darwin_compat_suffixes(raw: &[u8]) -> Vec<u8> {
    let Ok(mut s) = std::str::from_utf8(raw).map(str::to_owned) else {
        return raw.to_vec();
    };
    loop {
        let mut changed = false;
        for suffix in ["$UNIX2003", "$NOCANCEL", "$1050", "$DARWIN_EXTSN"] {
            if let Some(prefix) = s.strip_suffix(suffix) {
                s = prefix.to_owned();
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    s.into_bytes()
}

pub(crate) fn normalize_output_segname<'a>(segname: &'a str, sectname: &str) -> &'a str {
    if segname == "__TEXT" {
        return "__TEXT";
    }
    if segname == "__DATA_CONST"
        || segname == "__AUTH_CONST"
        || segname == "__DATA"
    {
        return "__DATA";
    }
    if segname.is_empty() {
        if sectname.starts_with("__text")
            || sectname == "__cstring"
            || sectname.starts_with("__literal")
            || sectname == "__eh_frame"
            || sectname == "__gcc_except_tab"
        {
            return "__TEXT";
        }
        return "__DATA";
    }
    segname
}

pub(crate) fn normalize_output_sectname<'a>(out_seg: &str, sectname: &'a str) -> &'a str {
    match (out_seg, sectname) {
        ("__TEXT", "__textcoal_nt" | "__StaticInit") => "__text",
        ("__TEXT", "__const_coal") => "__const",
        ("__DATA", "__const_coal" | "__datacoal_nt") => {
            if sectname == "__const_coal" {
                "__const"
            } else {
                "__data"
            }
        }
        _ => sectname,
    }
}

pub(crate) fn clean_output_section_flags(
    in_flags: macho::SectionFlags,
) -> macho::SectionFlags {
    let typ = if in_flags.typ() == macho::S_COALESCED {
        macho::S_REGULAR
    } else {
        in_flags.typ()
    };
    let keep_attrs = in_flags
        & (macho::S_ATTR_PURE_INSTRUCTIONS | macho::S_ATTR_SOME_INSTRUCTIONS);
    typ | keep_attrs
}

pub(crate) fn ensure_output_section(
    sections: &mut Vec<OutputSection>,
    key_map: &mut HashMap<OutputSectionKey, usize>,
    segname: &str,
    sectname: &str,
    flags: macho::SectionFlags,
    align_pow2: u32,
) -> usize {
    let key = OutputSectionKey {
        segname: segname.to_owned(),
        sectname: sectname.to_owned(),
    };
    if let Some(&idx) = key_map.get(&key) {
        return idx;
    }
    let idx = sections.len();
    sections.push(OutputSection {
        segname: segname.to_owned(),
        sectname: sectname.to_owned(),
        flags,
        align_pow2,
        reserved1: 0,
        reserved2: 0,
        va: 0,
        size: 0,
        file_offset: 0,
        data: Vec::new(),
        chunks: Vec::new(),
    });
    key_map.insert(key, idx);
    idx
}

pub(crate) fn append_regular_chunk(
    out_sect: &mut OutputSection,
    obj_idx: usize,
    sect_idx: usize,
    in_sect: &ParsedSection,
) -> Result<()> {
    out_sect.align_pow2 = out_sect.align_pow2.max(in_sect.align_pow2);
    out_sect.flags |= in_sect.flags
        & (macho::S_ATTR_PURE_INSTRUCTIONS | macho::S_ATTR_SOME_INSTRUCTIONS);
    let align_bytes = pow2_u32(in_sect.align_pow2)?;
    let cur_len =
        u32::try_from(out_sect.data.len()).context("section data overflow")?;
    let aligned_off = align_up_u32(cur_len, align_bytes)?;
    let pad_len = usize::try_from(aligned_off.saturating_sub(cur_len))
        .context("pad usize")?;
    let fill_byte = if out_sect.flags.contains(macho::S_ATTR_PURE_INSTRUCTIONS)
    {
        0x90u8 // IA-32 NOP padding between aligned code subsections
    } else {
        0u8
    };
    out_sect
        .data
        .resize(out_sect.data.len().saturating_add(pad_len), fill_byte);
    out_sect.data.extend_from_slice(&in_sect.data);
    out_sect.size =
        u32::try_from(out_sect.data.len()).context("section size overflow")?;
    out_sect.chunks.push(PlacedChunk {
        obj_idx,
        sect_idx,
        offset_in_out_sect: aligned_off,
        trimmed_size: in_sect.size,
    });
    Ok(())
}

pub(crate) fn encode_section32(sect: &OutputSection) -> macho::Section32<LittleEndian> {
    macho::Section32 {
        sectname: pad_name_16(&sect.sectname),
        segname: pad_name_16(&sect.segname),
        addr: U32::new(LittleEndian, sect.va),
        size: U32::new(LittleEndian, sect.size),
        offset: U32::new(LittleEndian, sect.file_offset),
        align: U32::new(LittleEndian, sect.align_pow2),
        reloff: U32::new(LittleEndian, 0),
        nreloc: U32::new(LittleEndian, 0),
        flags: U32::new(LittleEndian, sect.flags),
        reserved1: U32::new(LittleEndian, sect.reserved1),
        reserved2: U32::new(LittleEndian, sect.reserved2),
    }
}

pub(crate) fn encode_dylinker_command(path: &str) -> Result<Vec<u8>> {
    let hdr_size: usize = size_of::<macho::DylinkerCommand<LittleEndian>>();
    let raw_len = hdr_size
        .checked_add(path.len())
        .and_then(|n| n.checked_add(1))
        .context("dylinker command size overflow")?;
    let cmdsize = align_up_usize(raw_len, 4)?;
    let cmd = macho::DylinkerCommand {
        cmd: U32::new(LittleEndian, macho::LC_LOAD_DYLINKER),
        cmdsize: U32::new(
            LittleEndian,
            u32::try_from(cmdsize).context("dylinker cmdsize")?,
        ),
        name: macho::LcStr {
            offset: U32::new(
                LittleEndian,
                u32::try_from(hdr_size).context("hdr_size")?,
            ),
        },
    };
    let mut buf = vec![0u8; cmdsize];
    let mut pos = 0;
    write_slice_at(&mut buf, &mut pos, bytes_of(&cmd))?;
    write_slice_at(&mut buf, &mut pos, path.as_bytes())?;
    Ok(buf)
}

pub(crate) fn encode_id_dylib_command(install_name: &str) -> Result<Vec<u8>> {
    let hdr_size: usize = size_of::<macho::DylibCommand<LittleEndian>>();
    let raw_len = hdr_size
        .checked_add(install_name.len())
        .and_then(|n| n.checked_add(1))
        .context("id dylib command size overflow")?;
    let cmdsize = align_up_usize(raw_len, 4)?;
    let ver_1 = pack_macho_version(1, 0, 0);
    let cmd = macho::DylibCommand {
        cmd: U32::new(LittleEndian, macho::LC_ID_DYLIB),
        cmdsize: U32::new(
            LittleEndian,
            u32::try_from(cmdsize).context("id dylib cmdsize")?,
        ),
        dylib: macho::Dylib {
            name: macho::LcStr {
                offset: U32::new(
                    LittleEndian,
                    u32::try_from(hdr_size).context("hdr_size")?,
                ),
            },
            timestamp: U32::new(LittleEndian, 1),
            current_version: U32::new(LittleEndian, macho::Version(ver_1)),
            compatibility_version: U32::new(
                LittleEndian,
                macho::Version(ver_1),
            ),
        },
    };
    let mut buf = vec![0u8; cmdsize];
    let mut pos = 0;
    write_slice_at(&mut buf, &mut pos, bytes_of(&cmd))?;
    write_slice_at(&mut buf, &mut pos, install_name.as_bytes())?;
    Ok(buf)
}

pub(crate) fn encode_dylib_command(stub: &DylibStub) -> Result<Vec<u8>> {
    let hdr_size: usize = size_of::<macho::DylibCommand<LittleEndian>>();
    let raw_len = hdr_size
        .checked_add(stub.install_name.len())
        .and_then(|n| n.checked_add(1))
        .context("dylib command size overflow")?;
    let cmdsize = align_up_usize(raw_len, 4)?;
    let lc_type = if stub.weak {
        macho::LC_LOAD_WEAK_DYLIB
    } else {
        macho::LC_LOAD_DYLIB
    };
    let cmd = macho::DylibCommand {
        cmd: U32::new(LittleEndian, lc_type),
        cmdsize: U32::new(
            LittleEndian,
            u32::try_from(cmdsize).context("dylib cmdsize")?,
        ),
        dylib: macho::Dylib {
            name: macho::LcStr {
                offset: U32::new(
                    LittleEndian,
                    u32::try_from(hdr_size).context("hdr_size")?,
                ),
            },
            timestamp: U32::new(LittleEndian, 2),
            current_version: U32::new(
                LittleEndian,
                macho::Version(stub.current_version),
            ),
            compatibility_version: U32::new(
                LittleEndian,
                macho::Version(stub.compatibility_version),
            ),
        },
    };
    let mut buf = vec![0u8; cmdsize];
    let mut pos = 0;
    write_slice_at(&mut buf, &mut pos, bytes_of(&cmd))?;
    write_slice_at(&mut buf, &mut pos, stub.install_name.as_bytes())?;
    Ok(buf)
}

pub(crate) fn pad_name_16(name: &str) -> [u8; 16] {
    let mut out = [0u8; 16];
    let src = name.as_bytes();
    let copy_len = src.len().min(16);
    if let (Some(dst_s), Some(src_s)) =
        (out.get_mut(..copy_len), src.get(..copy_len))
    {
        dst_s.copy_from_slice(src_s);
    }
    out
}

pub(crate) fn trim_nul(bytes: &[u8]) -> &[u8] {
    if let Some(pos) = bytes.iter().position(|&b| b == 0) {
        bytes.get(..pos).unwrap_or(bytes)
    } else {
        bytes
    }
}

pub(crate) fn natural_align_pow2(size: u32) -> u32 {
    if size >= 16 {
        4
    } else if size >= 8 {
        3
    } else if size >= 4 {
        2
    } else if size >= 2 {
        1
    } else {
        0
    }
}

pub(crate) fn pow2_u32(exp: u32) -> Result<u32> {
    ensure!(exp < 31, "excessive section alignment 2^{exp}");
    Ok(1u32 << exp)
}

pub(crate) fn align_up_u32(val: u32, align: u32) -> Result<u32> {
    if align <= 1 {
        return Ok(val);
    }
    let mask = align.saturating_sub(1);
    val.checked_add(mask)
        .map(|v| v & !mask)
        .context("u32 alignment overflow")
}

pub(crate) fn align_up_usize(val: usize, align: usize) -> Result<usize> {
    if align <= 1 {
        return Ok(val);
    }
    let mask = align.saturating_sub(1);
    val.checked_add(mask)
        .map(|v| v & !mask)
        .context("usize alignment overflow")
}

pub(crate) fn read_u32_le(buf: &[u8], offset: usize) -> Result<u32> {
    let s = buf
        .get(offset..offset.saturating_add(4))
        .context("out-of-bounds u32 read")?;
    let arr = <[u8; 4]>::try_from(s).context("short u32 slice")?;
    Ok(u32::from_le_bytes(arr))
}

pub(crate) fn write_u32_le(buf: &mut [u8], offset: usize, val: u32) -> Result<()> {
    let dst = buf
        .get_mut(offset..offset.saturating_add(4))
        .context("out-of-bounds u32 write")?;
    dst.copy_from_slice(&val.to_le_bytes());
    Ok(())
}

pub(crate) fn write_slice_at(
    buf: &mut [u8],
    cursor: &mut usize,
    src: &[u8],
) -> Result<()> {
    let end = cursor
        .checked_add(src.len())
        .context("output buffer cursor overflow")?;
    let dst = buf
        .get_mut(*cursor..end)
        .context("output buffer write out of bounds")?;
    dst.copy_from_slice(src);
    *cursor = end;
    Ok(())
}
