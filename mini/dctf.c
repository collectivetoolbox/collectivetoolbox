#include <stdio.h>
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

#include <stdlib.h>
#include <string.h>
#include "dctf.h"

cp_t cp_zero() {
    cp_t r;
    int i;
    for (i = 0; i < 16; i++) r.b[i] = 0;
    return r;
}

cp_t cp_from_ulong(v)
unsigned long v;
{
    cp_t r;
    int i;
    r = cp_zero();
    for (i = 0; i < 16 && v != 0UL; i++) {
        r.b[i] = (unsigned char)(v & 0xffUL);
        v >>= 8;
    }
    return r;
}

cp_t cp_short(n)
unsigned long n;
{
    return cp_from_ulong(DC_SHORT_BASE + n);
}

cp_t cp_fmt(n)
unsigned long n;
{
    return cp_from_ulong(DC_FMT_BASE + n);
}

int cp_is_zero(a)
cp_t a;
{
    int i;
    for (i = 0; i < 16; i++) {
        if (a.b[i] != 0) return 0;
    }
    return 1;
}

int cp_eq(a, b)
cp_t a;
cp_t b;
{
    int i;
    for (i = 0; i < 16; i++) {
        if (a.b[i] != b.b[i]) return 0;
    }
    return 1;
}

int cp_cmp(a, b)
cp_t a;
cp_t b;
{
    int i;
    for (i = 15; i >= 0; i--) {
        if (a.b[i] < b.b[i]) return -1;
        if (a.b[i] > b.b[i]) return 1;
    }
    return 0;
}

int cp_fits_ulong(a)
cp_t a;
{
    int i;
    int maxb;
    maxb = (int)sizeof(unsigned long);
    for (i = maxb; i < 16; i++) {
        if (a.b[i] != 0) return 0;
    }
    return 1;
}

unsigned long cp_to_ulong(a)
cp_t a;
{
    unsigned long v;
    int i;
    int maxb;
    v = 0UL;
    maxb = (int)sizeof(unsigned long);
    if (maxb > 16) maxb = 16;
    for (i = maxb - 1; i >= 0; i--) {
        v = (v << 8) | (unsigned long)a.b[i];
    }
    return v;
}

int cp_is_short(a, out_n)
cp_t a;
unsigned long * out_n;
{
    unsigned long v;
    if (!cp_fits_ulong(a)) return 0;
    v = cp_to_ulong(a);
    if (v >= DC_SHORT_BASE && v < DC_FMT_BASE) {
        if (out_n) *out_n = v - DC_SHORT_BASE;
        return 1;
    }
    return 0;
}

int cp_is_fmt(a, out_n)
cp_t a;
unsigned long * out_n;
{
    unsigned long v;
    if (!cp_fits_ulong(a)) return 0;
    v = cp_to_ulong(a);
    if (v >= DC_FMT_BASE && v < DC_FMT_BASE + DC_SHORT_BASE) {
        if (out_n) *out_n = v - DC_FMT_BASE;
        return 1;
    }
    return 0;
}

int cp_is_sys(a)
cp_t a;
{
    int i;
    for (i = 5; i < 16; i++) {
        if (a.b[i] != 0) return 0;
    }
    return a.b[4] == 2;
}

int cp_bitlen(a)
cp_t a;
{
    int i;
    int bit;
    for (i = 15; i >= 0; i--) {
        if (a.b[i] != 0) {
            for (bit = 7; bit >= 0; bit--) {
                if ((a.b[i] >> bit) & 1) {
                    return i * 8 + bit + 1;
                }
            }
        }
    }
    return 0;
}

int cp_get_bit(a, bit)
cp_t a;
int bit;
{
    if (bit < 0 || bit >= 128) return 0;
    return (a.b[bit >> 3] >> (bit & 7)) & 1;
}

int cp_shl6_or(a, sixbits)
cp_t * a;
unsigned int sixbits;
{
    int i;
    unsigned int carry;
    carry = sixbits & 0x3fU;
    for (i = 0; i < 16; i++) {
        unsigned int cur;
        cur = ((unsigned int)a->b[i] << 6) | carry;
        a->b[i] = (unsigned char)(cur & 0xffU);
        carry = cur >> 8;
    }
}

int cp_shr6(a)
cp_t * a;
{
    int i;
    for (i = 0; i < 15; i++) {
        a->b[i] = (unsigned char)((a->b[i] >> 6) | ((a->b[i + 1] & 0x3fU) << 2));
    }
    a->b[15] = (unsigned char)(a->b[15] >> 6);
}

int cp_print(a, fp)
cp_t a;
FILE * fp;
{
    unsigned long n;
    if (cp_is_short(a, &n)) {
        fprintf(fp, "%lu", n);
    } else if (cp_is_fmt(a, &n)) {
        fprintf(fp, "f%lu", n);
    } else if (cp_fits_ulong(a)) {
        unsigned long v;
        v = cp_to_ulong(a);
        if (v >= 32UL && v < 127UL) {
            fprintf(fp, "'%c'", (int)v);
        } else {
            fprintf(fp, "l%lu", v);
        }
    } else {
        int i;
        fprintf(fp, "0x");
        for (i = 15; i >= 0; i--) {
            if (a.b[i] != 0 || i == 0) {
                fprintf(fp, "%02x", a.b[i]);
            }
        }
    }
}

int cp_print_seq(cps, len, fp)
cp_t * cps;
size_t len;
FILE * fp;
{
    size_t i;
    for (i = 0; i < len; i++) {
        if (i > 0) fputc(' ', fp);
        cp_print(cps[i], fp);
    }
}

/* Dynamic byte buffer */
int bb_init(b)
bytebuf_t * b;
{
    b->data = NULL;
    b->len = 0;
    b->cap = 0;
}

int bb_free(b)
bytebuf_t * b;
{
    free(b->data);
    b->data = NULL;
    b->len = 0;
    b->cap = 0;
}

int bb_clear(b)
bytebuf_t * b;
{
    b->len = 0;
}

int bb_reserve(b, extra)
bytebuf_t * b;
size_t extra;
{
    size_t need;
    size_t ncap;
    unsigned char *nd;
    need = b->len + extra;
    if (need <= b->cap) return 0;
    ncap = b->cap ? b->cap * 2 : 64;
    while (ncap < need) ncap *= 2;
    nd = (unsigned char *)realloc(b->data, ncap);
    if (!nd) return -1;
    b->data = nd;
    b->cap = ncap;
    return 0;
}

int bb_push(b, c)
bytebuf_t * b;
unsigned char c;
{
    if (bb_reserve(b, 1) != 0) return -1;
    b->data[b->len++] = c;
    return 0;
}

int bb_append(b, src, n)
bytebuf_t * b;
unsigned char * src;
size_t n;
{
    if (n == 0) return 0;
    if (bb_reserve(b, n) != 0) return -1;
    memcpy(b->data + b->len, src, n);
    b->len += n;
    return 0;
}

int bb_append_u32_le(b, v)
bytebuf_t * b;
unsigned long v;
{
    unsigned char tmp[4];
    tmp[0] = (unsigned char)(v & 0xffUL);
    tmp[1] = (unsigned char)((v >> 8) & 0xffUL);
    tmp[2] = (unsigned char)((v >> 16) & 0xffUL);
    tmp[3] = (unsigned char)((v >> 24) & 0xffUL);
    return bb_append(b, tmp, 4);
}

int bb_append_uleb(b, v)
bytebuf_t * b;
unsigned long v;
{
    do {
        unsigned char byte;
        byte = (unsigned char)(v & 0x7fUL);
        v >>= 7;
        if (v != 0UL) byte |= 0x80;
        if (bb_push(b, byte) != 0) return -1;
    } while (v != 0UL);
    return 0;
}

int bb_append_sleb(b, v)
bytebuf_t * b;
long v;
{
    int more;
    more = 1;
    while (more) {
        unsigned char byte;
        byte = (unsigned char)(v & 0x7fL);
        v >>= 7;
        if ((v == 0 && (byte & 0x40) == 0) || (v == -1 && (byte & 0x40) != 0)) {
            more = 0;
        } else {
            byte |= 0x80;
        }
        if (bb_push(b, byte) != 0) return -1;
    }
    return 0;
}

int bb_append_sleb_cp(b, neg, mag)
bytebuf_t * b;
int neg;
cp_t mag;
{
    /* Encode signed 64-bit magnitude as SLEB128 via two's complement bytes */
    unsigned char val[16];
    int i;
    int carry;
    int more;
    for (i = 0; i < 16; i++) val[i] = mag.b[i];
    if (neg) {
        carry = 1;
        for (i = 0; i < 16; i++) {
            unsigned int s;
            s = (unsigned int)(~val[i] & 0xff) + (unsigned int)carry;
            val[i] = (unsigned char)(s & 0xff);
            carry = (int)(s >> 8);
        }
    }
    more = 1;
    while (more) {
        unsigned char byte;
        unsigned char sign_fill;
        int all_same;
        byte = val[0] & 0x7f;
        /* arithmetic shift right by 7 */
        sign_fill = (val[15] & 0x80) ? 0xfe : 0x00;
        for (i = 0; i < 15; i++) {
            val[i] = (unsigned char)((val[i] >> 7) | ((val[i + 1] & 0x7f) << 1));
        }
        val[15] = (unsigned char)((val[15] >> 7) | sign_fill);
        all_same = 1;
        for (i = 0; i < 16; i++) {
            unsigned char exp;
            exp = (byte & 0x40) ? 0xff : 0x00;
            if (val[i] != exp) {
                all_same = 0;
                break;
            }
        }
        if (all_same) {
            more = 0;
        } else {
            byte |= 0x80;
        }
        if (bb_push(b, byte) != 0) return -1;
    }
    return 0;
}

/* Dynamic codepoint buffer */
int cb_init(b)
cpbuf_t * b;
{
    b->data = NULL;
    b->len = 0;
    b->cap = 0;
}

int cb_free(b)
cpbuf_t * b;
{
    free(b->data);
    b->data = NULL;
    b->len = 0;
    b->cap = 0;
}

int cb_clear(b)
cpbuf_t * b;
{
    b->len = 0;
}

int cb_push(b, c)
cpbuf_t * b;
cp_t c;
{
    if (b->len >= b->cap) {
        size_t ncap;
        cp_t *nd;
        ncap = b->cap ? b->cap * 2 : 32;
        nd = (cp_t *)realloc(b->data, ncap * sizeof(cp_t));
        if (!nd) return -1;
        b->data = nd;
        b->cap = ncap;
    }
    b->data[b->len++] = c;
    return 0;
}

int cb_append(b, src, n)
cpbuf_t * b;
cp_t * src;
size_t n;
{
    size_t i;
    if (n == 0) return 0;
    if (b->len + n > b->cap) {
        size_t ncap;
        cp_t *nd;
        ncap = b->cap ? b->cap * 2 : 32;
        while (ncap < b->len + n) ncap *= 2;
        nd = (cp_t *)realloc(b->data, ncap * sizeof(cp_t));
        if (!nd) return -1;
        b->data = nd;
        b->cap = ncap;
    }
    for (i = 0; i < n; i++) b->data[b->len + i] = src[i];
    b->len += n;
    return 0;
}

/* DcTF decoding */
int dctf_decode_one(buf, len, pos, out)
unsigned char * buf;
size_t len;
size_t * pos;
cp_t * out;
{
    size_t p;
    unsigned char b0;
    cp_t val;
    p = *pos;
    if (p >= len) return -1;
    b0 = buf[p++];
    if (b0 < 0x80) {
        *out = cp_from_ulong((unsigned long)b0);
        *pos = p;
        return 0;
    }
    if (b0 == 0xff) {
        unsigned char b1;
        int k;
        int t;
        int ncont;
        int i;
        if (p >= len) return -1;
        b1 = buf[p++];
        if ((b1 & 0xc0) != 0x80) return -1;
        k = (b1 >> 2) & 0x0f;
        t = b1 & 0x03;
        ncont = 6 + k;
        val = cp_from_ulong((unsigned long)t);
        if (p + (size_t)ncont > len) return -1;
        for (i = 0; i < ncont; i++) {
            unsigned char cb;
            cb = buf[p++];
            if ((cb & 0xc0) != 0x80) return -1;
            cp_shl6_or(&val, (unsigned int)(cb & 0x3f));
        }
        *out = val;
        *pos = p;
        return 0;
    }
    {
        int n;
        unsigned int m;
        int i;
        n = 0;
        m = 0x80U;
        while ((b0 & m) != 0) {
            n++;
            m >>= 1;
        }
        if (n < 2 || n > 7) return -1;
        if (p + (size_t)(n - 1) > len) return -1;
        val = cp_from_ulong((unsigned long)(b0 & ((1 << (8 - n)) - 1)));
        for (i = 0; i < n - 1; i++) {
            unsigned char cb;
            cb = buf[p++];
            if ((cb & 0xc0) != 0x80) return -1;
            cp_shl6_or(&val, (unsigned int)(cb & 0x3f));
        }
        *out = val;
        *pos = p;
        return 0;
    }
}

int dctf_encode_one(c, out)
cp_t c;
bytebuf_t * out;
{
    int blen;
    int n;
    blen = cp_bitlen(c);
    if (blen <= 7) {
        return bb_push(out, c.b[0]);
    }
    for (n = 2; n <= 7; n++) {
        int maxbits;
        maxbits = (7 - n) + 6 * (n - 1);
        if (blen <= maxbits) {
            unsigned char lead;
            int shift;
            int top;
            int i;
            lead = (unsigned char)((0xff << (8 - n)) & 0xff);
            shift = 6 * (n - 1);
            top = 0;
            for (i = maxbits - 1; i >= shift; i--) {
                top = (top << 1) | cp_get_bit(c, i);
            }
            if (bb_push(out, (unsigned char)(lead | top)) != 0) return -1;
            for (i = n - 2; i >= 0; i--) {
                int s;
                int g;
                int j;
                s = i * 6;
                g = 0;
                for (j = 5; j >= 0; j--) {
                    g = (g << 1) | cp_get_bit(c, s + j);
                }
                if (bb_push(out, (unsigned char)(0x80 | g)) != 0) return -1;
            }
            return 0;
        }
    }
    {
        int k;
        for (k = 0; k < 16; k++) {
            int ncont;
            int maxbits;
            ncont = 6 + k;
            maxbits = 2 + 6 * ncont;
            if (blen <= maxbits) {
                int s;
                int t;
                int i;
                if (bb_push(out, 0xff) != 0) return -1;
                s = 6 * ncont;
                t = (cp_get_bit(c, s + 1) << 1) | cp_get_bit(c, s);
                if (bb_push(out, (unsigned char)(0x80 | (k << 2) | t)) != 0) return -1;
                for (i = ncont - 1; i >= 0; i--) {
                    int gs;
                    int g;
                    int j;
                    gs = i * 6;
                    g = 0;
                    for (j = 5; j >= 0; j--) {
                        g = (g << 1) | cp_get_bit(c, gs + j);
                    }
                    if (bb_push(out, (unsigned char)(0x80 | g)) != 0) return -1;
                }
                return 0;
            }
        }
    }
    return -1;
}

int dctf_decode_all(buf, len, out)
unsigned char * buf;
size_t len;
cpbuf_t * out;
{
    size_t pos;
    pos = 0;
    while (pos < len) {
        cp_t c;
        if (dctf_decode_one(buf, len, &pos, &c) != 0) return -1;
        if (cb_push(out, c) != 0) return -1;
    }
    return 0;
}

int dctf_encode_all(cps, len, out)
cp_t * cps;
size_t len;
bytebuf_t * out;
{
    size_t i;
    for (i = 0; i < len; i++) {
        if (dctf_encode_one(cps[i], out) != 0) return -1;
    }
    return 0;
}

int dc_read_number(cps, len, pos, neg, mag)
cp_t * cps;
size_t len;
size_t * pos;
int * neg;
cp_t * mag;
{
    size_t p;
    unsigned long n;
    cp_t val;
    int is_neg;
    int saw_digit;
    p = *pos;
    if (p + 3 > len) return -1;
    if (!cp_is_short(cps[p], &n) || n != 6UL) return -1;
    p++;
    if (!cp_is_fmt(cps[p], &n) || n != 199UL) return -1;
    p++;
    is_neg = 0;
    if (p < len && cp_is_short(cps[p], &n) && n == 11UL) {
        is_neg = 1;
        p++;
    }
    val = cp_zero();
    saw_digit = 0;
    while (p < len && cp_is_short(cps[p], &n) && n >= 127UL && n <= 190UL) {
        cp_shl6_or(&val, (unsigned int)(n - 127UL));
        saw_digit = 1;
        p++;
    }
    if (!saw_digit) return -1;
    if (p >= len || !cp_is_short(cps[p], &n) || n != 7UL) return -1;
    p++;
    *neg = is_neg;
    *mag = val;
    *pos = p;
    return 0;
}

int dc_write_number(mag, neg, out)
cp_t mag;
int neg;
cpbuf_t * out;
{
    unsigned char digits[24];
    int nd;
    int i;
    if (cb_push(out, cp_short(6)) != 0) return -1;
    if (cb_push(out, cp_fmt(199)) != 0) return -1;
    if (neg && !cp_is_zero(mag)) {
        if (cb_push(out, cp_short(11)) != 0) return -1;
    }
    if (cp_is_zero(mag)) {
        if (cb_push(out, cp_short(127)) != 0) return -1;
    } else {
        nd = 0;
        while (!cp_is_zero(mag) && nd < 24) {
            digits[nd++] = (unsigned char)(mag.b[0] & 0x3f);
            cp_shr6(&mag);
        }
        for (i = nd - 1; i >= 0; i--) {
            if (cb_push(out, cp_short(127UL + (unsigned long)digits[i])) != 0) return -1;
        }
    }
    return cb_push(out, cp_short(7));
}

int dc_write_ulong(v, out)
unsigned long v;
cpbuf_t * out;
{
    return dc_write_number(cp_from_ulong(v), 0, out);
}

int dc_write_string(raw, raw_len, out)
cp_t * raw;
size_t raw_len;
cpbuf_t * out;
{
    size_t i;
    if (cb_push(out, cp_short(260)) != 0) return -1;
    if (cb_push(out, cp_short(262)) != 0) return -1;
    if (cb_push(out, cp_short(264)) != 0) return -1;
    if (cb_push(out, cp_short(263)) != 0) return -1;
    for (i = 0; i < raw_len; i++) {
        unsigned long n;
        if (cp_is_short(raw[i], &n) && (n == 255UL || n == 261UL || n == 2239UL)) {
            if (cb_push(out, cp_short(255)) != 0) return -1;
        }
        if (cb_push(out, raw[i]) != 0) return -1;
    }
    return cb_push(out, cp_short(261));
}

int dc_read_string(cps, len, pos, out)
cp_t * cps;
size_t len;
size_t * pos;
cpbuf_t * out;
{
    size_t p;
    unsigned long n;
    p = *pos;
    if (p + 5 > len) return -1;
    if (!cp_is_short(cps[p], &n) || n != 260UL) return -1;
    if (!cp_is_short(cps[p + 1], &n) || n != 262UL) return -1;
    if (!cp_is_short(cps[p + 2], &n) || n != 264UL) return -1;
    if (!cp_is_short(cps[p + 3], &n) || n != 263UL) return -1;
    p += 4;
    while (p < len) {
        if (cp_is_short(cps[p], &n) && n == 255UL) {
            if (p + 1 >= len) return -1;
            if (cb_push(out, cps[p + 1]) != 0) return -1;
            p += 2;
        } else if (cp_is_short(cps[p], &n) && n == 261UL) {
            p++;
            *pos = p;
            return 0;
        } else {
            if (cb_push(out, cps[p]) != 0) return -1;
            p++;
        }
    }
    return -1;
}
