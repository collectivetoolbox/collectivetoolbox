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
 * UNIX V5 /bin/cc constraints discovered empirically:
 * - First byte of every preprocessed file must be '#'.
 * - Only #define and #include exist (no #ifdef/#ifndef/#else/#endif).
 * - Put #defines at the top of included headers before multiline comments.
 * - Identifiers must be unique in their first 8 characters.
 * - No typedef, const, void, enum, unsigned, long, or prototypes.
 */

/* File I/O (fopen/fread/fwrite/fseek/ftell/fclose on modern OS). */
C_FILE *c_open();
int c_close();
int c_read();
int c_write();
int c_seek();
int c_tell();

/* Memory allocation (malloc/calloc/realloc/free on modern OS). */
char *c_alloc();
char *c_calloc();
char *c_reallc();
int c_free();

/* Minimal portable memory/string routines. */
char *c_mcpy();
char *c_mmov();
char *c_mset();
int c_mcmp();
int c_slen();
int c_scmp();
int c_sncmp();

/* Console/diagnostic output (stdout/stderr on modern OS; fd 1/2 on V5). */
int c_puts();
int c_eputs();
int c_putch();
int c_eputch();
