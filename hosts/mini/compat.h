#define C_SSET 0
#define C_SCUR 1
#define C_SEND 2
#define C_NULL 0
#define C_FILE char
#define memcpy c_mcpy
#define memmove c_mmov
#define memset c_mset
#define memcmp c_mcmp
#define strlen c_slen
#define strcmp c_scmp
#define strncmp c_sncmp
#define malloc c_alloc
#define calloc c_calloc
#define putchar c_putch
#define puts c_puts
/* SPDX-License-Identifier: AGPL-3.0-or-later */
/*
 * This file is part of Collective Toolbox, a database and document workspace and utilities.
 * Copyright (C) 2026 Collective Toolbox Developers
 * Contact: info@collectivetoolbox.com
 *
 * This program is free software: you can redistribute it and/or modify it under
 * the terms of the GNU Affero General Public License as published by the Free
 * Software Foundation, either version 3 of the License, or (at your option) any
 * later version.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT ANY
 * WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
 * A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License along
 * with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

/*
 * compat.h -- Minimal OS and C-library abstraction for the Collective Toolbox
 * "desert-island" mini host (`hosts/mini/`).
 *
 * Link exactly one platform shim:
 *   - `cmp_std.c` : Standard ANSI/ISO C89+ (`<stdio.h>`, `<stdlib.h>`, `<string.h>`)
 *                   for Linux, macOS (including PowerPC Panther), BSD, Windows, etc.
 *   - `cmp_v5.c`  : Pre-ANSI 1973/1974 Research UNIX V4 & V5 system calls on 16-bit
 *                   PDP-11 (`open`, `creat`, `read`, `write`, `seek`, `unlink`,
 *                   `alloc`, `fork`, `execv`, `wait`).
 *
 * Pre-ANSI 1973/1974 Research UNIX V4 & V5 `/bin/cc` dialect rules:
 *   1. Byte 0 of every `.c` and `.h` file must be `#` so `/bin/cc` runs the
 *      preprocessor, and `#define` lines must appear before multiline comments.
 *   2. Only `#define` and `#include` exist (zero `#ifdef`/`#ifndef`/`#else`).
 *   3. Identifiers are significant to 8 characters; external linker symbols are
 *      significant to 7 characters (`_` prefix added by `/bin/cc`).
 *   4. No `typedef`, `const`, `void`, `enum`, `unsigned`, `long`, `float`,
 *      `double`, prototypes, casts, `0x` hex literals, `//` comments, array
 *      initializers, or struct pass/return/assign by value.
 *   5. Declare pointer-returning extern functions INSIDE the calling function
 *      body (`C_FILE *c_open();`, `char *c_alloc();`, etc.): UNIX V4 `/bin/cc`
 *      emits a 2-byte COMMON symbol (`000002C`) for file-scope pointer-returning
 *      declarations, causing linker collisions.
 *
 * Symbol Glossary (7-char unique external names):
 *   c_open(path, mode)        - open binary file ("rb", "wb", "w+", "r+") -> C_FILE*
 *   c_close(fp)               - close open C_FILE* (0 = ok, -1 = err)
 *   c_read(fp, buf, n)        - read up to n bytes; returns bytes read (0 on EOF)
 *   c_write(fp, buf, n)       - write n bytes; returns bytes written
 *   c_seek(fp, off, whence)   - seek by native signed int byte offset
 *   c_tell(fp)                - return low native int byte offset
 *   c_sk32(fp, off4, whence)  - seek to exact 32-bit unsigned byte offset `off4[4]`
 *   c_tl32(fp, out4)          - store exact 32-bit unsigned byte offset in `out4[4]`
 *   c_unl(path)               - remove/unlink file at `path` (0 = ok, -1 = err)
 *   c_getc()                  - read one unsigned byte (0..255) from stdin, or -1 EOF
 *   c_run(prog, argv)         - spawn child program and wait for exit status
 *   c_alloc(n)                - allocate n uninitialized heap bytes -> char*
 *   c_calloc(cnt, sz)         - allocate zeroed cnt*sz heap bytes -> char*
 *   c_reallc(p, old_n, new_n) - resize heap block from old_n to new_n bytes -> char*
 *   c_free(p)                 - free heap block (safe on C_NULL)
 *   c_mcpy(dst, src, n)       - non-overlapping byte copy -> char*
 *   c_mmov(dst, src, n)       - overlap-safe byte copy -> char*
 *   c_mset(dst, c, n)         - fill n bytes with (c & 0377) -> char*
 *   c_mcmp(a, b, n)           - unsigned lexicographic compare of n bytes
 *   c_slen(s)                 - NUL-terminated string length
 *   c_scmp(a, b)              - unsigned NUL-terminated string compare
 *   c_sncmp(a, b, n)          - bounded unsigned string compare up to n bytes
 *   c_putch(c) / c_eputch(c)  - write 1 byte to stdout / stderr
 *   c_puts(s)  / c_eputs(s)   - write NUL-terminated string to stdout / stderr
 */

extern int c_close();
extern int c_read();
extern int c_write();
extern int c_seek();
extern int c_tell();
extern int c_sk32();
extern int c_tl32();
extern int c_unl();
extern int c_getc();
extern int c_run();
extern int c_free();
extern int c_mcmp();
extern int c_slen();
extern int c_scmp();
extern int c_sncmp();
extern int c_puts();
extern int c_eputs();
extern int c_putch();
extern int c_eputch();
