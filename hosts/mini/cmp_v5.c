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

/*
 * cmp_v5.c -- Pre-ANSI 1973/1974 Research UNIX V4 & V5 backend for `compat.h`.
 *
 * Key UNIX V4/V5 kernel behaviors handled here:
 *   1. `creat(path, 0644)` returns a WRITE-ONLY descriptor. For `"w+"` read/write
 *      scratch/swap files, we `creat()`, `close()`, and reopen via `open(path, 2)`.
 *   2. `seek(fd, offset, ptrname)` takes a 16-bit signed `offset`:
 *        - ptrname 0, 1, 2: byte offset (reaches only 0..32767 bytes!)
 *        - ptrname 3, 4, 5: 512-byte block offset (`offset * 512`).
 *      `c_sk32()` rewinds to block 0 (`seek(fd, 0, 0)`), advances in `<= 16384`
 *      block steps via `seek(fd, step, 4)` (8 MiB per step, never negative in
 *      16-bit signed `int`), and finishes with `seek(fd, rem, 1)` (`0..511`),
 *      supporting arbitrary 32-bit offsets across regular files and raw disks
 *      such as `/dev/rp0` (40 MB RP03) or `/dev/rk1..7`.
 */

/*
 * struct cfile:
 * Open file descriptor wrapper tracking exact 32-bit byte position `cf_pos[4]`.
 *   cf_fd  - UNIX V4/V5 kernel file descriptor (0..14)
 *   cf_eof - 1 after `read()` returns 0, cleared on seek
 *   cf_pos - current 32-bit little-endian byte offset
 */
struct cfile {
    int cf_fd;
    int cf_eof;
    char cf_pos[4];
};

/*
 * Self-contained word-aligned coalescing free-list heap allocator over `sbrk()`.
 * Replaces 1973/1974 UNIX V4/V5 `/lib/libc.a`'s `alloc.o`, which uses a large
 * `_slop` increment and calls `write(1, "Out of space\n", 13); exit()` on OOM
 * instead of returning `C_NULL` (preventing `vmem_t` from spilling to disk!).
 */
struct cm_hdr {
    struct cm_hdr *mh_nxt;
    int mh_nu;
};

struct cm_hdr g_cmbas;
struct cm_hdr *g_cmfrp;

struct cm_hdr *cm_more(nu)
int nu;
{
    char *sbrk();
    char *cp;
    struct cm_hdr *up;
    int rnu;

    rnu = (nu < 64) ? 64 : nu;
    if (rnu > 7500) rnu = nu;
    cp = sbrk(rnu * (sizeof *up));
    if (cp == -1 && rnu > nu) {
        rnu = nu;
        cp = sbrk(rnu * (sizeof *up));
    }
    if (cp == -1) return C_NULL;
    up = cp;
    up->mh_nu = rnu;
    c_free(up + 1);
    return g_cmfrp;
}

/* c_addpos: add non-negative 16-bit count `n` into 4-byte little-endian `pos4`. */
int c_addpos(pos4, n)
char *pos4;
int n;
{
    int i;
    int carry;
    int sum;
    carry = n & 0377;
    sum = (pos4[0] & 0377) + carry;
    pos4[0] = sum & 0377;
    carry = ((n >> 8) & 0377) + ((sum >> 8) & 0377);
    for (i = 1; i < 4; i++) {
        sum = (pos4[i] & 0377) + carry;
        pos4[i] = sum & 0377;
        carry = (sum >> 8) & 0377;
    }
    return 0;
}

/*
 * c_open: open `path` under Research UNIX V4/V5.
 *   "r" / "rb" -> `open(path, 0)` (read-only)
 *   "r+"       -> `open(path, 2)` (read-write existing file or raw block device)
 *   "w" / "wb" -> `creat(path, 0644)` (create/truncate write-only)
 *   "w+"       -> `creat` + `close` + `open(path, 2)` (create/truncate read-write)
 */
C_FILE *c_open(path, mode)
char *path;
char *mode;
{
    char *alloc();
    int fd;
    struct cfile *h;
    if (!path || !mode) return C_NULL;
    if (mode[0] == 'r' && mode[1] == '+') {
        fd = open(path, 2);
    } else if (mode[0] == 'w' && mode[1] == '+') {
        fd = creat(path, 0644);
        if (fd < 0) return C_NULL;
        close(fd);
        fd = open(path, 2);
    } else if (mode[0] == 'r') {
        fd = open(path, 0);
    } else if (mode[0] == 'w') {
        fd = creat(path, 0644);
    } else {
        return C_NULL;
    }
    if (fd < 0) return C_NULL;
    h = c_alloc(sizeof *h);
    if (!h) {
        close(fd);
        return C_NULL;
    }
    h->cf_fd = fd;
    h->cf_eof = 0;
    h->cf_pos[0] = 0;
    h->cf_pos[1] = 0;
    h->cf_pos[2] = 0;
    h->cf_pos[3] = 0;
    return h;
}

/* c_close: close UNIX fd and free `struct cfile`. */
int c_close(fp)
C_FILE *fp;
{
    struct cfile *h;
    int r;
    if (!fp) return -1;
    h = fp;
    r = close(h->cf_fd);
    c_free(h);
    return r;
}

/* c_read: read up to `n` bytes from `fp`, advancing 32-bit `cf_pos`. */
int c_read(fp, buf, n)
C_FILE *fp;
char *buf;
int n;
{
    struct cfile *h;
    int total;
    int r;
    if (!fp || n <= 0) return 0;
    h = fp;
    total = 0;
    while (total < n) {
        r = read(h->cf_fd, buf + total, n - total);
        if (r == 0) {
            h->cf_eof = 1;
            break;
        }
        if (r < 0) break;
        c_addpos(h->cf_pos, r);
        total = total + r;
    }
    return total;
}

/* c_write: write `n` bytes to `fp`, advancing 32-bit `cf_pos`. */
int c_write(fp, buf, n)
C_FILE *fp;
char *buf;
int n;
{
    struct cfile *h;
    int total;
    int r;
    if (!fp || n <= 0) return 0;
    h = fp;
    total = 0;
    while (total < n) {
        r = write(h->cf_fd, buf + total, n - total);
        if (r <= 0) return (total > 0) ? total : r;
        c_addpos(h->cf_pos, r);
        total = total + r;
    }
    return total;
}

/* c_seek: small native-int byte seek (kept for small headers and tests). */
int c_seek(fp, off, whence)
C_FILE *fp;
int off;
int whence;
{
    char off4[4];
    struct cfile *h;
    if (!fp) return -1;
    h = fp;
    if (whence == C_SSET && off >= 0) {
        off4[0] = off & 0377;
        off4[1] = (off >> 8) & 0377;
        off4[2] = 0;
        off4[3] = 0;
        return c_sk32(fp, off4, C_SSET);
    }
    h->cf_eof = 0;
    return seek(h->cf_fd, off, whence);
}

/* c_tell: return low 16-bit integer file position of `fp`. */
int c_tell(fp)
C_FILE *fp;
{
    struct cfile *h;
    if (!fp) return -1;
    h = fp;
    return (h->cf_pos[0] & 0377) | ((h->cf_pos[1] & 0377) << 8);
}

/*
 * c_sk32: seek to exact 32-bit unsigned byte offset `off4[0..3]` using V4/V5
 * 512-byte block seeks (`ptrname = 4`, relative blocks in steps <= 16384) plus
 * intra-block byte seek (`ptrname = 1`, `0..511`).
 */
int c_sk32(fp, off4, whence)
C_FILE *fp;
char *off4;
int whence;
{
    struct cfile *h;
    int b0;
    int b1;
    int b2;
    int b3;
    int rem;
    int blks_lo;
    int blks_hi;
    int step;
    if (!fp) return -1;
    h = fp;
    h->cf_eof = 0;
    if (whence == C_SEND) {
        return seek(h->cf_fd, 0, 2);
    }
    if (whence != C_SSET) return -1;
    if (seek(h->cf_fd, 0, 0) < 0) return -1;

    b0 = off4[0] & 0377;
    b1 = off4[1] & 0377;
    b2 = off4[2] & 0377;
    b3 = off4[3] & 0377;

    /* Divide 32-bit offset by 512: rem = low 9 bits, block count = upper 23 bits. */
    rem = b0 | ((b1 & 1) << 8);
    blks_lo = (b1 >> 1) | ((b2 & 0177) << 7); /* low 14 bits of block index (0..16383) */
    blks_hi = (b2 >> 7) | (b3 << 1);          /* count of 16384-block (8 MiB) chunks */

    while (blks_hi > 0) {
        step = 16384;
        if (seek(h->cf_fd, step, 4) < 0) return -1;
        blks_hi = blks_hi - 1;
    }
    if (blks_lo > 0) {
        if (seek(h->cf_fd, blks_lo, 4) < 0) return -1;
    }
    if (rem > 0) {
        if (seek(h->cf_fd, rem, 1) < 0) return -1;
    }
    h->cf_pos[0] = b0;
    h->cf_pos[1] = b1;
    h->cf_pos[2] = b2;
    h->cf_pos[3] = b3;
    return 0;
}

/* c_tl32: copy current 32-bit file position into `out4[0..3]`. */
int c_tl32(fp, out4)
C_FILE *fp;
char *out4;
{
    struct cfile *h;
    if (!fp || !out4) return -1;
    h = fp;
    out4[0] = h->cf_pos[0];
    out4[1] = h->cf_pos[1];
    out4[2] = h->cf_pos[2];
    out4[3] = h->cf_pos[3];
    return 0;
}

/* c_unl: unlink file at `path` (0 = ok, -1 = error). */
int c_unl(path)
char *path;
{
    if (!path) return -1;
    return (unlink(path) < 0) ? -1 : 0;
}

/* c_getc: read 1 unsigned byte (0..255) from fd 0 (stdin), or -1 on EOF. */
int c_getc()
{
    char ch;
    int r;
    r = read(0, &ch, 1);
    if (r <= 0) return -1;
    return ch & 0377;
}

/*
 * c_run: spawn child process `prog` with `argv` using UNIX V4/V5 `fork`,
 * `execv`, and `wait`, returning the child's exit code (0..255) or -1 on error.
 */
int c_run(prog, argv)
char *prog;
char **argv;
{
    int pid;
    int wpid;
    int status;
    pid = fork();
    if (pid < 0) return -1;
    if (pid == 0) {
        execv(prog, argv);
        exit(127);
    }
    status = 0;
    for (;;) {
        wpid = wait(&status);
        if (wpid < 0) return -1;
        if (wpid == pid) break;
    }
    if ((status & 0377) != 0) return -1;
    return (status >> 8) & 0377;
}

/* c_alloc: allocate `n` heap bytes from coalescing `sbrk()` free list. */
char *c_alloc(n)
int n;
{
    struct cm_hdr *p;
    struct cm_hdr *prv;
    int nu;

    if (n <= 0 || n > 28000) return C_NULL;
    nu = ((n + (sizeof *p) - 1) / (sizeof *p)) + 1;
    prv = g_cmfrp;
    if (!prv) {
        g_cmbas.mh_nxt = &g_cmbas;
        g_cmbas.mh_nu = 0;
        g_cmfrp = &g_cmbas;
        prv = &g_cmbas;
    }
    p = prv->mh_nxt;
    for (;;) {
        if (p->mh_nu >= nu) {
            if (p->mh_nu == nu) {
                prv->mh_nxt = p->mh_nxt;
            } else {
                p->mh_nu = p->mh_nu - nu;
                p = p + p->mh_nu;
                p->mh_nu = nu;
            }
            g_cmfrp = prv;
            return p + 1;
        }
        if (p == g_cmfrp) {
            p = cm_more(nu);
            if (!p) return C_NULL;
        }
        prv = p;
        p = p->mh_nxt;
    }
}

/* c_calloc: allocate `count * size` zeroed heap bytes (overflow-checked for 16-bit). */
char *c_calloc(count, size)
int count;
int size;
{
    char *c_mset();
    int total;
    char *p;
    if (count <= 0 || size <= 0) return C_NULL;
    if (count > 28000 / size) return C_NULL;
    total = count * size;
    p = c_alloc(total);
    if (p) c_mset(p, 0, total);
    return p;
}

/* c_reallc: resize heap block `ptr` from `old_n` bytes to `new_n` bytes. */
char *c_reallc(ptr, old_n, new_n)
char *ptr;
int old_n;
int new_n;
{
    char *c_mcpy();
    char *p;
    int copy_n;
    if (new_n <= 0) {
        if (ptr) c_free(ptr);
        return C_NULL;
    }
    p = c_alloc(new_n);
    if (!p) return C_NULL;
    if (ptr) {
        copy_n = old_n;
        if (new_n < copy_n) copy_n = new_n;
        if (copy_n > 0) c_mcpy(p, ptr, copy_n);
        c_free(ptr);
    }
    return p;
}

/* c_free: return block `ptr` to free list, coalescing adjacent neighbors. */
int c_free(ptr)
char *ptr;
{
    struct cm_hdr *bp;
    struct cm_hdr *p;

    if (!ptr || !g_cmfrp) return 0;
    bp = ptr;
    bp = bp - 1;
    p = g_cmfrp;
    while (!(bp > p && bp < p->mh_nxt)) {
        if (p >= p->mh_nxt && (bp > p || bp < p->mh_nxt)) break;
        p = p->mh_nxt;
    }
    if (bp + bp->mh_nu == p->mh_nxt) {
        bp->mh_nu = bp->mh_nu + p->mh_nxt->mh_nu;
        bp->mh_nxt = p->mh_nxt->mh_nxt;
    } else {
        bp->mh_nxt = p->mh_nxt;
    }
    if (p + p->mh_nu == bp) {
        p->mh_nu = p->mh_nu + bp->mh_nu;
        p->mh_nxt = bp->mh_nxt;
    } else {
        p->mh_nxt = bp;
    }
    g_cmfrp = p;
    return 0;
}

/* c_mcpy: copy `n` non-overlapping bytes from `src` to `dst`. */
char *c_mcpy(dst, src, n)
char *dst;
char *src;
int n;
{
    int i;
    for (i = 0; i < n; i++) dst[i] = src[i];
    return dst;
}

/* c_mmov: copy `n` potentially overlapping bytes from `src` to `dst`. */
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

/* c_mset: fill `n` bytes at `dst` with `c`. */
char *c_mset(dst, c, n)
char *dst;
int c;
int n;
{
    int i;
    for (i = 0; i < n; i++) dst[i] = c;
    return dst;
}

/* c_mcmp: three-way unsigned byte comparison over `n` bytes. */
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

/* c_slen: NUL-terminated string length. */
int c_slen(s)
char *s;
{
    int n;
    n = 0;
    while (s[n]) n++;
    return n;
}

/* c_scmp: unsigned NUL-terminated string compare. */
int c_scmp(a, b)
char *a;
char *b;
{
    int i;
    i = 0;
    while (a[i] && a[i] == b[i]) i++;
    return (a[i] & 0377) - (b[i] & 0377);
}

/* c_sncmp: bounded unsigned string compare up to `n` bytes. */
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

/* c_putch: write 1 byte `c` to fd 1 (stdout). */
int c_putch(c)
int c;
{
    char ch;
    ch = c;
    write(1, &ch, 1);
    return c & 0377;
}

/* c_eputch: write 1 byte `c` to fd 2 (stderr). */
int c_eputch(c)
int c;
{
    char ch;
    ch = c;
    write(2, &ch, 1);
    return c & 0377;
}

/* c_puts: write NUL-terminated string `s` to fd 1 (stdout). */
int c_puts(s)
char *s;
{
    return write(1, s, c_slen(s));
}

/* c_eputs: write NUL-terminated string `s` to fd 2 (stderr). */
int c_eputs(s)
char *s;
{
    return write(2, s, c_slen(s));
}

/* c_exit: terminate process with exit code `code` (`/lib/crt0.o` clears r0!). */
int c_exit(code)
int code;
{
    exit(code);
    return code;
}
