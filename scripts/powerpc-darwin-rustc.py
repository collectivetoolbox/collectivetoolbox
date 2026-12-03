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

"""RUSTC_WRAPPER for `powerpc-apple-darwin8` executable linking.

Upstream `rustc` 1.92 compiles all `rlib` and `staticlib` crates for our custom
`powerpc-apple-darwin8` target natively, but `rustc_codegen_ssa::back::link`
has a hardcoded `x86`/`x86_64`/`arm*` architecture match in `add_apple_sdk`
when invoking an external Darwin linker (`--emit=link` on a `bin` or `--test`
target).

For non-`powerpc-apple-darwin8` targets and all library/query invocations, this
wrapper `execvp`s `rustc` directly with zero overhead. When linking a
`powerpc-apple-darwin8` executable (`--crate-type bin` or `--test`), it:
  1. Runs `rustc` with `--emit=...,obj -C codegen-units=1` to emit the binary's
     ELF object file (including the synthesized C `main` entry shim).
  2. Runs `rustc --crate-type staticlib --print native-static-libs` on a tiny
     shim importing the binary's `--extern` `.rlib` crates so `rustc` resolves
     and packs the exact transitive `.rlib` + bundled C static archive graph.
  3. Extracts any `.rcgu.o` members containing `inventory` / static constructor
     sections (`__DATA,__mod_init_func*`, `.init_array`, `.ctors`) so archive
     member selection never skips unreferenced constructor crates.
  4. Invokes `scripts/powerpc-darwin-clang` (`ld.lld` -> `ctb-macho-ld -arch ppc`)
     to produce the final 32-bit PowerPC Mach-O `MH_EXECUTE` binary.
"""

from __future__ import annotations

import json
import os
import pathlib
import re
import shlex
import subprocess
import sys
import tempfile


FALLBACK_FRAMEWORKS = (
    "CoreFoundation",
    "Security",
    "SystemConfiguration",
    "ApplicationServices",
    "Foundation",
    "AppKit",
    "IOKit",
    "ServiceManagement",
)


def expand_args(raw_args: list[str]) -> list[str]:
    out: list[str] = []
    for arg in raw_args:
        if arg.startswith("@") and len(arg) > 1:
            rsp = pathlib.Path(arg[1:])
            if rsp.is_file():
                for line in rsp.read_text(encoding="utf-8").splitlines():
                    out.append(line)
                continue
        out.append(arg)
    return out


def extract_ctor_objects_from_gnu_ar(
    archive_path: pathlib.Path, out_dir: pathlib.Path
) -> list[pathlib.Path]:
    data = archive_path.read_bytes()
    if not data.startswith(b"!<arch>\n"):
        return []

    ctor_objs: list[pathlib.Path] = []
    strtab = b""
    pos = 8
    n = len(data)
    idx = 0
    while pos + 60 <= n:
        hdr = data[pos : pos + 60]
        if hdr[58:60] != b"`\n":
            break
        name_field = hdr[0:16].decode("latin1", errors="replace").strip()
        size_str = hdr[48:58].decode("ascii", errors="replace").strip()
        try:
            size = int(size_str)
        except ValueError:
            break
        body_start = pos + 60
        body_end = min(body_start + size, n)
        body = data[body_start:body_end]
        pos = body_end + (size & 1)

        if name_field == "//":
            strtab = body
            continue
        if name_field in ("/", "/SYM64/"):
            continue

        member_name = name_field
        if name_field.startswith("#1/"):
            try:
                ext_len = int(name_field[3:])
                member_name = (
                    body[:ext_len]
                    .rstrip(b"\x00")
                    .decode("latin1", errors="replace")
                )
                body = body[ext_len:]
            except ValueError:
                pass
        elif name_field.startswith("/") and name_field[1:].isdigit() and strtab:
            off = int(name_field[1:])
            if off < len(strtab):
                end_nl = strtab.find(b"\n", off)
                raw_n = strtab[off:] if end_nl == -1 else strtab[off:end_nl]
                member_name = raw_n.rstrip(b"/\r").decode(
                    "latin1", errors="replace"
                )
        else:
            member_name = name_field.rstrip("/")

        is_elf_ctor = body.startswith(b"\x7fELF") and (
            b"__mod_init_func" in body
            or b".init_array" in body
            or b".ctors" in body
        )
        # Under ThinLTO (`lto = "thin"`), `.rcgu.o` members are LLVM bitcode
        # (`BC\xc0\xde`) whose strings are 6-bit VBR bit-packed rather than
        # byte-aligned; extract bitcode members from crates that use `inventory`
        # (`ctb_*`, `ctoolbox*`, `typetag*`) so archive member selection never
        # skips unreferenced `inventory::submit!` static constructors.
        is_bc = body.startswith(b"BC\xc0\xde") or body.startswith(
            b"\xde\xc0\x17\x0b"
        )
        is_inventory_bc = is_bc and member_name.startswith(
            ("ctb_", "ctoolbox", "typetag")
        )

        if is_elf_ctor or is_inventory_bc:
            obj_out = out_dir / f"ctb_ctor_{idx}.o"
            obj_out.write_bytes(body)
            ctor_objs.append(obj_out)
            idx += 1

    return ctor_objs


def main() -> int:
    if len(sys.argv) < 2:
        sys.stderr.write("powerpc-darwin-rustc: missing rustc argv[1]\n")
        return 1

    rustc = sys.argv[1]
    raw_args = sys.argv[2:]
    args = expand_args(raw_args)

    target_val: str | None = None
    crate_types: list[str] = []
    emit_spec: str | None = None
    has_print = False
    has_version = False
    is_test = False
    crate_name: str | None = None
    out_dir: str | None = None
    output_path: str | None = None
    extra_filename = ""
    error_format_json = False
    linker: str | None = None
    user_link_args: list[str] = []
    extern_args: list[str] = []
    search_args: list[str] = []
    lib_args: list[str] = []
    z_flags: list[str] = []
    sysroot_arg: str | None = None
    kept_codegen_opts: list[str] = []

    i = 0
    while i < len(args):
        a = args[i]
        if a == "--target" and i + 1 < len(args):
            target_val = args[i + 1]
            i += 2
            continue
        if a.startswith("--target="):
            target_val = a.split("=", 1)[1]
            i += 1
            continue
        if a == "--crate-type" and i + 1 < len(args):
            crate_types.extend(args[i + 1].split(","))
            i += 2
            continue
        if a.startswith("--crate-type="):
            crate_types.extend(a.split("=", 1)[1].split(","))
            i += 1
            continue
        if a == "--emit" and i + 1 < len(args):
            emit_spec = args[i + 1]
            i += 2
            continue
        if a.startswith("--emit="):
            emit_spec = a.split("=", 1)[1]
            i += 1
            continue
        if a == "--print" or a.startswith("--print="):
            has_print = True
            i += 1
            continue
        if a in ("-vV", "-V", "--version"):
            has_version = True
            i += 1
            continue
        if a == "--test":
            is_test = True
            i += 1
            continue
        if a == "--crate-name" and i + 1 < len(args):
            crate_name = args[i + 1]
            i += 2
            continue
        if a.startswith("--crate-name="):
            crate_name = a.split("=", 1)[1]
            i += 1
            continue
        if a == "--out-dir" and i + 1 < len(args):
            out_dir = args[i + 1]
            i += 2
            continue
        if a.startswith("--out-dir="):
            out_dir = a.split("=", 1)[1]
            i += 1
            continue
        if a == "-o" and i + 1 < len(args):
            output_path = args[i + 1]
            i += 2
            continue
        if a.startswith("--error-format=") and a.split("=", 1)[1] == "json":
            error_format_json = True
            i += 1
            continue
        if a == "--error-format" and i + 1 < len(args):
            if args[i + 1] == "json":
                error_format_json = True
            i += 2
            continue
        if a == "--extern" and i + 1 < len(args):
            extern_args.append(args[i + 1])
            i += 2
            continue
        if a.startswith("--extern="):
            extern_args.append(a.split("=", 1)[1])
            i += 1
            continue
        if a == "-L" and i + 1 < len(args):
            search_args.append(args[i + 1])
            i += 2
            continue
        if a.startswith("-L") and len(a) > 2:
            search_args.append(a[2:])
            i += 1
            continue
        if a == "-l" and i + 1 < len(args):
            lib_args.append(args[i + 1])
            i += 2
            continue
        if a.startswith("-l") and len(a) > 2:
            lib_args.append(a[2:])
            i += 1
            continue
        if a == "-Z" and i + 1 < len(args):
            z_flags.append(args[i + 1])
            i += 2
            continue
        if a.startswith("-Z") and len(a) > 2:
            z_flags.append(a[2:])
            i += 1
            continue
        if a == "--sysroot" and i + 1 < len(args):
            sysroot_arg = args[i + 1]
            i += 2
            continue
        if a.startswith("--sysroot="):
            sysroot_arg = a.split("=", 1)[1]
            i += 1
            continue
        if a == "-C" and i + 1 < len(args):
            c_opt = args[i + 1]
            i += 2
        elif a.startswith("-C") and len(a) > 2:
            c_opt = a[2:]
            i += 1
        else:
            i += 1
            continue

        if c_opt.startswith("extra-filename="):
            extra_filename = c_opt.split("=", 1)[1]
        elif c_opt.startswith("linker="):
            linker = c_opt.split("=", 1)[1]
        elif c_opt.startswith("link-arg="):
            user_link_args.append(c_opt.split("=", 1)[1])
        elif c_opt.startswith("link-args="):
            user_link_args.extend(shlex.split(c_opt.split("=", 1)[1]))
        elif c_opt.startswith(
            (
                "opt-level=",
                "panic=",
                "debuginfo=",
                "overflow-checks=",
                "target-cpu=",
                "target-feature=",
                "relocation-model=",
            )
        ):
            kept_codegen_opts.append(c_opt)

    is_ppc_darwin = target_val is not None and (
        target_val == "powerpc-apple-darwin8"
        or target_val.endswith("/powerpc-apple-darwin8.json")
        or target_val.endswith("\\powerpc-apple-darwin8.json")
        or target_val == "powerpc-apple-darwin8.json"
    )
    emit_kinds = (
        ["link"] if emit_spec is None else [e for e in emit_spec.split(",") if e]
    )
    wants_exec_link = (
        is_ppc_darwin
        and not has_print
        and not has_version
        and "link" in emit_kinds
        and (is_test or "bin" in crate_types or len(crate_types) == 0)
    )

    if not wants_exec_link:
        os.execvp(rustc, [rustc, *raw_args])

    repo_root = pathlib.Path(__file__).resolve().parent.parent
    if not linker:
        linker = str(repo_root / "scripts/powerpc-darwin-clang")
    elif not os.path.isabs(linker):
        linker = str(repo_root / linker)

    # Determine final binary path expected by Cargo / caller
    if output_path is not None:
        final_bin = pathlib.Path(output_path)
    else:
        base_dir = pathlib.Path(out_dir) if out_dir is not None else pathlib.Path(".")
        cname = crate_name if crate_name is not None else "rust_out"
        final_bin = base_dir / f"{cname}{extra_filename}"

    # Step 1: Compile binary/test crate to single `.o` (+ other requested emits like `dep-info`)
    new_emit_kinds = [("obj" if k == "link" else k) for k in emit_kinds]
    seen_emit: set[str] = set()
    dedup_emit: list[str] = []
    for k in new_emit_kinds:
        if k not in seen_emit:
            seen_emit.add(k)
            dedup_emit.append(k)
    step1_emit = ",".join(dedup_emit)

    step1_args: list[str] = []
    skip_next = False
    replaced_emit = False
    for idx, a in enumerate(args):
        if skip_next:
            skip_next = False
            continue
        if a == "--emit" and idx + 1 < len(args):
            step1_args.append(f"--emit={step1_emit}")
            replaced_emit = True
            skip_next = True
            continue
        if a.startswith("--emit="):
            step1_args.append(f"--emit={step1_emit}")
            replaced_emit = True
            continue
        if a == "-o" and idx + 1 < len(args) and emit_spec is None:
            step1_args.extend(["-o", f"{output_path}.o"])
            skip_next = True
            continue
        step1_args.append(a)
    if not replaced_emit:
        step1_args.append(f"--emit={step1_emit}")
    step1_args.append("-Clto=off")
    step1_args.append("-Ccodegen-units=1")

    sub_env = {
        k: v for k, v in os.environ.items() if k != "CARGO_MAKEFLAGS"
    }

    step1 = subprocess.run(
        [rustc, *step1_args],
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        env=sub_env,
    )
    if step1.stdout:
        sys.stdout.write(step1.stdout)

    emitted_obj_path: pathlib.Path | None = None
    for line in step1.stderr.splitlines(keepends=True):
        if error_format_json and line.startswith("{"):
            try:
                msg = json.loads(line)
                if (
                    msg.get("$message_type") == "artifact"
                    and msg.get("emit") == "obj"
                ):
                    emitted_obj_path = pathlib.Path(msg["artifact"])
                    continue
            except json.JSONDecodeError:
                pass
        sys.stderr.write(line)

    if step1.returncode != 0:
        return step1.returncode

    if emitted_obj_path is None:
        if output_path is not None and emit_spec is None:
            emitted_obj_path = pathlib.Path(f"{output_path}.o")
        else:
            emitted_obj_path = final_bin.with_suffix(".o")

    if not emitted_obj_path.is_file():
        sys.stderr.write(
            f"powerpc-darwin-rustc: expected object file {emitted_obj_path} was not produced\n"
        )
        return 1

    # Step 2: Build a temporary `staticlib` bundle of all transitive `.rlib` + native C static archives
    has_noprelude_core = False
    has_noprelude_std = False
    rlib_crate_names: list[str] = []
    seen_crate_names: set[str] = set()

    for ext in extern_args:
        if "=" not in ext:
            continue
        lhs, _ = ext.split("=", 1)
        if lhs == "noprelude:core":
            has_noprelude_core = True
        if lhs == "noprelude:std":
            has_noprelude_std = True

    for ext in extern_args:
        if "=" not in ext:
            continue
        lhs, rhs = ext.split("=", 1)
        if lhs.startswith("noprelude:") or lhs == "proc_macro":
            continue
        if not rhs.endswith(".rlib"):
            continue
        # Handle optional modifiers like `priv:foo=/path/to/libfoo.rlib`
        cname_part = lhs.split(":")[-1]
        if cname_part and cname_part not in seen_crate_names:
            seen_crate_names.add(cname_part)
            rlib_crate_names.append(cname_part)

    use_no_std = has_noprelude_core and not has_noprelude_std

    def write_shim(shim_path: pathlib.Path, crate_list: list[str]) -> None:
        shim_lines: list[str] = []
        if is_test and not use_no_std:
            shim_lines.append("#![feature(test)]")
        if has_noprelude_std:
            shim_lines.append("#![no_std]")
            shim_lines.append("#![allow(unused_extern_crates)]")
            shim_lines.append("extern crate std;")
        elif use_no_std:
            shim_lines.append("#![feature(no_core)]")
            shim_lines.append("#![no_core]")
            shim_lines.append("#![allow(unused_extern_crates)]")
            shim_lines.append("extern crate core;")
        else:
            shim_lines.append("#![allow(unused_extern_crates)]")
        if is_test and not use_no_std:
            shim_lines.append("extern crate test as _;")
        for cname_part in crate_list:
            if cname_part in ("crate", "self", "super", "Self", "std", "core", "test"):
                continue
            shim_lines.append(f"extern crate r#{cname_part} as _;")
        shim_path.write_text("\n".join(shim_lines) + "\n", encoding="utf-8")

    with tempfile.TemporaryDirectory(prefix="ctb-ppc-rustc-") as tmp:
        tmp_dir = pathlib.Path(tmp)
        shim_rs = tmp_dir / "shim.rs"
        write_shim(shim_rs, rlib_crate_names)

        step2_cmd: list[str] = [
            rustc,
            "--crate-name",
            "ctb_ppc_deps_bundle",
            "--edition=2021",
            str(shim_rs),
            "--crate-type",
            "staticlib",
            "--emit=link",
            "--print",
            "native-static-libs",
            "--out-dir",
            str(tmp_dir),
            "--target",
            str(target_val),
            "-Awarnings",
        ]
        if sysroot_arg is not None:
            step2_cmd.extend(["--sysroot", sysroot_arg])
        for zf in z_flags:
            step2_cmd.extend(["-Z", zf])
        for c_opt in kept_codegen_opts:
            step2_cmd.extend(["-C", c_opt])
        for sp in search_args:
            step2_cmd.extend(["-L", sp])
        for lb in lib_args:
            step2_cmd.extend(["-l", lb])
        for ext in extern_args:
            step2_cmd.extend(["--extern", ext])

        step2 = subprocess.run(
            step2_cmd,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
            env=sub_env,
        )
        if (
            step2.returncode != 0
            and "duplicate lang item in crate `" in step2.stderr
        ):
            conflict_crates = set(
                re.findall(r"duplicate lang item in crate `([^`]+)`", step2.stderr)
            ) - {"std", "core"}
            if conflict_crates:
                rlib_crate_names = [
                    c for c in rlib_crate_names if c not in conflict_crates
                ]
                write_shim(shim_rs, rlib_crate_names)
                step2 = subprocess.run(
                    step2_cmd,
                    stdout=subprocess.PIPE,
                    stderr=subprocess.PIPE,
                    text=True,
                    env=sub_env,
                )
        if step2.returncode != 0:
            sys.stderr.write(
                "powerpc-darwin-rustc: staticlib dependency bundle failed:\n"
                + step2.stderr
            )
            return step2.returncode

        native_static_libs_flags: list[str] = []
        for line in step2.stderr.splitlines():
            marker = "native-static-libs:"
            if marker in line:
                tail = line.split(marker, 1)[1].strip()
                if tail:
                    native_static_libs_flags.extend(shlex.split(tail))

        bundle_a = tmp_dir / "libctb_ppc_deps_bundle.a"
        if not bundle_a.is_file():
            sys.stderr.write(
                f"powerpc-darwin-rustc: missing bundle archive {bundle_a}\n"
            )
            return 1

        # Step 3: Extract `.rcgu.o` members containing `inventory` / static constructors
        ctor_objs = extract_ctor_objects_from_gnu_ar(bundle_a, tmp_dir)

        # Step 4: Link final PowerPC Mach-O executable via `scripts/powerpc-darwin-clang`
        link_cmd: list[str] = [
            linker,
            str(emitted_obj_path),
            *(str(p) for p in ctor_objs),
            str(bundle_a),
        ]
        for sp in search_args:
            # Strip `dependency=` / `native=` / `all=` / `framework=` prefixes for cc/-L/-F
            if sp.startswith("framework="):
                link_cmd.append(f"-F{sp.split('=', 1)[1]}")
            elif "=" in sp and sp.split("=", 1)[0] in (
                "dependency",
                "native",
                "crate",
                "all",
            ):
                link_cmd.append(f"-L{sp.split('=', 1)[1]}")
            else:
                link_cmd.append(f"-L{sp}")

        link_cmd.extend(user_link_args)
        link_cmd.extend(native_static_libs_flags)
        link_cmd.append("-lobjc")
        for fw in FALLBACK_FRAMEWORKS:
            link_cmd.extend(["-framework", fw])
        link_cmd.extend(["-o", str(final_bin)])

        step4 = subprocess.run(
            link_cmd,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            text=True,
        )
        if step4.stdout:
            sys.stdout.write(step4.stdout)
        if step4.stderr:
            if error_format_json:
                sys.stderr.write(
                    json.dumps(
                        {
                            "$message_type": "diagnostic",
                            "message": f"linking with `{linker}` failed:\n{step4.stderr}",
                            "code": None,
                            "level": "error" if step4.returncode != 0 else "note",
                            "spans": [],
                            "children": [],
                            "rendered": f"error: linking with `{linker}` failed:\n{step4.stderr}\n",
                        }
                    )
                    + "\n"
                )
            else:
                sys.stderr.write(step4.stderr)

        if step4.returncode != 0:
            return step4.returncode

    # Remove intermediate `.o` emitted in `--out-dir` so target/ stays tidy
    try:
        emitted_obj_path.unlink()
    except OSError:
        pass

    if error_format_json:
        sys.stderr.write(
            json.dumps(
                {
                    "$message_type": "artifact",
                    "artifact": str(final_bin),
                    "emit": "link",
                }
            )
            + "\n"
        )

    return 0


if __name__ == "__main__":
    sys.exit(main())
