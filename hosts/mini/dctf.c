#include "compat.h"
#include "dctf.h"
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
 * dctf.c -- 128-bit Document Character (`cp_t`), `DcTF`, `DcMixed3` (`DcMM`),
 * numeric/string literal, error-record, and pin-description codecs.
 * Pure pre-ANSI K&R C (compiles cleanly under UNIX V4/V5 `/bin/cc` and ISO C).
 */

/* cp_add_int: add non-negative native `int n` to 128-bit `a` (16/32-bit safe). */
int cp_add_int(a, n)
cp_t *a;
int n;
{
    int i;
    int nb;
    int carry;
    int addb;
    int s;
    nb = sizeof nb;
    carry = 0;
    for (i = 0; i < 16; i++) {
        addb = (i < nb) ? (n & 0377) : 0;
        if (i < nb) n = n >> 8;
        if (addb == 0 && carry == 0 && i >= nb) break;
        s = (a->b[i] & 0377) + addb + carry;
        a->b[i] = s & 0377;
        carry = (s >> 8) & 0377;
    }
    return 0;
}

/* cp_zero: set all 16 bytes of `out` to 0. */
int cp_zero(out)
cp_t *out;
{
    int i;
    for (i = 0; i < 16; i++) out->b[i] = 0;
    return 0;
}

/* cp_from_int: set `out` from non-negative native `int v` (16-bit & 32-bit safe). */
int cp_from_int(v, out)
int v;
cp_t *out;
{
    int i;
    int nb;
    cp_zero(out);
    if (v <= 0) return 0;
    nb = sizeof nb;
    if (nb > 16) nb = 16;
    for (i = 0; i < nb; i++) {
        out->b[i] = v & 0377;
        v = v >> 8;
    }
    return 0;
}

/* cp_f32: zero-extend 4-byte little-endian unsigned `in4[0..3]` into `out`. */
int cp_f32(in4, out)
char *in4;
cp_t *out;
{
    cp_zero(out);
    out->b[0] = in4[0];
    out->b[1] = in4[1];
    out->b[2] = in4[2];
    out->b[3] = in4[3];
    return 0;
}

/* cp_u32: if `a < 2^32`, copy `a->b[0..3]` to `out4` and return 1; else 0. */
int cp_u32(a, out4)
cp_t *a;
char *out4;
{
    int i;
    for (i = 4; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    if (out4) {
        out4[0] = a->b[0];
        out4[1] = a->b[1];
        out4[2] = a->b[2];
        out4[3] = a->b[3];
    }
    return 1;
}

/* cp_short: encode Short Dc ID `n` (`1114112 + n`, `0 <= n <= 65535`). */
int cp_short(n, out)
int n;
cp_t *out;
{
    cp_zero(out);
    out->b[0] = n & 0377;
    out->b[1] = (n >> 8) & 0377;
    out->b[2] = 021;
    return 0;
}

/* cp_fmt: encode Format Dc ID `f<n>` (`2228224 + n`). */
int cp_fmt(n, out)
int n;
cp_t *out;
{
    cp_zero(out);
    out->b[2] = 042;
    cp_add_int(out, n);
    return 0;
}

/* cp_copy: copy 128-bit `src` into `dst`. */
int cp_copy(dst, src)
cp_t *dst;
cp_t *src;
{
    char *c_mcpy();
    memcpy(dst->b, src->b, 16);
    return 0;
}

/* cp_is_zero: return 1 if `a == 0`, else 0. */
int cp_is_zero(a)
cp_t *a;
{
    int i;
    for (i = 0; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    return 1;
}

/* cp_eq: return 1 if `a == b`, else 0. */
int cp_eq(a, b)
cp_t *a;
cp_t *b;
{
    int i;
    for (i = 0; i < 16; i++) {
        if (a->b[i] != b->b[i]) return 0;
    }
    return 1;
}

/* cp_cmp: unsigned 128-bit three-way compare (-1, 0, +1). */
int cp_cmp(a, b)
cp_t *a;
cp_t *b;
{
    int i;
    int av;
    int bv;
    for (i = 15; i >= 0; i--) {
        av = a->b[i] & 0377;
        bv = b->b[i] & 0377;
        if (av < bv) return -1;
        if (av > bv) return 1;
    }
    return 0;
}

/*
 * cp_fits_int: return 1 if `a` fits in a non-negative native signed `int`
 * (`0..32767` on 16-bit PDP-11, `0..2147483647` on 32/64-bit hosts).
 */
int cp_fits_int(a)
cp_t *a;
{
    int i;
    int nb;
    nb = sizeof nb;
    if (nb > 4) nb = 4;
    for (i = nb; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    if ((a->b[nb - 1] & 0200) != 0) return 0;
    return 1;
}

/* cp_to_int: extract non-negative native `int` value from `a`. */
int cp_to_int(a)
cp_t *a;
{
    int nb;
    int lo;
    int hi;
    lo = (a->b[0] & 0377) | ((a->b[1] & 0377) << 8);
    nb = sizeof nb;
    if (nb >= 4) {
        hi = (a->b[2] & 0377) | ((a->b[3] & 0377) << 8);
        return lo | (hi << 16);
    }
    return lo;
}

/*
 * cp_is_short: return 1 if `a` is in the Short Dc block (`1114112..1179647` or
 * non-negative int Short ID `0..32767` on 16-bit), writing Short ID to `*out_n`.
 */
int cp_is_short(a, out_n)
cp_t *a;
int *out_n;
{
    int i;
    int v;
    int nb;
    for (i = 3; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    if ((a->b[2] & 0377) != 021) return 0;
    nb = sizeof nb;
    if (nb < 4 && (a->b[1] & 0200) != 0) return 0;
    v = (a->b[0] & 0377) | ((a->b[1] & 0377) << 8);
    if (out_n) *out_n = v;
    return 1;
}

/*
 * cp_is_fmt: return 1 if `a` is in the Format Dc block (`2228224..3342335`,
 * `042 <= b[2] <= 062`), writing Format ID `n` to `*out_n` when representable.
 */
int cp_is_fmt(a, out_n)
cp_t *a;
int *out_n;
{
    int i;
    int b2;
    int nb;
    int v;
    for (i = 3; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    b2 = a->b[2] & 0377;
    if (b2 < 042 || b2 > 062) return 0;
    nb = sizeof nb;
    if (nb < 4) {
        if (b2 != 042 || (a->b[1] & 0200) != 0) return 0;
        v = (a->b[0] & 0377) | ((a->b[1] & 0377) << 8);
    } else {
        v = (a->b[0] & 0377) | ((a->b[1] & 0377) << 8) | ((b2 - 042) << 16);
    }
    if (out_n) *out_n = v;
    return 1;
}

/*
 * cp_isys: return 1 if `a` is in the 64-bit System graph region
 * `8589934592..=17179869183` (`2^33 .. 2^34 - 1`, i.e. `b[4]` in `{2, 3}`).
 */
int cp_isys(a)
cp_t *a;
{
    int i;
    int b4;
    for (i = 5; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    b4 = a->b[4] & 0377;
    return (b4 == 2 || b4 == 3) ? 1 : 0;
}

/* cp_bitlen: return `1 + floor(log2(a))`, or `0` when `a == 0`. */
int cp_bitlen(a)
cp_t *a;
{
    int i;
    int bit;
    int bv;
    for (i = 15; i >= 0; i--) {
        bv = a->b[i] & 0377;
        if (bv != 0) {
            for (bit = 7; bit >= 0; bit--) {
                if ((bv >> bit) & 1) {
                    return i * 8 + bit + 1;
                }
            }
        }
    }
    return 0;
}

/* cp_get_bit: return bit `bit` (`0..127`) of `a` (`0` or `1`). */
int cp_get_bit(a, bit)
cp_t *a;
int bit;
{
    if (bit < 0 || bit >= 128) return 0;
    return ((a->b[bit >> 3] & 0377) >> (bit & 7)) & 1;
}

/* cp_shl6_or: shift `a` left by 6 bits and OR in `(sixbits & 077)`. */
int cp_shl6_or(a, sixbits)
cp_t *a;
int sixbits;
{
    int i;
    int carry;
    int cur;
    carry = sixbits & 077;
    for (i = 0; i < 16; i++) {
        cur = ((a->b[i] & 0377) << 6) | carry;
        a->b[i] = cur & 0377;
        carry = (cur >> 8) & 0377;
    }
    return 0;
}

/* cp_shr6: logical right-shift `a` by 6 bits. */
int cp_shr6(a)
cp_t *a;
{
    int i;
    int lo;
    int hi;
    for (i = 0; i < 15; i++) {
        lo = (a->b[i] & 0377) >> 6;
        hi = ((a->b[i + 1] & 077) << 2) & 0377;
        a->b[i] = lo | hi;
    }
    a->b[15] = (a->b[15] & 0377) >> 6;
    return 0;
}

int out_str(fp, s)
C_FILE *fp;
char *s;
{
    return c_write(fp, s, strlen(s));
}

int out_uint(fp, v)
C_FILE *fp;
int v;
{
    char buf[12];
    int i;
    int n;
    if (v == 0) return c_write(fp, "0", 1);
    n = 0;
    while (v > 0 && n < 12) {
        buf[n++] = '0' + (v % 10);
        v = v / 10;
    }
    for (i = n - 1; i >= 0; i--) {
        c_write(fp, buf + i, 1);
    }
    return 0;
}

int out_hex2(fp, b)
C_FILE *fp;
int b;
{
    char *hx;
    char pair[2];
    hx = "0123456789abcdef";
    pair[0] = hx[(b >> 4) & 017];
    pair[1] = hx[b & 017];
    return c_write(fp, pair, 2);
}

/* cp_print: write concise human-readable Dc shorthand for `a` to `fp`. */
int cp_print(a, fp)
cp_t *a;
C_FILE *fp;
{
    int n;
    int i;
    int started;
    char ch;
    if (cp_is_short(a, &n)) {
        out_uint(fp, n);
    } else if (cp_is_fmt(a, &n)) {
        out_str(fp, "f");
        out_uint(fp, n);
    } else if (cp_fits_int(a)) {
        n = cp_to_int(a);
        if (n >= 32 && n < 127) {
            ch = n;
            out_str(fp, "'");
            c_write(fp, &ch, 1);
            out_str(fp, "'");
        } else {
            out_str(fp, "u");
            out_uint(fp, n);
        }
    } else {
        out_str(fp, "0x");
        started = 0;
        for (i = 15; i >= 0; i--) {
            if (started || a->b[i] != 0 || i == 0) {
                out_hex2(fp, a->b[i] & 0377);
                started = 1;
            }
        }
    }
    return 0;
}

/* cp_pseq: print space-separated sequence `cps[0..len-1]` to `fp`. */
int cp_pseq(cps, len, fp)
cp_t *cps;
int len;
C_FILE *fp;
{
    int i;
    for (i = 0; i < len; i++) {
        if (i > 0) out_str(fp, " ");
        cp_print(&cps[i], fp);
    }
    return 0;
}

/* Dynamic byte buffer (`bytebuf_t`) */
int bb_init(b)
bytebuf_t *b;
{
    b->data = C_NULL;
    b->len = 0;
    b->cap = 0;
    return 0;
}

int bb_free(b)
bytebuf_t *b;
{
    c_free(b->data);
    b->data = C_NULL;
    b->len = 0;
    b->cap = 0;
    return 0;
}

int bb_clear(b)
bytebuf_t *b;
{
    b->len = 0;
    return 0;
}

int bb_reserve(b, extra)
bytebuf_t *b;
int extra;
{
    char *c_reallc();
    int need;
    int ncap;
    char *nd;
    if (extra < 0) return -1;
    need = b->len + extra;
    if (need < b->len) return -1;
    if (need <= b->cap) return 0;
    ncap = b->cap ? b->cap : 64;
    while (ncap < need) {
        if (ncap > 15000 && (sizeof ncap) < 4) {
            ncap = need;
            break;
        }
        ncap = ncap * 2;
    }
    nd = c_reallc(b->data, b->cap, ncap);
    if (!nd) return -1;
    b->data = nd;
    b->cap = ncap;
    return 0;
}

int bb_push(b, c)
bytebuf_t *b;
int c;
{
    if (bb_reserve(b, 1) != 0) return -1;
    b->data[b->len++] = c;
    return 0;
}

int bb_app(b, src, n)
bytebuf_t *b;
char *src;
int n;
{
    char *c_mcpy();
    if (n <= 0) return 0;
    if (bb_reserve(b, n) != 0) return -1;
    memcpy(b->data + b->len, src, n);
    b->len = b->len + n;
    return 0;
}

/* bb_au32: append 4-byte little-endian integer `v` (16/32-bit safe). */
int bb_au32(b, v)
bytebuf_t *b;
int v;
{
    char tmp[4];
    int sz;
    sz = sizeof sz;
    tmp[0] = v & 0377;
    tmp[1] = (v >> 8) & 0377;
    if (sz >= 4) {
        tmp[2] = (v >> 16) & 0377;
        tmp[3] = (v >> 24) & 0377;
    } else {
        tmp[2] = 0;
        tmp[3] = 0;
    }
    return bb_app(b, tmp, 4);
}

/* bb_auleb: append unsigned LEB128 from non-negative native `int v`. */
int bb_auleb(b, v)
bytebuf_t *b;
int v;
{
    cp_t tmp;
    cp_from_int(v, &tmp);
    return bb_aucp(b, &tmp);
}

/* bb_asleb: append signed LEB128 from signed native `int v`. */
int bb_asleb(b, v)
bytebuf_t *b;
int v;
{
    int more;
    int byte;
    more = 1;
    while (more) {
        byte = v & 0177;
        v = v >> 7;
        if ((v == 0 && (byte & 0100) == 0) || (v == -1 && (byte & 0100) != 0)) {
            more = 0;
        } else {
            byte = byte | 0200;
        }
        if (bb_push(b, byte) != 0) return -1;
    }
    return 0;
}

/* bb_aucp: append unsigned LEB128 directly from 128-bit `cp_t *mag`. */
int bb_aucp(b, mag)
bytebuf_t *b;
cp_t *mag;
{
    cp_t cur;
    int byte;
    int i;
    cp_copy(&cur, mag);
    do {
        byte = cur.b[0] & 0177;
        for (i = 0; i < 15; i++) {
            cur.b[i] = (((cur.b[i] & 0377) >> 7) |
                        ((cur.b[i + 1] & 0177) << 1)) & 0377;
        }
        cur.b[15] = (cur.b[15] & 0377) >> 7;
        if (!cp_is_zero(&cur)) byte = byte | 0200;
        if (bb_push(b, byte) != 0) return -1;
    } while (!cp_is_zero(&cur));
    return 0;
}

/* bb_ascp: append signed LEB128 from `(neg, mag)` 128-bit magnitude. */
int bb_ascp(b, neg, mag)
bytebuf_t *b;
int neg;
cp_t *mag;
{
    char val[16];
    int i;
    int carry;
    int more;
    int s;
    int byte;
    int sign_fill;
    int all_same;
    int exp;
    for (i = 0; i < 16; i++) val[i] = mag->b[i];
    if (neg && !cp_is_zero(mag)) {
        carry = 1;
        for (i = 0; i < 16; i++) {
            s = ((~val[i]) & 0377) + carry;
            val[i] = s & 0377;
            carry = (s >> 8) & 0377;
        }
    }
    more = 1;
    while (more) {
        byte = val[0] & 0177;
        sign_fill = (val[15] & 0200) ? 0376 : 0;
        for (i = 0; i < 15; i++) {
            val[i] = (((val[i] & 0377) >> 7) | ((val[i + 1] & 0177) << 1)) & 0377;
        }
        val[15] = (((val[15] & 0377) >> 7) | sign_fill) & 0377;
        all_same = 1;
        exp = (byte & 0100) ? 0377 : 0;
        for (i = 0; i < 16; i++) {
            if ((val[i] & 0377) != exp) {
                all_same = 0;
                break;
            }
        }
        if (all_same) {
            more = 0;
        } else {
            byte = byte | 0200;
        }
        if (bb_push(b, byte) != 0) return -1;
    }
    return 0;
}

/* Dynamic codepoint buffer (`cpbuf_t`) */
int cb_init(b)
cpbuf_t *b;
{
    b->cdata = C_NULL;
    b->clen = 0;
    b->ccap = 0;
    return 0;
}

int cb_free(b)
cpbuf_t *b;
{
    c_free(b->cdata);
    b->cdata = C_NULL;
    b->clen = 0;
    b->ccap = 0;
    return 0;
}

int cb_clear(b)
cpbuf_t *b;
{
    b->clen = 0;
    return 0;
}

int cb_push(b, c)
cpbuf_t *b;
cp_t *c;
{
    char *c_reallc();
    int ncap;
    char *nd;
    if (b->clen >= b->ccap) {
        ncap = b->ccap ? (b->ccap * 2) : 32;
        if ((sizeof ncap) < 4 && ncap > 1800) ncap = b->clen + 16;
        nd = c_reallc(b->cdata, b->ccap * 16, ncap * 16);
        if (!nd) return -1;
        b->cdata = nd;
        b->ccap = ncap;
    }
    cp_copy(&b->cdata[b->clen++], c);
    return 0;
}

int cb_app(b, src, n)
cpbuf_t *b;
cp_t *src;
int n;
{
    int i;
    if (n <= 0) return 0;
    for (i = 0; i < n; i++) {
        if (cb_push(b, &src[i]) != 0) return -1;
    }
    return 0;
}

/*
 * dt_dec1: decode 1 canonical (shortest-form) DcTF codepoint at `*pos`.
 * Rejects truncated sequences, non-continuation bytes (`(cb & 0300) != 0200`),
 * and overlong non-shortest encodings. Returns 0 on success, -1 on error.
 */
int dt_dec1(buf, len, pos, out)
char *buf;
int len;
int *pos;
cp_t *out;
{
    int p;
    int b0;
    int b1;
    int k;
    int t;
    int ncont;
    int n;
    int m;
    int i;
    int cb;
    int min_bits;
    cp_t val;

    p = *pos;
    if (p < 0 || p >= len) return -1;
    b0 = buf[p++] & 0377;
    if (b0 < 0200) {
        cp_from_int(b0, out);
        *pos = p;
        return 0;
    }
    if (b0 == 0377) {
        if (p >= len) return -1;
        b1 = buf[p++] & 0377;
        if ((b1 & 0300) != 0200) return -1;
        k = (b1 >> 2) & 017;
        t = b1 & 03;
        ncont = 6 + k;
        if (ncont > len - p) return -1;
        cp_from_int(t, &val);
        for (i = 0; i < ncont; i++) {
            cb = buf[p++] & 0377;
            if ((cb & 0300) != 0200) return -1;
            cp_shl6_or(&val, cb & 077);
        }
        min_bits = (k == 0) ? 37 : (3 + 6 * (5 + k));
        if (cp_bitlen(&val) < min_bits) return -1;
        cp_copy(out, &val);
        *pos = p;
        return 0;
    }
    n = 0;
    m = 0200;
    while ((b0 & m) != 0) {
        n++;
        m = (m >> 1) & 0377;
    }
    if (n < 2 || n > 7) return -1;
    if (n - 1 > len - p) return -1;
    cp_from_int(b0 & ((1 << (8 - n)) - 1), &val);
    for (i = 0; i < n - 1; i++) {
        cb = buf[p++] & 0377;
        if ((cb & 0300) != 0200) return -1;
        cp_shl6_or(&val, cb & 077);
    }
    min_bits = (n == 2) ? 8 : (5 * n - 3);
    if (cp_bitlen(&val) < min_bits) return -1;
    cp_copy(out, &val);
    *pos = p;
    return 0;
}

/* dt_enc1: encode 128-bit `c` into shortest-form DcTF bytes in `out`. */
int dt_enc1(c, out)
cp_t *c;
bytebuf_t *out;
{
    int blen;
    int n;
    int maxbits;
    int lead;
    int shift;
    int top;
    int i;
    int s;
    int g;
    int j;
    int k;
    int ncont;
    int t;
    int gs;

    blen = cp_bitlen(c);
    if (blen <= 7) {
        return bb_push(out, c->b[0] & 0377);
    }
    for (n = 2; n <= 7; n++) {
        maxbits = (7 - n) + 6 * (n - 1);
        if (blen <= maxbits) {
            lead = (0377 << (8 - n)) & 0377;
            shift = 6 * (n - 1);
            top = 0;
            for (i = maxbits - 1; i >= shift; i--) {
                top = (top << 1) | cp_get_bit(c, i);
            }
            if (bb_push(out, lead | top) != 0) return -1;
            for (i = n - 2; i >= 0; i--) {
                s = i * 6;
                g = 0;
                for (j = 5; j >= 0; j--) {
                    g = (g << 1) | cp_get_bit(c, s + j);
                }
                if (bb_push(out, 0200 | g) != 0) return -1;
            }
            return 0;
        }
    }
    for (k = 0; k < 16; k++) {
        ncont = 6 + k;
        maxbits = 2 + 6 * ncont;
        if (blen <= maxbits) {
            if (bb_push(out, 0377) != 0) return -1;
            s = 6 * ncont;
            t = (cp_get_bit(c, s + 1) << 1) | cp_get_bit(c, s);
            if (bb_push(out, 0200 | (k << 2) | t) != 0) return -1;
            for (i = ncont - 1; i >= 0; i--) {
                gs = i * 6;
                g = 0;
                for (j = 5; j >= 0; j--) {
                    g = (g << 1) | cp_get_bit(c, gs + j);
                }
                if (bb_push(out, 0200 | g) != 0) return -1;
            }
            return 0;
        }
    }
    return -1;
}

/* dt_deca: decode pure DcTF byte slice `buf[0..len-1]` into `out`. */
int dt_deca(buf, len, out)
char *buf;
int len;
cpbuf_t *out;
{
    int pos;
    cp_t c;
    pos = 0;
    while (pos < len) {
        if (dt_dec1(buf, len, &pos, &c) != 0) return -1;
        if (cb_push(out, &c) != 0) return -1;
    }
    return 0;
}

/* dt_enca: encode `cps[0..len-1]` into DcTF bytes in `out`. */
int dt_enca(cps, len, out)
cp_t *cps;
int len;
bytebuf_t *out;
{
    int i;
    for (i = 0; i < len; i++) {
        if (dt_enc1(&cps[i], out) != 0) return -1;
    }
    return 0;
}

/*
 * dm_skhd: return 21 if `buf[0..len-1]` starts with the 21-byte on-disk `.dcmm`
 * identification header (`"DcMM\0"` + 16-byte UUID), else 0.
 */
int dm_skhd(buf, len)
char *buf;
int len;
{
    if (len >= 21 &&
        (buf[0] & 0377) == 0104 &&
        (buf[1] & 0377) == 0143 &&
        (buf[2] & 0377) == 0115 &&
        (buf[3] & 0377) == 0115 &&
        (buf[4] & 0377) == 0000) {
        return 21;
    }
    return 0;
}

/*
 * dm_rbe: decode 16-byte big-endian unsigned integer at `p` into non-negative
 * native `int *out_n`. Returns 0 on success, -1 if value overflows native int.
 */
int dm_rbe(p, out_n)
char *p;
int *out_n;
{
    int nb;
    int zend;
    int i;
    int v;
    nb = sizeof nb;
    if (nb > 4) nb = 4;
    zend = 16 - nb;
    for (i = 0; i < zend; i++) {
        if (p[i] != 0) return -1;
    }
    if ((p[zend] & 0200) != 0) return -1;
    v = 0;
    for (i = zend; i < 16; i++) {
        v = (v << 8) | (p[i] & 0377);
    }
    *out_n = v;
    return 0;
}

/*
 * dm_rlen: inspect bytes starting at `p203` (immediately after `Dc 203`).
 * Returns:
 *    1 : valid raw `DcMixed3` (`0x80..0x84`) or legacy `DcMixed2` (`0..4`) frame;
 *        populates `*out_flen` (bytes from `p203` to frame end), `*out_doff` /
 *        `*out_dlen` (payload slice), and `*out_moff` / `*out_mlen` (metadata).
 *    0 : `buf[p203]` is not a raw binary frame tag (ordinary Base64 Dc 203).
 *   -1 : `buf[p203]` is a raw frame tag whose header or payload is malformed.
 */
int dm_rlen(buf, len, p203, out_flen, out_doff, out_dlen, out_moff, out_mlen)
char *buf;
int len;
int p203;
int *out_flen;
int *out_doff;
int *out_dlen;
int *out_moff;
int *out_mlen;
{
    int tb;
    int tn;
    int is_v3;
    int is_v2;
    int p;
    int dlen;
    int mlen;
    int moff;
    int doff;

    if (p203 >= len) return 0;
    tb = buf[p203] & 0377;
    is_v3 = ((tb & 0300) == 0200);
    is_v2 = (tb < 5);
    if (!is_v3 && !is_v2) return 0;
    tn = tb & 0177;
    if (tn > 4) return is_v3 ? -1 : 0;

    p = p203 + 1;
    if (16 > len - p) return -1;
    if (dm_rbe(buf + p, &dlen) != 0) return -1;
    p = p + 16;

    moff = 0;
    mlen = 0;
    if (tn == 0 || tn == 1) {
        doff = p;
    } else if (tn == 2) {
        if (16 > len - p) return -1;
        if (dm_rbe(buf + p, &mlen) != 0) return -1;
        p = p + 16;
        if (mlen > len - p) return -1;
        moff = p;
        doff = p + mlen;
    } else {
        if (32 > len - p) return -1;
        doff = p + 32;
    }
    if (dlen > len - doff) return -1;

    if (out_flen) *out_flen = (doff + dlen) - p203;
    if (out_doff) *out_doff = doff;
    if (out_dlen) *out_dlen = dlen;
    if (out_moff) *out_moff = moff;
    if (out_mlen) *out_mlen = mlen;
    return 1;
}

/* dm_b64: append Base64 Dcs (Short Dc 127..190, pad 195) for `payload[0..plen-1]`. */
int dm_b64(payload, plen, out)
char *payload;
int plen;
cpbuf_t *out;
{
    int i;
    int b0;
    int b1;
    int b2;
    cp_t tmp;
    for (i = 0; i < plen; i = i + 3) {
        b0 = payload[i] & 0377;
        b1 = (i + 1 < plen) ? (payload[i + 1] & 0377) : 0;
        b2 = (i + 2 < plen) ? (payload[i + 2] & 0377) : 0;
        cp_short(127 + ((b0 >> 2) & 63), &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        cp_short(127 + (((b0 & 3) << 4) | ((b1 >> 4) & 15)), &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        if (i + 1 < plen) cp_short(127 + (((b1 & 15) << 2) | ((b2 >> 6) & 3)), &tmp);
        else cp_short(195, &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        if (i + 2 < plen) cp_short(127 + (b2 & 63), &tmp);
        else cp_short(195, &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
    }
    return 0;
}

/*
 * dm_deca: decode a `DcMixed3` / `DcMixed2` / `DcTF` byte buffer into `cp_t`
 * codepoints in `out` (auto-skipping an optional 21-byte `DcMM\0` file header
 * and expanding any raw `Dc 203` binary frame into canonical `Dc 203 [meta]
 * [number:dlen] [base64 Dcs] Dc 204` tokens).
 */
int dm_deca(buf, len, out)
char *buf;
int len;
cpbuf_t *out;
{
    int pos;
    int esc;
    int sn;
    int r;
    int flen;
    int doff;
    int dlen;
    int moff;
    int mlen;
    int mp;
    cp_t c;
    cp_t mc;
    cp_t tag;

    pos = dm_skhd(buf, len);
    esc = 0;
    while (pos < len) {
        if (dt_dec1(buf, len, &pos, &c) != 0) return -1;
        if (cb_push(out, &c) != 0) return -1;
        if (esc) {
            esc = 0;
            continue;
        }
        if (cp_is_short(&c, &sn) && sn == 255) {
            esc = 1;
            continue;
        }
        if (cp_is_short(&c, &sn) && sn == 203) {
            r = dm_rlen(buf, len, pos, &flen, &doff, &dlen, &moff, &mlen);
            if (r < 0) return -1;
            if (r > 0) {
                mp = moff;
                while (mp < moff + mlen) {
                    if (dt_dec1(buf, moff + mlen, &mp, &mc) != 0) return -1;
                    if (cb_push(out, &mc) != 0) return -1;
                }
                if (dc_wint(dlen, out) != 0) return -1;
                if (dm_b64(buf + doff, dlen, out) != 0) return -1;
                cp_short(204, &tag);
                if (cb_push(out, &tag) != 0) return -1;
                pos = pos + flen;
            }
        }
    }
    return 0;
}

/*
 * dm_uwst: unwrap a `[string]` literal (`Dc 260 [264 | 262 264 263]? ... Dc 261`)
 * starting at `*pos` in `buf[0..len-1]` directly into raw `DcMixed3` bytes in
 * `out`, preserving embedded `0x80..0x83` binary frames in O(1) at 1.0x size.
 */
int dm_uwst(buf, len, pos, out)
char *buf;
int len;
int *pos;
bytebuf_t *out;
{
    int p;
    int p2;
    int ts;
    int sn;
    int r;
    int flen;
    cp_t c;
    cp_t t2;
    cp_t t3;

    p = *pos;
    if (dt_dec1(buf, len, &p, &c) != 0) return -1;
    if (!cp_is_short(&c, &sn) || sn != 260) return -1;

    /* Optional type header: `264` or `262 264 263`. */
    p2 = p;
    if (dt_dec1(buf, len, &p2, &c) == 0 && cp_is_short(&c, &sn)) {
        if (sn == 264) {
            p = p2;
        } else if (sn == 262) {
            if (dt_dec1(buf, len, &p2, &t2) != 0 ||
                !cp_is_short(&t2, &sn) || sn != 264) return -1;
            if (dt_dec1(buf, len, &p2, &t3) != 0 ||
                !cp_is_short(&t3, &sn) || sn != 263) return -1;
            p = p2;
        }
    }

    while (p < len) {
        ts = p;
        if (dt_dec1(buf, len, &p, &c) != 0) return -1;
        if (cp_is_short(&c, &sn) && sn == 261) {
            *pos = p;
            return 0;
        }
        if (cp_is_short(&c, &sn) && sn == 255) {
            ts = p;
            if (dt_dec1(buf, len, &p, &c) != 0) return -1;
            if (bb_app(out, buf + ts, p - ts) != 0) return -1;
        } else if (cp_is_short(&c, &sn) && sn == 203) {
            r = dm_rlen(buf, len, p, &flen, C_NULL, C_NULL, C_NULL, C_NULL);
            if (r < 0) return -1;
            if (r > 0) {
                if (bb_app(out, buf + ts, (p - ts) + flen) != 0) return -1;
                p = p + flen;
            } else {
                if (bb_app(out, buf + ts, p - ts) != 0) return -1;
            }
        } else {
            if (bb_app(out, buf + ts, p - ts) != 0) return -1;
        }
    }
    return -1;
}

/*
 * dm_wrst: wrap raw `DcMixed3` bytes `raw[0..raw_len-1]` into a canonical
 * `[string]` literal (`Dc 260 262 264 263 <escaped> Dc 261`) in `out`,
 * preserving embedded `0x80..0x83` frames at 1.0x size (upgrading any legacy
 * `DcMixed2` frame tags via `| 0200`).
 */
int dm_wrst(raw, raw_len, out)
char *raw;
int raw_len;
bytebuf_t *out;
{
    int p;
    int ts;
    int sn;
    int r;
    int flen;
    cp_t c;
    cp_t esc_cp;
    cp_t hdr[4];
    int i;

    cp_short(260, &hdr[0]);
    cp_short(262, &hdr[1]);
    cp_short(264, &hdr[2]);
    cp_short(263, &hdr[3]);
    for (i = 0; i < 4; i++) {
        if (dt_enc1(&hdr[i], out) != 0) return -1;
    }
    cp_short(255, &esc_cp);

    p = dm_skhd(raw, raw_len);
    while (p < raw_len) {
        ts = p;
        if (dt_dec1(raw, raw_len, &p, &c) != 0) return -1;
        if (cp_is_short(&c, &sn) && sn == 203) {
            r = dm_rlen(raw, raw_len, p, &flen, C_NULL, C_NULL, C_NULL, C_NULL);
            if (r < 0) return -1;
            if (r > 0) {
                if (bb_app(out, raw + ts, p - ts) != 0) return -1;
                if (bb_push(out, (raw[p] & 0377) | 0200) != 0) return -1;
                if (flen > 1 && bb_app(out, raw + p + 1, flen - 1) != 0) return -1;
                p = p + flen;
                continue;
            }
            if (dt_enc1(&esc_cp, out) != 0) return -1;
            if (bb_app(out, raw + ts, p - ts) != 0) return -1;
        } else if (cp_is_short(&c, &sn) &&
                   (sn == 255 || sn == 261 || sn == 2239)) {
            if (dt_enc1(&esc_cp, out) != 0) return -1;
            if (bb_app(out, raw + ts, p - ts) != 0) return -1;
        } else {
            if (bb_app(out, raw + ts, p - ts) != 0) return -1;
        }
    }
    cp_short(261, &c);
    return dt_enc1(&c, out);
}

/* dc_rnum: read `[number]` (`Dc 6 <fmt> [Dc 11]? <b64_digit>+ Dc 7`). */
int dc_rnum(cps, len, pos, neg, mag)
cp_t *cps;
int len;
int *pos;
int *neg;
cp_t *mag;
{
    int p;
    int n;
    cp_t val;
    int is_neg;
    int saw_digit;
    p = *pos;
    if (p + 3 > len) return -1;
    if (!cp_is_short(&cps[p], &n) || n != 6) return -1;
    p++;
    if (!cp_is_fmt(&cps[p], C_NULL)) return -1;
    p++;
    is_neg = 0;
    if (p < len && cp_is_short(&cps[p], &n) && n == 11) {
        is_neg = 1;
        p++;
    }
    cp_zero(&val);
    saw_digit = 0;
    while (p < len && cp_is_short(&cps[p], &n) && n >= 127 && n <= 190) {
        cp_shl6_or(&val, n - 127);
        saw_digit = 1;
        p++;
    }
    if (!saw_digit) return -1;
    if (p >= len || !cp_is_short(&cps[p], &n) || n != 7) return -1;
    p++;
    *neg = is_neg;
    cp_copy(mag, &val);
    *pos = p;
    return 0;
}

int push_short(out, n)
cpbuf_t *out;
int n;
{
    cp_t tmp;
    cp_short(n, &tmp);
    return cb_push(out, &tmp);
}

int push_fmt(out, n)
cpbuf_t *out;
int n;
{
    cp_t tmp;
    cp_fmt(n, &tmp);
    return cb_push(out, &tmp);
}

/* dc_wnum: encode `(neg, mag_in)` as `Dc 6 f199 [11] digit+ Dc 7`. */
int dc_wnum(mag_in, neg, out)
cp_t *mag_in;
int neg;
cpbuf_t *out;
{
    char digits[24];
    cp_t mag;
    int nd;
    int i;
    cp_copy(&mag, mag_in);
    if (push_short(out, 6) != 0) return -1;
    if (push_fmt(out, 199) != 0) return -1;
    if (neg && !cp_is_zero(&mag)) {
        if (push_short(out, 11) != 0) return -1;
    }
    if (cp_is_zero(&mag)) {
        if (push_short(out, 127) != 0) return -1;
    } else {
        nd = 0;
        while (!cp_is_zero(&mag) && nd < 24) {
            digits[nd++] = mag.b[0] & 077;
            cp_shr6(&mag);
        }
        for (i = nd - 1; i >= 0; i--) {
            if (push_short(out, 127 + (digits[i] & 0377)) != 0) return -1;
        }
    }
    return push_short(out, 7);
}

/* dc_wint: encode non-negative native `int v` as a Dc number. */
int dc_wint(v, out)
int v;
cpbuf_t *out;
{
    cp_t tmp;
    cp_from_int(v, &tmp);
    return dc_wnum(&tmp, 0, out);
}

/* dc_wstr: wrap `raw[0..raw_len-1]` in `Dc 260 262 264 263 ... Dc 261`. */
int dc_wstr(raw, raw_len, out)
cp_t *raw;
int raw_len;
cpbuf_t *out;
{
    int i;
    int n;
    if (push_short(out, 260) != 0) return -1;
    if (push_short(out, 262) != 0) return -1;
    if (push_short(out, 264) != 0) return -1;
    if (push_short(out, 263) != 0) return -1;
    for (i = 0; i < raw_len; i++) {
        if (cp_is_short(&raw[i], &n) && (n == 255 || n == 261 || n == 2239)) {
            if (push_short(out, 255) != 0) return -1;
        }
        if (cb_push(out, &raw[i]) != 0) return -1;
    }
    return push_short(out, 261);
}

/* dc_rstr: unwrap `[string]` literal (`260 [264 | 262 264 263]? ... 261`) into `out`. */
int dc_rstr(cps, len, pos, out)
cp_t *cps;
int len;
int *pos;
cpbuf_t *out;
{
    int p;
    int n;
    int n2;
    int n3;
    p = *pos;
    if (p + 2 > len) return -1;
    if (!cp_is_short(&cps[p], &n) || n != 260) return -1;
    p++;
    if (p < len && cp_is_short(&cps[p], &n)) {
        if (n == 264) {
            p++;
        } else if (n == 262) {
            if (p + 2 >= len) return -1;
            if (!cp_is_short(&cps[p + 1], &n2) || n2 != 264) return -1;
            if (!cp_is_short(&cps[p + 2], &n3) || n3 != 263) return -1;
            p = p + 3;
        }
    }
    while (p < len) {
        if (cp_is_short(&cps[p], &n) && n == 255) {
            if (p + 1 >= len) return -1;
            if (cb_push(out, &cps[p + 1]) != 0) return -1;
            p = p + 2;
        } else if (cp_is_short(&cps[p], &n) && n == 261) {
            p++;
            *pos = p;
            return 0;
        } else {
            if (cb_push(out, &cps[p]) != 0) return -1;
            p++;
        }
    }
    return -1;
}

/* dc_werr: encode ASCII error `msg` inside `Dc 552 .. Dc 553` into `out_bb`. */
int dc_werr(msg, out_bb)
char *msg;
bytebuf_t *out_bb;
{
    cp_t c;
    int i;
    cp_short(552, &c);
    if (dt_enc1(&c, out_bb) != 0) return -1;
    if (msg) {
        for (i = 0; msg[i]; i++) {
            cp_from_int(msg[i] & 0377, &c);
            if (dt_enc1(&c, out_bb) != 0) return -1;
        }
    }
    cp_short(553, &c);
    return dt_enc1(&c, out_bb);
}

/* dc_ratm: read one `[atom_dc]` (allowing optional `Dc 2239` / `Dc 255` quotes). */
int dc_ratm(cps, len, pos, allow_q, out_cp)
cp_t *cps;
int len;
int *pos;
int allow_q;
cp_t *out_cp;
{
    int p;
    int n;
    p = *pos;
    if (p >= len) return -1;
    if (allow_q && cp_is_short(&cps[p], &n) && n == 2239) {
        p++;
        if (p >= len) return -1;
    }
    if (cp_is_short(&cps[p], &n) && n == 255) {
        p++;
        if (p >= len) return -1;
        cp_copy(out_cp, &cps[p]);
        *pos = p + 1;
        return 0;
    }
    if (cp_is_short(&cps[p], &n) && n == 643) return -1;
    cp_copy(out_cp, &cps[p]);
    *pos = p + 1;
    return 0;
}

/*
 * dc_rpin: parse a `[pin_description]` starting at `cps[*pos]`:
 *   - `Dc 1965 (Dc 641 <atom> | Dc 1967 <atom>)+ Dc 1966`
 *   - or, when `allow_leg != 0`, legacy `Dc 641 <atom>`.
 * Verifies System-block bounds (`cp_isys`) and `sys_pin <= glob_pin`.
 * Returns 0 on success (advancing `*pos` and writing `*out_pin`), -1 on error.
 */
int dc_rpin(cps, len, pos, out_pin, allow_leg)
cp_t *cps;
int len;
int *pos;
cp_t *out_pin;
int allow_leg;
{
    int p;
    int n;
    int has_sys;
    int has_glb;
    cp_t sys_id;
    cp_t glb_id;

    p = *pos;
    if (p >= len) return -1;
    if (cp_is_short(&cps[p], &n) && n == 1965) {
        p++;
        has_sys = 0;
        has_glb = 0;
        while (p < len) {
            if (cp_is_short(&cps[p], &n) && n == 1966) {
                p++;
                if (!has_sys && !has_glb) return -1;
                if (has_sys && has_glb && cp_cmp(&sys_id, &glb_id) > 0) return -1;
                cp_copy(out_pin, has_sys ? &sys_id : &glb_id);
                *pos = p;
                return 0;
            }
            if (cp_is_short(&cps[p], &n) && n == 641) {
                if (has_sys) return -1;
                p++;
                if (dc_ratm(cps, len, &p, 1, &sys_id) != 0) return -1;
                if (!cp_isys(&sys_id)) return -1;
                has_sys = 1;
            } else if (cp_is_short(&cps[p], &n) && n == 1967) {
                if (has_glb) return -1;
                p++;
                if (dc_ratm(cps, len, &p, 1, &glb_id) != 0) return -1;
                if (!cp_isys(&glb_id)) return -1;
                has_glb = 1;
            } else {
                return -1;
            }
        }
        return -1;
    }
    if (allow_leg && cp_is_short(&cps[p], &n) && n == 641) {
        p++;
        if (dc_ratm(cps, len, &p, 1, &sys_id) != 0) return -1;
        if (!cp_isys(&sys_id)) return -1;
        cp_copy(out_pin, &sys_id);
        *pos = p;
        return 0;
    }
    return -1;
}
