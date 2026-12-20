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

/* Modern ANSI/ISO C backend for compat.h (uses stdio/stdlib/string, no POSIX open/read). */

struct cfile {
    FILE *fp;
};

C_FILE *c_open(path, mode)
char *path;
char *mode;
{
    FILE *f;
    struct cfile *h;
    if (!path || !mode) return C_NULL;
    f = fopen(path, mode);
    if (!f) return C_NULL;
    h = (struct cfile *)malloc(sizeof(struct cfile));
    if (!h) {
        fclose(f);
        return C_NULL;
    }
    h->fp = f;
    return (C_FILE *)h;
}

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

int c_write(fp, buf, n)
C_FILE *fp;
char *buf;
int n;
{
    struct cfile *h;
    if (!fp || n <= 0) return 0;
    h = (struct cfile *)fp;
    return (int)fwrite(buf, 1, (size_t)n, h->fp);
}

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

int c_tell(fp)
C_FILE *fp;
{
    struct cfile *h;
    if (!fp) return -1;
    h = (struct cfile *)fp;
    return (int)ftell(h->fp);
}

char *c_alloc(n)
int n;
{
    if (n <= 0) return C_NULL;
    return (char *)malloc((size_t)n);
}

char *c_calloc(count, size)
int count;
int size;
{
    if (count <= 0 || size <= 0) return C_NULL;
    return (char *)calloc((size_t)count, (size_t)size);
}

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

int c_free(ptr)
char *ptr;
{
    if (ptr) free(ptr);
    return 0;
}

char *c_mcpy(dst, src, n)
char *dst;
char *src;
int n;
{
    if (n <= 0) return dst;
    return (char *)memcpy(dst, src, (size_t)n);
}

char *c_mmov(dst, src, n)
char *dst;
char *src;
int n;
{
    if (n <= 0) return dst;
    return (char *)memmove(dst, src, (size_t)n);
}

char *c_mset(dst, c, n)
char *dst;
int c;
int n;
{
    if (n <= 0) return dst;
    return (char *)memset(dst, c, (size_t)n);
}

int c_mcmp(a, b, n)
char *a;
char *b;
int n;
{
    if (n <= 0) return 0;
    return memcmp(a, b, (size_t)n);
}

int c_slen(s)
char *s;
{
    return (int)strlen(s);
}

int c_scmp(a, b)
char *a;
char *b;
{
    return strcmp(a, b);
}

int c_sncmp(a, b, n)
char *a;
char *b;
int n;
{
    if (n <= 0) return 0;
    return strncmp(a, b, (size_t)n);
}

int c_putch(c)
int c;
{
    return putchar(c);
}

int c_eputch(c)
int c;
{
    return fputc(c, stderr);
}

int c_puts(s)
char *s;
{
    return fputs(s, stdout);
}

int c_eputs(s)
char *s;
{
    return fputs(s, stderr);
}
