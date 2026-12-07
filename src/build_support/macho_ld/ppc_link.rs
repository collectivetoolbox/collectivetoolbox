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

//! 32-bit big-endian PowerPC ELF-to-Mach-O (`MH_EXECUTE`) linker driver.
//!
//! Pipeline:
//! 1. Resolves `-L`, `-F`, and `-syslibroot` `.tbd` stubs and ELF `.o`/`.a`/`.rlib`
//!    inputs.
//! 2. Runs a fast `ld.lld -m elf32ppc --gc-sections` discovery pass to determine
//!    the exact set of live undefined external Darwin symbols after archive
//!    member selection and dead-section elimination.
//! 3. Verifies every live external symbol against the fail-closed signature
//!    registry in [`super::ppc_abi`], generating SVR4-to-PowerOpen call thunks
//!    for functions (backed by `S_NON_LAZY_SYMBOL_POINTERS`) and a stub `.so`
//!    for external data globals.
//! 4. Runs `ld.lld -m elf32ppc --gc-sections --eh-frame-hdr --no-pie` with an
//!    exact virtual-address linker script (automatically inserting branch
//!    islands when `__TEXT` exceeds PowerPC's ±32 MiB `bl` range).
//! 5. Emits a big-endian 32-bit `MH_EXECUTE` (`CPU_TYPE_POWERPC`) binary for
//!    Mac OS X 10.4 Tiger and 10.5 Leopard.

#[allow(
    unused_imports,
    clippy::wildcard_imports,
    reason = "Standard workspace module prelude"
)]
use crate::utilities::*;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use object::endian::{BigEndian, U16, U32};
use object::pod::bytes_of;
use object::read::archive::ArchiveFile;
use object::read::elf::{ElfFile32, ElfSection32};
use object::{
    Object, ObjectSection, ObjectSymbol, RelocationTarget, elf, macho,
};

use super::cli::{LinkInput, LinkerConfig};
use super::link::strip_darwin_compat_suffixes;
use super::ppc_abi::{
    PpcSymbolSpec, emit_svr4_to_poweropen_thunk_asm,
    emit_svr4_to_poweropen_thunk_asm_ext, lookup_ppc_darwin_symbol,
};
use super::tbd::{DylibStub, pack_macho_version};

const PAGE_SIZE: u32 = 0x1000;
const TEXT_BASE_VA: u32 = 0x1000;
const DYLINKER_PATH: &[u8] = b"/usr/lib/dyld";
const PPC_THREAD_STATE_FLAVOR: u32 = 1;
const PPC_THREAD_STATE_COUNT: u32 = 40;

static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

struct TempDirGuard {
    path: PathBuf,
}

impl TempDirGuard {
    fn create() -> Result<Self> {
        let seq = TMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let pid = std::process::id();
        let dir =
            std::env::temp_dir().join(format!("ctb-ppc-macho-ld-{pid}-{seq}"));
        fs::create_dir_all(&dir).with_context(|| {
            format!("failed to create temp dir '{}'", dir.display())
        })?;
        Ok(Self { path: dir })
    }
}

impl Drop for TempDirGuard {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

#[derive(Debug, Clone)]
struct ExternalPpcImport {
    canonical_name: Vec<u8>,
    dylib_ordinal: u8,
    weak_ref: bool,
    spec: PpcSymbolSpec,
    output_sym_idx: u32,
}

#[derive(Debug, Clone)]
struct OutSectionData {
    sectname: &'static str,
    segname: &'static str,
    addr: u32,
    size: u32,
    offset: u32,
    align_pow2: u32,
    flags: u32,
    reserved1: u32,
    reserved2: u32,
}

fn align_up_u32(val: u32, align: u32) -> Result<u32> {
    let mask = align.checked_sub(1).context("align must be non-zero")?;
    let added = val.checked_add(mask).context("u32 alignment overflow")?;
    Ok(added & !mask)
}

fn align_up_usize(val: usize, align: usize) -> Result<usize> {
    let mask = align.checked_sub(1).context("align must be non-zero")?;
    let added = val.checked_add(mask).context("usize alignment overflow")?;
    Ok(added & !mask)
}

fn pad_name_16(name: &str) -> [u8; 16] {
    let mut out = [0u8; 16];
    let bytes = name.as_bytes();
    let copy_len = bytes.len().min(16);
    if let (Some(dst), Some(src)) =
        (out.get_mut(..copy_len), bytes.get(..copy_len))
    {
        dst.copy_from_slice(src);
    }
    out
}

// Classic Mach-O `dyld` (including Rhapsody 5.3 / Darwin 1.x) binary-searches
// the undefined symbol range (`iundefsym..iundefsym+nundefsym`), so these
// entries MUST remain in strict ASCII lexicographical order by Mach-O name.
const BOOTSTRAP_PPC_SYMS: &[(&str, &[u8])] = &[
    ("__ctb_boot_NSAddressOfSymbol", b"_NSAddressOfSymbol"),
    ("__ctb_boot_NSIsSymbolNameDefined", b"_NSIsSymbolNameDefined"),
    ("__ctb_boot_NSLookupAndBindSymbol", b"_NSLookupAndBindSymbol"),
    ("__ctb_boot_abort", b"_abort"),
    ("__ctb_boot_access", b"_access"),
    ("__ctb_boot_exit", b"_exit"),
    ("__ctb_boot_write", b"_write"),
];

fn runtime_install_name_for_stub(stub: &DylibStub) -> &str {
    // Use `/System/Library/Frameworks/System.framework/Versions/B/System` on
    // PPC: it is the canonical System library on Mac OS X Server 1.0 and
    // Public Beta (where `/usr/lib/libSystem.B.dylib` did not exist yet), and
    // remains a symlink to `/usr/lib/libSystem.B.dylib` on 10.0..10.15.
    if stub.install_name == "/usr/lib/libSystem.B.dylib" {
        "/System/Library/Frameworks/System.framework/Versions/B/System"
    } else {
        stub.install_name.as_str()
    }
}

fn is_linker_provided_elf_symbol(name: &[u8]) -> bool {
    matches!(
        name,
        b"__mh_execute_header"
            | b"_mh_execute_header"
            | b"__dso_handle"
            | b"_dso_handle"
            | b"__eh_frame_start"
            | b"__eh_frame_end"
            | b"__eh_frame_hdr_start"
            | b"__eh_frame_hdr_end"
            | b"__init_array_start"
            | b"__init_array_end"
            | b"_SDA_BASE_"
            | b"_SDA2_BASE_"
            | b"_GLOBAL_OFFSET_TABLE_"
            | b"__ctb_boot_NSIsSymbolNameDefined"
            | b"__ctb_boot_NSLookupAndBindSymbol"
            | b"__ctb_boot_NSAddressOfSymbol"
            | b"__ctb_boot_access"
            | b"__ctb_boot_write"
            | b"__ctb_boot_abort"
            | b"__ctb_boot_exit"
    )
}

/// Locates the `ld.lld` binary matching the active `rustc` toolchain's LLVM
/// version (so ThinLTO bitcode produced by `rustc` is always readable), falling
/// back to `ld.lld` on `PATH`.
fn find_lld_binary() -> PathBuf {
    let rustc_bin = std::env::var_os("RUSTC")
        .map_or_else(|| PathBuf::from("rustc"), PathBuf::from);
    if let Ok(out) = Command::new(&rustc_bin)
        .args(["--print", "target-libdir"])
        .output()
        && out.status.success()
        && let Ok(libdir_str) = std::str::from_utf8(&out.stdout)
    {
        let libdir = Path::new(libdir_str.trim());
        if let Some(target_dir) = libdir.parent() {
            let gcc_lld = target_dir.join("bin/gcc-ld/ld.lld");
            if gcc_lld.is_file() {
                return gcc_lld;
            }
        }
    }
    PathBuf::from("ld.lld")
}

/// Collects all global symbol names defined in static `.a`/`.rlib` archive
/// symbol indices and `.o` ELF inputs so `\x01_`-prefixed macOS `bindgen`
/// externs (e.g. `_aws_lc_*`) can be aliased to internal ELF C definitions
/// (`aws_lc_*`) rather than misclassified as external Darwin dylib imports.
fn collect_defined_internal_elf_symbols(
    elf_inputs: &[PathBuf],
) -> Result<HashSet<Vec<u8>>> {
    let mut defined = HashSet::new();
    for path in elf_inputs {
        let data = fs::read(path).with_context(|| {
            format!("failed to read ELF input {}", path.display())
        })?;
        if let Ok(archive) = ArchiveFile::parse(data.as_slice()) {
            if let Ok(Some(syms)) = archive.symbols() {
                for sym in syms.flatten() {
                    defined.insert(sym.name().to_vec());
                }
            }
        } else if let Ok(elf_obj) =
            ElfFile32::<BigEndian>::parse(data.as_slice())
        {
            for sym in elf_obj.symbols() {
                if sym.is_definition()
                    && sym.is_global()
                    && let Ok(name) = sym.name_bytes()
                    && !name.is_empty()
                {
                    defined.insert(name.to_vec());
                }
            }
        }
    }
    Ok(defined)
}

/// Executes the 32-bit big-endian PowerPC ELF-to-Mach-O link pipeline.
///
/// # Errors
/// Returns an error if input resolution fails, any external Darwin symbol is
/// un-audited or missing from `.tbd` stubs, `ld.lld` fails, or unexpected ELF
/// relocations appear.
#[allow(
    clippy::too_many_lines,
    reason = "Sequential multi-stage ELF-to-Mach-O linker pipeline"
)]
pub fn run_ppc_linker(config: &LinkerConfig) -> Result<()> {
    ensure!(
        !config.dylib,
        "ctb-macho-ld (-arch ppc): -dynamiclib is not supported; only MH_EXECUTE is supported"
    );

    // 1. Collect search directories, ELF inputs, and `.tbd` stubs.
    let mut lib_search = config.lib_dirs.clone();
    let mut fw_search = config.framework_dirs.clone();
    if !config.no_standard_dirs
        && let Some(sr) = &config.sysroot
    {
        lib_search.push(sr.join("usr/lib"));
        lib_search.push(sr.join("usr/local/lib"));
        fw_search.push(sr.join("System/Library/Frameworks"));
        fw_search.push(sr.join("Library/Frameworks"));
    }

    let mut elf_inputs: Vec<PathBuf> = Vec::new();
    let mut dylib_stubs: Vec<DylibStub> = Vec::new();
    let mut seen_install_names: HashMap<String, usize> = HashMap::new();

    for input in &config.inputs {
        match input {
            LinkInput::Path(p) => {
                resolve_ppc_path_input(
                    p,
                    false,
                    &mut elf_inputs,
                    &mut dylib_stubs,
                    &mut seen_install_names,
                )?;
            }
            LinkInput::Library { name, weak } => {
                let resolved = find_library_ppc(name, &lib_search);
                if let Some(found) = resolved {
                    resolve_ppc_path_input(
                        &found,
                        *weak,
                        &mut elf_inputs,
                        &mut dylib_stubs,
                        &mut seen_install_names,
                    )?;
                } else if !weak {
                    bail!(
                        "ctb-macho-ld (-arch ppc): library not found for -l{name}"
                    );
                }
            }
            LinkInput::Framework { name, weak } => {
                let resolved = find_framework_ppc(name, &fw_search);
                if let Some(found) = resolved {
                    resolve_ppc_path_input(
                        &found,
                        *weak,
                        &mut elf_inputs,
                        &mut dylib_stubs,
                        &mut seen_install_names,
                    )?;
                } else if !weak {
                    bail!(
                        "ctb-macho-ld (-arch ppc): framework not found for -framework {name}"
                    );
                }
            }
        }
    }

    ensure!(
        !elf_inputs.is_empty(),
        "ctb-macho-ld (-arch ppc): no input object or archive files supplied"
    );

    let tmp_guard = TempDirGuard::create()?;
    let tmp_dir = &tmp_guard.path;

    let entry_elf_sym = config.entry_symbol.as_str();
    let lld_bin = find_lld_binary();
    let lto_cache_dir = std::env::var_os("CTB_HOST_WORKSPACE_ROOT")
        .map_or_else(
            || tmp_dir.join("lto-cache"),
            |ws| {
                PathBuf::from(ws)
                    .join("target/powerpc-apple-darwin8/thinlto-cache")
            },
        );
    fs::create_dir_all(&lto_cache_dir)
        .context("failed to create ThinLTO cache directory")?;
    let lto_cache_arg =
        format!("--thinlto-cache-dir={}", lto_cache_dir.display());
    let lto_policy_arg = "--thinlto-cache-policy=cache_size_bytes=2g";

    let defined_internal_syms =
        collect_defined_internal_elf_symbols(&elf_inputs)?;
    let use_dynamic_imports =
        defined_internal_syms.contains(b"__ctb_ppc_imports_va".as_slice());

    // 2. Pass 1: run `ld.lld --gc-sections --unresolved-symbols=ignore-all` to
    //    discover the exact live undefined external symbols, resolving any
    //    `\x01_<sym>` bindgen Mach-O-prefixed references against internal ELF C
    //    archive definitions (`<sym>`).
    let pass1_elf_path = tmp_dir.join("pass1.elf");
    let mut bindgen_aliases: BTreeMap<String, String> = BTreeMap::new();
    let mut live_undef_elf_syms: BTreeMap<Vec<u8>, bool> = BTreeMap::new();

    for _iter in 0_u8..4_u8 {
        let mut pass1_cmd = Command::new(&lld_bin);
        pass1_cmd
            .arg("-m")
            .arg("elf32ppc")
            .arg("--gc-sections")
            .arg("--unresolved-symbols=ignore-all")
            .arg("--no-pie")
            .arg("--mllvm=-relocation-model=pic")
            .arg(&lto_cache_arg)
            .arg(lto_policy_arg)
            .arg("-e")
            .arg(entry_elf_sym);
        for sym in &config.forced_symbols {
            let trimmed = sym.strip_prefix('_').unwrap_or(sym.as_str());
            pass1_cmd.arg("-u").arg(trimmed);
        }
        for (prefixed, unprefixed) in &bindgen_aliases {
            pass1_cmd.arg("-u").arg(unprefixed);
            pass1_cmd.arg(format!("--defsym={prefixed}={unprefixed}"));
        }
        for inp in &elf_inputs {
            pass1_cmd.arg(inp);
        }
        pass1_cmd.arg("-o").arg(&pass1_elf_path);

        let pass1_out = pass1_cmd
            .output()
            .context("failed to execute ld.lld for PowerPC Pass 1")?;
        if !pass1_out.status.success() {
            bail!(
                "ctb-macho-ld (-arch ppc): ld.lld Pass 1 failed:\n{}",
                String::from_utf8_lossy(&pass1_out.stderr)
            );
        }

        let pass1_bytes = fs::read(&pass1_elf_path)
            .context("failed to read Pass 1 ELF output")?;
        let pass1_elf = ElfFile32::<BigEndian>::parse(pass1_bytes.as_slice())
            .context("failed to parse Pass 1 ELF32 output")?;

        live_undef_elf_syms.clear();
        let mut added_alias = false;
        for sym in pass1_elf.symbols() {
            if !sym.is_undefined() {
                continue;
            }
            let name = sym.name_bytes()?;
            if name.is_empty() || is_linker_provided_elf_symbol(name) {
                continue;
            }
            if name.first() == Some(&b'_')
                && !defined_internal_syms.contains(name)
                && let Some(stripped) = name.get(1..)
                && !stripped.is_empty()
                && defined_internal_syms.contains(stripped)
                && let (Ok(pref_str), Ok(unpref_str)) =
                    (std::str::from_utf8(name), std::str::from_utf8(stripped))
            {
                if bindgen_aliases
                    .insert(pref_str.to_owned(), unpref_str.to_owned())
                    .is_none()
                {
                    added_alias = true;
                }
                continue;
            }
            let is_weak = sym.is_weak();
            live_undef_elf_syms
                .entry(name.to_vec())
                .and_modify(|prev_weak| *prev_weak = *prev_weak && is_weak)
                .or_insert(is_weak);
        }

        if !added_alias {
            break;
        }
    }

    // 3. Resolve every live undefined symbol to its `.tbd` dylib and fail-closed
    //    PowerOpen ABI signature!
    let mut used_dylib_indices: Vec<usize> = Vec::new();
    let mut dylib_idx_to_ordinal: HashMap<usize, u8> = HashMap::new();
    if let Some(sys_idx) = dylib_stubs
        .iter()
        .position(|s| s.install_name == "/usr/lib/libSystem.B.dylib")
    {
        used_dylib_indices.push(sys_idx);
        dylib_idx_to_ordinal.insert(sys_idx, 1);
    }

    let mut ext_imports_map: BTreeMap<Vec<u8>, ExternalPpcImport> =
        BTreeMap::new();
    let mut elf_undef_to_canonical: BTreeMap<Vec<u8>, (Vec<u8>, bool)> =
        BTreeMap::new();

    let mut missing_abi_syms: Vec<String> = Vec::new();
    let mut missing_stub_syms: Vec<String> = Vec::new();
    let mut weak_null_syms: Vec<String> = Vec::new();

    for (elf_name, is_weak_ref) in &live_undef_elf_syms {
        let mut macho_raw =
            Vec::with_capacity(elf_name.len().saturating_add(1));
        macho_raw.push(b'_');
        macho_raw.extend_from_slice(elf_name);
        let canonical = strip_darwin_compat_suffixes(&macho_raw);

        let matched_dylib = dylib_stubs.iter().position(|stub| {
            stub.symbols.contains(&canonical)
                || stub.symbols.contains(&macho_raw)
        });
        let Some(d_idx) = matched_dylib else {
            if *is_weak_ref {
                // Weak optional C hooks not exported by any Darwin `.tbd` stub
                // (e.g. BoringSSL/AWS-LC `OPENSSL_memory_*` and `sdallocx`)
                // must resolve to NULL (`0`) rather than a non-NULL thunk!
                let elf_str = std::str::from_utf8(elf_name)
                    .context("non-UTF-8 weak ELF symbol name")?;
                weak_null_syms.push(elf_str.to_owned());
                continue;
            }
            missing_stub_syms.push(format!(
                "{} (Mach-O {})",
                String::from_utf8_lossy(elf_name),
                String::from_utf8_lossy(&canonical),
            ));
            continue;
        };

        let Some(spec) = lookup_ppc_darwin_symbol(&canonical) else {
            missing_abi_syms.push(format!(
                "{} (Mach-O {})",
                String::from_utf8_lossy(elf_name),
                String::from_utf8_lossy(&canonical),
            ));
            continue;
        };

        let ordinal =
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
            };

        ext_imports_map
            .entry(canonical.clone())
            .and_modify(|imp| {
                imp.weak_ref = imp.weak_ref && *is_weak_ref;
                if imp.dylib_ordinal == macho::DYNAMIC_LOOKUP_ORDINAL.0
                    && ordinal != macho::DYNAMIC_LOOKUP_ORDINAL.0
                {
                    imp.dylib_ordinal = ordinal;
                }
            })
            .or_insert_with(|| ExternalPpcImport {
                canonical_name: canonical.clone(),
                dylib_ordinal: ordinal,
                weak_ref: *is_weak_ref,
                spec,
                output_sym_idx: 0,
            });

        elf_undef_to_canonical
            .insert(elf_name.clone(), (canonical, *is_weak_ref));
    }

    if !missing_abi_syms.is_empty() || !missing_stub_syms.is_empty() {
        let mut msg = String::new();
        if !missing_abi_syms.is_empty() {
            msg.push_str(
                "ctb-macho-ld (-arch ppc): external Darwin symbols missing audited PowerOpen ABI signatures in src/build_support/macho_ld/ppc_abi.rs:\n",
            );
            for s in &missing_abi_syms {
                msg.push_str("  - ");
                msg.push_str(s);
                msg.push('\n');
            }
        }
        if !missing_stub_syms.is_empty() {
            msg.push_str(
                "ctb-macho-ld (-arch ppc): undefined symbols not exported by any supplied .tbd stub:\n",
            );
            for s in &missing_stub_syms {
                msg.push_str("  - ");
                msg.push_str(s);
                msg.push('\n');
            }
        }
        bail!("{msg}");
    }

    // 4. Generate `thunks.S` (`.ctb_nl_ptrs` + optional `.ctb_ext_ptrs` +
    //    SVR4->PowerOpen function thunks) and `libext_data.so` (`STT_OBJECT`
    //    stubs for external data globals).
    let mut nl_slot_canonicals: Vec<Vec<u8>> = Vec::new();
    let mut canonical_to_nl_label: HashMap<Vec<u8>, String> = HashMap::new();
    let mut canonical_to_nl_slot_idx: HashMap<Vec<u8>, u32> = HashMap::new();
    for canon in ext_imports_map.keys() {
        let slot_idx = nl_slot_canonicals.len();
        let slot_idx_u32 =
            u32::try_from(slot_idx).context("nl_slot_index overflow")?;
        let label = format!(".Lctb_nl_ptr_{slot_idx}");
        nl_slot_canonicals.push(canon.clone());
        canonical_to_nl_label.insert(canon.clone(), label);
        canonical_to_nl_slot_idx.insert(canon.clone(), slot_idx_u32);
    }

    let mut thunks_asm = String::with_capacity(4096);
    if use_dynamic_imports {
        ensure!(
            !used_dylib_indices.is_empty(),
            "ctb-macho-ld (-arch ppc): dynamic import mode requires libSystem .tbd stub"
        );
        writeln!(thunks_asm, ".section .ctb_nl_ptrs,\"aw\",@progbits")?;
        writeln!(thunks_asm, ".p2align 2")?;
        for idx in 0..BOOTSTRAP_PPC_SYMS.len() {
            writeln!(thunks_asm, ".Lctb_boot_nl_ptr_{idx}:")?;
            writeln!(thunks_asm, "    .long 0")?;
        }
        writeln!(thunks_asm)?;
        if !nl_slot_canonicals.is_empty() {
            writeln!(thunks_asm, ".section .ctb_ext_ptrs,\"aw\",@progbits")?;
            writeln!(thunks_asm, ".p2align 2")?;
            for idx in 0..nl_slot_canonicals.len() {
                writeln!(thunks_asm, ".Lctb_nl_ptr_{idx}:")?;
                writeln!(thunks_asm, "    .long 0")?;
            }
            writeln!(thunks_asm)?;
        }
    } else if !nl_slot_canonicals.is_empty() {
        writeln!(thunks_asm, ".section .ctb_nl_ptrs,\"aw\",@progbits")?;
        writeln!(thunks_asm, ".p2align 2")?;
        for idx in 0..nl_slot_canonicals.len() {
            writeln!(thunks_asm, ".Lctb_nl_ptr_{idx}:")?;
            writeln!(thunks_asm, "    .long 0")?;
        }
        writeln!(thunks_asm)?;
    }

    writeln!(thunks_asm, ".section .text.ctb_ppc_thunks,\"ax\",@progbits")?;
    if use_dynamic_imports {
        for (b_idx, &(boot_elf_sym, boot_macho_sym)) in
            BOOTSTRAP_PPC_SYMS.iter().enumerate()
        {
            let Some(PpcSymbolSpec::Func(boot_sig)) =
                lookup_ppc_darwin_symbol(boot_macho_sym)
            else {
                bail!(
                    "internal error: missing bootstrap ABI spec for {}",
                    String::from_utf8_lossy(boot_macho_sym)
                );
            };
            let boot_nl_lbl = format!(".Lctb_boot_nl_ptr_{b_idx}");
            let boot_thunk = emit_svr4_to_poweropen_thunk_asm(
                boot_elf_sym,
                &boot_nl_lbl,
                &boot_sig,
            )?;
            thunks_asm.push_str(&boot_thunk);
            thunks_asm.push('\n');
        }
    }

    let mut unres_rodata_asm = String::new();
    let mut ext_data_asm = String::from(".data\n.p2align 2\n");
    let mut has_ext_data = false;

    for (thunk_seq, (elf_name, (canon, is_weak))) in
        elf_undef_to_canonical.iter().enumerate()
    {
        let elf_str = std::str::from_utf8(elf_name)
            .context("non-UTF-8 ELF symbol name")?;
        let imp = ext_imports_map
            .get(canon)
            .context("missing ExternalPpcImport")?;
        match imp.spec {
            PpcSymbolSpec::Func(sig) => {
                let nl_label = canonical_to_nl_label
                    .get(canon)
                    .context("missing nl_ptr label")?;
                let thunk = if use_dynamic_imports {
                    let trap_lbl = format!(".Lctb_unres_trap_{thunk_seq}");
                    let msg_lbl = format!(".Lctb_unres_msg_{thunk_seq}");
                    let dylib_pos = usize::from(
                        imp.dylib_ordinal
                            .checked_sub(1)
                            .context("dylib_ordinal must be >= 1")?,
                    );
                    let d_idx = *used_dylib_indices
                        .get(dylib_pos)
                        .context("invalid dylib_ordinal index")?;
                    let stub = dylib_stubs
                        .get(d_idx)
                        .context("invalid dylib stub index")?;
                    let rname = runtime_install_name_for_stub(stub);
                    let canon_str = String::from_utf8_lossy(canon);
                    writeln!(unres_rodata_asm, "{msg_lbl}:")?;
                    writeln!(
                        unres_rodata_asm,
                        "    .asciz \"{canon_str} ({rname})\""
                    )?;
                    emit_svr4_to_poweropen_thunk_asm_ext(
                        elf_str,
                        nl_label,
                        &sig,
                        Some((&trap_lbl, &msg_lbl)),
                    )?
                } else {
                    emit_svr4_to_poweropen_thunk_asm(elf_str, nl_label, &sig)?
                };
                thunks_asm.push_str(&thunk);
                thunks_asm.push('\n');
            }
            PpcSymbolSpec::Data => {
                has_ext_data = true;
                if *is_weak {
                    writeln!(ext_data_asm, ".weak \"{elf_str}\"")?;
                } else {
                    writeln!(ext_data_asm, ".globl \"{elf_str}\"")?;
                }
                writeln!(ext_data_asm, ".type \"{elf_str}\", @object")?;
                writeln!(ext_data_asm, ".size \"{elf_str}\", 4")?;
                writeln!(ext_data_asm, "\"{elf_str}\":")?;
                writeln!(ext_data_asm, "    .long 0")?;
            }
        }
    }
    if !unres_rodata_asm.is_empty() {
        writeln!(thunks_asm, ".section .rodata.ctb_unres_msgs,\"a\",@progbits")?;
        thunks_asm.push_str(&unres_rodata_asm);
    }

    let thunks_s_path = tmp_dir.join("thunks.S");
    let thunks_o_path = tmp_dir.join("thunks.o");
    fs::write(&thunks_s_path, &thunks_asm)
        .context("failed to write thunks.S")?;
    let clang_thunks = Command::new("clang")
        .args([
            "--target=powerpc-unknown-linux-gnu",
            "-mcpu=750",
            "-c",
            thunks_s_path.to_str().context("non-UTF-8 thunks.S path")?,
            "-o",
            thunks_o_path.to_str().context("non-UTF-8 thunks.o path")?,
        ])
        .output()
        .context("failed to assemble thunks.S with clang")?;
    if !clang_thunks.status.success() {
        bail!(
            "ctb-macho-ld (-arch ppc): assembling thunks.S failed:\n{}",
            String::from_utf8_lossy(&clang_thunks.stderr)
        );
    }

    let ext_data_so_path = tmp_dir.join("libext_data.so");
    if has_ext_data {
        let ext_s = tmp_dir.join("ext_data.s");
        let ext_o = tmp_dir.join("ext_data.o");
        fs::write(&ext_s, &ext_data_asm)
            .context("failed to write ext_data.s")?;
        let clang_ext = Command::new("clang")
            .args([
                "--target=powerpc-unknown-linux-gnu",
                "-mcpu=750",
                "-c",
                ext_s.to_str().context("non-UTF-8 ext_data.s path")?,
                "-o",
                ext_o.to_str().context("non-UTF-8 ext_data.o path")?,
            ])
            .output()
            .context("failed to assemble ext_data.s")?;
        if !clang_ext.status.success() {
            bail!(
                "ctb-macho-ld (-arch ppc): assembling ext_data.s failed:\n{}",
                String::from_utf8_lossy(&clang_ext.stderr)
            );
        }
        let lld_so = Command::new(&lld_bin)
            .args([
                "-m",
                "elf32ppc",
                "-shared",
                ext_o.to_str().context("non-UTF-8 ext_data.o path")?,
                "-o",
                ext_data_so_path
                    .to_str()
                    .context("non-UTF-8 libext_data.so path")?,
            ])
            .output()
            .context("failed to link libext_data.so")?;
        if !lld_so.status.success() {
            bail!(
                "ctb-macho-ld (-arch ppc): linking libext_data.so failed:\n{}",
                String::from_utf8_lossy(&lld_so.stderr)
            );
        }
    }

    // 5. Pre-encode `LC_LOAD_DYLINKER` and `LC_LOAD_DYLIB` blobs and compute
    //    `header_reserve` (reserving up to 4 `__TEXT` sections + 5 `__DATA`
    //    sections so `.text` sits cleanly after all load commands + headerpad).
    let dylinker_cmd_bytes = encode_dylinker_cmd_be(DYLINKER_PATH)?;
    let lc_dylib_indices: &[usize] = if use_dynamic_imports {
        used_dylib_indices.get(..1).unwrap_or(&[])
    } else {
        used_dylib_indices.as_slice()
    };
    let mut dylib_cmd_blobs: Vec<Vec<u8>> =
        Vec::with_capacity(lc_dylib_indices.len());
    for &d_idx in lc_dylib_indices {
        let stub =
            dylib_stubs.get(d_idx).context("invalid dylib stub index")?;
        dylib_cmd_blobs.push(encode_dylib_cmd_be(stub)?);
    }

    let seg_hdr_sz =
        u32::try_from(size_of::<macho::SegmentCommand32<BigEndian>>())
            .context("SegmentCommand32 size")?;
    let sect_hdr_sz = u32::try_from(size_of::<macho::Section32<BigEndian>>())
        .context("Section32 size")?;
    let mach_hdr_sz =
        u32::try_from(size_of::<macho::MachHeader32<BigEndian>>())
            .context("MachHeader32 size")?;
    let unixthread_cmd_sz: u32 = 16u32
        .checked_add(
            PPC_THREAD_STATE_COUNT
                .checked_mul(4)
                .context("thread state size")?,
        )
        .context("unixthread size")?;
    let vermin_cmd_sz =
        u32::try_from(size_of::<macho::VersionMinCommand<BigEndian>>())
            .context("VersionMinCommand size")?;
    let symtab_cmd_sz =
        u32::try_from(size_of::<macho::SymtabCommand<BigEndian>>())
            .context("SymtabCommand size")?;
    let dysymtab_cmd_sz =
        u32::try_from(size_of::<macho::DysymtabCommand<BigEndian>>())
            .context("DysymtabCommand size")?;

    let mut dylibs_total_sz: u32 = 0;
    for blob in &dylib_cmd_blobs {
        let b_len = u32::try_from(blob.len()).context("dylib cmd len")?;
        dylibs_total_sz = dylibs_total_sz
            .checked_add(b_len)
            .context("dylibs_total_sz overflow")?;
    }

    // Worst-case load command reserve: 4 segments (PAGEZERO + TEXT(4) + DATA(5)
    // + LINKEDIT) + DYLINKER + UNIXTHREAD + VERMIN + SYMTAB + DYSYMTAB + DYLIBs.
    let max_cmds_bytes = seg_hdr_sz
        .checked_mul(4)
        .context("seg*4")?
        .checked_add(sect_hdr_sz.checked_mul(9).context("sect*9")?)
        .context("+sects")?
        .checked_add(
            u32::try_from(dylinker_cmd_bytes.len()).context("dylinker len")?,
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

    let header_reserve = align_up_u32(
        mach_hdr_sz
            .checked_add(max_cmds_bytes)
            .context("hdr+cmds")?
            .checked_add(config.headerpad)
            .context("+headerpad")?,
        16,
    )?;
    let first_text_va = TEXT_BASE_VA
        .checked_add(header_reserve)
        .context("first_text_va overflow")?;

    // 6. Pass 2: write `layout.ld` and link at final Mach-O virtual addresses
    //    via `ld.lld -m elf32ppc --gc-sections --eh-frame-hdr --no-pie`.
    let layout_ld_path = tmp_dir.join("layout.ld");
    let layout_ld = format!(
        "ENTRY(\"{entry_elf_sym}\")\n\
SECTIONS {{\n\
    . = 0x{first_text_va:x};\n\
    PROVIDE_HIDDEN(__mh_execute_header = 0x{TEXT_BASE_VA:x});\n\
    PROVIDE_HIDDEN(_mh_execute_header = 0x{TEXT_BASE_VA:x});\n\
    PROVIDE_HIDDEN(__dso_handle = 0x{TEXT_BASE_VA:x});\n\
    PROVIDE_HIDDEN(_dso_handle = 0x{TEXT_BASE_VA:x});\n\
    .text : ALIGN(16) {{\n\
        *(\"__TEXT,__text*\")\n\
        *(.text .text.* .stub .gnu.linkonce.t.*)\n\
    }}\n\
    .rodata : ALIGN(16) {{\n\
        *(.rodata .rodata.* .sdata2 .sdata2.* .gcc_except_table .gcc_except_table.* .gnu.linkonce.r.*)\n\
        *(\"__TEXT,*\")\n\
    }}\n\
    .eh_frame_hdr : ALIGN(4) {{\n\
        PROVIDE_HIDDEN(__eh_frame_hdr_start = .);\n\
        KEEP(*(.eh_frame_hdr))\n\
        PROVIDE_HIDDEN(__eh_frame_hdr_end = .);\n\
    }}\n\
    .eh_frame : ALIGN(4) {{\n\
        PROVIDE_HIDDEN(__eh_frame_start = .);\n\
        KEEP(*(.eh_frame .eh_frame.*))\n\
        LONG(0);\n\
        PROVIDE_HIDDEN(__eh_frame_end = .);\n\
    }}\n\
    . = ALIGN(0x{PAGE_SIZE:x});\n\
    .ctb_nl_ptrs : ALIGN(4) {{\n\
        KEEP(*(.ctb_nl_ptrs))\n\
    }}\n\
    .ctb_ext_ptrs : ALIGN(4) {{\n\
        KEEP(*(.ctb_ext_ptrs))\n\
    }}\n\
    .dyld_data : ALIGN(4) {{\n\
        KEEP(*(.dyld_data))\n\
    }}\n\
    .data : ALIGN(16) {{\n\
        PROVIDE_HIDDEN(__init_array_start = .);\n\
        KEEP(*(SORT_BY_INIT_PRIORITY(.init_array.*) .init_array))\n\
        KEEP(*(SORT_BY_INIT_PRIORITY(.ctors.*) .ctors))\n\
        KEEP(*(\"__DATA,__mod_init_func*\"))\n\
        PROVIDE_HIDDEN(__init_array_end = .);\n\
        KEEP(*(SORT_BY_INIT_PRIORITY(.fini_array.*) .fini_array))\n\
        KEEP(*(SORT_BY_INIT_PRIORITY(.dtors.*) .dtors))\n\
        *(.data .data.* .data.rel.ro .data.rel.ro.* .sdata .sdata.* .got2 .got2.* .got .got.* .got.plt .plt .iplt .branch_lt .tdata .tdata.* .gnu.linkonce.d.*)\n\
        *(\"__DATA,*\")\n\
        *(\"__DATA_CONST,*\")\n\
    }}\n\
    .bss : ALIGN(16) {{\n\
        *(.tbss .tbss.* .sbss .sbss.* .bss .bss.* .dynbss COMMON)\n\
    }}\n\
    . = ALIGN(0x{PAGE_SIZE:x}) + 0x100000;\n\
    .dynsym : {{ *(.dynsym) }}\n\
    .dynstr : {{ *(.dynstr) }}\n\
    .gnu.hash : {{ *(.gnu.hash) }}\n\
    .hash : {{ *(.hash) }}\n\
    .gnu.version : {{ *(.gnu.version) }}\n\
    .gnu.version_r : {{ *(.gnu.version_r) }}\n\
    .rela.dyn : {{ *(.rela.dyn) }}\n\
    .rela.plt : {{ *(.rela.plt) }}\n\
    .dynamic : {{ *(.dynamic) }}\n\
    /DISCARD/ : {{\n\
        *(.comment .note .note.* .llvmbc .llvmcmd \"__LLVM,*\")\n\
    }}\n\
}}\n"
    );
    fs::write(&layout_ld_path, &layout_ld)
        .context("failed to write layout.ld")?;

    let pass2_elf_path = tmp_dir.join("pass2.elf");
    let mut pass2_cmd = Command::new(&lld_bin);
    pass2_cmd
        .arg("-m")
        .arg("elf32ppc")
        .arg("--gc-sections")
        .arg("--eh-frame-hdr")
        .arg(&lto_cache_arg)
        .arg(lto_policy_arg)
        .arg("--no-pie")
        .arg("--mllvm=-relocation-model=pic")
        .arg("-Bdynamic")
        .arg("-z")
        .arg("nocopyreloc")
        .arg("-z")
        .arg("norelro")
        .arg("-z")
        .arg("max-page-size=0x1000")
        .arg("-T")
        .arg(&layout_ld_path);
    for sym in &config.forced_symbols {
        let trimmed = sym.strip_prefix('_').unwrap_or(sym.as_str());
        pass2_cmd.arg("-u").arg(trimmed);
    }
    for (prefixed, unprefixed) in &bindgen_aliases {
        pass2_cmd.arg("-u").arg(unprefixed);
        pass2_cmd.arg(format!("--defsym={prefixed}={unprefixed}"));
    }
    for weak_sym in &weak_null_syms {
        pass2_cmd.arg(format!("--defsym={weak_sym}=0"));
    }
    for inp in &elf_inputs {
        pass2_cmd.arg(inp);
    }
    pass2_cmd.arg(&thunks_o_path);
    if has_ext_data {
        pass2_cmd.arg(&ext_data_so_path);
    }
    pass2_cmd.arg("-o").arg(&pass2_elf_path);

    let pass2_out = pass2_cmd
        .output()
        .context("failed to execute ld.lld for PowerPC Pass 2")?;
    if !pass2_out.status.success() {
        bail!(
            "ctb-macho-ld (-arch ppc): ld.lld Pass 2 failed:\n{}",
            String::from_utf8_lossy(&pass2_out.stderr)
        );
    }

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
        for canon in &nl_slot_canonicals {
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
        for &d_idx in &used_dylib_indices {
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
        for canon in &nl_slot_canonicals {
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

    for blob in &dylib_cmd_blobs {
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

fn compute_align_pow2(align_bytes: u64) -> u32 {
    if align_bytes <= 1 {
        0
    } else {
        align_bytes.trailing_zeros()
    }
}

fn encode_section32_be(s: &OutSectionData) -> macho::Section32<BigEndian> {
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

fn encode_dylinker_cmd_be(path: &[u8]) -> Result<Vec<u8>> {
    let hdr_sz = size_of::<macho::DylinkerCommand<BigEndian>>();
    let raw_len = hdr_sz
        .checked_add(path.len())
        .and_then(|v| v.checked_add(1))
        .context("dylinker cmd len")?;
    let aligned_len = align_up_usize(raw_len, 4)?;
    let mut buf = vec![0u8; aligned_len];
    let cmd = macho::DylinkerCommand {
        cmd: U32::new(BigEndian, macho::LC_LOAD_DYLINKER),
        cmdsize: U32::new(
            BigEndian,
            u32::try_from(aligned_len).context("dylinker cmdsize")?,
        ),
        name: macho::LcStr {
            offset: U32::new(
                BigEndian,
                u32::try_from(hdr_sz).context("dylinker name offset")?,
            ),
        },
    };
    let mut cursor = 0usize;
    write_slice_at(&mut buf, &mut cursor, bytes_of(&cmd))?;
    write_slice_at(&mut buf, &mut cursor, path)?;
    Ok(buf)
}

fn encode_dylib_cmd_be(stub: &DylibStub) -> Result<Vec<u8>> {
    let runtime_install_name = runtime_install_name_for_stub(stub);
    let name_bytes = runtime_install_name.as_bytes();
    let hdr_sz = size_of::<macho::DylibCommand<BigEndian>>();
    let raw_len = hdr_sz
        .checked_add(name_bytes.len())
        .and_then(|v| v.checked_add(1))
        .context("dylib cmd len")?;
    let aligned_len = align_up_usize(raw_len, 4)?;
    let mut buf = vec![0u8; aligned_len];
    let lc_kind = if stub.weak {
        macho::LC_LOAD_WEAK_DYLIB
    } else {
        macho::LC_LOAD_DYLIB
    };
    let cmd = macho::DylibCommand {
        cmd: U32::new(BigEndian, lc_kind),
        cmdsize: U32::new(
            BigEndian,
            u32::try_from(aligned_len).context("dylib cmdsize")?,
        ),
        dylib: macho::Dylib {
            name: macho::LcStr {
                offset: U32::new(
                    BigEndian,
                    u32::try_from(hdr_sz).context("dylib name offset")?,
                ),
            },
            timestamp: U32::new(BigEndian, 2),
            current_version: U32::new(
                BigEndian,
                macho::Version(stub.current_version),
            ),
            compatibility_version: U32::new(
                BigEndian,
                macho::Version(stub.compatibility_version),
            ),
        },
    };
    let mut cursor = 0usize;
    write_slice_at(&mut buf, &mut cursor, bytes_of(&cmd))?;
    write_slice_at(&mut buf, &mut cursor, name_bytes)?;
    Ok(buf)
}

fn write_slice_at(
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

fn resolve_ppc_path_input(
    path: &Path,
    weak: bool,
    elf_inputs: &mut Vec<PathBuf>,
    dylib_stubs: &mut Vec<DylibStub>,
    seen_install_names: &mut HashMap<String, usize>,
) -> Result<()> {
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    if ext == "tbd" {
        let raw = fs::read(path).with_context(|| {
            format!("failed to read .tbd '{}'", path.display())
        })?;
        let stub = DylibStub::parse_bytes(&raw, path, weak)?;
        register_dylib_stub(stub, dylib_stubs, seen_install_names);
        return Ok(());
    }
    if ext == "dylib" {
        let sibling_tbd = path.with_extension("tbd");
        if sibling_tbd.is_file() {
            let raw = fs::read(&sibling_tbd).with_context(|| {
                format!("failed to read .tbd '{}'", sibling_tbd.display())
            })?;
            let stub = DylibStub::parse_bytes(&raw, &sibling_tbd, weak)?;
            register_dylib_stub(stub, dylib_stubs, seen_install_names);
            return Ok(());
        }
        bail!(
            "ctb-macho-ld (-arch ppc): cannot link Mach-O dylib '{}' without matching .tbd stub",
            path.display()
        );
    }
    ensure!(
        path.is_file(),
        "ctb-macho-ld (-arch ppc): input file '{}' does not exist",
        path.display()
    );
    elf_inputs.push(path.to_path_buf());
    Ok(())
}

fn register_dylib_stub(
    stub: DylibStub,
    dylib_stubs: &mut Vec<DylibStub>,
    seen_install_names: &mut HashMap<String, usize>,
) {
    if let Some(&existing_idx) = seen_install_names.get(&stub.install_name) {
        if let Some(existing) = dylib_stubs.get_mut(existing_idx) {
            existing.weak = existing.weak && stub.weak;
            existing.symbols.extend(stub.symbols);
        }
    } else {
        let idx = dylib_stubs.len();
        seen_install_names.insert(stub.install_name.clone(), idx);
        dylib_stubs.push(stub);
    }
}

fn find_library_ppc(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    for dir in dirs {
        for candidate in [
            dir.join(format!("lib{name}.a")),
            dir.join(format!("lib{name}.tbd")),
            dir.join(format!("lib{name}.dylib")),
        ] {
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    None
}

fn find_framework_ppc(name: &str, dirs: &[PathBuf]) -> Option<PathBuf> {
    for dir in dirs {
        let tbd = dir
            .join(format!("{name}.framework"))
            .join(format!("{name}.tbd"));
        if tbd.is_file() {
            return Some(tbd);
        }
    }
    None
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
    use object::read::macho::{MachHeader as _, MachOFile32};

    fn has_ppc_elf_cross_toolchain() -> bool {
        let has_clang = Command::new("clang")
            .args(["--target=powerpc-unknown-linux-gnu", "--version"])
            .output()
            .is_ok_and(|out| out.status.success());
        let has_lld = Command::new(find_lld_binary())
            .arg("--version")
            .output()
            .is_ok_and(|out| out.status.success());
        has_clang && has_lld
    }

    #[test]
    fn test_link_minimal_ppc_executable_and_fail_closed() {
        if !has_ppc_elf_cross_toolchain() {
            println!(
                "Notice: clang/ld.lld with powerpc-unknown-linux-gnu target not available; skipping PowerPC cross-linker test."
            );
            return;
        }
        let tmp = TempDirGuard::create().unwrap();
        let dir = &tmp.path;

        let tbd_path = dir.join("libSystem.tbd");
        fs::write(
            &tbd_path,
            "--- !tapi-tbd\n\
tbd-version:     4\n\
targets:         [ ppc-macos ]\n\
install-name:    '/usr/lib/libSystem.B.dylib'\n\
current-version: 88.3.10\n\
exports:\n\
  - targets:         [ ppc-macos ]\n\
    symbols:         [ '_exit', '_lseek', '___stdoutp', '_mystery_unaudited_fn' ]\n\
...\n",
        )
        .unwrap();

        let src_c = dir.join("test_ppc.c");
        fs::write(
            &src_c,
            "extern void *__stdoutp;\n\
extern long long lseek(int fd, long long off, int whence);\n\
extern void exit(int code);\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_data_fixups_va = 0;\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_data_fixups_count = 0;\n\
void start(void) {\n\
    long long pos = lseek(__stdoutp != 0 ? 1 : 0, 0x123456789abcdef0LL, (int)(__ctb_data_fixups_va + __ctb_data_fixups_count));\n\
    exit((int)pos);\n\
}\n",
        )
        .unwrap();

        let obj_o = dir.join("test_ppc.o");
        let st = Command::new("clang")
            .args([
                "--target=powerpc-unknown-linux-gnu",
                "-mcpu=750",
                "-fPIC",
                "-O2",
                "-c",
                src_c.to_str().unwrap(),
                "-o",
                obj_o.to_str().unwrap(),
            ])
            .status()
            .unwrap();
        assert!(st.success());

        let out_bin = dir.join("out_ppc_macho");
        let cfg = LinkerConfig::parse_args(&[
            String::from("-arch"),
            String::from("ppc"),
            format!("-L{}", dir.display()),
            String::from("-lSystem"),
            String::from("-o"),
            out_bin.to_str().unwrap().to_owned(),
            obj_o.to_str().unwrap().to_owned(),
        ])
        .unwrap();
        run_ppc_linker(&cfg).unwrap();

        let macho_bytes = fs::read(&out_bin).unwrap();
        assert_eq!(&macho_bytes[..4], &[0xfe, 0xed, 0xfa, 0xce]);
        let parsed =
            MachOFile32::<BigEndian>::parse(macho_bytes.as_slice()).unwrap();
        assert_eq!(
            parsed.macho_header().cputype(BigEndian),
            macho::CPU_TYPE_POWERPC
        );
        assert_eq!(
            parsed.macho_header().filetype(BigEndian),
            macho::MH_EXECUTE
        );
        assert!(parsed.section_by_name("__nl_symbol_ptr").is_some());

        // Verify external data relocation (`___stdoutp`) uses `__nl_symbol_ptr`
        // + `__ctb_data_fixups_*` rather than `MH_EXECUTE` `extrel` records
        // (which crash pre-10.2 Darwin dyld with SIGBUS).
        let mut dysym_opt = None;
        let mut cmds = parsed.macho_load_commands().unwrap();
        while let Some(cmd) = cmds.next().unwrap() {
            if let Some(d) = cmd.dysymtab().unwrap() {
                dysym_opt = Some(*d);
            }
        }
        let dysym = dysym_opt.expect("missing LC_DYSYMTAB");
        assert_eq!(dysym.nextrel.get(BigEndian), 0);
        assert_eq!(dysym.extreloff.get(BigEndian), 0);
        assert!(dysym.nindirectsyms.get(BigEndian) >= 3);

        // Now verify fail-closed rejection on `_mystery_unaudited_fn`!
        let bad_c = dir.join("bad_ppc.c");
        fs::write(
            &bad_c,
            "extern int mystery_unaudited_fn(int x);\n\
void start(void) { (void)mystery_unaudited_fn(1); }\n",
        )
        .unwrap();
        let bad_o = dir.join("bad_ppc.o");
        assert!(
            Command::new("clang")
                .args([
                    "--target=powerpc-unknown-linux-gnu",
                    "-mcpu=750",
                    "-fPIC",
                    "-O2",
                    "-c",
                    bad_c.to_str().unwrap(),
                    "-o",
                    bad_o.to_str().unwrap(),
                ])
                .status()
                .unwrap()
                .success()
        );
        let bad_cfg = LinkerConfig::parse_args(&[
            String::from("-arch"),
            String::from("ppc"),
            format!("-L{}", dir.display()),
            String::from("-lSystem"),
            String::from("-o"),
            dir.join("bad_out").to_str().unwrap().to_owned(),
            bad_o.to_str().unwrap().to_owned(),
        ])
        .unwrap();
        let err = run_ppc_linker(&bad_cfg).unwrap_err();
        let msg = format!("{err:#}");
        assert!(
            msg.contains("mystery_unaudited_fn"),
            "unexpected err: {msg}"
        );
    }

    #[test]
    fn test_link_ppc_progressive_dynamic_framework_imports() {
        if !has_ppc_elf_cross_toolchain() {
            println!(
                "Notice: clang/ld.lld with powerpc-unknown-linux-gnu target not available; skipping PowerPC cross-linker test."
            );
            return;
        }
        let tmp = TempDirGuard::create().unwrap();
        let dir = &tmp.path;

        let sys_tbd = dir.join("libSystem.tbd");
        fs::write(
            &sys_tbd,
            "--- !tapi-tbd\n\
tbd-version:     4\n\
targets:         [ ppc-macos ]\n\
install-name:    '/usr/lib/libSystem.B.dylib'\n\
current-version: 88.3.10\n\
exports:\n\
  - targets:         [ ppc-macos ]\n\
    symbols:         [ '_exit', '_kqueue', '_NSIsSymbolNameDefined', '_NSLookupAndBindSymbol', '_NSAddressOfSymbol', '_access', '_write', '_abort' ]\n\
...\n",
        )
        .unwrap();

        let sc_dir = dir.join("SystemConfiguration.framework");
        fs::create_dir_all(&sc_dir).unwrap();
        fs::write(
            sc_dir.join("SystemConfiguration.tbd"),
            "--- !tapi-tbd\n\
tbd-version:     4\n\
targets:         [ ppc-macos ]\n\
install-name:    '/System/Library/Frameworks/SystemConfiguration.framework/Versions/A/SystemConfiguration'\n\
current-version: 1.0.0\n\
exports:\n\
  - targets:         [ ppc-macos ]\n\
    symbols:         [ '_SCDynamicStoreCopyProxies', '_kSCPropNetProxiesHTTPProxy' ]\n\
...\n",
        )
        .unwrap();

        let src_c = dir.join("dyn_ppc.c");
        fs::write(
            &src_c,
            "extern const void *kSCPropNetProxiesHTTPProxy;\n\
extern void *SCDynamicStoreCopyProxies(void *store);\n\
extern int kqueue(void);\n\
extern void __ctb_boot_exit(int status) __attribute__((noreturn));\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_data_fixups_va = 0;\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_data_fixups_count = 0;\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_ppc_dylibs_va = 0;\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_ppc_dylibs_count = 0;\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_ppc_imports_va = 0;\n\
__attribute__((section(\".data\"), used)) volatile unsigned int __ctb_ppc_imports_count = 0;\n\
void __ctb_ppc_missing_symbol_abort(const char *desc) { (void)desc; __ctb_boot_exit(99); }\n\
void start(void) {\n\
    void *p = SCDynamicStoreCopyProxies((void *)kSCPropNetProxiesHTTPProxy);\n\
    int kq = kqueue();\n\
    __ctb_boot_exit((p != 0 ? 1 : 0) + kq + (int)__ctb_ppc_imports_count);\n\
}\n",
        )
        .unwrap();

        let obj_o = dir.join("dyn_ppc.o");
        assert!(
            Command::new("clang")
                .args([
                    "--target=powerpc-unknown-linux-gnu",
                    "-mcpu=750",
                    "-fPIC",
                    "-O2",
                    "-c",
                    src_c.to_str().unwrap(),
                    "-o",
                    obj_o.to_str().unwrap(),
                ])
                .status()
                .unwrap()
                .success()
        );

        let out_bin = dir.join("out_dyn_ppc_macho");
        let cfg = LinkerConfig::parse_args(&[
            String::from("-arch"),
            String::from("ppc"),
            format!("-L{}", dir.display()),
            format!("-F{}", dir.display()),
            String::from("-lSystem"),
            String::from("-framework"),
            String::from("SystemConfiguration"),
            String::from("-o"),
            out_bin.to_str().unwrap().to_owned(),
            obj_o.to_str().unwrap().to_owned(),
        ])
        .unwrap();
        run_ppc_linker(&cfg).unwrap();

        let macho_bytes = fs::read(&out_bin).unwrap();
        let parsed =
            MachOFile32::<BigEndian>::parse(macho_bytes.as_slice()).unwrap();

        // Only `System.framework` must be emitted as `LC_LOAD_DYLIB`; optional
        // frameworks (`SystemConfiguration`) are resolved dynamically via
        // `__ctb_ppc_dylibs_va` so pre-10.2 dyld never aborts at launch.
        let mut loaded_dylibs = Vec::new();
        let mut cmds = parsed.macho_load_commands().unwrap();
        while let Some(cmd) = cmds.next().unwrap() {
            if let Some(d) = cmd.dylib().unwrap() {
                let s = cmd.string(BigEndian, d.dylib.name).unwrap();
                loaded_dylibs
                    .push(String::from_utf8_lossy(s).into_owned());
            }
        }
        assert_eq!(
            loaded_dylibs,
            vec!["/System/Library/Frameworks/System.framework/Versions/B/System"]
        );
        assert!(parsed.section_by_name("__ext_sym_ptr").is_some());
        let undef_names: Vec<Vec<u8>> = parsed
            .symbols()
            .filter(|s| s.is_undefined())
            .map(|s| s.name_bytes().unwrap().to_vec())
            .collect();
        assert_eq!(undef_names.len(), BOOTSTRAP_PPC_SYMS.len());
        assert!(undef_names.windows(2).all(|w| w[0] < w[1]));
    }
}
