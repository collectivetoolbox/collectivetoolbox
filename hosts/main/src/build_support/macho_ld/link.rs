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

//! Core 32-bit IA-32 classic Mach-O (`MH_EXECUTE`) static linker.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use object::endian::{BigEndian, LittleEndian, U16, U32};
use object::macho;
use object::pod::bytes_of;
use object::read::archive::ArchiveFile;
use object::read::macho::{MachHeader, MachOFile32, Nlist};

use super::cli::{LinkInput, LinkerConfig};
use super::eh_frame::{
    ObjectSectionSpan, relocate_object_eh_frame, trim_eh_frame_terminator,
};
use super::tbd::{DylibStub, pack_macho_version};

mod emit_executable;
mod object_loader;
pub use object_loader::strip_darwin_compat_suffixes;

const PAGE_SIZE: u32 = 0x1000;
const TEXT_BASE_VA: u32 = 0x1000;
const STUB_ENTRY_SIZE: u32 = 6;
const PTR_ENTRY_SIZE: u32 = 4;

const X86_THREAD_STATE32_FLAVOR: u32 = 1;
const TIGER_DTK_THREAD_STATE_FLAVOR: u32 = 0xffff_ffff;
const X86_THREAD_STATE32_COUNT: u32 = 16;
const USER_CODE_SELECTOR: u32 = 0x17;
const USER_DATA_SELECTOR: u32 = 0x1f;

#[derive(Debug, Clone)]
struct ParsedSection {
    segname: String,
    sectname: String,
    orig_addr: u32,
    size: u32,
    align_pow2: u32,
    flags: macho::SectionFlags,
    reserved1: u32,
    data: Vec<u8>,
    relocs: Vec<macho::Relocation<LittleEndian>>,
}

impl ParsedSection {
    fn section_type(&self) -> macho::SectionType {
        self.flags.typ()
    }

    fn is_debug(&self) -> bool {
        self.flags.contains(macho::S_ATTR_DEBUG) || self.segname == "__DWARF"
    }

    fn is_pointer_section(&self) -> bool {
        let typ = self.section_type();
        typ == macho::S_NON_LAZY_SYMBOL_POINTERS
            || typ == macho::S_LAZY_SYMBOL_POINTERS
    }

    fn is_zerofill(&self) -> bool {
        let typ = self.section_type();
        typ == macho::S_ZEROFILL || typ == macho::S_GB_ZEROFILL
    }
}

#[derive(Debug, Clone)]
struct ParsedSymbol {
    name: Vec<u8>,
    n_type: macho::SymbolFlags,
    n_sect: u8,
    n_desc: macho::SymbolDesc,
    n_value: u32,
}

#[derive(Debug, Clone)]
struct ParsedObject {
    label: String,
    sections: Vec<ParsedSection>,
    symbols: Vec<ParsedSymbol>,
    indirect_symbols: Vec<u32>,
}

#[derive(Debug, Clone)]
struct ArchiveMemberCandidate {
    object: ParsedObject,
    defined_symbols: Vec<Vec<u8>>,
    loaded: bool,
}

#[derive(Debug, Clone, Copy)]
enum GlobalDef {
    Section {
        obj_idx: usize,
        sect_idx: usize,
        offset_in_sect: u32,
        weak: bool,
        pext: bool,
    },
    Absolute {
        value: u32,
        weak: bool,
        pext: bool,
    },
    Common {
        size: u32,
        align_pow2: u32,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct OutputSectionKey {
    segname: String,
    sectname: String,
}

#[derive(Debug, Clone)]
struct PlacedChunk {
    obj_idx: usize,
    sect_idx: usize,
    offset_in_out_sect: u32,
    trimmed_size: u32,
}

#[derive(Debug, Clone)]
struct OutputSection {
    segname: String,
    sectname: String,
    flags: macho::SectionFlags,
    align_pow2: u32,
    reserved1: u32,
    reserved2: u32,
    va: u32,
    size: u32,
    file_offset: u32,
    data: Vec<u8>,
    chunks: Vec<PlacedChunk>,
}

#[derive(Debug, Clone)]
struct ExternalImport {
    canonical_name: Vec<u8>,
    dylib_ordinal: u8,
    weak_ref: bool,
    output_sym_idx: u32,
}

#[derive(Debug, Clone)]
enum NlPointerSource {
    LocalVa(u32),
    AbsValue(u32),
    External(Vec<u8>),
}

/// Executes the Mach-O link operation specified by `config` and writes the
/// linked executable to `config.output`.
///
/// # Errors
/// Returns an error if any input cannot be parsed, duplicate strong symbols
/// exist, undefined symbols remain unresolved, or relocations overflow.
pub fn run_linker(config: &LinkerConfig) -> Result<()> {
    let mut lib_dirs = config.lib_dirs.clone();
    let mut framework_dirs = config.framework_dirs.clone();
    if !config.no_standard_dirs {
        if let Some(sysroot) = &config.sysroot {
            let sys_lib = sysroot.join("usr/lib");
            if sys_lib.is_dir() && !lib_dirs.contains(&sys_lib) {
                lib_dirs.push(sys_lib);
            }
            let sys_fw = sysroot.join("System/Library/Frameworks");
            if sys_fw.is_dir() && !framework_dirs.contains(&sys_fw) {
                framework_dirs.push(sys_fw);
            }
        }
    }

    let mut active_objects: Vec<ParsedObject> = Vec::new();
    let mut archive_members: Vec<ArchiveMemberCandidate> = Vec::new();
    let mut dylib_stubs: Vec<DylibStub> = Vec::new();
    let mut seen_dylib_names: HashSet<String> = HashSet::new();

    for input in &config.inputs {
        match input {
            LinkInput::Path(path) => {
                load_path_input(
                    path,
                    false,
                    &mut active_objects,
                    &mut archive_members,
                    &mut dylib_stubs,
                    &mut seen_dylib_names,
                )?;
            }
            LinkInput::Library { name, weak } => {
                let resolved = resolve_library_path(name, &lib_dirs)
                    .with_context(|| {
                        format!("library not found for -l{name}")
                    })?;
                load_path_input(
                    &resolved,
                    *weak,
                    &mut active_objects,
                    &mut archive_members,
                    &mut dylib_stubs,
                    &mut seen_dylib_names,
                )?;
            }
            LinkInput::Framework { name, weak } => {
                let resolved = resolve_framework_path(name, &framework_dirs)
                    .with_context(|| {
                        format!("framework not found for -framework {name}")
                    })?;
                load_path_input(
                    &resolved,
                    *weak,
                    &mut active_objects,
                    &mut archive_members,
                    &mut dylib_stubs,
                    &mut seen_dylib_names,
                )?;
            }
        }
    }

    ensure!(
        !active_objects.is_empty() || !archive_members.is_empty(),
        "ctb-macho-ld: no input object or archive files supplied"
    );

    let mut defined_globals: HashMap<Vec<u8>, GlobalDef> = HashMap::new();
    let mut undefined_globals: BTreeMap<Vec<u8>, bool> = BTreeMap::new();
    let text_base_va = if config.dylib { 0 } else { TEXT_BASE_VA };

    // Synthesize standard Mach-O header handles at `__TEXT` base.
    let primary_hdr_sym: &[u8] = if config.dylib {
        b"__mh_dylib_header"
    } else {
        b"__mh_execute_header"
    };
    defined_globals.insert(
        primary_hdr_sym.to_vec(),
        GlobalDef::Absolute {
            value: text_base_va,
            weak: false,
            pext: false,
        },
    );
    for synth in [
        &b"___mh_execute_header"[..],
        &b"___mh_dylib_header"[..],
        &b"___dso_handle"[..],
        &b"__dso_handle"[..],
    ] {
        defined_globals.insert(
            synth.to_vec(),
            GlobalDef::Absolute {
                value: text_base_va,
                weak: true,
                pext: true,
            },
        );
    }

    // Seed initial required symbols.
    let entry_candidates = entry_symbol_candidates(&config.entry_symbol);
    if !config.dylib {
        for cand in &entry_candidates {
            undefined_globals.insert(cand.clone(), true);
        }
        undefined_globals.insert(b"_main".to_vec(), false);
    }
    for sym in &config.forced_symbols {
        let bytes = sym.as_bytes().to_vec();
        if !defined_globals.contains_key(&bytes) {
            undefined_globals.insert(bytes, false);
        }
    }

    for obj_idx in 0..active_objects.len() {
        register_object_symbols(
            obj_idx,
            &active_objects,
            &mut defined_globals,
            &mut undefined_globals,
        )?;
    }

    // Iteratively pull archive members that satisfy currently undefined symbols.
    loop {
        let mut added_any = false;
        for cand in &mut archive_members {
            if cand.loaded {
                continue;
            }
            let needed = cand
                .defined_symbols
                .iter()
                .any(|sym| undefined_globals.contains_key(sym));
            if needed {
                cand.loaded = true;
                let new_obj_idx = active_objects.len();
                active_objects.push(cand.object.clone());
                register_object_symbols(
                    new_obj_idx,
                    &active_objects,
                    &mut defined_globals,
                    &mut undefined_globals,
                )?;
                added_any = true;
            }
        }
        if !added_any {
            break;
        }
    }

    // Clean up optional entry alias (`start` vs `_start`) once at least one exists.
    let resolved_entry_sym = if config.dylib {
        Vec::new()
    } else {
        let found = entry_candidates
            .iter()
            .find(|cand| defined_globals.contains_key(*cand))
            .cloned()
            .with_context(|| {
                format!(
                    "entry point '{}' (or '_{}') is not defined in linked objects",
                    config.entry_symbol, config.entry_symbol
                )
            })?;
        for cand in &entry_candidates {
            undefined_globals.remove(cand);
        }
        found
    };

    // Resolve remaining undefined globals against dylib stubs (applying Darwin 8
    // suffix normalization for ABI-compatible $UNIX2003 / $NOCANCEL / $1050 names).
    let mut raw_to_canonical_ext: HashMap<Vec<u8>, Vec<u8>> = HashMap::new();
    let mut used_dylib_indices: Vec<usize> = Vec::new();
    let mut dylib_idx_to_ordinal: HashMap<usize, u8> = HashMap::new();
    let mut ext_imports_map: BTreeMap<Vec<u8>, ExternalImport> =
        BTreeMap::new();

    for (raw_undef, is_weak_ref) in &undefined_globals {
        let raw_str = String::from_utf8_lossy(raw_undef);
        ensure!(
            !raw_str.contains("$INODE64"),
            "ctb-macho-ld: unhandled 64-bit inode symbol '{raw_str}' is not provided by static compatibility shim"
        );
        let canonical = strip_darwin_compat_suffixes(raw_undef);
        let matched_dylib = dylib_stubs.iter().position(|stub| {
            stub.symbols.contains(&canonical)
                || stub.symbols.contains(raw_undef)
        });

        let ordinal = if let Some(d_idx) = matched_dylib {
            if let Some(&existing_ord) = dylib_idx_to_ordinal.get(&d_idx) {
                existing_ord
            } else {
                used_dylib_indices.push(d_idx);
                let ord = u8::try_from(used_dylib_indices.len())
                    .context("exceeded maximum Mach-O dylib ordinal (253)")?;
                ensure!(
                    ord <= macho::MAX_LIBRARY_ORDINAL,
                    "exceeded MAX_LIBRARY_ORDINAL"
                );
                dylib_idx_to_ordinal.insert(d_idx, ord);
                ord
            }
        } else if *is_weak_ref {
            macho::DYNAMIC_LOOKUP_ORDINAL.0
        } else {
            bail!(
                "ctb-macho-ld: undefined symbol '{}' (canonical '{}')",
                raw_str,
                String::from_utf8_lossy(&canonical)
            );
        };

        raw_to_canonical_ext.insert(raw_undef.clone(), canonical.clone());
        if let Some(existing) = ext_imports_map.get_mut(&canonical) {
            if !*is_weak_ref {
                existing.weak_ref = false;
            }
        } else {
            ext_imports_map.insert(
                canonical.clone(),
                ExternalImport {
                    canonical_name: canonical,
                    dylib_ordinal: ordinal,
                    weak_ref: *is_weak_ref,
                    output_sym_idx: 0,
                },
            );
        }
    }

    let exe_bytes = build_executable(
        config,
        &active_objects,
        &defined_globals,
        &resolved_entry_sym,
        &dylib_stubs,
        &used_dylib_indices,
        &raw_to_canonical_ext,
        &mut ext_imports_map,
    )?;

    if let Some(parent) = config.output.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).with_context(|| {
                format!("failed to create output dir '{}'", parent.display())
            })?;
        }
    }
    fs::write(&config.output, &exe_bytes).with_context(|| {
        format!("failed to write executable '{}'", config.output.display())
    })?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&config.output)
            .context("failed to stat output executable")?
            .permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&config.output, perms)
            .context("failed to chmod +x output executable")?;
    }

    Ok(())
}

use emit_executable::build_executable;
use object_loader::*;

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
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::arithmetic_side_effects,
    reason = "Unit tests validate known static inputs"
)]
mod tests {
    use super::*;
    use object::read::{Object, ObjectSymbol};

    #[test]
    fn test_link_minimal_i386_executable() {
        let tmp_dir = std::env::temp_dir()
            .join(format!("ctb_macho_ld_test_{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp_dir);
        fs::create_dir_all(&tmp_dir).expect("create temp dir");
        let tbd_path = tmp_dir.join("libSystem.B.tbd");
        fs::write(
            &tbd_path,
            "--- !tapi-tbd\ntbd-version: 4\ntargets: [ i386-macos ]\ninstall-name: '/usr/lib/libSystem.B.dylib'\ncurrent-version: 88.1.3\nexports:\n  - targets: [ i386-macos ]\n    symbols: [ _exit, _puts ]\n...\n",
        )
        .expect("write tbd");

        // Hand-assemble a minimal valid 32-bit i386 MH_OBJECT defining `start`
        // (`pushl $msg; call _puts; pushl $0; call _exit`).
        let mut obj = Vec::new();
        let sect_size: usize =
            core::mem::size_of::<macho::Section32<LittleEndian>>();
        let seg_cmd_size = u32::try_from(
            core::mem::size_of::<macho::SegmentCommand32<LittleEndian>>()
                + sect_size * 2,
        )
        .expect("seg cmd size");
        let sym_cmd_size = u32::try_from(core::mem::size_of::<
            macho::SymtabCommand<LittleEndian>,
        >())
        .expect("sym cmd size");
        let sizeofcmds = seg_cmd_size + sym_cmd_size;

        let code_bytes: [u8; 20] = [
            0x68, 0x14, 0x00, 0x00,
            0x00, // pushl $0x14 (cstring @ orig_addr 0x14)
            0xe8, 0xf2, 0xff, 0xff,
            0xff, // call _puts (0 - (5 + 5) = -10 = 0xfffffff6; wait: site=6, orig_next_pc=10 => -10 = 0xf6)
            0x6a, 0x00, // pushl $0
            0xe8, 0xe8, 0xff, 0xff,
            0xff, // call _exit (site=13, orig_next_pc=17 => -17 = 0xef)
            0xf4, 0x90, 0x90,
        ];
        let mut fixed_code = code_bytes;
        fixed_code[6..10].copy_from_slice(&(-10i32).to_le_bytes());
        fixed_code[13..17].copy_from_slice(&(-17i32).to_le_bytes());
        let cstr_bytes = b"hi\0\0";

        let hdr_size = u32::try_from(core::mem::size_of::<
            macho::MachHeader32<LittleEndian>,
        >())
        .expect("hdr size");
        let text_off = hdr_size + sizeofcmds;
        let cstr_off = text_off + 20;
        let reloc_off = cstr_off + 4;
        let sym_off = reloc_off + 24;
        let str_off = sym_off + 48;
        let strtab = b"\0start\0_puts\0_exit\0_main\0\0\0\0";

        let hdr = macho::MachHeader32 {
            magic: U32::new(BigEndian, macho::MH_CIGAM),
            cputype: U32::new(LittleEndian, macho::CPU_TYPE_X86),
            cpusubtype: U32::new(
                LittleEndian,
                macho::CpuSubtype::from(macho::CPU_SUBTYPE_I386_ALL),
            ),
            filetype: U32::new(LittleEndian, macho::MH_OBJECT),
            ncmds: U32::new(LittleEndian, 2),
            sizeofcmds: U32::new(LittleEndian, sizeofcmds),
            flags: U32::new(LittleEndian, macho::FileFlags(0)),
        };
        obj.extend_from_slice(bytes_of(&hdr));

        let seg = macho::SegmentCommand32 {
            cmd: U32::new(LittleEndian, macho::LC_SEGMENT),
            cmdsize: U32::new(LittleEndian, seg_cmd_size),
            segname: [0; 16],
            vmaddr: U32::new(LittleEndian, 0),
            vmsize: U32::new(LittleEndian, 24),
            fileoff: U32::new(LittleEndian, text_off),
            filesize: U32::new(LittleEndian, 24),
            maxprot: U32::new(
                LittleEndian,
                macho::VM_PROT_READ
                    | macho::VM_PROT_WRITE
                    | macho::VM_PROT_EXECUTE,
            ),
            initprot: U32::new(
                LittleEndian,
                macho::VM_PROT_READ
                    | macho::VM_PROT_WRITE
                    | macho::VM_PROT_EXECUTE,
            ),
            nsects: U32::new(LittleEndian, 2),
            flags: U32::new(LittleEndian, macho::SegmentFlags(0)),
        };
        obj.extend_from_slice(bytes_of(&seg));

        let s_text = macho::Section32 {
            sectname: pad_name_16("__text"),
            segname: pad_name_16("__TEXT"),
            addr: U32::new(LittleEndian, 0),
            size: U32::new(LittleEndian, 20),
            offset: U32::new(LittleEndian, text_off),
            align: U32::new(LittleEndian, 2),
            reloff: U32::new(LittleEndian, reloc_off),
            nreloc: U32::new(LittleEndian, 3),
            flags: U32::new(
                LittleEndian,
                macho::S_REGULAR
                    | macho::S_ATTR_PURE_INSTRUCTIONS
                    | macho::S_ATTR_SOME_INSTRUCTIONS,
            ),
            reserved1: U32::new(LittleEndian, 0),
            reserved2: U32::new(LittleEndian, 0),
        };
        obj.extend_from_slice(bytes_of(&s_text));

        let s_cstr = macho::Section32 {
            sectname: pad_name_16("__cstring"),
            segname: pad_name_16("__TEXT"),
            addr: U32::new(LittleEndian, 20),
            size: U32::new(LittleEndian, 4),
            offset: U32::new(LittleEndian, cstr_off),
            align: U32::new(LittleEndian, 0),
            reloff: U32::new(LittleEndian, 0),
            nreloc: U32::new(LittleEndian, 0),
            flags: U32::new(
                LittleEndian,
                macho::SectionFlags::from(macho::S_CSTRING_LITERALS),
            ),
            reserved1: U32::new(LittleEndian, 0),
            reserved2: U32::new(LittleEndian, 0),
        };
        obj.extend_from_slice(bytes_of(&s_cstr));

        let symcmd = macho::SymtabCommand {
            cmd: U32::new(LittleEndian, macho::LC_SYMTAB),
            cmdsize: U32::new(LittleEndian, sym_cmd_size),
            symoff: U32::new(LittleEndian, sym_off),
            nsyms: U32::new(LittleEndian, 4),
            stroff: U32::new(LittleEndian, str_off),
            strsize: U32::new(
                LittleEndian,
                u32::try_from(strtab.len()).expect("len"),
            ),
        };
        obj.extend_from_slice(bytes_of(&symcmd));
        obj.extend_from_slice(&fixed_code);
        obj.extend_from_slice(cstr_bytes);

        let r0 = macho::RelocationInfo {
            r_address: 1,
            r_symbolnum: 2, // section 2 (__cstring), local
            r_pcrel: false,
            r_length: 2,
            r_extern: false,
            r_type: macho::GENERIC_RELOC_VANILLA,
        }
        .relocation(LittleEndian);
        let r1 = macho::RelocationInfo {
            r_address: 6,
            r_symbolnum: 1, // symbol 1 (_puts), extern pcrel
            r_pcrel: true,
            r_length: 2,
            r_extern: true,
            r_type: macho::GENERIC_RELOC_VANILLA,
        }
        .relocation(LittleEndian);
        let r2 = macho::RelocationInfo {
            r_address: 13,
            r_symbolnum: 2, // symbol 2 (_exit), extern pcrel
            r_pcrel: true,
            r_length: 2,
            r_extern: true,
            r_type: macho::GENERIC_RELOC_VANILLA,
        }
        .relocation(LittleEndian);
        obj.extend_from_slice(bytes_of(&r0));
        obj.extend_from_slice(bytes_of(&r1));
        obj.extend_from_slice(bytes_of(&r2));

        let n0 = macho::Nlist32 {
            n_strx: U32::new(LittleEndian, 1),
            n_type: macho::N_SECT | macho::N_EXT,
            n_sect: 1,
            n_desc: U16::new(LittleEndian, macho::SymbolDesc(0)),
            n_value: U32::new(LittleEndian, 0),
        };
        let n1 = macho::Nlist32 {
            n_strx: U32::new(LittleEndian, 7),
            n_type: macho::N_UNDF | macho::N_EXT,
            n_sect: 0,
            n_desc: U16::new(LittleEndian, macho::SymbolDesc(0)),
            n_value: U32::new(LittleEndian, 0),
        };
        let n2 = macho::Nlist32 {
            n_strx: U32::new(LittleEndian, 13),
            n_type: macho::N_UNDF | macho::N_EXT,
            n_sect: 0,
            n_desc: U16::new(LittleEndian, macho::SymbolDesc(0)),
            n_value: U32::new(LittleEndian, 0),
        };
        let n3 = macho::Nlist32 {
            n_strx: U32::new(LittleEndian, 19),
            n_type: macho::N_SECT | macho::N_EXT,
            n_sect: 1,
            n_desc: U16::new(LittleEndian, macho::SymbolDesc(0)),
            n_value: U32::new(LittleEndian, 0),
        };
        obj.extend_from_slice(bytes_of(&n0));
        obj.extend_from_slice(bytes_of(&n1));
        obj.extend_from_slice(bytes_of(&n2));
        obj.extend_from_slice(bytes_of(&n3));
        obj.extend_from_slice(strtab);

        let obj_path = tmp_dir.join("start.o");
        fs::write(&obj_path, &obj).expect("write obj");
        let exe_path = tmp_dir.join("out_exe");

        let cfg = LinkerConfig::parse_args(&[
            "-arch".to_owned(),
            "i386".to_owned(),
            format!("-L{}", tmp_dir.display()),
            obj_path.display().to_string(),
            "-lSystem.B".to_owned(),
            "-o".to_owned(),
            exe_path.display().to_string(),
        ])
        .expect("parse_args");

        run_linker(&cfg).expect("run_linker");

        let exe_bytes = fs::read(&exe_path).expect("read exe");
        let parsed = MachOFile32::<LittleEndian>::parse(exe_bytes.as_slice())
            .expect("parse MachO32");
        assert_eq!(parsed.kind(), object::ObjectKind::Executable);
        assert!(parsed.section_by_name("__symbol_stub").is_some());
        assert!(parsed.section_by_name("__nl_symbol_ptr").is_some());
        assert!(
            parsed
                .symbols()
                .any(|sym| sym.name() == Ok("__mh_execute_header")
                    && sym.is_global()),
            "__mh_execute_header must be exported in extdef_syms for _NSGetMachExecuteHeader"
        );
        let _ = fs::remove_dir_all(&tmp_dir);
    }
}
