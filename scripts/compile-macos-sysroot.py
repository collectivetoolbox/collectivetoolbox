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

from macos_sysroot_patches import SURGICAL_FREEBSD_PATCHES, apply_surgical_patches
from macos_sysroot_stubs import PPC_DARWIN_CC_FLAGS, build_sysroot_stubs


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

build_sysroot_stubs(workspace_root, sysroot, cleaned_sdk_root, vendor_crates, lib_dir, fw_dir, lic_dir)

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
