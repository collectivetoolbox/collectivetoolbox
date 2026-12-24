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
 * Minimal compatibility shim header shared by modern ANSI/ISO C (link cmp_std.c)
 * and pre-ANSI 1974 Research UNIX V5 /bin/cc (link cmp_v5.c).
 *
 * UNIX V4 & V5 /bin/cc constraints discovered empirically:
 * - First byte of every preprocessed file must be '#'.
 * - Only #define and #include exist (no #ifdef/#ifndef/#else/#endif).
 * - Put #defines at the top of included headers before multiline comments.
 * - Identifiers must be unique in their first 8 characters.
 * - No typedef, const, void, enum, unsigned, long, prototypes, or casts.
 * - UNIX V4 /bin/cc emits a 2-byte COMMON symbol (000002C) for file-scope
 *   pointer-returning function declarations (e.g. `char *c_alloc();`), causing
 *   "Multiply defined" linker errors. Declare pointer-returning extern functions
 *   at function scope where called (e.g. inside the calling function body).
 */

/* File I/O (fopen/fread/fwrite/fseek/ftell/fclose on modern OS).
 * Pointer-returning functions (declare at function scope for UNIX V4):
 *   C_FILE *c_open();
 *   char *c_alloc();
 *   char *c_calloc();
 *   char *c_reallc();
 *   char *c_mcpy();
 *   char *c_mmov();
 *   char *c_mset();
 */
extern int c_close();
extern int c_read();
extern int c_write();
extern int c_seek();
extern int c_tell();

/* Memory allocation (malloc/calloc/realloc/free on modern OS). */
extern int c_free();

/* Minimal portable memory/string routines. */
extern int c_mcmp();
extern int c_slen();
extern int c_scmp();
extern int c_sncmp();

/* Console/diagnostic output (stdout/stderr on modern OS; fd 1/2 on V5). */
extern int c_puts();
extern int c_eputs();
extern int c_putch();
extern int c_eputch();
