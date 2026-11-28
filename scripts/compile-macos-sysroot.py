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

"""Assemble built/macos-sysroot strictly from vendored and workspace sources.

Inputs (100% local repository / toolchain files, zero network or /tmp inputs):
- vendor/macos-minimal-sdk/src/usr/include and src/x86_64/libSystem.s
- vendor/macos-minimal-sdk-patches/ (upstream Apple open-source header additions)
- vendor/ctb-vendored/vendor/ and src/ (and rustc's rust-src if installed) for
  extern "C" symbol names exported by dynamic library / framework link stubs,
  retaining full original copyright and license notices from every source crate.
"""

import os
import re
import shutil
import subprocess
import sys

script_dir = os.path.dirname(os.path.realpath(__file__))
workspace_root = os.path.realpath(os.path.join(script_dir, ".."))
os.chdir(workspace_root)

sdk_root = os.path.join(workspace_root, "vendor/macos-minimal-sdk")
sdk_include = os.path.join(sdk_root, "src/usr/include")
sdk_libsystem_s = os.path.join(sdk_root, "src/x86_64/libSystem.s")
patches_root = os.path.join(workspace_root, "vendor/macos-minimal-sdk-patches")
vendor_crates = os.path.join(workspace_root, "vendor/ctb-vendored/vendor")
sysroot = os.path.join(workspace_root, "built/macos-sysroot")

if not os.path.isdir(sdk_include) or not os.path.isfile(sdk_libsystem_s):
    sys.exit(
        f"error: vendor/macos-minimal-sdk is missing expected files ({sdk_include}, {sdk_libsystem_s})"
    )

if os.path.lexists(sysroot):
    print(f"Cleaning existing macOS sysroot at {sysroot}...")
    if os.path.islink(sysroot) or not os.path.isdir(sysroot):
        os.unlink(sysroot)
    else:
        shutil.rmtree(sysroot)

inc_dir = os.path.join(sysroot, "usr/include")
lib_dir = os.path.join(sysroot, "usr/lib")
fw_dir = os.path.join(sysroot, "System/Library/Frameworks")
lic_dir = os.path.join(sysroot, "licenses")
os.makedirs(lib_dir, exist_ok=True)
os.makedirs(fw_dir, exist_ok=True)
os.makedirs(lic_dir, exist_ok=True)

print(f"1. Copying headers from {sdk_include} into {inc_dir}...")
shutil.copytree(sdk_include, inc_dir, dirs_exist_ok=True, symlinks=True)

# pthread/sched.h in macos-minimal-sdk provides <sched.h> (_SCHED_H_); copy
# verbatim so full original copyright/license header is preserved intact.
pthread_sched = os.path.join(inc_dir, "pthread/sched.h")
top_sched = os.path.join(inc_dir, "sched.h")
if os.path.isfile(pthread_sched) and not os.path.lexists(top_sched):
    shutil.copy2(pthread_sched, top_sched)


def copy_tree_contents(src_sub, dst_sub):
    if not os.path.isdir(src_sub):
        return 0
    os.makedirs(dst_sub, exist_ok=True)
    count = 0
    for root, dirs, files in os.walk(src_sub):
        rel = os.path.relpath(root, src_sub)
        target_root = dst_sub if rel == "." else os.path.join(dst_sub, rel)
        os.makedirs(target_root, exist_ok=True)
        for d in dirs:
            os.makedirs(os.path.join(target_root, d), exist_ok=True)
        for f in files:
            src_f = os.path.join(root, f)
            dst_f = os.path.join(target_root, f)
            # Do not overwrite headers already provided (and patched for standalone
            # cross-compilation, such as machine/_types.h and sys/cdefs.h) by
            # vendor/macos-minimal-sdk.
            if os.path.lexists(dst_f):
                continue
            shutil.copy2(src_f, dst_f)
            count += 1
    return count


if os.path.isdir(patches_root):
    print(f"2. Overlaying headers from {patches_root}...")
    overlay_dir_mappings = [
        ("xnu/osfmk/mach", "mach"),
        ("xnu/osfmk/machine", "machine"),
        ("xnu/osfmk/i386", "i386"),
        ("xnu/bsd/sys", "sys"),
        ("xnu/bsd/net", "net"),
        ("xnu/bsd/netinet", "netinet"),
        ("xnu/bsd/netinet6", "netinet6"),
        ("xnu/bsd/arpa", "arpa"),
        ("xnu/bsd/machine", "machine"),
        ("xnu/bsd/i386", "i386"),
        ("Libc/include", ""),
        ("usr/include", ""),
    ]
    for patch_sub, inc_sub in overlay_dir_mappings:
        src_p = os.path.join(patches_root, patch_sub)
        dst_p = inc_dir if not inc_sub else os.path.join(inc_dir, inc_sub)
        copy_tree_contents(src_p, dst_p)

    # Libm Intel fenv.h (prefer Source/Intel/fenv.h over PPC/i386 wrapper Source/fenv.h)
    fenv_intel = os.path.join(patches_root, "Libm/Source/Intel/fenv.h")
    fenv_generic = os.path.join(patches_root, "Libm/Source/fenv.h")
    if os.path.isfile(fenv_intel):
        shutil.copy2(fenv_intel, os.path.join(inc_dir, "fenv.h"))
    elif os.path.isfile(fenv_generic):
        shutil.copy2(fenv_generic, os.path.join(inc_dir, "fenv.h"))

    # Libinfo netdb.h
    netdb_patch = os.path.join(patches_root, "Libinfo/lookup.subproj/netdb.h")
    if os.path.isfile(netdb_patch):
        shutil.copy2(netdb_patch, os.path.join(inc_dir, "netdb.h"))

# Ensure machine/_limits.h exists for !__DARWIN_UNIX03 (10.4 Tiger) builds
machine_limits_priv = os.path.join(inc_dir, "machine", "_limits.h")
if not os.path.exists(machine_limits_priv):
    os.makedirs(os.path.dirname(machine_limits_priv), exist_ok=True)
    with open(machine_limits_priv, "w", encoding="utf-8") as fp:
        fp.write(
            "// SPDX-License-Identifier: CC0-1.0\n"
            "#ifndef _BSD_MACHINE__LIMITS_H_\n"
            "#define _BSD_MACHINE__LIMITS_H_\n"
            "#define __DARWIN_CLK_TCK 100\n"
            "#endif\n"
        )

# Preserve all SDK & patch license/readme files inside built/macos-sysroot/licenses/
for src_repo, label in [(sdk_root, "macos-minimal-sdk"), (patches_root, "macos-minimal-sdk-patches")]:
    if not os.path.isdir(src_repo):
        continue
    for root, dirs, files in os.walk(src_repo):
        dirs[:] = [d for d in dirs if d != ".git"]
        for f in files:
            upper = f.upper()
            if "LICENSE" in upper or "COPYING" in upper or "README" in upper or "COPYRIGHT" in upper:
                rel = os.path.relpath(os.path.join(root, f), src_repo)
                dst_lic = os.path.join(lic_dir, label, rel)
                os.makedirs(os.path.dirname(dst_lic), exist_ok=True)
                shutil.copy2(os.path.join(root, f), dst_lic)


COMMENT_RE = re.compile(r"//[^\n]*|/\*[\s\S]*?\*/")
EXTERN_OPEN_RE = re.compile(r'(?:unsafe\s+)?extern\s+"(?:C(?:-unwind)?|system)"\s*\{')
LINK_NAME_RE = re.compile(r'link_name\s*=\s*"([^"]+)"')
ITEM_DECL_RE = re.compile(
    r"\b(?:fn|static(?:\s+mut)?)\s+(?:r#)?([A-Za-z_][A-Za-z0-9_]*)\b"
)
VALID_MACHO_SYM_RE = re.compile(r"^[A-Za-z_.$][A-Za-z0-9_.$]*$")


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


def format_yaml_license_header(crate_dirs, include_workspace_notice=False):
    lines = [
        "# Generated at build time by scripts/compile-macos-sysroot.py from local vendored",
        "# FFI declarations. Original copyright and license notices of the source crates:",
        "#",
    ]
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
        # `--- !tapi-tbd` must appear at byte 0 for LLVM identify_magic() to
        # classify the file as `file_magic::tapi_file`.
        fp.write("--- !tapi-tbd\n")
        fp.write(license_comment)
        fp.write("tbd-version:     4\n")
        fp.write("targets:         [ i386-macos, x86_64-macos ]\n")
        fp.write(f"install-name:    '{install_name}'\n")
        if current_version:
            fp.write(f"current-version: {current_version}\n")
        if sorted_syms:
            fp.write("exports:\n")
            fp.write("  - targets:         [ i386-macos, x86_64-macos ]\n")
            fp.write("    symbols:         [\n")
            for idx, sym in enumerate(sorted_syms):
                comma = "," if idx + 1 < len(sorted_syms) else ""
                fp.write(f"      '{sym}'{comma}\n")
            fp.write("    ]\n")
        fp.write("...\n")


print("3. Extracting FFI symbols from vendored crates and compiling libSystem.B.dylib...")

non_apple_os_Excludes = (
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

extra_libsystem_syms = {
    # C / compiler runtime symbols exported by libSystem.B.dylib (<assert.h> and
    # libsystem_c atexit ABI) referenced by C crates such as aws-lc-sys, plus
    # base Darwin 8 (10.4 Tiger) unsuffixed POSIX/Mach symbols called by our
    # legacy 32-bit compatibility shim and startup stub.
    "___assert_rtn",
    "___cxa_atexit",
    "___cxa_finalize",
    "___cxa_finalize_ranges",
    "___keymgr_dwarf2_register_sections",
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
    "_acl_get_file",
    "_acl_set_file",
    "_acl_delete_def_file",
    "_mach_init_routine",
    "__cthread_init_routine",
    "_thread_get_state",
    "_mach_thread_self",
    "_mach_port_deallocate",
    "_valloc",
    "_arc4random",
    "_vsyslog",
}
for cdir in libsystem_crate_dirs:
    extra_libsystem_syms.update(
        extract_extern_symbols_from_tree(cdir, exclude_substrings=non_apple_os_Excludes)
    )
extra_libsystem_syms.update(
    extract_extern_symbols_from_tree(
        os.path.join(workspace_root, "src"),
        exclude_substrings=("windows", "x11_client"),
    )
)

# Also scan rust-src standard library / unwind if installed in the active rustc sysroot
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
            extra_libsystem_syms.update(
                extract_extern_symbols_from_tree(full_sub, exclude_substrings=non_apple_os_Excludes)
            )
    if os.path.isdir(rust_lib_root):
        rust_src_dirs.append(rust_lib_root)
except Exception:
    pass

# Read existing symbols from vendor/macos-minimal-sdk/src/x86_64/libSystem.s
with open(sdk_libsystem_s, "r", encoding="utf-8") as fp:
    base_libsystem_asm = fp.read()

existing_libsystem_syms = set(
    re.findall(r"^\.global\s+([^\s]+)", base_libsystem_asm, flags=re.MULTILINE)
)

# Exclude symbols belonging to separate dylibs/frameworks so two-level namespace stays exact
separate_prefixes = (
    "_CF",
    "_kCF",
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

# LLVM lowers `pow(10.0, x)` and `sin`/`cos` pairs on Darwin 10.9+ targets to
# libSystem math intrinsics not declared in Rust `extern "C"` blocks.
extra_libsystem_syms.update(
    {
        "___exp10",
        "___exp10f",
        "___sincos_stret",
        "___sincosf_stret",
    }
)

added_libsystem_syms = sorted(
    s
    for s in (extra_libsystem_syms - existing_libsystem_syms - linker_synthesized_syms)
    if not s.startswith(separate_prefixes)
)

# Save full license attribution for libSystem stub additions into built/macos-sysroot/licenses/
libsystem_notice_path = os.path.join(lic_dir, "libSystem-stub-sources-LICENSES.txt")
with open(libsystem_notice_path, "w", encoding="utf-8") as fp:
    fp.write(
        format_yaml_license_header(
            libsystem_crate_dirs + rust_src_dirs, include_workspace_notice=True
        )
    )

combined_asm_path = os.path.join(lib_dir, "libSystem.combined.s")
with open(combined_asm_path, "w", encoding="utf-8") as fp:
    fp.write(base_libsystem_asm)
    if not base_libsystem_asm.endswith("\n"):
        fp.write("\n")
    fp.write("\n// Additional libSystem symbol stubs extracted from vendored Rust crates\n")
    fp.write("// (see licenses/libSystem-stub-sources-LICENSES.txt for full license texts)\n")
    for sym in added_libsystem_syms:
        fp.write(f".global {sym}\n{sym}:\n")

libsystem_dylib = os.path.join(lib_dir, "libSystem.B.dylib")
subprocess.run(
    [
        "clang",
        "-dynamiclib",
        "--target=x86_64-apple-macos10.14",
        "-fuse-ld=lld",
        "-nostdlib",
        "-Wl,-install_name,/usr/lib/libSystem.B.dylib",
        "-Wl,-compatibility_version,1.0.0",
        "-Wl,-current_version,1292.100.5",
        "-o",
        libsystem_dylib,
        combined_asm_path,
    ],
    check=True,
)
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

libsystem_license_header = format_yaml_license_header(
    libsystem_crate_dirs + rust_src_dirs, include_workspace_notice=True
)
all_libsystem_syms = (existing_libsystem_syms | set(added_libsystem_syms)) - linker_synthesized_syms
write_tbd_v4(
    os.path.join(lib_dir, "libSystem.B.tbd"),
    "/usr/lib/libSystem.B.dylib",
    all_libsystem_syms,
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

# On Mac OS X 10.4–10.5, DWARF `_Unwind_*` routines live in `/usr/lib/libgcc_s.1.dylib`
# (and 10.6–10.14 keep `/usr/lib/libgcc_s.1.dylib` as a re-export stub to libSystem).
gcc_s_syms = {
    "__Unwind_RaiseException",
    "__Unwind_Resume",
    "__Unwind_DeleteException",
    "__Unwind_GetIP",
    "__Unwind_GetLanguageSpecificData",
    "__Unwind_GetRegionStart",
    "__Unwind_SetGR",
    "__Unwind_SetIP",
    "__Unwind_Backtrace",
    "__Unwind_GetCFA",
    "__Unwind_GetDataRelBase",
    "__Unwind_GetTextRelBase",
    "___register_frame",
}
write_tbd_v4(
    os.path.join(lib_dir, "libgcc_s.1.tbd"),
    "/usr/lib/libgcc_s.1.dylib",
    gcc_s_syms,
    format_yaml_license_header(rust_src_dirs, include_workspace_notice=True),
)
os.symlink("libgcc_s.1.tbd", os.path.join(lib_dir, "libgcc_s.tbd"))

print(
    f"Compiled libSystem.B.dylib + .tbd ({len(existing_libsystem_syms)} SDK + {len(added_libsystem_syms)} FFI symbols)"
)

print("4. Generating .tbd v4 stubs for open-source macOS libraries and frameworks...")

# 4a. /usr/lib/{libobjc.A, libiconv.2, libbsm.0, libresolv.9}.tbd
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
objc_syms = set()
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
    format_yaml_license_header(objc_crate_dirs),
)
os.symlink("libobjc.A.tbd", os.path.join(lib_dir, "libobjc.tbd"))

libc_dir = os.path.join(vendor_crates, "libc")
nix_dir = os.path.join(vendor_crates, "nix")
libc_apple_syms = extract_extern_symbols_from_tree(
    os.path.join(libc_dir, "src/unix/bsd/apple")
)
nix_syms = extract_extern_symbols_from_tree(nix_dir, exclude_substrings=non_apple_os_Excludes)

iconv_syms = {
    s for s in libc_apple_syms if s.startswith(("_iconv", "_libiconv"))
}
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
    s for s in (libc_apple_syms | nix_syms) if s.startswith(("_audit_", "_au_"))
}
write_tbd_v4(
    os.path.join(lib_dir, "libbsm.0.tbd"),
    "/usr/lib/libbsm.0.dylib",
    bsm_syms,
    format_yaml_license_header([libc_dir, nix_dir]),
)
os.symlink("libbsm.0.tbd", os.path.join(lib_dir, "libbsm.tbd"))

resolv_syms = {
    s for s in libc_apple_syms if s.startswith(("_res_", "_dn_"))
}
write_tbd_v4(
    os.path.join(lib_dir, "libresolv.9.tbd"),
    "/usr/lib/libresolv.9.dylib",
    resolv_syms,
    format_yaml_license_header([libc_dir]),
)
os.symlink("libresolv.9.tbd", os.path.join(lib_dir, "libresolv.tbd"))

# 4b. System/Library/Frameworks/*.framework/*.tbd (all open-source Apple frameworks)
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

src_macos_syms = extract_extern_symbols_from_tree(
    os.path.join(workspace_root, "src"),
    exclude_substrings=("windows", "x11_client"),
)

for fw_name, install_name, crate_list, check_workspace, prefixes in framework_specs:
    cdirs = [
        os.path.join(vendor_crates, c)
        for c in crate_list
        if os.path.isdir(os.path.join(vendor_crates, c))
    ]
    raw_syms = set()
    for cdir in cdirs:
        raw_syms.update(extract_extern_symbols_from_tree(cdir, exclude_substrings=non_apple_os_Excludes))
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

print("5. Compiling 32-bit Darwin 8 startup stubs and legacy polyfill archive...")
macos_support_dir = os.path.join(workspace_root, "src/build_support/macos")
i386_cc_flags = [
    "clang",
    "--target=i386-apple-macosx10.4.0",
    "-march=pentium-m",
    "-msse2",
    "-mdynamic-no-pic",
    "-femulated-tls",
    f"--sysroot={sysroot}",
    "-Qunused-arguments",
]
subprocess.run(
    i386_cc_flags
    + [
        "-c",
        os.path.join(macos_support_dir, "crt1_i386.S"),
        "-o",
        os.path.join(lib_dir, "crt1_i386.o"),
    ],
    check=True,
)
subprocess.run(
    i386_cc_flags
    + [
        "-O2",
        "-c",
        os.path.join(macos_support_dir, "crt1_runtime.c"),
        "-o",
        os.path.join(lib_dir, "crt1_runtime_i386.o"),
    ],
    check=True,
)
shim_obj = os.path.join(lib_dir, "darwin_legacy_shim.o")
shim_a = os.path.join(lib_dir, "libctb_darwin_legacy_shim.a")
subprocess.run(
    i386_cc_flags
    + [
        "-O2",
        "-Wall",
        "-Wextra",
        "-Wno-unused-parameter",
        "-c",
        os.path.join(macos_support_dir, "darwin_legacy_shim.c"),
        "-o",
        shim_obj,
    ],
    check=True,
)
subprocess.run(["llvm-ar", "rcs", shim_a, shim_obj], check=True)
os.remove(shim_obj)
print("  Compiled crt1_i386.o, crt1_runtime_i386.o, and libctb_darwin_legacy_shim.a")

# Create lightweight symlink overlay of rust-src fixing Rust 1.92's 64-bit-only
# `as i64` cast in `library/std/src/sys/pal/unix/sync/condvar.rs` on 32-bit Apple.
if rust_src_dirs:
    orig_rust_src = rust_src_dirs[0]
    overlay_rust_src = os.path.join(sysroot, "rust-src")
    patched_rel = "library/std/src/sys/pal/unix/sync/condvar.rs"
    patched_parts = patched_rel.split("/")

    def build_symlink_overlay(src_dir, dst_dir, depth):
        os.makedirs(dst_dir, exist_ok=True)
        branch_name = patched_parts[depth] if depth < len(patched_parts) else None
        for entry in os.listdir(src_dir):
            s_path = os.path.join(src_dir, entry)
            d_path = os.path.join(dst_dir, entry)
            if entry == branch_name:
                if depth == len(patched_parts) - 1:
                    with open(s_path, "r", encoding="utf-8") as rfp:
                        src_text = rfp.read()
                    patched_text = src_text.replace(
                        "const MAX_DURATION: Duration = Duration::from_nanos(u64::MAX);",
                        "const MAX_DURATION: Duration = if core::mem::size_of::<libc::time_t>() < 8 {\n"
                        "            Duration::from_secs(i32::MAX as u64)\n"
                        "        } else {\n"
                        "            Duration::from_nanos(u64::MAX)\n"
                        "        };",
                    ).replace(
                        "tv_sec: dur.as_secs() as i64,\n            tv_nsec: dur.subsec_nanos() as i64,",
                        "tv_sec: dur.as_secs() as libc::time_t,\n            tv_nsec: dur.subsec_nanos() as libc::c_long,",
                    )
                    with open(d_path, "w", encoding="utf-8") as wfp:
                        wfp.write(patched_text)
                else:
                    build_symlink_overlay(s_path, d_path, depth + 1)
            else:
                os.symlink(s_path, d_path)

    build_symlink_overlay(orig_rust_src, overlay_rust_src, 0)
    print(f"  Generated 32-bit Apple rust-src overlay at {overlay_rust_src}")

print(f"macOS sysroot ready at {sysroot}")
