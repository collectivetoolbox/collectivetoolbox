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

"""Assemble a GPL-compatible macOS cross-compilation sysroot at built/macos-sysroot.

Inputs (100% local repository / toolchain files, zero APSL inputs, zero network):
- vendor/freebsd-sysroot/ (BSD-2/3-Clause & Apache-2.0 WITH LLVM-exception C/POSIX/BSD headers)
- vendor/macos-minimal-sdk-cleaned/ (GPL-compatible cleaned Darwin headers & compiler-rt stub list)
- vendor/macos-minimal-sdk-patches/ (>6-line Darwin-adapted headers retaining full
  upstream FreeBSD/LLVM/libc copyright and license headers, organized 1-to-1 by upstream root)
- vendor/macos-minimal-sdk-additions/ (first-party AGPL-3.0-or-later Darwin glue headers)
- vendor/ctb-vendored/vendor/ and src/ (and rustc's rust-src if installed) for
  extern "C" symbol names exported by dynamic library / framework link stubs,
  retaining full original copyright and license notices from every source.
- src/build_support/macos/ (AGPL-3.0-or-later Darwin 8 i386 startup & compatibility shim)
"""

import json
import os
import re
import shutil
import struct
import subprocess
import sys

script_dir = os.path.dirname(os.path.realpath(__file__))
workspace_root = os.path.realpath(os.path.join(script_dir, ".."))
os.chdir(workspace_root)

freebsd_root = os.path.join(workspace_root, "vendor/freebsd-sysroot")
freebsd_include = os.path.join(freebsd_root, "usr/include")
cleaned_sdk_root = os.path.join(workspace_root, "vendor/macos-minimal-sdk-cleaned")
cleaned_sdk_src = os.path.join(cleaned_sdk_root, "src")
cleaned_sdk_include = os.path.join(cleaned_sdk_src, "usr/include")
patches_root = os.path.join(workspace_root, "vendor/macos-minimal-sdk-patches")
patches_fbsd_include = os.path.join(patches_root, "freebsd-sysroot/usr/include")
patches_cleaned_include = os.path.join(patches_root, "macos-minimal-sdk-cleaned/src/usr/include")
additions_root = os.path.join(workspace_root, "vendor/macos-minimal-sdk-additions")
additions_include = os.path.join(additions_root, "usr/include")
vendor_crates = os.path.join(workspace_root, "vendor/ctb-vendored/vendor")
sysroot = os.path.join(workspace_root, "built/macos-sysroot")

for req_dir in (
    freebsd_include,
    cleaned_sdk_include,
    patches_fbsd_include,
    patches_cleaned_include,
    additions_include,
):
    if not os.path.isdir(req_dir):
        sys.exit(f"error: required sysroot input directory missing: {req_dir}")

PATCH_NOTICE = "/* Patched for Collective Toolbox (under this file's existing license). */\n"


def split_provenance_and_active(text):
    marker = "// End provenance source\n"
    if marker in text:
        prefix, active = text.rsplit(marker, 1)
        return prefix + marker, active
    return "", text


def insert_patch_notice(prov_prefix, active):
    if prov_prefix:
        return prov_prefix + PATCH_NOTICE + active
    stripped = active.lstrip("\n")
    leading_newlines = active[: len(active) - len(stripped)]
    if stripped.startswith("/*"):
        end_idx = stripped.find("*/")
        if end_idx != -1:
            nl_idx = stripped.find("\n", end_idx)
            if nl_idx != -1:
                pos = nl_idx + 1
                return leading_newlines + stripped[:pos] + PATCH_NOTICE + stripped[pos:]
    if stripped.startswith("//"):
        lines = stripped.splitlines(keepends=True)
        idx = 0
        while idx < len(lines) and lines[idx].lstrip().startswith("//"):
            idx += 1
        return (
            leading_newlines
            + "".join(lines[:idx])
            + "// Patched for Collective Toolbox (under this file's existing license).\n"
            + "".join(lines[idx:])
        )
    return PATCH_NOTICE + active


def patch_header_file(path, label, replacements=(), regex_replacements=(), append_text=""):
    with open(path, "r", encoding="utf-8") as fp:
        raw = fp.read()
    prov_prefix, active = split_provenance_and_active(raw)
    for old, new in replacements:
        if old not in active:
            raise RuntimeError(
                f"patch_header_file({label}): expected snippet not found:\n{old!r}"
            )
        active = active.replace(old, new, 1)
    for pattern, repl in regex_replacements:
        updated, count = re.subn(pattern, repl, active, flags=re.MULTILINE)
        if count == 0:
            raise RuntimeError(
                f"patch_header_file({label}): expected regex not matched: {pattern!r}"
            )
        active = updated
    if append_text:
        if not active.endswith("\n"):
            active += "\n"
        active += append_text
    with open(path, "w", encoding="utf-8") as fp:
        fp.write(insert_patch_notice(prov_prefix, active))


# Small (<=6-line) surgical Darwin ABI adjustments to FreeBSD/LLVM headers
SURGICAL_FREEBSD_PATCHES = [
    (
        "assert.h",
        [
            ("__assert(__func__", "__assert_rtn(__func__"),
            (
                "void __assert(const char *, const char *, int, const char *) __dead2;",
                "void __assert_rtn(const char *, const char *, int, const char *) __dead2;",
            ),
        ],
        [],
        "",
    ),
    (
        "sys/_clock_id.h",
        [
            (
                "#define CLOCK_MONOTONIC\t\t4\n"
                "#define CLOCK_UPTIME_FAST\t8",
                "#define CLOCK_MONOTONIC_RAW\t4\n"
                "#define CLOCK_MONOTONIC\t\t6\n"
                "#define CLOCK_UPTIME_RAW\t8\n"
                "#define CLOCK_UPTIME_FAST\t8",
            ),
            (
                "#define CLOCK_THREAD_CPUTIME_ID\t14\n"
                "#define\tCLOCK_PROCESS_CPUTIME_ID 15",
                "#define\tCLOCK_PROCESS_CPUTIME_ID 12\n"
                "#define CLOCK_THREAD_CPUTIME_ID\t16",
            ),
        ],
        [],
        "",
    ),
    (
        "sys/_sigset.h",
        [
            (
                "typedef struct __sigset {\n"
                "\t__uint32_t __bits[_SIG_WORDS];\n"
                "} __sigset_t;",
                "typedef __uint32_t __sigset_t;",
            ),
        ],
        [],
        "",
    ),
    (
        "x86/_limits.h",
        [("#define\t__MINSIGSTKSZ\t(512 * 4)", "#define\t__MINSIGSTKSZ\t32768")],
        [],
        "",
    ),
    (
        "sys/syslimits.h",
        [
            ("#define\tNGROUPS_MAX\t \t 1023", "#define\tNGROUPS_MAX\t\t   16"),
            ("#define\tOPEN_MAX\t\t   64", "#define\tOPEN_MAX\t\t10240"),
        ],
        [],
        "",
    ),
    (
        "wchar.h",
        [
            ("#include <_ctype.h>\n", ""),
            ("#define\twcwidth(_c)\t__wcwidth(_c)\n", ""),
        ],
        [],
        "",
    ),
    (
        "x86/signal.h",
        [
            ("struct __sigset sc_mask;", "__sigset_t sc_mask;"),
            ("typedef long sig_atomic_t;", "typedef int sig_atomic_t;"),
            (
                "struct __sigset sc_mask;\t/* signal mask to restore */",
                "__sigset_t sc_mask;\t/* signal mask to restore */",
            ),
            (
                "#endif /* __amd64__ */",
                "#endif /* __amd64__ */\n\n"
                "#if defined(__aarch64__) || defined(__arm64__) || defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__)\n"
                "typedef int sig_atomic_t;\n"
                "#endif",
            ),
        ],
        [],
        "",
    ),
    (
        "x86/ucontext.h",
        [],
        [],
        "/* Apple arm64 & ppc mcontext_t pointer typedefs (matching vendored libc crate, MIT OR Apache-2.0). */\n"
        "#if defined(__aarch64__) || defined(__arm64__)\n"
        "struct __darwin_mcontext64;\n"
        "typedef struct __darwin_mcontext64 *mcontext_t;\n"
        "#elif defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__)\n"
        "struct __darwin_mcontext;\n"
        "typedef struct __darwin_mcontext *mcontext_t;\n"
        "#endif\n",
    ),
    (
        "x86/float.h",
        [
            (
                "#define LDBL_MANT_DIG\t64",
                "#if defined(__aarch64__) || defined(__arm64__) || defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__)\n"
                "#define LDBL_MANT_DIG\t__LDBL_MANT_DIG__\n"
                "#define LDBL_EPSILON\t__LDBL_EPSILON__\n"
                "#define LDBL_DIG\t__LDBL_DIG__\n"
                "#define LDBL_MIN_EXP\t__LDBL_MIN_EXP__\n"
                "#define LDBL_MIN\t__LDBL_MIN__\n"
                "#define LDBL_MIN_10_EXP\t__LDBL_MIN_10_EXP__\n"
                "#define LDBL_MAX_EXP\t__LDBL_MAX_EXP__\n"
                "#define LDBL_MAX\t__LDBL_MAX__\n"
                "#define LDBL_MAX_10_EXP\t__LDBL_MAX_10_EXP__\n"
                "#if __ISO_C_VISIBLE >= 2011\n"
                "#define\tLDBL_TRUE_MIN\t__LDBL_DENORM_MIN__\n"
                "#define\tLDBL_DECIMAL_DIG __LDBL_DECIMAL_DIG__\n"
                "#define\tLDBL_HAS_SUBNORM __LDBL_HAS_DENORM__\n"
                "#endif\n"
                "#else\n"
                "#define LDBL_MANT_DIG\t64",
            ),
            (
                "#define\tLDBL_HAS_SUBNORM 1\n#endif /* __ISO_C_VISIBLE >= 2011 */",
                "#define\tLDBL_HAS_SUBNORM 1\n#endif /* __ISO_C_VISIBLE >= 2011 */\n#endif",
            ),
        ],
        [],
        "",
    ),
    (
        "unistd.h",
        [
            ("#define\t_SC_XOPEN_XCU_VERSION\t117 /* user */", "#define\t_SC_XOPEN_XCU_VERSION\t121 /* user */"),
            ("#define\t_SC_PHYS_PAGES\t\t121", "#define\t_SC_PHYS_PAGES\t\t200"),
            (
                "int\t getgrouplist(const char *, gid_t, gid_t *, int *);",
                "int\t getgrouplist(const char *, int, int *, int *);",
            ),
            ("int\t initgroups(const char *, gid_t);", "int\t initgroups(const char *, int);"),
        ],
        [],
        "",
    ),
    (
        "sys/random.h",
        [
            (
                "ssize_t getrandom(void *buf, size_t buflen, unsigned int flags);",
                "ssize_t getrandom(void *buf, size_t buflen, unsigned int flags);\n"
                "int getentropy(void *buf, size_t buflen);",
            )
        ],
        [],
        "",
    ),
    (
        "x86/setjmp.h",
        [
            (
                "#define\t_JBLEN\t12",
                "#if defined(__aarch64__) || defined(__arm64__)\n"
                "#define\t_JBLEN\t28\n"
                "#elif defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__)\n"
                "#define\t_JBLEN\t192\n"
                "#else\n"
                "#define\t_JBLEN\t20\n"
                "#endif",
            )
        ],
        [],
        "",
    ),
    (
        "sys/cdefs.h",
        [
            (
                '#define __DARWIN_SUF_64_BIT_INO_T "$INODE64"\n'
                "#if defined(__i386__) && __DARWIN_UNIX03",
                "#ifdef __ELF__\n"
                '#define __DARWIN_SYM_PREFIX ""\n'
                "#else\n"
                '#define __DARWIN_SYM_PREFIX "_"\n'
                "#endif\n"
                "#if defined(__aarch64__) || defined(__arm64__)\n"
                '#define __DARWIN_SUF_64_BIT_INO_T ""\n'
                '#define __DARWIN_SUF_1050 ""\n'
                "#else\n"
                '#define __DARWIN_SUF_64_BIT_INO_T "$INODE64"\n'
                '#define __DARWIN_SUF_1050 "$1050"\n'
                "#endif\n"
                "#if (defined(__i386__) || defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__)) && __DARWIN_UNIX03",
            ),
            (
                '#define __DARWIN_ALIAS(sym) __asm("_" __STRING(sym) __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_ALIAS_C(sym) __asm("_" __STRING(sym) __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_ALIAS_I(sym) __asm("_" __STRING(sym) __DARWIN_SUF_64_BIT_INO_T __DARWIN_SUF_UNIX03)\n'
                "#if defined(__i386__) || defined(__x86_64__)\n"
                '#define __DARWIN_INODE64(sym) __asm("_" __STRING(sym) __DARWIN_SUF_64_BIT_INO_T)\n'
                "#else\n"
                "#define __DARWIN_INODE64(sym)\n"
                "#endif\n"
                '#define __DARWIN_1050(sym) __asm("_" __STRING(sym) "$1050")\n'
                '#define __DARWIN_1050ALIAS(sym) __asm("_" __STRING(sym) "$1050" __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_1050ALIAS_C(sym) __asm("_" __STRING(sym) "$1050" __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_1050ALIAS_I(sym) __asm("_" __STRING(sym) "$1050" __DARWIN_SUF_64_BIT_INO_T __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_1050INODE64(sym) __asm("_" __STRING(sym) "$1050" __DARWIN_SUF_64_BIT_INO_T)\n'
                '#define __DARWIN_EXTSN(sym) __asm("_" __STRING(sym) "$DARWIN_EXTSN")\n'
                '#define __DARWIN_EXTSN_C(sym) __asm("_" __STRING(sym) "$DARWIN_EXTSN")',
                '#define __DARWIN_ALIAS(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_ALIAS_C(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_ALIAS_I(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_64_BIT_INO_T __DARWIN_SUF_UNIX03)\n'
                "#if defined(__i386__) || defined(__x86_64__) || defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__)\n"
                '#define __DARWIN_INODE64(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_64_BIT_INO_T)\n'
                "#else\n"
                "#define __DARWIN_INODE64(sym)\n"
                "#endif\n"
                '#define __DARWIN_1050(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_1050)\n'
                '#define __DARWIN_1050ALIAS(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_1050 __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_1050ALIAS_C(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_1050 __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_1050ALIAS_I(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_1050 __DARWIN_SUF_64_BIT_INO_T __DARWIN_SUF_UNIX03)\n'
                '#define __DARWIN_1050INODE64(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) __DARWIN_SUF_1050 __DARWIN_SUF_64_BIT_INO_T)\n'
                '#define __DARWIN_EXTSN(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) "$DARWIN_EXTSN")\n'
                '#define __DARWIN_EXTSN_C(sym) __asm(__DARWIN_SYM_PREFIX __STRING(sym) "$DARWIN_EXTSN")',
            ),
        ],
        [],
        "",
    ),
    (
        "sys/select.h",
        [
            ("typedef\tunsigned long\t__fd_mask;", "typedef\t__int32_t\t__fd_mask;"),
            (
                "#define\t__fdset_mask(n)\t((__fd_mask)1 << ((n) % _NFDBITS))",
                "#define\t__fdset_mask(n)\t((__uint32_t)1 << ((n) % _NFDBITS))",
            ),
        ],
        [],
        "",
    ),
    (
        "sys/socket.h",
        [
            ("#define\tSO_NOSIGPIPE\t0x00000800", "#define\tSO_NOSIGPIPE\t0x1022"),
            ("#define\tAF_INET6\t28", "#define\tAF_INET6\t30"),
            ("#define\tMSG_NOSIGNAL\t 0x00020000", "#define\tMSG_NOSIGNAL\t 0x00080000"),
        ],
        [],
        "",
    ),
    (
        "netdb.h",
        [
            ("#define\th_errno (*__h_errno())", "extern int h_errno;"),
            ("#define\tAI_NUMERICSERV\t0x00000008", "#define\tAI_NUMERICSERV\t0x00001000"),
            ("#define\tNI_NUMERICSCOPE\t0x00000020", "#define\tNI_NUMERICSCOPE\t0x00000100"),
            (
                "int\t\tgetnameinfo(const struct sockaddr *, socklen_t, char *,\n"
                "\t\t\t    size_t, char *, size_t, int);",
                "int\t\tgetnameinfo(const struct sockaddr *, socklen_t, char *,\n"
                "\t\t\t    socklen_t, char *, socklen_t, int);",
            ),
        ],
        [],
        "",
    ),
    (
        "TargetConditionals.h",
        [
            (
                "#define TARGET_CPU_PPC          0",
                "#define TARGET_CPU_PPC          (defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__))",
            ),
            (
                "#define TARGET_RT_LITTLE_ENDIAN 1\n"
                "#define TARGET_RT_BIG_ENDIAN    0",
                "#ifdef __BIG_ENDIAN__\n"
                "#define TARGET_RT_LITTLE_ENDIAN 0\n"
                "#define TARGET_RT_BIG_ENDIAN    1\n"
                "#else\n"
                "#define TARGET_RT_LITTLE_ENDIAN 1\n"
                "#define TARGET_RT_BIG_ENDIAN    0\n"
                "#endif",
            ),
        ],
        [],
        "",
    ),
    (
        "llvm-libc-types/fenv_t.h",
        [
            ("#elif defined(__x86_64__)", "#elif defined(__x86_64__) || defined(__i386__)"),
            (
                "#elif defined(__riscv)",
                "#elif defined(__riscv) || defined(__ppc__) || defined(__powerpc__) || defined(__POWERPC__)",
            ),
        ],
        [],
        "",
    ),
    (
        "fenv.h",
        [
            (
                "extern const fenv_t _FE_DFL_ENV;\n"
                "#undef FE_DFL_ENV\n"
                "#define FE_DFL_ENV (&_FE_DFL_ENV)",
                "extern const fenv_t _FE_DFL_ENV;\n"
                "#undef FE_DFL_ENV\n"
                "#define FE_DFL_ENV (&_FE_DFL_ENV)\n"
                "extern const fenv_t _FE_DFL_DISABLE_DENORMS_ENV;\n"
                "#define FE_DFL_DISABLE_DENORMS_ENV (&_FE_DFL_DISABLE_DENORMS_ENV)",
            )
        ],
        [],
        "",
    ),
]


def apply_surgical_patches(target_inc_dir, patches_list):
    for rel_path, repls, regex_repls, append_txt in patches_list:
        patch_header_file(
            os.path.join(target_inc_dir, rel_path),
            rel_path,
            replacements=repls,
            regex_replacements=regex_repls,
            append_text=append_txt,
        )


if os.path.lexists(sysroot):
    print(f"Cleaning existing macOS sysroot at {sysroot} (preserving unchanged rust-src)...")
    if os.path.islink(sysroot) or not os.path.isdir(sysroot):
        os.unlink(sysroot)
    else:
        for entry in os.listdir(sysroot):
            if entry == "rust-src":
                continue
            ep = os.path.join(sysroot, entry)
            if os.path.islink(ep) or not os.path.isdir(ep):
                os.unlink(ep)
            else:
                shutil.rmtree(ep)

inc_dir = os.path.join(sysroot, "usr/include")
lib_dir = os.path.join(sysroot, "usr/lib")
fw_dir = os.path.join(sysroot, "System/Library/Frameworks")
lic_dir = os.path.join(sysroot, "licenses")
os.makedirs(lib_dir, exist_ok=True)
os.makedirs(fw_dir, exist_ok=True)
os.makedirs(lic_dir, exist_ok=True)

print(f"1. Copying base BSD/POSIX headers from {freebsd_include} into {inc_dir}...")
shutil.copytree(freebsd_include, inc_dir, dirs_exist_ok=True, symlinks=True)

print("2. Copying licenses and provenance manifests into built/macos-sysroot/licenses/...")
freebsd_lic_dst = os.path.join(lic_dir, "freebsd-sysroot")
os.makedirs(freebsd_lic_dst, exist_ok=True)
freebsd_share_lic = os.path.join(freebsd_root, "share/licenses")
if os.path.isdir(freebsd_share_lic):
    shutil.copytree(
        freebsd_share_lic,
        os.path.join(freebsd_lic_dst, "share/licenses"),
        dirs_exist_ok=True,
    )
for manifest_name in ("header-provenance.json", "reviewed-manifest.json"):
    m_src = os.path.join(freebsd_root, manifest_name)
    if os.path.isfile(m_src):
        shutil.copy2(m_src, os.path.join(freebsd_lic_dst, manifest_name))


def extract_leading_notice(file_path):
    with open(file_path, "r", encoding="utf-8", errors="replace") as fp:
        lines = fp.readlines()
    out = []
    in_block = False
    for ln in lines[:80]:
        s = ln.strip()
        if not out and not s:
            continue
        if in_block:
            out.append(ln.rstrip("\n"))
            if "*/" in s:
                in_block = False
            continue
        if s.startswith("/*"):
            out.append(ln.rstrip("\n"))
            if "*/" not in s:
                in_block = True
            continue
        if s.startswith("//") or s.startswith("#"):
            out.append(ln.rstrip("\n"))
            continue
        break
    return "\n".join(out).strip()


cleaned_notices = [
    "Copyright and license notices of files used from vendor/macos-minimal-sdk-cleaned/",
    "====================================================================================",
    "",
]
for root, dirs, files in os.walk(cleaned_sdk_root):
    dirs.sort()
    for f in sorted(files):
        full = os.path.join(root, f)
        if not os.path.isfile(full):
            continue
        rel = os.path.relpath(full, cleaned_sdk_root)
        notice = extract_leading_notice(full)
        cleaned_notices.append(f"--- {rel} ---")
        cleaned_notices.append(notice if notice else "(no header comment)")
        cleaned_notices.append("")

with open(
    os.path.join(lic_dir, "macos-minimal-sdk-cleaned-NOTICES.txt"),
    "w",
    encoding="utf-8",
) as fp:
    fp.write("\n".join(cleaned_notices))

print("3. Overlaying cleaned Darwin headers, patches, and first-party additions...")

cleaned_overlay_relpaths = [
    "glob.h",
    "langinfo.h",
    "strhash.h",
    "arm/_limits.h",
    "arm/_param.h",
    "arm/_types.h",
    "bsm/audit.h",
    "i386/_types.h",
    "libkern/arm/OSByteOrder.h",
    "sys/rbtree.h",
]
for sub_dir in ("dispatch", "os"):
    sub_full = os.path.join(cleaned_sdk_include, sub_dir)
    for root, _, files in os.walk(sub_full):
        for f in sorted(files):
            cleaned_overlay_relpaths.append(
                os.path.relpath(os.path.join(root, f), cleaned_sdk_include)
            )

for rel in sorted(set(cleaned_overlay_relpaths)):
    src_f = os.path.join(cleaned_sdk_include, rel)
    dst_f = os.path.join(inc_dir, rel)
    os.makedirs(os.path.dirname(dst_f), exist_ok=True)
    shutil.copy2(src_f, dst_f)

shutil.copy2(
    os.path.join(cleaned_sdk_src, "availability.h"),
    os.path.join(inc_dir, "Availability.h"),
)

# Overlay >6-line patched upstream headers from vendor/macos-minimal-sdk-patches/
shutil.copytree(patches_fbsd_include, inc_dir, dirs_exist_ok=True, symlinks=True)
shutil.copytree(patches_cleaned_include, inc_dir, dirs_exist_ok=True, symlinks=True)

# Overlay first-party AGPL-3 headers from vendor/macos-minimal-sdk-additions/
shutil.copytree(additions_include, inc_dir, dirs_exist_ok=True, symlinks=True)

# Apply small (<=6-line) surgical Darwin ABI adjustments to remaining FreeBSD headers
apply_surgical_patches(inc_dir, SURGICAL_FREEBSD_PATCHES)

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

print("7. Compiling 32-bit Darwin 8 startup stubs and legacy polyfill archive...")
macos_support_dir = os.path.join(workspace_root, "src/build_support/macos")
i386_cc_flags = [
    "clang",
    "--target=i386-apple-macosx10.4.0",
    "-march=pentium-m",
    "-msse2",
    "-mdynamic-no-pic",
    "-femulated-tls",
    "-fno-builtin",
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

ppc_cc_flags = [
    "clang",
    "--target=powerpc-unknown-linux-gnu",
    *PPC_DARWIN_CC_FLAGS,
    "-fno-builtin",
    f"--sysroot={sysroot}",
    "-Qunused-arguments",
]
subprocess.run(
    ppc_cc_flags
    + [
        "-c",
        os.path.join(macos_support_dir, "crt1_ppc.S"),
        "-o",
        os.path.join(lib_dir, "crt1_ppc.o"),
    ],
    check=True,
)
subprocess.run(
    ppc_cc_flags
    + [
        "-O2",
        "-c",
        os.path.join(macos_support_dir, "crt1_runtime.c"),
        "-o",
        os.path.join(lib_dir, "crt1_runtime_ppc.o"),
    ],
    check=True,
)
ppc_shim_objs = []
for src_name, obj_name in (
    ("darwin_legacy_shim.c", "darwin_legacy_shim_ppc.o"),
    ("ppc_darwin_callbacks.c", "ppc_darwin_callbacks_ppc.o"),
    ("ppc_rhapsody_shim.c", "ppc_rhapsody_shim_ppc.o"),
):
    out_obj = os.path.join(lib_dir, obj_name)
    subprocess.run(
        ppc_cc_flags
        + [
            "-O2",
            "-Wall",
            "-Wextra",
            "-Wno-unused-parameter",
            "-c",
            os.path.join(macos_support_dir, src_name),
            "-o",
            out_obj,
        ],
        check=True,
    )
    ppc_shim_objs.append(out_obj)

if rust_src_dirs:
    libunwind_root = os.path.join(rust_src_dirs[0], "src/llvm-project/libunwind")
    libunwind_src = os.path.join(libunwind_root, "src")
    libunwind_inc = os.path.join(libunwind_root, "include")
    libunwind_lic = os.path.join(libunwind_root, "LICENSE.TXT")
    if os.path.isdir(libunwind_src) and os.path.isdir(libunwind_inc):
        if os.path.isfile(libunwind_lic):
            shutil.copy2(
                libunwind_lic,
                os.path.join(lic_dir, "llvm-libunwind-LICENSE.txt"),
            )
        prefix_hdr = os.path.join(macos_support_dir, "ppc_libunwind_prefix.h")
        common_unw = [
            f"-I{macos_support_dir}",
            f"-I{libunwind_inc}",
            f"-I{libunwind_src}",
            "-include",
            prefix_hdr,
            "-DNDEBUG",
            "-O2",
        ]
        cxx_unw_obj = os.path.join(lib_dir, "ppc_libunwind_cxx.o")
        subprocess.run(
            [
                "clang++",
                "--target=powerpc-unknown-linux-gnu",
                *PPC_DARWIN_CC_FLAGS,
                f"--sysroot={sysroot}",
                "-Qunused-arguments",
                "-nostdinc++",
                "-std=c++17",
                "-fno-exceptions",
                "-fno-rtti",
                "-funwind-tables",
                *common_unw,
                "-c",
                os.path.join(libunwind_src, "libunwind.cpp"),
                "-o",
                cxx_unw_obj,
            ],
            check=True,
        )
        ppc_shim_objs.append(cxx_unw_obj)
        for c_unw in ("UnwindLevel1.c", "UnwindLevel1-gcc-ext.c"):
            c_unw_obj = os.path.join(lib_dir, f"ppc_{c_unw}.o")
            subprocess.run(
                ppc_cc_flags
                + [
                    "-std=c99",
                    "-fexceptions",
                    "-funwind-tables",
                    *common_unw,
                    "-c",
                    os.path.join(libunwind_src, c_unw),
                    "-o",
                    c_unw_obj,
                ],
                check=True,
            )
            ppc_shim_objs.append(c_unw_obj)
        for s_unw in ("UnwindRegistersRestore.S", "UnwindRegistersSave.S"):
            s_unw_obj = os.path.join(lib_dir, f"ppc_{s_unw}.o")
            subprocess.run(
                ppc_cc_flags
                + [
                    *common_unw,
                    "-c",
                    os.path.join(libunwind_src, s_unw),
                    "-o",
                    s_unw_obj,
                ],
                check=True,
            )
            ppc_shim_objs.append(s_unw_obj)

ppc_shim_a = os.path.join(lib_dir, "libctb_darwin_legacy_shim_ppc.a")
subprocess.run(["llvm-ar", "rcs", ppc_shim_a, *ppc_shim_objs], check=True)
for obj_p in ppc_shim_objs:
    os.remove(obj_p)
print("  Compiled crt1_ppc.o, crt1_runtime_ppc.o, and libctb_darwin_legacy_shim_ppc.a")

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
                    existing_text = None
                    if os.path.isfile(d_path) and not os.path.islink(d_path):
                        with open(d_path, "r", encoding="utf-8") as efp:
                            existing_text = efp.read()
                    if existing_text != patched_text:
                        if os.path.lexists(d_path):
                            os.unlink(d_path)
                        with open(d_path, "w", encoding="utf-8") as wfp:
                            wfp.write(patched_text)
                else:
                    if os.path.islink(d_path):
                        os.unlink(d_path)
                    build_symlink_overlay(s_path, d_path, depth + 1)
            else:
                if os.path.islink(d_path) and os.readlink(d_path) == s_path:
                    continue
                if os.path.lexists(d_path):
                    if os.path.islink(d_path) or not os.path.isdir(d_path):
                        os.unlink(d_path)
                    else:
                        shutil.rmtree(d_path)
                os.symlink(s_path, d_path)

    build_symlink_overlay(orig_rust_src, overlay_rust_src, 0)
    print(f"  Generated 32-bit Apple rust-src overlay at {overlay_rust_src}")

print(f"macOS sysroot ready at {sysroot}")

# From llvm/LICENSE.TXT:
#
# ```
# ==============================================================================
# The LLVM Project is under the Apache License v2.0 with LLVM Exceptions:
# ==============================================================================
#
#                                  Apache License
#                            Version 2.0, January 2004
#                         http://www.apache.org/licenses/
#
#     TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION
#
#     1. Definitions.
#
#       "License" shall mean the terms and conditions for use, reproduction,
#       and distribution as defined by Sections 1 through 9 of this document.
#
#       "Licensor" shall mean the copyright owner or entity authorized by
#       the copyright owner that is granting the License.
#
#       "Legal Entity" shall mean the union of the acting entity and all
#       other entities that control, are controlled by, or are under common
#       control with that entity. For the purposes of this definition,
#       "control" means (i) the power, direct or indirect, to cause the
#       direction or management of such entity, whether by contract or
#       otherwise, or (ii) ownership of fifty percent (50%) or more of the
#       outstanding shares, or (iii) beneficial ownership of such entity.
#
#       "You" (or "Your") shall mean an individual or Legal Entity
#       exercising permissions granted by this License.
#
#       "Source" form shall mean the preferred form for making modifications,
#       including but not limited to software source code, documentation
#       source, and configuration files.
#
#       "Object" form shall mean any form resulting from mechanical
#       transformation or translation of a Source form, including but
#       not limited to compiled object code, generated documentation,
#       and conversions to other media types.
#
#       "Work" shall mean the work of authorship, whether in Source or
#       Object form, made available under the License, as indicated by a
#       copyright notice that is included in or attached to the work
#       (an example is provided in the Appendix below).
#
#       "Derivative Works" shall mean any work, whether in Source or Object
#       form, that is based on (or derived from) the Work and for which the
#       editorial revisions, annotations, elaborations, or other modifications
#       represent, as a whole, an original work of authorship. For the purposes
#       of this License, Derivative Works shall not include works that remain
#       separable from, or merely link (or bind by name) to the interfaces of,
#       the Work and Derivative Works thereof.
#
#       "Contribution" shall mean any work of authorship, including
#       the original version of the Work and any modifications or additions
#       to that Work or Derivative Works thereof, that is intentionally
#       submitted to Licensor for inclusion in the Work by the copyright owner
#       or by an individual or Legal Entity authorized to submit on behalf of
#       the copyright owner. For the purposes of this definition, "submitted"
#       means any form of electronic, verbal, or written communication sent
#       to the Licensor or its representatives, including but not limited to
#       communication on electronic mailing lists, source code control systems,
#       and issue tracking systems that are managed by, or on behalf of, the
#       Licensor for the purpose of discussing and improving the Work, but
#       excluding communication that is conspicuously marked or otherwise
#       designated in writing by the copyright owner as "Not a Contribution."
#
#       "Contributor" shall mean Licensor and any individual or Legal Entity
#       on behalf of whom a Contribution has been received by Licensor and
#       subsequently incorporated within the Work.
#
#     2. Grant of Copyright License. Subject to the terms and conditions of
#       this License, each Contributor hereby grants to You a perpetual,
#       worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#       copyright license to reproduce, prepare Derivative Works of,
#       publicly display, publicly perform, sublicense, and distribute the
#       Work and such Derivative Works in Source or Object form.
#
#     3. Grant of Patent License. Subject to the terms and conditions of
#       this License, each Contributor hereby grants to You a perpetual,
#       worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#       (except as stated in this section) patent license to make, have made,
#       use, offer to sell, sell, import, and otherwise transfer the Work,
#       where such license applies only to those patent claims licensable
#       by such Contributor that are necessarily infringed by their
#       Contribution(s) alone or by combination of their Contribution(s)
#       with the Work to which such Contribution(s) was submitted. If You
#       institute patent litigation against any entity (including a
#       cross-claim or counterclaim in a lawsuit) alleging that the Work
#       or a Contribution incorporated within the Work constitutes direct
#       or contributory patent infringement, then any patent licenses
#       granted to You under this License for that Work shall terminate
#       as of the date such litigation is filed.
#
#     4. Redistribution. You may reproduce and distribute copies of the
#       Work or Derivative Works thereof in any medium, with or without
#       modifications, and in Source or Object form, provided that You
#       meet the following conditions:
#
#       (a) You must give any other recipients of the Work or
#           Derivative Works a copy of this License; and
#
#       (b) You must cause any modified files to carry prominent notices
#           stating that You changed the files; and
#
#       (c) You must retain, in the Source form of any Derivative Works
#           that You distribute, all copyright, patent, trademark, and
#           attribution notices from the Source form of the Work,
#           excluding those notices that do not pertain to any part of
#           the Derivative Works; and
#
#       (d) If the Work includes a "NOTICE" text file as part of its
#           distribution, then any Derivative Works that You distribute must
#           include a readable copy of the attribution notices contained
#           within such NOTICE file, excluding those notices that do not
#           pertain to any part of the Derivative Works, in at least one
#           of the following places: within a NOTICE text file distributed
#           as part of the Derivative Works; within the Source form or
#           documentation, if provided along with the Derivative Works; or,
#           within a display generated by the Derivative Works, if and
#           wherever such third-party notices normally appear. The contents
#           of the NOTICE file are for informational purposes only and
#           do not modify the License. You may add Your own attribution
#           notices within Derivative Works that You distribute, alongside
#           or as an addendum to the NOTICE text from the Work, provided
#           that such additional attribution notices cannot be construed
#           as modifying the License.
#
#       You may add Your own copyright statement to Your modifications and
#       may provide additional or different license terms and conditions
#       for use, reproduction, or distribution of Your modifications, or
#       for any such Derivative Works as a whole, provided Your use,
#       reproduction, and distribution of the Work otherwise complies with
#       the conditions stated in this License.
#
#     5. Submission of Contributions. Unless You explicitly state otherwise,
#       any Contribution intentionally submitted for inclusion in the Work
#       by You to the Licensor shall be under the terms and conditions of
#       this License, without any additional terms or conditions.
#       Notwithstanding the above, nothing herein shall supersede or modify
#       the terms of any separate license agreement you may have executed
#       with Licensor regarding such Contributions.
#
#     6. Trademarks. This License does not grant permission to use the trade
#       names, trademarks, service marks, or product names of the Licensor,
#       except as required for reasonable and customary use in describing the
#       origin of the Work and reproducing the content of the NOTICE file.
#
#     7. Disclaimer of Warranty. Unless required by applicable law or
#       agreed to in writing, Licensor provides the Work (and each
#       Contributor provides its Contributions) on an "AS IS" BASIS,
#       WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
#       implied, including, without limitation, any warranties or conditions
#       of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
#       PARTICULAR PURPOSE. You are solely responsible for determining the
#       appropriateness of using or redistributing the Work and assume any
#       risks associated with Your exercise of permissions under this License.
#
#     8. Limitation of Liability. In no event and under no legal theory,
#       whether in tort (including negligence), contract, or otherwise,
#       unless required by applicable law (such as deliberate and grossly
#       negligent acts) or agreed to in writing, shall any Contributor be
#       liable to You for damages, including any direct, indirect, special,
#       incidental, or consequential damages of any character arising as a
#       result of this License or out of the use or inability to use the
#       Work (including but not limited to damages for loss of goodwill,
#       work stoppage, computer failure or malfunction, or any and all
#       other commercial damages or losses), even if such Contributor
#       has been advised of the possibility of such damages.
#
#     9. Accepting Warranty or Additional Liability. While redistributing
#       the Work or Derivative Works thereof, You may choose to offer,
#       and charge a fee for, acceptance of support, warranty, indemnity,
#       or other liability obligations and/or rights consistent with this
#       License. However, in accepting such obligations, You may act only
#       on Your own behalf and on Your sole responsibility, not on behalf
#       of any other Contributor, and only if You agree to indemnify,
#       defend, and hold each Contributor harmless for any liability
#       incurred by, or claims asserted against, such Contributor by reason
#       of your accepting any such warranty or additional liability.
#
#     END OF TERMS AND CONDITIONS
#
#     APPENDIX: How to apply the Apache License to your work.
#
#       To apply the Apache License to your work, attach the following
#       boilerplate notice, with the fields enclosed by brackets "[]"
#       replaced with your own identifying information. (Don't include
#       the brackets!)  The text should be enclosed in the appropriate
#       comment syntax for the file format. We also recommend that a
#       file or class name and description of purpose be included on the
#       same "printed page" as the copyright notice for easier
#       identification within third-party archives.
#
#     Copyright [yyyy] [name of copyright owner]
#
#     Licensed under the Apache License, Version 2.0 (the "License");
#     you may not use this file except in compliance with the License.
#     You may obtain a copy of the License at
#
#        http://www.apache.org/licenses/LICENSE-2.0
#
#     Unless required by applicable law or agreed to in writing, software
#     distributed under the License is distributed on an "AS IS" BASIS,
#     WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
#     See the License for the specific language governing permissions and
#     limitations under the License.
#
#
# ---- LLVM Exceptions to the Apache 2.0 License ----
#
# As an exception, if, as a result of your compiling your source code, portions
# of this Software are embedded into an Object form of such source code, you
# may redistribute such embedded portions in such Object form without complying
# with the conditions of Sections 4(a), 4(b) and 4(d) of the License.
#
# In addition, if you combine or link compiled forms of this Software with
# software that is licensed under the GPLv2 ("Combined Software") and if a
# court of competent jurisdiction determines that the patent provision (Section
# 3), the indemnity provision (Section 9) or other Section of the License
# conflicts with the conditions of the GPLv2, you may retroactively and
# prospectively choose to deem waived or otherwise exclude such Section(s) of
# the License, but only in their entirety and only with respect to the Combined
# Software.
#
# ==============================================================================
# Software from third parties included in the LLVM Project:
# ==============================================================================
# The LLVM Project contains third party software which is under different license
# terms. All such code will be identified clearly using at least one of two
# mechanisms:
# 1) It will be in a separate directory tree with its own `LICENSE.txt` or
#    `LICENSE` file at the top containing the specific license and restrictions
#    which apply to that software, or
# 2) It will contain specific license and restriction terms at the top of every
#    file.
#
# ==============================================================================
# Legacy LLVM License (https://llvm.org/docs/DeveloperPolicy.html#legacy):
# ==============================================================================
# University of Illinois/NCSA
# Open Source License
#
# Copyright (c) 2003-2019 University of Illinois at Urbana-Champaign.
# All rights reserved.
#
# Developed by:
#
#     LLVM Team
#
#     University of Illinois at Urbana-Champaign
#
#     http://llvm.org
#
# Permission is hereby granted, free of charge, to any person obtaining a copy of
# this software and associated documentation files (the "Software"), to deal with
# the Software without restriction, including without limitation the rights to
# use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
# of the Software, and to permit persons to whom the Software is furnished to do
# so, subject to the following conditions:
#
#     * Redistributions of source code must retain the above copyright notice,
#       this list of conditions and the following disclaimers.
#
#     * Redistributions in binary form must reproduce the above copyright notice,
#       this list of conditions and the following disclaimers in the
#       documentation and/or other materials provided with the distribution.
#
#     * Neither the names of the LLVM Team, University of Illinois at
#       Urbana-Champaign, nor the names of its contributors may be used to
#       endorse or promote products derived from this Software without specific
#       prior written permission.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
# FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL THE
# CONTRIBUTORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS WITH THE
# SOFTWARE.
#
# ```
#
# From llvm/libc/LICENSE.TXT:
#
# ```
# ==============================================================================
# The LLVM Project is under the Apache License v2.0 with LLVM Exceptions:
# ==============================================================================
#
#                                  Apache License
#                            Version 2.0, January 2004
#                         http://www.apache.org/licenses/
#
#     TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION
#
#     1. Definitions.
#
#       "License" shall mean the terms and conditions for use, reproduction,
#       and distribution as defined by Sections 1 through 9 of this document.
#
#       "Licensor" shall mean the copyright owner or entity authorized by
#       the copyright owner that is granting the License.
#
#       "Legal Entity" shall mean the union of the acting entity and all
#       other entities that control, are controlled by, or are under common
#       control with that entity. For the purposes of this definition,
#       "control" means (i) the power, direct or indirect, to cause the
#       direction or management of such entity, whether by contract or
#       otherwise, or (ii) ownership of fifty percent (50%) or more of the
#       outstanding shares, or (iii) beneficial ownership of such entity.
#
#       "You" (or "Your") shall mean an individual or Legal Entity
#       exercising permissions granted by this License.
#
#       "Source" form shall mean the preferred form for making modifications,
#       including but not limited to software source code, documentation
#       source, and configuration files.
#
#       "Object" form shall mean any form resulting from mechanical
#       transformation or translation of a Source form, including but
#       not limited to compiled object code, generated documentation,
#       and conversions to other media types.
#
#       "Work" shall mean the work of authorship, whether in Source or
#       Object form, made available under the License, as indicated by a
#       copyright notice that is included in or attached to the work
#       (an example is provided in the Appendix below).
#
#       "Derivative Works" shall mean any work, whether in Source or Object
#       form, that is based on (or derived from) the Work and for which the
#       editorial revisions, annotations, elaborations, or other modifications
#       represent, as a whole, an original work of authorship. For the purposes
#       of this License, Derivative Works shall not include works that remain
#       separable from, or merely link (or bind by name) to the interfaces of,
#       the Work and Derivative Works thereof.
#
#       "Contribution" shall mean any work of authorship, including
#       the original version of the Work and any modifications or additions
#       to that Work or Derivative Works thereof, that is intentionally
#       submitted to Licensor for inclusion in the Work by the copyright owner
#       or by an individual or Legal Entity authorized to submit on behalf of
#       the copyright owner. For the purposes of this definition, "submitted"
#       means any form of electronic, verbal, or written communication sent
#       to the Licensor or its representatives, including but not limited to
#       communication on electronic mailing lists, source code control systems,
#       and issue tracking systems that are managed by, or on behalf of, the
#       Licensor for the purpose of discussing and improving the Work, but
#       excluding communication that is conspicuously marked or otherwise
#       designated in writing by the copyright owner as "Not a Contribution."
#
#       "Contributor" shall mean Licensor and any individual or Legal Entity
#       on behalf of whom a Contribution has been received by Licensor and
#       subsequently incorporated within the Work.
#
#     2. Grant of Copyright License. Subject to the terms and conditions of
#       this License, each Contributor hereby grants to You a perpetual,
#       worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#       copyright license to reproduce, prepare Derivative Works of,
#       publicly display, publicly perform, sublicense, and distribute the
#       Work and such Derivative Works in Source or Object form.
#
#     3. Grant of Patent License. Subject to the terms and conditions of
#       this License, each Contributor hereby grants to You a perpetual,
#       worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#       (except as stated in this section) patent license to make, have made,
#       use, offer to sell, sell, import, and otherwise transfer the Work,
#       where such license applies only to those patent claims licensable
#       by such Contributor that are necessarily infringed by their
#       Contribution(s) alone or by combination of their Contribution(s)
#       with the Work to which such Contribution(s) was submitted. If You
#       institute patent litigation against any entity (including a
#       cross-claim or counterclaim in a lawsuit) alleging that the Work
#       or a Contribution incorporated within the Work constitutes direct
#       or contributory patent infringement, then any patent licenses
#       granted to You under this License for that Work shall terminate
#       as of the date such litigation is filed.
#
#     4. Redistribution. You may reproduce and distribute copies of the
#       Work or Derivative Works thereof in any medium, with or without
#       modifications, and in Source or Object form, provided that You
#       meet the following conditions:
#
#       (a) You must give any other recipients of the Work or
#           Derivative Works a copy of this License; and
#
#       (b) You must cause any modified files to carry prominent notices
#           stating that You changed the files; and
#
#       (c) You must retain, in the Source form of any Derivative Works
#           that You distribute, all copyright, patent, trademark, and
#           attribution notices from the Source form of the Work,
#           excluding those notices that do not pertain to any part of
#           the Derivative Works; and
#
#       (d) If the Work includes a "NOTICE" text file as part of its
#           distribution, then any Derivative Works that You distribute must
#           include a readable copy of the attribution notices contained
#           within such NOTICE file, excluding those notices that do not
#           pertain to any part of the Derivative Works, in at least one
#           of the following places: within a NOTICE text file distributed
#           as part of the Derivative Works; within the Source form or
#           documentation, if provided along with the Derivative Works; or,
#           within a display generated by the Derivative Works, if and
#           wherever such third-party notices normally appear. The contents
#           of the NOTICE file are for informational purposes only and
#           do not modify the License. You may add Your own attribution
#           notices within Derivative Works that You distribute, alongside
#           or as an addendum to the NOTICE text from the Work, provided
#           that such additional attribution notices cannot be construed
#           as modifying the License.
#
#       You may add Your own copyright statement to Your modifications and
#       may provide additional or different license terms and conditions
#       for use, reproduction, or distribution of Your modifications, or
#       for any such Derivative Works as a whole, provided Your use,
#       reproduction, and distribution of the Work otherwise complies with
#       the conditions stated in this License.
#
#     5. Submission of Contributions. Unless You explicitly state otherwise,
#       any Contribution intentionally submitted for inclusion in the Work
#       by You to the Licensor shall be under the terms and conditions of
#       this License, without any additional terms or conditions.
#       Notwithstanding the above, nothing herein shall supersede or modify
#       the terms of any separate license agreement you may have executed
#       with Licensor regarding such Contributions.
#
#     6. Trademarks. This License does not grant permission to use the trade
#       names, trademarks, service marks, or product names of the Licensor,
#       except as required for reasonable and customary use in describing the
#       origin of the Work and reproducing the content of the NOTICE file.
#
#     7. Disclaimer of Warranty. Unless required by applicable law or
#       agreed to in writing, Licensor provides the Work (and each
#       Contributor provides its Contributions) on an "AS IS" BASIS,
#       WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
#       implied, including, without limitation, any warranties or conditions
#       of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
#       PARTICULAR PURPOSE. You are solely responsible for determining the
#       appropriateness of using or redistributing the Work and assume any
#       risks associated with Your exercise of permissions under this License.
#
#     8. Limitation of Liability. In no event and under no legal theory,
#       whether in tort (including negligence), contract, or otherwise,
#       unless required by applicable law (such as deliberate and grossly
#       negligent acts) or agreed to in writing, shall any Contributor be
#       liable to You for damages, including any direct, indirect, special,
#       incidental, or consequential damages of any character arising as a
#       result of this License or out of the use or inability to use the
#       Work (including but not limited to damages for loss of goodwill,
#       work stoppage, computer failure or malfunction, or any and all
#       other commercial damages or losses), even if such Contributor
#       has been advised of the possibility of such damages.
#
#     9. Accepting Warranty or Additional Liability. While redistributing
#       the Work or Derivative Works thereof, You may choose to offer,
#       and charge a fee for, acceptance of support, warranty, indemnity,
#       or other liability obligations and/or rights consistent with this
#       License. However, in accepting such obligations, You may act only
#       on Your own behalf and on Your sole responsibility, not on behalf
#       of any other Contributor, and only if You agree to indemnify,
#       defend, and hold each Contributor harmless for any liability
#       incurred by, or claims asserted against, such Contributor by reason
#       of your accepting any such warranty or additional liability.
#
#     END OF TERMS AND CONDITIONS
#
#     APPENDIX: How to apply the Apache License to your work.
#
#       To apply the Apache License to your work, attach the following
#       boilerplate notice, with the fields enclosed by brackets "[]"
#       replaced with your own identifying information. (Don't include
#       the brackets!)  The text should be enclosed in the appropriate
#       comment syntax for the file format. We also recommend that a
#       file or class name and description of purpose be included on the
#       same "printed page" as the copyright notice for easier
#       identification within third-party archives.
#
#     Copyright [yyyy] [name of copyright owner]
#
#     Licensed under the Apache License, Version 2.0 (the "License");
#     you may not use this file except in compliance with the License.
#     You may obtain a copy of the License at
#
#        http://www.apache.org/licenses/LICENSE-2.0
#
#     Unless required by applicable law or agreed to in writing, software
#     distributed under the License is distributed on an "AS IS" BASIS,
#     WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
#     See the License for the specific language governing permissions and
#     limitations under the License.
#
#
# ---- LLVM Exceptions to the Apache 2.0 License ----
#
# As an exception, if, as a result of your compiling your source code, portions
# of this Software are embedded into an Object form of such source code, you
# may redistribute such embedded portions in such Object form without complying
# with the conditions of Sections 4(a), 4(b) and 4(d) of the License.
#
# In addition, if you combine or link compiled forms of this Software with
# software that is licensed under the GPLv2 ("Combined Software") and if a
# court of competent jurisdiction determines that the patent provision (Section
# 3), the indemnity provision (Section 9) or other Section of the License
# conflicts with the conditions of the GPLv2, you may retroactively and
# prospectively choose to deem waived or otherwise exclude such Section(s) of
# the License, but only in their entirety and only with respect to the Combined
# Software.
#
# ==============================================================================
# Software from third parties included in the LLVM Project:
# ==============================================================================
# The LLVM Project contains third party software which is under different license
# terms. All such code will be identified clearly using at least one of two
# mechanisms:
# 1) It will be in a separate directory tree with its own `LICENSE.txt` or
#    `LICENSE` file at the top containing the specific license and restrictions
#    which apply to that software, or
# 2) It will contain specific license and restriction terms at the top of every
#    file.
#
# ==============================================================================
# Legacy LLVM License (https://llvm.org/docs/DeveloperPolicy.html#legacy):
# ==============================================================================
# University of Illinois/NCSA
# Open Source License
#
# Copyright (c) 2007-2019 University of Illinois at Urbana-Champaign.
# All rights reserved.
#
# Developed by:
#
#     LLVM Team
#
#     University of Illinois at Urbana-Champaign
#
#     http://llvm.org
#
# Permission is hereby granted, free of charge, to any person obtaining a copy of
# this software and associated documentation files (the "Software"), to deal with
# the Software without restriction, including without limitation the rights to
# use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
# of the Software, and to permit persons to whom the Software is furnished to do
# so, subject to the following conditions:
#
#     * Redistributions of source code must retain the above copyright notice,
#       this list of conditions and the following disclaimers.
#
#     * Redistributions in binary form must reproduce the above copyright notice,
#       this list of conditions and the following disclaimers in the
#       documentation and/or other materials provided with the distribution.
#
#     * Neither the names of the LLVM Team, University of Illinois at
#       Urbana-Champaign, nor the names of its contributors may be used to
#       endorse or promote products derived from this Software without specific
#       prior written permission.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
# FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL THE
# CONTRIBUTORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS WITH THE
# SOFTWARE.
# ```
#
# From llvm/clang/LICENSE.TXT:
#
# ```
# ==============================================================================
# The LLVM Project is under the Apache License v2.0 with LLVM Exceptions:
# ==============================================================================
#
#                                  Apache License
#                            Version 2.0, January 2004
#                         http://www.apache.org/licenses/
#
#     TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION
#
#     1. Definitions.
#
#       "License" shall mean the terms and conditions for use, reproduction,
#       and distribution as defined by Sections 1 through 9 of this document.
#
#       "Licensor" shall mean the copyright owner or entity authorized by
#       the copyright owner that is granting the License.
#
#       "Legal Entity" shall mean the union of the acting entity and all
#       other entities that control, are controlled by, or are under common
#       control with that entity. For the purposes of this definition,
#       "control" means (i) the power, direct or indirect, to cause the
#       direction or management of such entity, whether by contract or
#       otherwise, or (ii) ownership of fifty percent (50%) or more of the
#       outstanding shares, or (iii) beneficial ownership of such entity.
#
#       "You" (or "Your") shall mean an individual or Legal Entity
#       exercising permissions granted by this License.
#
#       "Source" form shall mean the preferred form for making modifications,
#       including but not limited to software source code, documentation
#       source, and configuration files.
#
#       "Object" form shall mean any form resulting from mechanical
#       transformation or translation of a Source form, including but
#       not limited to compiled object code, generated documentation,
#       and conversions to other media types.
#
#       "Work" shall mean the work of authorship, whether in Source or
#       Object form, made available under the License, as indicated by a
#       copyright notice that is included in or attached to the work
#       (an example is provided in the Appendix below).
#
#       "Derivative Works" shall mean any work, whether in Source or Object
#       form, that is based on (or derived from) the Work and for which the
#       editorial revisions, annotations, elaborations, or other modifications
#       represent, as a whole, an original work of authorship. For the purposes
#       of this License, Derivative Works shall not include works that remain
#       separable from, or merely link (or bind by name) to the interfaces of,
#       the Work and Derivative Works thereof.
#
#       "Contribution" shall mean any work of authorship, including
#       the original version of the Work and any modifications or additions
#       to that Work or Derivative Works thereof, that is intentionally
#       submitted to Licensor for inclusion in the Work by the copyright owner
#       or by an individual or Legal Entity authorized to submit on behalf of
#       the copyright owner. For the purposes of this definition, "submitted"
#       means any form of electronic, verbal, or written communication sent
#       to the Licensor or its representatives, including but not limited to
#       communication on electronic mailing lists, source code control systems,
#       and issue tracking systems that are managed by, or on behalf of, the
#       Licensor for the purpose of discussing and improving the Work, but
#       excluding communication that is conspicuously marked or otherwise
#       designated in writing by the copyright owner as "Not a Contribution."
#
#       "Contributor" shall mean Licensor and any individual or Legal Entity
#       on behalf of whom a Contribution has been received by Licensor and
#       subsequently incorporated within the Work.
#
#     2. Grant of Copyright License. Subject to the terms and conditions of
#       this License, each Contributor hereby grants to You a perpetual,
#       worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#       copyright license to reproduce, prepare Derivative Works of,
#       publicly display, publicly perform, sublicense, and distribute the
#       Work and such Derivative Works in Source or Object form.
#
#     3. Grant of Patent License. Subject to the terms and conditions of
#       this License, each Contributor hereby grants to You a perpetual,
#       worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#       (except as stated in this section) patent license to make, have made,
#       use, offer to sell, sell, import, and otherwise transfer the Work,
#       where such license applies only to those patent claims licensable
#       by such Contributor that are necessarily infringed by their
#       Contribution(s) alone or by combination of their Contribution(s)
#       with the Work to which such Contribution(s) was submitted. If You
#       institute patent litigation against any entity (including a
#       cross-claim or counterclaim in a lawsuit) alleging that the Work
#       or a Contribution incorporated within the Work constitutes direct
#       or contributory patent infringement, then any patent licenses
#       granted to You under this License for that Work shall terminate
#       as of the date such litigation is filed.
#
#     4. Redistribution. You may reproduce and distribute copies of the
#       Work or Derivative Works thereof in any medium, with or without
#       modifications, and in Source or Object form, provided that You
#       meet the following conditions:
#
#       (a) You must give any other recipients of the Work or
#           Derivative Works a copy of this License; and
#
#       (b) You must cause any modified files to carry prominent notices
#           stating that You changed the files; and
#
#       (c) You must retain, in the Source form of any Derivative Works
#           that You distribute, all copyright, patent, trademark, and
#           attribution notices from the Source form of the Work,
#           excluding those notices that do not pertain to any part of
#           the Derivative Works; and
#
#       (d) If the Work includes a "NOTICE" text file as part of its
#           distribution, then any Derivative Works that You distribute must
#           include a readable copy of the attribution notices contained
#           within such NOTICE file, excluding those notices that do not
#           pertain to any part of the Derivative Works, in at least one
#           of the following places: within a NOTICE text file distributed
#           as part of the Derivative Works; within the Source form or
#           documentation, if provided along with the Derivative Works; or,
#           within a display generated by the Derivative Works, if and
#           wherever such third-party notices normally appear. The contents
#           of the NOTICE file are for informational purposes only and
#           do not modify the License. You may add Your own attribution
#           notices within Derivative Works that You distribute, alongside
#           or as an addendum to the NOTICE text from the Work, provided
#           that such additional attribution notices cannot be construed
#           as modifying the License.
#
#       You may add Your own copyright statement to Your modifications and
#       may provide additional or different license terms and conditions
#       for use, reproduction, or distribution of Your modifications, or
#       for any such Derivative Works as a whole, provided Your use,
#       reproduction, and distribution of the Work otherwise complies with
#       the conditions stated in this License.
#
#     5. Submission of Contributions. Unless You explicitly state otherwise,
#       any Contribution intentionally submitted for inclusion in the Work
#       by You to the Licensor shall be under the terms and conditions of
#       this License, without any additional terms or conditions.
#       Notwithstanding the above, nothing herein shall supersede or modify
#       the terms of any separate license agreement you may have executed
#       with Licensor regarding such Contributions.
#
#     6. Trademarks. This License does not grant permission to use the trade
#       names, trademarks, service marks, or product names of the Licensor,
#       except as required for reasonable and customary use in describing the
#       origin of the Work and reproducing the content of the NOTICE file.
#
#     7. Disclaimer of Warranty. Unless required by applicable law or
#       agreed to in writing, Licensor provides the Work (and each
#       Contributor provides its Contributions) on an "AS IS" BASIS,
#       WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
#       implied, including, without limitation, any warranties or conditions
#       of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
#       PARTICULAR PURPOSE. You are solely responsible for determining the
#       appropriateness of using or redistributing the Work and assume any
#       risks associated with Your exercise of permissions under this License.
#
#     8. Limitation of Liability. In no event and under no legal theory,
#       whether in tort (including negligence), contract, or otherwise,
#       unless required by applicable law (such as deliberate and grossly
#       negligent acts) or agreed to in writing, shall any Contributor be
#       liable to You for damages, including any direct, indirect, special,
#       incidental, or consequential damages of any character arising as a
#       result of this License or out of the use or inability to use the
#       Work (including but not limited to damages for loss of goodwill,
#       work stoppage, computer failure or malfunction, or any and all
#       other commercial damages or losses), even if such Contributor
#       has been advised of the possibility of such damages.
#
#     9. Accepting Warranty or Additional Liability. While redistributing
#       the Work or Derivative Works thereof, You may choose to offer,
#       and charge a fee for, acceptance of support, warranty, indemnity,
#       or other liability obligations and/or rights consistent with this
#       License. However, in accepting such obligations, You may act only
#       on Your own behalf and on Your sole responsibility, not on behalf
#       of any other Contributor, and only if You agree to indemnify,
#       defend, and hold each Contributor harmless for any liability
#       incurred by, or claims asserted against, such Contributor by reason
#       of your accepting any such warranty or additional liability.
#
#     END OF TERMS AND CONDITIONS
#
#     APPENDIX: How to apply the Apache License to your work.
#
#       To apply the Apache License to your work, attach the following
#       boilerplate notice, with the fields enclosed by brackets "[]"
#       replaced with your own identifying information. (Don't include
#       the brackets!)  The text should be enclosed in the appropriate
#       comment syntax for the file format. We also recommend that a
#       file or class name and description of purpose be included on the
#       same "printed page" as the copyright notice for easier
#       identification within third-party archives.
#
#     Copyright [yyyy] [name of copyright owner]
#
#     Licensed under the Apache License, Version 2.0 (the "License");
#     you may not use this file except in compliance with the License.
#     You may obtain a copy of the License at
#
#        http://www.apache.org/licenses/LICENSE-2.0
#
#     Unless required by applicable law or agreed to in writing, software
#     distributed under the License is distributed on an "AS IS" BASIS,
#     WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
#     See the License for the specific language governing permissions and
#     limitations under the License.
#
#
# ---- LLVM Exceptions to the Apache 2.0 License ----
#
# As an exception, if, as a result of your compiling your source code, portions
# of this Software are embedded into an Object form of such source code, you
# may redistribute such embedded portions in such Object form without complying
# with the conditions of Sections 4(a), 4(b) and 4(d) of the License.
#
# In addition, if you combine or link compiled forms of this Software with
# software that is licensed under the GPLv2 ("Combined Software") and if a
# court of competent jurisdiction determines that the patent provision (Section
# 3), the indemnity provision (Section 9) or other Section of the License
# conflicts with the conditions of the GPLv2, you may retroactively and
# prospectively choose to deem waived or otherwise exclude such Section(s) of
# the License, but only in their entirety and only with respect to the Combined
# Software.
#
# ==============================================================================
# Software from third parties included in the LLVM Project:
# ==============================================================================
# The LLVM Project contains third party software which is under different license
# terms. All such code will be identified clearly using at least one of two
# mechanisms:
# 1) It will be in a separate directory tree with its own `LICENSE.txt` or
#    `LICENSE` file at the top containing the specific license and restrictions
#    which apply to that software, or
# 2) It will contain specific license and restriction terms at the top of every
#    file.
#
# ==============================================================================
# Legacy LLVM License (https://llvm.org/docs/DeveloperPolicy.html#legacy):
# ==============================================================================
# University of Illinois/NCSA
# Open Source License
#
# Copyright (c) 2007-2019 University of Illinois at Urbana-Champaign.
# All rights reserved.
#
# Developed by:
#
#     LLVM Team
#
#     University of Illinois at Urbana-Champaign
#
#     http://llvm.org
#
# Permission is hereby granted, free of charge, to any person obtaining a copy of
# this software and associated documentation files (the "Software"), to deal with
# the Software without restriction, including without limitation the rights to
# use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies
# of the Software, and to permit persons to whom the Software is furnished to do
# so, subject to the following conditions:
#
#     * Redistributions of source code must retain the above copyright notice,
#       this list of conditions and the following disclaimers.
#
#     * Redistributions in binary form must reproduce the above copyright notice,
#       this list of conditions and the following disclaimers in the
#       documentation and/or other materials provided with the distribution.
#
#     * Neither the names of the LLVM Team, University of Illinois at
#       Urbana-Champaign, nor the names of its contributors may be used to
#       endorse or promote products derived from this Software without specific
#       prior written permission.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
# IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS
# FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.  IN NO EVENT SHALL THE
# CONTRIBUTORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
# LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
# OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS WITH THE
# SOFTWARE.
# ```
#
# From freebsd/COPYRIGHT:
#
# ```
# #	@(#)COPYRIGHT	8.2 (Berkeley) 3/21/94
#
# The compilation of software known as FreeBSD is distributed under the
# following terms:
#
# Copyright (c) 1992-2021 The FreeBSD Project.
#
# Redistribution and use in source and binary forms, with or without
# modification, are permitted provided that the following conditions
# are met:
# 1. Redistributions of source code must retain the above copyright
#    notice, this list of conditions and the following disclaimer.
# 2. Redistributions in binary form must reproduce the above copyright
#    notice, this list of conditions and the following disclaimer in the
#    documentation and/or other materials provided with the distribution.
#
# THIS SOFTWARE IS PROVIDED BY THE AUTHOR AND CONTRIBUTORS ``AS IS'' AND
# ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
# IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
# ARE DISCLAIMED.  IN NO EVENT SHALL THE AUTHOR OR CONTRIBUTORS BE LIABLE
# FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
# DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
# OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
# HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
# LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
# OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
# SUCH DAMAGE.
#
# The 4.4BSD and 4.4BSD-Lite software is distributed under the following
# terms:
#
# All of the documentation and software included in the 4.4BSD and 4.4BSD-Lite
# Releases is copyrighted by The Regents of the University of California.
#
# Copyright 1979, 1980, 1983, 1986, 1988, 1989, 1991, 1992, 1993, 1994
# 	The Regents of the University of California.  All rights reserved.
#
# Redistribution and use in source and binary forms, with or without
# modification, are permitted provided that the following conditions
# are met:
# 1. Redistributions of source code must retain the above copyright
#    notice, this list of conditions and the following disclaimer.
# 2. Redistributions in binary form must reproduce the above copyright
#    notice, this list of conditions and the following disclaimer in the
#    documentation and/or other materials provided with the distribution.
# 3. All advertising materials mentioning features or use of this software
#    must display the following acknowledgement:
# This product includes software developed by the University of
# California, Berkeley and its contributors.
# 4. Neither the name of the University nor the names of its contributors
#    may be used to endorse or promote products derived from this software
#    without specific prior written permission.
#
# THIS SOFTWARE IS PROVIDED BY THE REGENTS AND CONTRIBUTORS ``AS IS'' AND
# ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
# IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
# ARE DISCLAIMED.  IN NO EVENT SHALL THE REGENTS OR CONTRIBUTORS BE LIABLE
# FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL
# DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS
# OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION)
# HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT
# LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY
# OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF
# SUCH DAMAGE.
#
# The Institute of Electrical and Electronics Engineers and the American
# National Standards Committee X3, on Information Processing Systems have
# given us permission to reprint portions of their documentation.
#
# In the following statement, the phrase ``this text'' refers to portions
# of the system documentation.
#
# Portions of this text are reprinted and reproduced in electronic form in
# the second BSD Networking Software Release, from IEEE Std 1003.1-1988, IEEE
# Standard Portable Operating System Interface for Computer Environments
# (POSIX), copyright C 1988 by the Institute of Electrical and Electronics
# Engineers, Inc.  In the event of any discrepancy between these versions
# and the original IEEE Standard, the original IEEE Standard is the referee
# document.
#
# In the following statement, the phrase ``This material'' refers to portions
# of the system documentation.
#
# This material is reproduced with permission from American National
# Standards Committee X3, on Information Processing Systems.  Computer and
# Business Equipment Manufacturers Association (CBEMA), 311 First St., NW,
# Suite 500, Washington, DC 20001-2178.  The developmental work of
# Programming Language C was completed by the X3J11 Technical Committee.
#
# The views and conclusions contained in the software and documentation are
# those of the authors and should not be interpreted as representing official
# policies, either expressed or implied, of the Regents of the University
# of California.
#
#
# NOTE: The copyright of UC Berkeley's Berkeley Software Distribution ("BSD")
# source has been updated.  The copyright addendum may be found at
# ftp://ftp.cs.berkeley.edu/pub/4bsd/README.Impt.License.Change and is
# included below.
#
# July 22, 1999
#
# To All Licensees, Distributors of Any Version of BSD:
#
# As you know, certain of the Berkeley Software Distribution ("BSD") source
# code files require that further distributions of products containing all or
# portions of the software, acknowledge within their advertising materials
# that such products contain software developed by UC Berkeley and its
# contributors.
#
# Specifically, the provision reads:
#
# "     * 3. All advertising materials mentioning features or use of this software
#       *    must display the following acknowledgement:
#       *    This product includes software developed by the University of
#       *    California, Berkeley and its contributors."
#
# Effective immediately, licensees and distributors are no longer required to
# include the acknowledgement within advertising materials.  Accordingly, the
# foregoing paragraph of those BSD Unix files containing it is hereby deleted
# in its entirety.
#
# William Hoskins
# Director, Office of Technology Licensing
# University of California, Berkeley
# ```
#
# From libc 0.2.186 libc/LICENSE-MIT:
#
# ```
# Copyright (c) The Rust Project Developers
#
# Permission is hereby granted, free of charge, to any
# person obtaining a copy of this software and associated
# documentation files (the "Software"), to deal in the
# Software without restriction, including without
# limitation the rights to use, copy, modify, merge,
# publish, distribute, sublicense, and/or sell copies of
# the Software, and to permit persons to whom the Software
# is furnished to do so, subject to the following
# conditions:
#
# The above copyright notice and this permission notice
# shall be included in all copies or substantial portions
# of the Software.
#
# THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF
# ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED
# TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A
# PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT
# SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
# CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION
# OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR
# IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER
# DEALINGS IN THE SOFTWARE.
# ```
#
#
# From libc 0.2.186 libc/LICENSE-APACHE:
#
# ```
#                               Apache License
#                         Version 2.0, January 2004
#                      http://www.apache.org/licenses/
#
# TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION
#
# 1. Definitions.
#
#    "License" shall mean the terms and conditions for use, reproduction,
#    and distribution as defined by Sections 1 through 9 of this document.
#
#    "Licensor" shall mean the copyright owner or entity authorized by
#    the copyright owner that is granting the License.
#
#    "Legal Entity" shall mean the union of the acting entity and all
#    other entities that control, are controlled by, or are under common
#    control with that entity. For the purposes of this definition,
#    "control" means (i) the power, direct or indirect, to cause the
#    direction or management of such entity, whether by contract or
#    otherwise, or (ii) ownership of fifty percent (50%) or more of the
#    outstanding shares, or (iii) beneficial ownership of such entity.
#
#    "You" (or "Your") shall mean an individual or Legal Entity
#    exercising permissions granted by this License.
#
#    "Source" form shall mean the preferred form for making modifications,
#    including but not limited to software source code, documentation
#    source, and configuration files.
#
#    "Object" form shall mean any form resulting from mechanical
#    transformation or translation of a Source form, including but
#    not limited to compiled object code, generated documentation,
#    and conversions to other media types.
#
#    "Work" shall mean the work of authorship, whether in Source or
#    Object form, made available under the License, as indicated by a
#    copyright notice that is included in or attached to the work
#    (an example is provided in the Appendix below).
#
#    "Derivative Works" shall mean any work, whether in Source or Object
#    form, that is based on (or derived from) the Work and for which the
#    editorial revisions, annotations, elaborations, or other modifications
#    represent, as a whole, an original work of authorship. For the purposes
#    of this License, Derivative Works shall not include works that remain
#    separable from, or merely link (or bind by name) to the interfaces of,
#    the Work and Derivative Works thereof.
#
#    "Contribution" shall mean any work of authorship, including
#    the original version of the Work and any modifications or additions
#    to that Work or Derivative Works thereof, that is intentionally
#    submitted to Licensor for inclusion in the Work by the copyright owner
#    or by an individual or Legal Entity authorized to submit on behalf of
#    the copyright owner. For the purposes of this definition, "submitted"
#    means any form of electronic, verbal, or written communication sent
#    to the Licensor or its representatives, including but not limited to
#    communication on electronic mailing lists, source code control systems,
#    and issue tracking systems that are managed by, or on behalf of, the
#    Licensor for the purpose of discussing and improving the Work, but
#    excluding communication that is conspicuously marked or otherwise
#    designated in writing by the copyright owner as "Not a Contribution."
#
#    "Contributor" shall mean Licensor and any individual or Legal Entity
#    on behalf of whom a Contribution has been received by Licensor and
#    subsequently incorporated within the Work.
#
# 2. Grant of Copyright License. Subject to the terms and conditions of
#    this License, each Contributor hereby grants to You a perpetual,
#    worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#    copyright license to reproduce, prepare Derivative Works of,
#    publicly display, publicly perform, sublicense, and distribute the
#    Work and such Derivative Works in Source or Object form.
#
# 3. Grant of Patent License. Subject to the terms and conditions of
#    this License, each Contributor hereby grants to You a perpetual,
#    worldwide, non-exclusive, no-charge, royalty-free, irrevocable
#    (except as stated in this section) patent license to make, have made,
#    use, offer to sell, sell, import, and otherwise transfer the Work,
#    where such license applies only to those patent claims licensable
#    by such Contributor that are necessarily infringed by their
#    Contribution(s) alone or by combination of their Contribution(s)
#    with the Work to which such Contribution(s) was submitted. If You
#    institute patent litigation against any entity (including a
#    cross-claim or counterclaim in a lawsuit) alleging that the Work
#    or a Contribution incorporated within the Work constitutes direct
#    or contributory patent infringement, then any patent licenses
#    granted to You under this License for that Work shall terminate
#    as of the date such litigation is filed.
#
# 4. Redistribution. You may reproduce and distribute copies of the
#    Work or Derivative Works thereof in any medium, with or without
#    modifications, and in Source or Object form, provided that You
#    meet the following conditions:
#
#    (a) You must give any other recipients of the Work or
#        Derivative Works a copy of this License; and
#
#    (b) You must cause any modified files to carry prominent notices
#        stating that You changed the files; and
#
#    (c) You must retain, in the Source form of any Derivative Works
#        that You distribute, all copyright, patent, trademark, and
#        attribution notices from the Source form of the Work,
#        excluding those notices that do not pertain to any part of
#        the Derivative Works; and
#
#    (d) If the Work includes a "NOTICE" text file as part of its
#        distribution, then any Derivative Works that You distribute must
#        include a readable copy of the attribution notices contained
#        within such NOTICE file, excluding those notices that do not
#        pertain to any part of the Derivative Works, in at least one
#        of the following places: within a NOTICE text file distributed
#        as part of the Derivative Works; within the Source form or
#        documentation, if provided along with the Derivative Works; or,
#        within a display generated by the Derivative Works, if and
#        wherever such third-party notices normally appear. The contents
#        of the NOTICE file are for informational purposes only and
#        do not modify the License. You may add Your own attribution
#        notices within Derivative Works that You distribute, alongside
#        or as an addendum to the NOTICE text from the Work, provided
#        that such additional attribution notices cannot be construed
#        as modifying the License.
#
#    You may add Your own copyright statement to Your modifications and
#    may provide additional or different license terms and conditions
#    for use, reproduction, or distribution of Your modifications, or
#    for any such Derivative Works as a whole, provided Your use,
#    reproduction, and distribution of the Work otherwise complies with
#    the conditions stated in this License.
#
# 5. Submission of Contributions. Unless You explicitly state otherwise,
#    any Contribution intentionally submitted for inclusion in the Work
#    by You to the Licensor shall be under the terms and conditions of
#    this License, without any additional terms or conditions.
#    Notwithstanding the above, nothing herein shall supersede or modify
#    the terms of any separate license agreement you may have executed
#    with Licensor regarding such Contributions.
#
# 6. Trademarks. This License does not grant permission to use the trade
#    names, trademarks, service marks, or product names of the Licensor,
#    except as required for reasonable and customary use in describing the
#    origin of the Work and reproducing the content of the NOTICE file.
#
# 7. Disclaimer of Warranty. Unless required by applicable law or
#    agreed to in writing, Licensor provides the Work (and each
#    Contributor provides its Contributions) on an "AS IS" BASIS,
#    WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or
#    implied, including, without limitation, any warranties or conditions
#    of TITLE, NON-INFRINGEMENT, MERCHANTABILITY, or FITNESS FOR A
#    PARTICULAR PURPOSE. You are solely responsible for determining the
#    appropriateness of using or redistributing the Work and assume any
#    risks associated with Your exercise of permissions under this License.
#
# 8. Limitation of Liability. In no event and under no legal theory,
#    whether in tort (including negligence), contract, or otherwise,
#    unless required by applicable law (such as deliberate and grossly
#    negligent acts) or agreed to in writing, shall any Contributor be
#    liable to You for damages, including any direct, indirect, special,
#    incidental, or consequential damages of any character arising as a
#    result of this License or out of the use or inability to use the
#    Work (including but not limited to damages for loss of goodwill,
#    work stoppage, computer failure or malfunction, or any and all
#    other commercial damages or losses), even if such Contributor
#    has been advised of the possibility of such damages.
#
# 9. Accepting Warranty or Additional Liability. While redistributing
#    the Work or Derivative Works thereof, You may choose to offer,
#    and charge a fee for, acceptance of support, warranty, indemnity,
#    or other liability obligations and/or rights consistent with this
#    License. However, in accepting such obligations, You may act only
#    on Your own behalf and on Your sole responsibility, not on behalf
#    of any other Contributor, and only if You agree to indemnify,
#    defend, and hold each Contributor harmless for any liability
#    incurred by, or claims asserted against, such Contributor by reason
#    of your accepting any such warranty or additional liability.
#
# END OF TERMS AND CONDITIONS
# ```
