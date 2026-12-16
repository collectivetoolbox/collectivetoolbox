#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# This file is part of Collective Toolbox, a database and document workspace and utilities.
# Copyright (C) 2026 Collective Toolbox Developers
# Contact: info@collectivetoolbox.com
#
# This program is free software: you can redistribute it and/or modify it under
# the terms of the GNU Affero General Public License as published by the Free
# Software Foundation, either version 3 of the License, or (at your option) any
# later version.
#
# This program is distributed in the hope that it will be useful, but WITHOUT ANY
# WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
# A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License along
# with this program.  If not, see <https://www.gnu.org/licenses/>.

"""Header AST validation, FFI symbol extraction, and Mach-O/.tbd stub generation for compile-macos-sysroot.py."""

import os

if __name__ == "__main__":
    os.chdir(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import json
import os
import re
import struct
import subprocess
import sys

PPC_DARWIN_CC_FLAGS = (
    "-mcpu=750",
    "-fsigned-char",
    "-fPIC",
    "-femulated-tls",
    "-mlong-double-128",
    "-ffunction-sections",
    "-fdata-sections",
    "-U__linux__",
    "-U__linux",
    "-Ulinux",
    "-U__gnu_linux__",
    "-U__WINT_TYPE__",
    "-D__WINT_TYPE__=int",
    "-D__APPLE__=1",
    "-D__MACH__=1",
    "-D__ppc__=1",
    "-D__POWERPC__=1",
    "-D__MAC_OS_X_VERSION_MIN_REQUIRED=1040",
    "-D__ENVIRONMENT_MAC_OS_X_VERSION_MIN_REQUIRED__=1040",
)


def build_sysroot_stubs(workspace_root, sysroot, cleaned_sdk_root, vendor_crates, lib_dir, fw_dir, lic_dir):
    print("4. Validating sysroot headers with Clang AST dump on i386 & x86_64 and extracting C symbols...")

    VALIDATION_UMBRELLA_C = """\
#include <TargetConditionals.h>
#include <Availability.h>
#include <AvailabilityMacros.h>
#include <assert.h>
#include <ctype.h>
#include <dirent.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <fenv.h>
#include <float.h>
#include <fnmatch.h>
#include <glob.h>
#include <grp.h>
#include <inttypes.h>
#include <langinfo.h>
#include <libgen.h>
#include <limits.h>
#include <locale.h>
#include <math.h>
#include <netdb.h>
#include <poll.h>
#include <pthread.h>
#include <pwd.h>
#include <regex.h>
#include <sched.h>
#include <semaphore.h>
#include <setjmp.h>
#include <signal.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <syslog.h>
#include <termios.h>
#include <time.h>
#include <unistd.h>
#include <utime.h>
#include <wchar.h>
#include <wctype.h>
#include <arpa/inet.h>
#include <bsm/audit.h>
#include <crt_externs.h>
#include <dispatch/dispatch.h>
#include <mach/clock_types.h>
#include <mach/mach_time.h>
#include <mach/machine.h>
#include <mach/message.h>
#include <mach/port.h>
#include <mach-o/dyld.h>
#include <net/if.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <sys/file.h>
#include <sys/ioctl.h>
#include <sys/mman.h>
#include <sys/mount.h>
#include <sys/param.h>
#include <sys/random.h>
#include <sys/resource.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <sys/stat.h>
#include <sys/statvfs.h>
#include <sys/sysctl.h>
#include <sys/time.h>
#include <sys/times.h>
#include <sys/types.h>
#include <sys/uio.h>
#include <sys/un.h>
#include <sys/utsname.h>
#include <sys/wait.h>
"""

    VALID_MACHO_SYM_RE = re.compile(r"^[A-Za-z_.$][A-Za-z0-9_.$]*$")


    def extract_c_ast_symbols(target_triple, extra_flags=(), add_macho_underscore=False):
        cmd = [
            "clang",
            f"--target={target_triple}",
            f"--sysroot={sysroot}",
            *extra_flags,
            "-fsyntax-only",
            "-Xclang",
            "-ast-dump=json",
            "-x",
            "c",
            "-",
        ]
        proc = subprocess.run(
            cmd,
            input=VALIDATION_UMBRELLA_C,
            text=True,
            capture_output=True,
        )
        if proc.returncode != 0:
            sys.stderr.write(f"Header validation failed for {target_triple}:\n{proc.stderr}\n")
            sys.exit(1)
        ast_root = json.loads(proc.stdout)
        syms = set()
        for node in ast_root.get("inner", ()):
            kind = node.get("kind")
            if kind not in ("FunctionDecl", "VarDecl"):
                continue
            if node.get("storageClass") == "static":
                continue
            if node.get("isImplicit"):
                continue
            mangled = node.get("mangledName")
            if mangled:
                if add_macho_underscore:
                    mangled = "_" + mangled
                if VALID_MACHO_SYM_RE.match(mangled):
                    syms.add(mangled)
        return syms



    header_c_syms = set()
    header_c_syms.update(
        extract_c_ast_symbols(
            "i386-apple-macosx10.4.0",
            extra_flags=("-march=pentium-m", "-msse2", "-mdynamic-no-pic", "-femulated-tls"),
        )
    )
    header_c_syms.update(
        extract_c_ast_symbols(
            "powerpc-unknown-linux-gnu",
            extra_flags=PPC_DARWIN_CC_FLAGS,
            add_macho_underscore=True,
        )
    )
    header_c_syms.update(extract_c_ast_symbols("x86_64-apple-macos10.14"))
    header_c_syms.update(extract_c_ast_symbols("arm64-apple-macos11.0"))
    print(
        f"  Validated umbrella headers on i386, ppc, x86_64 & arm64 ({len(header_c_syms)} C header symbols)"
    )

    with open(os.path.join(cleaned_sdk_root, "generate-stubs.py"), "r", encoding="utf-8") as fp:
        gen_stubs_src = fp.read()
    compiler_rt_syms = set(re.findall(r"'([A-Za-z_.$][A-Za-z0-9_.$]*)'", gen_stubs_src))

    COMMENT_RE = re.compile(r"//[^\n]*|/\*[\s\S]*?\*/")
    EXTERN_OPEN_RE = re.compile(r'(?:unsafe\s+)?extern\s+"(?:C(?:-unwind)?|system)"\s*\{')
    LINK_NAME_RE = re.compile(r'link_name\s*=\s*"([^"]+)"')
    ITEM_DECL_RE = re.compile(
        r"\b(?:fn|static(?:\s+mut)?)\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)\b"
    )


    def to_macho_symbol(raw_name):
        if raw_name.startswith("\\u{1}"):
            sym = raw_name[5:]
        elif raw_name.startswith("\\x01"):
            sym = raw_name[4:]
        elif raw_name.startswith("\x01"):
            sym = raw_name[1:]
        else:
            sym = "_" + raw_name
        if VALID_MACHO_SYM_RE.match(sym):
            return sym
        return None


    def extract_extern_symbols_from_file(rs_path):
        with open(rs_path, "r", encoding="utf-8", errors="replace") as fp:
            raw = fp.read()
        if 'extern "' not in raw:
            return ()
        cleaned = COMMENT_RE.sub(" ", raw).replace("\\u{1}", "\\x01")
        syms = set()
        pos = 0
        n = len(cleaned)
        while pos < n:
            m = EXTERN_OPEN_RE.search(cleaned, pos)
            if not m:
                break
            brace_start = m.end() - 1
            depth = 1
            cursor = brace_start + 1
            while cursor < n and depth > 0:
                next_open = cleaned.find("{", cursor)
                next_close = cleaned.find("}", cursor)
                if next_close == -1:
                    cursor = n
                    break
                if next_open != -1 and next_open < next_close:
                    depth += 1
                    cursor = next_open + 1
                else:
                    depth -= 1
                    cursor = next_close + 1
            block = cleaned[brace_start + 1 : cursor - 1]
            for im in ITEM_DECL_RE.finditer(block):
                macho = to_macho_symbol(im.group(1))
                if macho:
                    syms.add(macho)
            for lm in LINK_NAME_RE.finditer(block):
                lm_sym = to_macho_symbol(lm.group(1))
                if lm_sym:
                    syms.add(lm_sym)
            pos = cursor
        return syms


    _TREE_SYM_CACHE = {}


    def extract_extern_symbols_from_tree(root_dir, exclude_substrings=()):
        cache_key = (root_dir, tuple(exclude_substrings))
        if cache_key in _TREE_SYM_CACHE:
            return _TREE_SYM_CACHE[cache_key]
        syms = set()
        if not os.path.isdir(root_dir):
            _TREE_SYM_CACHE[cache_key] = syms
            return syms
        for root, dirs, files in os.walk(root_dir):
            rel = os.path.relpath(root, root_dir).replace("\\", "/")
            if any(ex in rel for ex in exclude_substrings):
                dirs[:] = []
                continue
            for f in files:
                if f.endswith(".rs"):
                    syms.update(extract_extern_symbols_from_file(os.path.join(root, f)))
        _TREE_SYM_CACHE[cache_key] = syms
        return syms


    def read_crate_licenses(crate_dir):
        notices = []
        if not os.path.isdir(crate_dir):
            return notices
        for entry in sorted(os.listdir(crate_dir)):
            upper = entry.upper()
            full = os.path.join(crate_dir, entry)
            if os.path.isfile(full) and (
                upper.startswith("LICENSE")
                or upper.startswith("LICENCE")
                or upper.startswith("COPYING")
                or upper.startswith("COPYRIGHT")
            ):
                with open(full, "r", encoding="utf-8", errors="replace") as fp:
                    notices.append((f"{os.path.basename(crate_dir)}/{entry}", fp.read().strip()))
        return notices


    def format_yaml_license_header(
        crate_dirs, include_sysroot_headers_notice=False, include_workspace_notice=False
    ):
        lines = [
            "# Generated at build time by scripts/compile-macos-sysroot.py from local GPL-compatible",
            "# headers and vendored FFI declarations. Original copyright and license notices:",
            "#",
        ]
        if include_sysroot_headers_notice:
            lines.extend(
                [
                    "# === FreeBSD / LLVM sysroot headers, macos-minimal-sdk-cleaned & patches ===",
                    "# BSD-2-Clause, BSD-3-Clause, Apache-2.0 WITH LLVM-exception, MIT OR Apache-2.0,",
                    "# Public Domain, and AGPL-3.0-or-later. See built/macos-sysroot/licenses/ for full texts.",
                    "#",
                ]
            )
        seen = set()
        for cdir in crate_dirs:
            for label, text in read_crate_licenses(cdir):
                if label in seen:
                    continue
                seen.add(label)
                lines.append(f"# === {label} ===")
                for ln in text.splitlines():
                    lines.append(f"# {ln}" if ln else "#")
                lines.append("#")
        if include_workspace_notice:
            lines.append("# === Collective Toolbox workspace FFI declarations ===")
            lines.append("# Copyright (C) 2026 Collective Toolbox Developers")
            lines.append("# SPDX-License-Identifier: AGPL-3.0-or-later")
            lines.append("#")
        return "\n".join(lines) + "\n"


    def write_tbd_v4(tbd_path, install_name, symbols, license_comment, current_version=None):
        sorted_syms = sorted(s for s in symbols if s and VALID_MACHO_SYM_RE.match(s))
        os.makedirs(os.path.dirname(tbd_path), exist_ok=True)
        with open(tbd_path, "w", encoding="utf-8") as fp:
            fp.write("--- !tapi-tbd\n")
            fp.write(license_comment)
            fp.write("tbd-version:     4\n")
            fp.write("targets:         [ i386-macos, ppc-macos, x86_64-macos, arm64-macos ]\n")
            fp.write(f"install-name:    '{install_name}'\n")
            if current_version:
                fp.write(f"current-version: {current_version}\n")
            if sorted_syms:
                fp.write("exports:\n")
                fp.write("  - targets:         [ i386-macos, ppc-macos, x86_64-macos, arm64-macos ]\n")
                fp.write("    symbols:         [\n")
                for idx, sym in enumerate(sorted_syms):
                    comma = "," if idx + 1 < len(sorted_syms) else ""
                    fp.write(f"      '{sym}'{comma}\n")
                fp.write("    ]\n")
            fp.write("...\n")


    print("5. Extracting FFI symbols from vendored crates and compiling libSystem.B.dylib...")

    non_apple_os_excludes = (
        "linux_like",
        "solarish",
        "aix",
        "haiku",
        "hurd",
        "nto",
        "redox",
        "cygwin",
        "newlib",
        "freebsdlike",
        "netbsdlike",
        "openbsdlike",
        "fuchsia",
        "vxworks",
        "wasi",
        "windows",
        "hermit",
        "solid",
        "trusty",
        "espidf",
        "vita",
        "nuttx",
        "rtems",
        "l4re",
        "teeos",
        "zkvm",
    )

    libsystem_crate_names = [
        "libc",
        "rustix",
        "nix",
        "dispatch2",
        "block2",
        "backtrace",
        "sysinfo",
        "xattr",
        "filetime",
        "dirs-sys",
        "getrandom",
        "mio",
        "socket2",
        "signal-hook-registry",
        "parking_lot_core",
    ]

    libsystem_crate_dirs = [
        os.path.join(vendor_crates, name)
        for name in libsystem_crate_names
        if os.path.isdir(os.path.join(vendor_crates, name))
    ]
    rustpython_vendor_dir = os.path.join(
        workspace_root, "vendor/RustPython-f51f27c949a5675a5902e55e32139abbf852dfc5"
    )
    if os.path.isdir(rustpython_vendor_dir):
        libsystem_crate_dirs.append(rustpython_vendor_dir)

    libsystem_syms = set(header_c_syms) | set(compiler_rt_syms) | {
        "dyld_stub_binder",
        "___assert_rtn",
        "___cxa_atexit",
        "___cxa_finalize",
        "___cxa_finalize_ranges",
        "___keymgr_dwarf2_register_sections",
        "___exp10",
        "___exp10f",
        "___sincos_stret",
        "___sincosf_stret",
        "_environ",
        "___stdinp",
        "___stdoutp",
        "___stderrp",
        "__FE_DFL_ENV",
        "__FE_DFL_DISABLE_DENORMS_ENV",
        "_valloc",
        "_stat",
        "_lstat",
        "_fstat",
        "_statfs",
        "_fstatfs",
        "_getmntinfo",
        "_getfsstat",
        "_opendir",
        "_readdir",
        "_readdir_r",
        "_rewinddir",
        "_seekdir",
        "_telldir",
        "_semaphore_create",
        "_semaphore_destroy",
        "_semaphore_signal",
        "_semaphore_wait",
        "_semaphore_timedwait",
        "_host_statistics",
        "_getattrlist",
        "_setattrlist",
        "_acl_get_file",
        "_acl_set_file",
        "_acl_delete_def_file",
        "_mach_init_routine",
        "__cthread_init_routine",
        "_thread_get_state",
        "_mach_thread_self",
        "_mach_port_deallocate",
        "_arc4random",
        "_vsyslog",
    }

    for cdir in libsystem_crate_dirs:
        libsystem_syms.update(
            extract_extern_symbols_from_tree(cdir, exclude_substrings=non_apple_os_excludes)
        )
    libsystem_syms.update(
        extract_extern_symbols_from_tree(
            os.path.join(workspace_root, "src"),
            exclude_substrings=("windows", "x11_client"),
        )
    )

    rust_src_dirs = []
    try:
        rustc_sysroot = subprocess.check_output(
            ["rustc", "--print", "sysroot"], text=True
        ).strip()
        rust_lib_root = os.path.join(rustc_sysroot, "lib/rustlib/src/rust")
        for sub in (
            "library/std/src",
            "library/backtrace/src",
            "library/unwind/src",
            "library/panic_unwind/src",
        ):
            full_sub = os.path.join(rust_lib_root, sub)
            if os.path.isdir(full_sub):
                libsystem_syms.update(
                    extract_extern_symbols_from_tree(full_sub, exclude_substrings=non_apple_os_excludes)
                )
        if os.path.isdir(rust_lib_root):
            rust_src_dirs.append(rust_lib_root)
    except Exception:
        pass

    separate_prefixes = (
        "_CF",
        "_kCF",
        "_CG",
        "_kCG",
        "_GetCurrentProcess",
        "_TransformProcessType",
        "_SetFrontProcess",
        "_NS",
        "_SC",
        "_kSC",
        "_Sec",
        "_kSec",
        "_errSec",
        "_Authorization",
        "_SSL",
        "_CMS",
        "_CM",
        "_CSSM",
        "_MDS",
        "_IO",
        "_kIO",
        "_SMJob",
        "_kSM",
        "_objc_",
        "_sel_",
        "_class_",
        "_protocol_",
        "_method_",
        "_ivar_",
        "_property_",
        "_imp_",
        "_object_",
        "_OBJC_",
        "_iconv",
        "_libiconv",
        "_audit_",
        "_au_",
    )

    linker_synthesized_syms = {
        "__dso_handle",
        "___dso_handle",
        "__mh_execute_header",
        "___mh_execute_header",
        "__mh_dylib_header",
        "___mh_dylib_header",
        "__mh_bundle_header",
        "___mh_bundle_header",
        "_main",
    }

    filtered_libsystem_syms = sorted(
        {
            s
            for s in (libsystem_syms - linker_synthesized_syms)
            if VALID_MACHO_SYM_RE.match(s) and not s.startswith(separate_prefixes)
        }
        | {
            # Classic dyld C symbol lookup APIs exported by libSystem / System.framework
            # back to Mac OS X Server 1.0 and Public Beta (prior to dlopen/dlsym).
            "_NSIsSymbolNameDefined",
            "_NSLookupAndBindSymbol",
            "_NSAddressOfSymbol",
        }
    )

    libsystem_license_header = format_yaml_license_header(
        libsystem_crate_dirs + rust_src_dirs,
        include_sysroot_headers_notice=True,
        include_workspace_notice=True,
    )
    with open(os.path.join(lic_dir, "libSystem-stub-sources-LICENSES.txt"), "w", encoding="utf-8") as fp:
        fp.write(libsystem_license_header)

    combined_asm_path = os.path.join(lib_dir, "libSystem.combined.s")
    with open(combined_asm_path, "w", encoding="utf-8") as fp:
        fp.write("// GENERATED FILE - DO NOT EDIT\n")
        fp.write("// Generated by scripts/compile-macos-sysroot.py from sysroot headers\n")
        fp.write("// and local vendored FFI declarations (see licenses/libSystem-stub-sources-LICENSES.txt)\n")
        for sym in filtered_libsystem_syms:
            fp.write(f".global {sym}\n{sym}:\n")

    def write_universal_macho(output_path, slice_paths):
        """Combine little-endian Mach-O slices into a FAT_MAGIC (0xcafebabe) universal binary."""
        align_pow2 = 14  # 16 KiB page alignment (required for arm64 Mach-O slices)
        align_bytes = 1 << align_pow2
        slices = []
        for sp in slice_paths:
            with open(sp, "rb") as sfp:
                data = sfp.read()
            magic, cputype, cpusubtype = struct.unpack("<Iii", data[:12])
            if magic not in (0xFEEDFACE, 0xFEEDFACF):
                raise RuntimeError(f"Unexpected Mach-O magic {magic:#x} in {sp}")
            slices.append((cputype, cpusubtype, data))

        header_len = 8 + 20 * len(slices)
        cursor = (header_len + align_bytes - 1) & ~(align_bytes - 1)
        fat_header = bytearray(struct.pack(">II", 0xCAFEBABE, len(slices)))
        placed = []
        for cputype, cpusubtype, data in slices:
            fat_header.extend(
                struct.pack(">iiIII", cputype, cpusubtype, cursor, len(data), align_pow2)
            )
            placed.append((cursor, data))
            cursor = (cursor + len(data) + align_bytes - 1) & ~(align_bytes - 1)

        with open(output_path, "wb") as out_fp:
            out_fp.write(fat_header)
            pos = len(fat_header)
            for offset, data in placed:
                if offset > pos:
                    out_fp.write(b"\x00" * (offset - pos))
                out_fp.write(data)
                pos = offset + len(data)


    libsystem_dylib = os.path.join(lib_dir, "libSystem.B.dylib")
    libsystem_x64 = os.path.join(lib_dir, "libSystem.B.x86_64.dylib")
    libsystem_arm64 = os.path.join(lib_dir, "libSystem.B.arm64.dylib")
    for slice_target, slice_out in (
        ("x86_64-apple-macos10.14", libsystem_x64),
        ("arm64-apple-macos11.0", libsystem_arm64),
    ):
        subprocess.run(
            [
                "clang",
                "-dynamiclib",
                f"--target={slice_target}",
                "-fuse-ld=lld",
                "-nostdlib",
                "-Wl,-install_name,/usr/lib/libSystem.B.dylib",
                "-Wl,-compatibility_version,1.0.0",
                "-Wl,-current_version,1292.100.5",
                "-o",
                slice_out,
                combined_asm_path,
            ],
            check=True,
        )
    write_universal_macho(libsystem_dylib, [libsystem_x64, libsystem_arm64])
    os.remove(libsystem_x64)
    os.remove(libsystem_arm64)
    os.remove(combined_asm_path)

    for alias in (
        "libSystem.dylib",
        "libc.dylib",
        "libm.dylib",
        "libpthread.dylib",
        "libdl.dylib",
        "libinfo.dylib",
        "libSystem_blocks.dylib",
    ):
        alias_path = os.path.join(lib_dir, alias)
        if os.path.lexists(alias_path):
            os.unlink(alias_path)
        os.symlink("libSystem.B.dylib", alias_path)

    write_tbd_v4(
        os.path.join(lib_dir, "libSystem.B.tbd"),
        "/usr/lib/libSystem.B.dylib",
        filtered_libsystem_syms,
        libsystem_license_header,
        current_version="1292.100.5",
    )
    for alias in (
        "libSystem.tbd",
        "libc.tbd",
        "libm.tbd",
        "libpthread.tbd",
        "libdl.tbd",
        "libinfo.tbd",
        "libSystem_blocks.tbd",
    ):
        alias_path = os.path.join(lib_dir, alias)
        if os.path.lexists(alias_path):
            os.unlink(alias_path)
        os.symlink("libSystem.B.tbd", alias_path)

    gcc_s_syms = {
        "__Unwind_RaiseException",
        "__Unwind_Resume",
        "__Unwind_Resume_or_Rethrow",
        "__Unwind_DeleteException",
        "__Unwind_GetIP",
        "__Unwind_GetIPInfo",
        "__Unwind_GetLanguageSpecificData",
        "__Unwind_GetRegionStart",
        "__Unwind_GetGR",
        "__Unwind_SetGR",
        "__Unwind_SetIP",
        "__Unwind_Backtrace",
        "__Unwind_FindEnclosingFunction",
        "__Unwind_Find_FDE",
        "__Unwind_GetCFA",
        "__Unwind_GetDataRelBase",
        "__Unwind_GetTextRelBase",
        "___register_frame",
        "___deregister_frame",
        "___gcc_personality_v0",
        "___absvdi2",
        "___absvsi2",
        "___addvdi3",
        "___addvsi3",
        "___ashldi3",
        "___ashrdi3",
        "___clear_cache",
        "___clzdi2",
        "___clzsi2",
        "___cmpdi2",
        "___ctzdi2",
        "___ctzsi2",
        "___divdc3",
        "___divdi3",
        "___divsc3",
        "___divxc3",
        "___enable_execute_stack",
        "___eprintf",
        "___ffsdi2",
        "___fixdfdi",
        "___fixsfdi",
        "___fixunsdfdi",
        "___fixunsdfsi",
        "___fixunssfdi",
        "___fixunssfsi",
        "___fixunsxfdi",
        "___fixunsxfsi",
        "___fixxfdi",
        "___floatdidf",
        "___floatdisf",
        "___floatdixf",
        "___lshrdi3",
        "___moddi3",
        "___muldc3",
        "___muldi3",
        "___mulsc3",
        "___mulvdi3",
        "___mulvsi3",
        "___mulxc3",
        "___negdi2",
        "___negvdi2",
        "___negvsi2",
        "___paritydi2",
        "___paritysi2",
        "___popcountdi2",
        "___popcountsi2",
        "___powidf2",
        "___powisf2",
        "___powixf2",
        "___subvdi3",
        "___subvsi3",
        "___ucmpdi2",
        "___udivdi3",
        "___udivmoddi4",
        "___umoddi3",
    }
    write_tbd_v4(
        os.path.join(lib_dir, "libgcc_s.1.tbd"),
        "/usr/lib/libgcc_s.1.dylib",
        gcc_s_syms,
        format_yaml_license_header(rust_src_dirs, include_workspace_notice=True),
    )
    os.symlink("libgcc_s.1.tbd", os.path.join(lib_dir, "libgcc_s.tbd"))

    print(f"  Compiled libSystem.B.dylib + .tbd ({len(filtered_libsystem_syms)} symbols)")

    print("6. Generating .tbd v4 stubs for open-source macOS libraries and frameworks...")

    src_macos_syms = extract_extern_symbols_from_tree(
        os.path.join(workspace_root, "src"),
        exclude_substrings=("windows", "x11_client"),
    )

    objc_crate_dirs = [
        os.path.join(vendor_crates, c)
        for c in ("objc2",)
        if os.path.isdir(os.path.join(vendor_crates, c))
    ]
    objc_prefixes = (
        "_objc_",
        "_sel_",
        "_class_",
        "_protocol_",
        "_method_",
        "_ivar_",
        "_property_",
        "_imp_",
        "_object_",
        "_OBJC_",
        "__objc_",
    )
    objc_syms = {s for s in src_macos_syms if s.startswith(objc_prefixes)}
    for cdir in objc_crate_dirs:
        objc_syms.update(
            s
            for s in extract_extern_symbols_from_tree(
                cdir, exclude_substrings=("gnustep", "winobjc", "objfw")
            )
            if s.startswith(objc_prefixes)
        )
    write_tbd_v4(
        os.path.join(lib_dir, "libobjc.A.tbd"),
        "/usr/lib/libobjc.A.dylib",
        objc_syms,
        format_yaml_license_header(objc_crate_dirs, include_workspace_notice=True),
    )
    os.symlink("libobjc.A.tbd", os.path.join(lib_dir, "libobjc.tbd"))

    libc_dir = os.path.join(vendor_crates, "libc")
    nix_dir = os.path.join(vendor_crates, "nix")
    libc_apple_syms = extract_extern_symbols_from_tree(
        os.path.join(libc_dir, "src/unix/bsd/apple")
    )
    nix_syms = extract_extern_symbols_from_tree(nix_dir, exclude_substrings=non_apple_os_excludes)

    iconv_syms = {s for s in libc_apple_syms if s.startswith(("_iconv", "_libiconv"))}
    for base in list(iconv_syms):
        if base.startswith("_iconv"):
            iconv_syms.add("_lib" + base[1:])
    write_tbd_v4(
        os.path.join(lib_dir, "libiconv.2.tbd"),
        "/usr/lib/libiconv.2.dylib",
        iconv_syms,
        format_yaml_license_header([libc_dir]),
    )
    os.symlink("libiconv.2.tbd", os.path.join(lib_dir, "libiconv.tbd"))

    bsm_syms = {
        s for s in (libc_apple_syms | nix_syms | header_c_syms) if s.startswith(("_audit_", "_au_"))
    }
    write_tbd_v4(
        os.path.join(lib_dir, "libbsm.0.tbd"),
        "/usr/lib/libbsm.0.dylib",
        bsm_syms,
        format_yaml_license_header([libc_dir, nix_dir], include_sysroot_headers_notice=True),
    )
    os.symlink("libbsm.0.tbd", os.path.join(lib_dir, "libbsm.tbd"))

    resolv_syms = {s for s in libc_apple_syms if s.startswith(("_res_", "_dn_"))}
    write_tbd_v4(
        os.path.join(lib_dir, "libresolv.9.tbd"),
        "/usr/lib/libresolv.9.dylib",
        resolv_syms,
        format_yaml_license_header([libc_dir]),
    )
    os.symlink("libresolv.9.tbd", os.path.join(lib_dir, "libresolv.tbd"))

    framework_specs = [
        (
            "CoreFoundation",
            "/System/Library/Frameworks/CoreFoundation.framework/Versions/A/CoreFoundation",
            [
                "core-foundation-sys",
                "core-foundation",
                "objc2-core-foundation",
                "sys-locale",
                "iana-time-zone",
                "sysinfo",
            ],
            True,
            ("_CF", "_kCF"),
        ),
        (
            "ApplicationServices",
            "/System/Library/Frameworks/ApplicationServices.framework/Versions/A/ApplicationServices",
            [],
            True,
            ("_CG", "_kCG", "_GetCurrentProcess", "_TransformProcessType", "_SetFrontProcess"),
        ),
        (
            "Foundation",
            "/System/Library/Frameworks/Foundation.framework/Versions/C/Foundation",
            [],
            True,
            ("_NSGetUncaughtExceptionHandler", "_NSSetUncaughtExceptionHandler", "_NSLog"),
        ),
        (
            "AppKit",
            "/System/Library/Frameworks/AppKit.framework/Versions/C/AppKit",
            [],
            True,
            ("_NSApplicationLoad", "_NSApplicationMain", "_NSBeep"),
        ),
        (
            "IOKit",
            "/System/Library/Frameworks/IOKit.framework/Versions/A/IOKit",
            ["objc2-io-kit", "sysinfo"],
            False,
            ("_IO", "_kIO"),
        ),
        (
            "Security",
            "/System/Library/Frameworks/Security.framework/Versions/A/Security",
            ["security-framework-sys", "security-framework"],
            False,
            ("_Sec", "_kSec", "_errSec", "_Authorization", "_SSL", "_CMS", "_CM", "_CSSM", "_MDS"),
        ),
        (
            "ServiceManagement",
            "/System/Library/Frameworks/ServiceManagement.framework/Versions/A/ServiceManagement",
            ["security-framework"],
            True,
            ("_SM", "_kSM"),
        ),
        (
            "SystemConfiguration",
            "/System/Library/Frameworks/SystemConfiguration.framework/Versions/A/SystemConfiguration",
            ["system-configuration-sys", "system-configuration"],
            False,
            ("_SC", "_kSC", "_CN"),
        ),
    ]

    for fw_name, install_name, crate_list, check_workspace, prefixes in framework_specs:
        cdirs = [
            os.path.join(vendor_crates, c)
            for c in crate_list
            if os.path.isdir(os.path.join(vendor_crates, c))
        ]
        raw_syms = set()
        for cdir in cdirs:
            raw_syms.update(
                extract_extern_symbols_from_tree(cdir, exclude_substrings=non_apple_os_excludes)
            )
        if check_workspace:
            raw_syms.update(src_macos_syms)
        fw_syms = {s for s in raw_syms if s.startswith(prefixes)}
        tbd_out = os.path.join(fw_dir, f"{fw_name}.framework", f"{fw_name}.tbd")
        write_tbd_v4(
            tbd_out,
            install_name,
            fw_syms,
            format_yaml_license_header(cdirs, include_workspace_notice=check_workspace),
        )
        print(f"  Generated {fw_name}.framework/{fw_name}.tbd ({len(fw_syms)} symbols)")

