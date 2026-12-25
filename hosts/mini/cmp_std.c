#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "compat.h"
#undef memcpy
#undef memmove
#undef memset
#undef memcmp
#undef strlen
#undef strcmp
#undef strncmp
#undef malloc
#undef calloc
#undef putchar
#undef puts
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
 * cmp_std.c -- Standard ANSI/ISO C89+ implementation of `compat.h`.
 *
 * Uses only freestanding-universal ISO C `<stdio.h>`, `<stdlib.h>`, and
 * `<string.h>` facilities (no POSIX headers, no `#ifdef`, no endian assumptions).
 * Compiles cleanly on modern Linux, macOS (including big-endian PowerPC Panther),
 * FreeBSD/NetBSD/OpenBSD, and Windows.
 */

/* Wrapper holding standard C `FILE *` behind opaque `C_FILE *` (`char *`). */
struct cfile {
    FILE *fp;
};

/*
 * c_open: open file `path` in binary mode.
 * Normalized modes:
 *   "r" / "rb" -> "rb"  (read existing)
 *   "w" / "wb" -> "wb"  (create/truncate write)
 *   "w+"       -> "w+b" (create/truncate read+write, used by vmem swap shards)
 *   "r+"       -> "r+b" (open existing read+write, used by raw swap devices)
 */
C_FILE *c_open(path, mode)
char *path;
char *mode;
{
    FILE *f;
    struct cfile *h;
    char *fmode;
    if (!path || !mode) return C_NULL;
    if (mode[0] == 'r' && mode[1] == '+') fmode = "r+b";
    else if (mode[0] == 'w' && mode[1] == '+') fmode = "w+b";
    else if (mode[0] == 'w') fmode = "wb";
    else if (mode[0] == 'r') fmode = "rb";
    else return C_NULL;
    f = fopen(path, fmode);
    if (!f) return C_NULL;
    h = (struct cfile *)malloc(sizeof(struct cfile));
    if (!h) {
        fclose(f);
        return C_NULL;
    }
    h->fp = f;
    return (C_FILE *)h;
}

/* c_close: flush and close `fp`, freeing its wrapper handle. */
int c_close(fp)
C_FILE *fp;
{
    struct cfile *h;
    int r;
    if (!fp) return -1;
    h = (struct cfile *)fp;
    r = fclose(h->fp);
    free(h);
    return r;
}

/* c_read: read up to `n` bytes from `fp` into `buf`; returns byte count >= 0. */
int c_read(fp, buf, n)
C_FILE *fp;
char *buf;
int n;
{
    struct cfile *h;
    if (!fp || n <= 0) return 0;
    h = (struct cfile *)fp;
    return (int)fread(buf, 1, (size_t)n, h->fp);
}

/* c_write: write `n` bytes from `buf` to `fp`; returns bytes written. */
int c_write(fp, buf, n)
C_FILE *fp;
char *buf;
int n;
{
    struct cfile *h;
    int r;
    if (!fp || n <= 0) return 0;
    h = (struct cfile *)fp;
    r = (int)fwrite(buf, 1, (size_t)n, h->fp);
    fflush(h->fp);
    return r;
}

/* c_seek: seek within `fp` by native signed `int` offset. */
int c_seek(fp, off, whence)
C_FILE *fp;
int off;
int whence;
{
    struct cfile *h;
    int w;
    if (!fp) return -1;
    h = (struct cfile *)fp;
    w = SEEK_SET;
    if (whence == C_SCUR) w = SEEK_CUR;
    else if (whence == C_SEND) w = SEEK_END;
    return fseek(h->fp, (long)off, w);
}

/* c_tell: return low native `int` file position of `fp`. */
int c_tell(fp)
C_FILE *fp;
{
    struct cfile *h;
    if (!fp) return -1;
    h = (struct cfile *)fp;
    return (int)ftell(h->fp);
}

/*
 * c_sk32: seek to exact 32-bit unsigned byte offset stored little-endian in
 * `off4[0..3]`. Endian-neutral across little-endian x86 and big-endian PPC.
 * Splits seeks >= 2 GiB into two <= 1 GiB steps so 32-bit signed `long` in
 * `fseek()` never overflows on 32-bit platforms.
 */
int c_sk32(fp, off4, whence)
C_FILE *fp;
char *off4;
int whence;
{
    struct cfile *h;
    unsigned long u;
    long chunk;
    int w;
    if (!fp) return -1;
    h = (struct cfile *)fp;
    if (whence == C_SEND) {
        return fseek(h->fp, 0L, SEEK_END);
    }
    u = ((unsigned long)(off4[0] & 0377)) |
        (((unsigned long)(off4[1] & 0377)) << 8) |
        (((unsigned long)(off4[2] & 0377)) << 16) |
        (((unsigned long)(off4[3] & 0377)) << 24);
    w = (whence == C_SCUR) ? SEEK_CUR : SEEK_SET;
    if (w == SEEK_SET) {
        if (fseek(h->fp, 0L, SEEK_SET) != 0) return -1;
    }
    while (u > 0) {
        chunk = (u > 1073741824UL) ? 1073741824L : (long)u;
        if (fseek(h->fp, chunk, SEEK_CUR) != 0) return -1;
        u = u - (unsigned long)chunk;
    }
    return 0;
}

/*
 * c_tl32: store current 32-bit unsigned byte position of `fp` as 4 little-endian
 * bytes in `out4[0..3]`. Returns 0 on success, -1 on error.
 */
int c_tl32(fp, out4)
C_FILE *fp;
char *out4;
{
    struct cfile *h;
    long pos;
    unsigned long u;
    if (!fp || !out4) return -1;
    h = (struct cfile *)fp;
    pos = ftell(h->fp);
    if (pos < 0) return -1;
    u = (unsigned long)pos;
    out4[0] = (char)(u & 0377UL);
    out4[1] = (char)((u >> 8) & 0377UL);
    out4[2] = (char)((u >> 16) & 0377UL);
    out4[3] = (char)((u >> 24) & 0377UL);
    return 0;
}

/* c_unl: delete file at `path` (0 = ok, -1 = failure). */
int c_unl(path)
char *path;
{
    if (!path) return -1;
    return (remove(path) == 0) ? 0 : -1;
}

/* c_getc: read one unsigned byte (0..255) from stdin, or -1 on EOF. */
int c_getc()
{
    int c;
    c = fgetc(stdin);
    return (c == EOF) ? -1 : (c & 0377);
}

/*
 * c_run: execute external command `prog` with argument vector `argv` via ISO C
 * `system()` command-line assembly (used only if multi-pass binaries are tested
 * on an ISO C host; 32/64-bit `dc-exec` runs single-process without `c_run`).
 */
int c_run(prog, argv)
char *prog;
char **argv;
{
    char cmd[1024];
    int pos;
    int i;
    int j;
    int rc;
    (void)prog;
    if (!argv || !argv[0]) return -1;
    pos = 0;
    for (i = 0; argv[i]; i++) {
        if (i > 0 && pos + 1 < 1023) cmd[pos++] = ' ';
        for (j = 0; argv[i][j] && pos + 1 < 1023; j++) {
            cmd[pos++] = argv[i][j];
        }
    }
    cmd[pos] = '\0';
    rc = system(cmd);
    if (rc < 0) return -1;
    return (rc > 255) ? ((rc >> 8) & 0377) : rc;
}

/* c_alloc: allocate `n` bytes from the heap. */
char *c_alloc(n)
int n;
{
    if (n <= 0) return C_NULL;
    return (char *)malloc((size_t)n);
}

/* c_calloc: allocate `count * size` zero-initialized bytes from the heap. */
char *c_calloc(count, size)
int count;
int size;
{
    if (count <= 0 || size <= 0) return C_NULL;
    return (char *)calloc((size_t)count, (size_t)size);
}

/* c_reallc: resize heap allocation `ptr` from `old_n` bytes to `new_n` bytes. */
char *c_reallc(ptr, old_n, new_n)
char *ptr;
int old_n;
int new_n;
{
    (void)old_n;
    if (new_n <= 0) {
        free(ptr);
        return C_NULL;
    }
    return (char *)realloc(ptr, (size_t)new_n);
}

/* c_free: release heap allocation `ptr`. */
int c_free(ptr)
char *ptr;
{
    if (ptr) free(ptr);
    return 0;
}

/* c_mcpy: copy `n` non-overlapping bytes from `src` to `dst`. */
char *c_mcpy(dst, src, n)
char *dst;
char *src;
int n;
{
    if (n <= 0) return dst;
    return (char *)memcpy(dst, src, (size_t)n);
}

/* c_mmov: copy `n` potentially overlapping bytes from `src` to `dst`. */
char *c_mmov(dst, src, n)
char *dst;
char *src;
int n;
{
    if (n <= 0) return dst;
    return (char *)memmove(dst, src, (size_t)n);
}

/* c_mset: set `n` bytes at `dst` to `(c & 0377)`. */
char *c_mset(dst, c, n)
char *dst;
int c;
int n;
{
    if (n <= 0) return dst;
    return (char *)memset(dst, c, (size_t)n);
}

/* c_mcmp: three-way unsigned byte comparison over `n` bytes. */
int c_mcmp(a, b, n)
char *a;
char *b;
int n;
{
    int i;
    int da;
    int db;
    for (i = 0; i < n; i++) {
        da = a[i] & 0377;
        db = b[i] & 0377;
        if (da != db) return da - db;
    }
    return 0;
}

/* c_slen: return byte length of NUL-terminated string `s`. */
int c_slen(s)
char *s;
{
    return (int)strlen(s);
}

/* c_scmp: unsigned lexicographic comparison of NUL-terminated strings. */
int c_scmp(a, b)
char *a;
char *b;
{
    int i;
    i = 0;
    while (a[i] && a[i] == b[i]) i++;
    return (a[i] & 0377) - (b[i] & 0377);
}

/* c_sncmp: bounded unsigned lexicographic comparison up to `n` bytes. */
int c_sncmp(a, b, n)
char *a;
char *b;
int n;
{
    int i;
    for (i = 0; i < n; i++) {
        if (a[i] != b[i]) return (a[i] & 0377) - (b[i] & 0377);
        if (!a[i]) return 0;
    }
    return 0;
}

/* c_putch: write single byte `c` to stdout. */
int c_putch(c)
int c;
{
    return putchar(c & 0377);
}

/* c_eputch: write single byte `c` to stderr. */
int c_eputch(c)
int c;
{
    return fputc(c & 0377, stderr);
}

/* c_puts: write NUL-terminated string `s` to stdout (without extra newline). */
int c_puts(s)
char *s;
{
    return fputs(s, stdout);
}

/* c_eputs: write NUL-terminated string `s` to stderr. */
int c_eputs(s)
char *s;
{
    return fputs(s, stderr);
}

/* c_exit: terminate process with exit code `code` (UNIX V4/V5 crt0-safe). */
int c_exit(code)
int code;
{
    exit(code);
    return code;
}
