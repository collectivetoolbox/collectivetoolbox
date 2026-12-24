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

/* Byte-add helper for little-endian 128-bit cp_t values (adds non-negative int n). */
int cp_add_int(a, n)
cp_t *a;
int n;
{
    int i;
    int carry;
    int s;
    carry = n;
    for (i = 0; i < 16 && carry != 0; i++) {
        s = (a->b[i] & 0377) + (carry & 0377);
        a->b[i] = s & 0377;
        carry = ((carry >> 8) & 0377) + ((s >> 8) & 0377);
    }
    return 0;
}

/* Fill cp_t with 04200000 (DC_SHORT_BASE = 1114112) + n. */
int cp_short(n, out)
int n;
cp_t *out;
{
    cp_zero(out);
    out->b[2] = 021;
    cp_add_int(out, n);
    return 0;
}

/* Fill cp_t with 010400000 (DC_FMT_BASE = 2228224) + n. */
int cp_fmt(n, out)
int n;
cp_t *out;
{
    cp_zero(out);
    out->b[2] = 042;
    cp_add_int(out, n);
    return 0;
}

int cp_zero(out)
cp_t *out;
{
    int i;
    for (i = 0; i < 16; i++) out->b[i] = 0;
    return 0;
}

int cp_from_int(v, out)
int v;
cp_t *out;
{
    int i;
    int u;
    cp_zero(out);
    u = v;
    for (i = 0; i < 4 && u != 0; i++) {
        out->b[i] = u & 0377;
        u = (u >> 8) & 0377;
    }
    return 0;
}

int cp_copy(dst, src)
cp_t *dst;
cp_t *src;
{
    char *c_mcpy();
    memcpy(dst->b, src->b, 16);
    return 0;
}

int cp_is_zero(a)
cp_t *a;
{
    int i;
    for (i = 0; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    return 1;
}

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

/* True if cp_t fits in a non-negative 15-bit value (portable across 16-bit int). */
int cp_fits_int(a)
cp_t *a;
{
    int i;
    for (i = 2; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    if ((a->b[1] & 0200) != 0) return 0;
    return 1;
}

int cp_to_int(a)
cp_t *a;
{
    return ((a->b[1] & 0377) << 8) | (a->b[0] & 0377);
}

int cp_is_short(a, out_n)
cp_t *a;
int *out_n;
{
    int i;
    for (i = 3; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    if ((a->b[2] & 0377) != 021) return 0;
    if (out_n) *out_n = cp_to_int(a);
    return 1;
}

int cp_is_fmt(a, out_n)
cp_t *a;
int *out_n;
{
    int i;
    for (i = 3; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    if ((a->b[2] & 0377) != 042) return 0;
    if (out_n) *out_n = cp_to_int(a);
    return 1;
}

int cp_isys(a)
cp_t *a;
{
    int i;
    for (i = 5; i < 16; i++) {
        if (a->b[i] != 0) return 0;
    }
    return (a->b[4] & 0377) == 2;
}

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

int cp_get_bit(a, bit)
cp_t *a;
int bit;
{
    if (bit < 0 || bit >= 128) return 0;
    return ((a->b[bit >> 3] & 0377) >> (bit & 7)) & 1;
}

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

int cp_print(a, fp)
cp_t *a;
C_FILE *fp;
{
    int n;
    int i;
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
            out_str(fp, "l");
            out_uint(fp, n);
        }
    } else {
        out_str(fp, "0x");
        for (i = 15; i >= 0; i--) {
            if (a->b[i] != 0 || i == 0) {
                out_hex2(fp, a->b[i] & 0377);
            }
        }
    }
    return 0;
}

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

/* Dynamic byte buffer */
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
    need = b->len + extra;
    if (need <= b->cap) return 0;
    ncap = b->cap ? b->cap * 2 : 64;
    while (ncap < need) ncap = ncap * 2;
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

/* bb_au32: append 4-byte little-endian integer `v` (16-bit safe on PDP-11, 32-bit on GCC). */
int bb_au32(b, v)
bytebuf_t *b;
int v;
{
    char tmp[4]; /* output byte buffer */
    int sz;      /* native int byte width (no #ifdef) */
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

/* bb_auleb: append unsigned LEB128 integer `v` (16-bit safe on PDP-11, 31-bit safe on GCC). */
int bb_auleb(b, v)
bytebuf_t *b;
int v;
{
    int byte; /* 7-bit payload + continuation bit */
    int mask; /* logical right-shift mask for sizeof(int) (no #ifdef) */
    int sz;   /* native int byte width */
    sz = sizeof sz;
    mask = 0777;
    if (sz >= 4) {
        mask = (mask << 16) | ((0377 << 8) | 0377);
    }
    do {
        byte = v & 0177;
        v = (v >> 7) & mask;
        if (v != 0) byte = byte | 0200;
        if (bb_push(b, byte) != 0) return -1;
    } while (v != 0);
    return 0;
}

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
    if (neg) {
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

/* Dynamic codepoint buffer */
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
        ncap = b->ccap ? b->ccap * 2 : 32;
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
    char *c_reallc();
    int i;
    int ncap;
    char *nd;
    if (n <= 0) return 0;
    if (b->clen + n > b->ccap) {
        ncap = b->ccap ? b->ccap * 2 : 32;
        while (ncap < b->clen + n) ncap = ncap * 2;
        nd = c_reallc(b->cdata, b->ccap * 16, ncap * 16);
        if (!nd) return -1;
        b->cdata = nd;
        b->ccap = ncap;
    }
    for (i = 0; i < n; i++) cp_copy(&b->cdata[b->clen + i], &src[i]);
    b->clen = b->clen + n;
    return 0;
}

/* DcTF decoding */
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
    cp_t val;

    p = *pos;
    if (p >= len) return -1;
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
        cp_from_int(t, &val);
        if (p + ncont > len) return -1;
        for (i = 0; i < ncont; i++) {
            cb = buf[p++] & 0377;
            if ((cb & 0300) != 0200) return -1;
            cp_shl6_or(&val, cb & 077);
        }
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
    if (p + (n - 1) > len) return -1;
    cp_from_int(b0 & ((1 << (8 - n)) - 1), &val);
    for (i = 0; i < n - 1; i++) {
        cb = buf[p++] & 0377;
        if ((cb & 0300) != 0200) return -1;
        cp_shl6_or(&val, cb & 077);
    }
    cp_copy(out, &val);
    *pos = p;
    return 0;
}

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
    if (!cp_is_fmt(&cps[p], &n) || n != 199) return -1;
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

int dc_wint(v, out)
int v;
cpbuf_t *out;
{
    cp_t tmp;
    cp_from_int(v, &tmp);
    return dc_wnum(&tmp, 0, out);
}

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

int dc_rstr(cps, len, pos, out)
cp_t *cps;
int len;
int *pos;
cpbuf_t *out;
{
    int p;
    int n;
    p = *pos;
    if (p + 5 > len) return -1;
    if (!cp_is_short(&cps[p], &n) || n != 260) return -1;
    if (!cp_is_short(&cps[p + 1], &n) || n != 262) return -1;
    if (!cp_is_short(&cps[p + 2], &n) || n != 264) return -1;
    if (!cp_is_short(&cps[p + 3], &n) || n != 263) return -1;
    p = p + 4;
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
