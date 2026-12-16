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

"""Surgical FreeBSD-to-Darwin header patches for compile-macos-sysroot.py."""

import os

if __name__ == "__main__":
    os.chdir(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import os
import re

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

