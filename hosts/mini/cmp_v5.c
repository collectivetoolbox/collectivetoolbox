#include "compat.h"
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

/* Pre-ANSI 1974 Research UNIX V5 backend for compat.h. */

struct cfile {
    int fd;
    int eof;
    int pos;
};

C_FILE *c_open(path, mode)
char *path;
char *mode;
{
    int fd;
    struct cfile *h;
    if (!path || !mode) return C_NULL;
    if (mode[0] == 'r') {
        fd = open(path, 0);
    } else if (mode[0] == 'w') {
        fd = creat(path, 0644);
    } else {
        return C_NULL;
    }
    if (fd < 0) return C_NULL;
    h = alloc(6);
    if (!h) {
        close(fd);
        return C_NULL;
    }
    h->fd = fd;
    h->eof = 0;
    h->pos = 0;
    return h;
}

int c_close(fp)
C_FILE *fp;
{
    struct cfile *h;
    int r;
    if (!fp) return -1;
    h = fp;
    r = close(h->fd);
    free(h);
    return r;
}

int c_read(fp, buf, n)
C_FILE *fp;
char *buf;
int n;
{
    struct cfile *h;
    int r;
    if (!fp || n <= 0) return 0;
    h = fp;
    r = read(h->fd, buf, n);
    if (r == 0) h->eof = 1;
    if (r < 0) return 0;
    h->pos = h->pos + r;
    return r;
}

int c_write(fp, buf, n)
C_FILE *fp;
char *buf;
int n;
{
    struct cfile *h;
    int r;
    if (!fp || n <= 0) return 0;
    h = fp;
    r = write(h->fd, buf, n);
    if (r > 0) h->pos = h->pos + r;
    return r;
}

int c_seek(fp, off, whence)
C_FILE *fp;
int off;
int whence;
{
    struct cfile *h;
    int r;
    if (!fp) return -1;
    h = fp;
    h->eof = 0;
    r = seek(h->fd, off, whence);
    if (r == 0) {
        if (whence == C_SSET) h->pos = off;
        else if (whence == C_SCUR) h->pos = h->pos + off;
    }
    return r;
}

int c_tell(fp)
C_FILE *fp;
{
    struct cfile *h;
    if (!fp) return -1;
    h = fp;
    return h->pos;
}

char *c_alloc(n)
int n;
{
    if (n <= 0) return C_NULL;
    return alloc(n);
}

char *c_calloc(count, size)
int count;
int size;
{
    char *c_mset();
    int total;
    char *p;
    total = count * size;
    if (total <= 0) return C_NULL;
    p = alloc(total);
    if (p) c_mset(p, 0, total);
    return p;
}

char *c_reallc(ptr, old_n, new_n)
char *ptr;
int old_n;
int new_n;
{
    char *c_mcpy();
    char *p;
    int copy_n;
    if (new_n <= 0) {
        if (ptr) free(ptr);
        return C_NULL;
    }
    p = alloc(new_n);
    if (!p) return C_NULL;
    if (ptr) {
        copy_n = old_n;
        if (new_n < copy_n) copy_n = new_n;
        if (copy_n > 0) c_mcpy(p, ptr, copy_n);
        free(ptr);
    }
    return p;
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
    int i;
    for (i = 0; i < n; i++) dst[i] = src[i];
    return dst;
}

char *c_mmov(dst, src, n)
char *dst;
char *src;
int n;
{
    int i;
    if (dst < src) {
        for (i = 0; i < n; i++) dst[i] = src[i];
    } else if (dst > src) {
        for (i = n - 1; i >= 0; i--) dst[i] = src[i];
    }
    return dst;
}

char *c_mset(dst, c, n)
char *dst;
int c;
int n;
{
    int i;
    for (i = 0; i < n; i++) dst[i] = c;
    return dst;
}

int c_mcmp(a, b, n)
char *a;
char *b;
int n;
{
    int i;
    for (i = 0; i < n; i++) {
        if (a[i] != b[i]) return (a[i] & 0377) - (b[i] & 0377);
    }
    return 0;
}

int c_slen(s)
char *s;
{
    int n;
    n = 0;
    while (s[n]) n++;
    return n;
}

int c_scmp(a, b)
char *a;
char *b;
{
    int i;
    i = 0;
    while (a[i] && a[i] == b[i]) i++;
    return (a[i] & 0377) - (b[i] & 0377);
}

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

int c_putch(c)
int c;
{
    char ch;
    ch = c;
    write(1, &ch, 1);
    return c;
}

int c_eputch(c)
int c;
{
    char ch;
    ch = c;
    write(2, &ch, 1);
    return c;
}

int c_puts(s)
char *s;
{
    return write(1, s, c_slen(s));
}

int c_eputs(s)
char *s;
{
    return write(2, s, c_slen(s));
}
