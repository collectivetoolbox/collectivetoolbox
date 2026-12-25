#include "compat.h"
/* SPDX-License-Identifier: AGPL-3.0-or-later AND Apache-2.0 */
/* SPDX-License-Identifier for parts from wasm-rt: Apache-2.0 */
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
//  Copyright 2026 Abdi Moalim
//
//  Licensed under the Apache License, Version 2.0 (the "License");
//  you may not use this file except in compliance with the License.
//  You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.
*/

/*
 * wr_num.c -- Pure pre-ANSI K&R C exact fixed-width integer arithmetic
 * for WebAssembly i32 (n=4 bytes) and i64 (n=8 bytes) values.
 *
 * Values are stored as little-endian byte arrays (`char *`), with every
 * byte masked by `& 0377` before arithmetic because UNIX V4/V5 `char` is
 * signed and `int` is 16-bit. All functions support aliasing (`out == a`
 * or `out == b`) unless explicitly noted.
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wn_zero(out, n)          - set n-byte integer to 0
 *   wn_copy(out, a, n)       - copy n-byte integer a -> out
 *   wn_s32i(out, v, n)       - sign-extend native int v into n-byte out
 *   wn_u32i(out, v, n)       - zero-extend native int v into n-byte out
 *   wn_g16(a)                - extract low 16 bits of a as native int
 *   wn_eqz(a, n)             - return 1 if a == 0, else 0
 *   wn_eq(a, b, n)           - return 1 if a == b, else 0
 *   wn_ne(a, b, n)           - return 1 if a != b, else 0
 *   wn_cmpu(a, b, n)         - unsigned compare: -1, 0, +1
 *   wn_cmps(a, b, n)         - signed two's-complement compare: -1, 0, +1
 *   wn_add(out, a, b, n)     - out = (a + b) mod 2^(8*n)
 *   wn_sub(out, a, b, n)     - out = (a - b) mod 2^(8*n)
 *   wn_neg(out, a, n)        - out = (-a) mod 2^(8*n)
 *   wn_and(out, a, b, n)     - out = a & b
 *   wn_or(out, a, b, n)      - out = a | b
 *   wn_xor(out, a, b, n)     - out = a ^ b
 *   wn_mul(out, a, b, n)     - out = (a * b) mod 2^(8*n)
 *   wn_shl(out, a, sh, n)    - out = a << (sh & (8*n - 1))
 *   wn_shru(out, a, sh, n)   - out = logical a >> (sh & (8*n - 1))
 *   wn_shrs(out, a, sh, n)   - out = arithmetic a >> (sh & (8*n - 1))
 *   wn_rotl(out, a, sh, n)   - out = rotate-left a by (sh & (8*n - 1))
 *   wn_rotr(out, a, sh, n)   - out = rotate-right a by (sh & (8*n - 1))
 *   wn_clz(a, n)             - count leading zero bits in n-byte a
 *   wn_ctz(a, n)             - count trailing zero bits in n-byte a
 *   wn_popc(a, n)            - count set bits (population count) in a
 *   wn_exts(out, a, sw, n)   - sign-extend lowest sw bytes of a to n bytes
 *   wn_extu(out, a, sw, n)   - zero-extend lowest sw bytes of a to n bytes
 *   wn_drem(q, r, a, b, n)   - unsigned restoring division: a = q*b + r
 *   wn_divs(out, a, b, n)    - signed two's-complement division (0 on trap)
 *   wn_rems(out, a, b, n)    - signed two's-complement remainder (0 on trap)
 *   wn_ismin(a, n)           - return 1 if a == INT_MIN (-2^(8*n-1))
 *   wn_isneg(a, n)           - return 1 if sign bit of a is 1
 */

/* wn_zero: write 0 into `out[0..n-1]`. */
int wn_zero(out, n)
char *out;
int n;
{
    int i; /* byte index */
    for (i = 0; i < n; i++) out[i] = 0;
    return 0;
}

/* wn_copy: copy `a[0..n-1]` into `out[0..n-1]`. */
int wn_copy(out, a, n)
char *out;
char *a;
int n;
{
    int i; /* byte index */
    for (i = 0; i < n; i++) out[i] = a[i];
    return 0;
}

/* wn_s32i: sign-extend native signed `int v` into little-endian `out[0..n-1]`. */
int wn_s32i(out, v, n)
char *out;
int v;
int n;
{
    int i;    /* byte index */
    int fill; /* sign-extension byte: 0377 if negative, 0 otherwise */
    int nb;   /* native int byte width (2 on PDP-11, 4 on modern GCC) */
    nb = sizeof i;
    fill = (v < 0) ? 0377 : 0;
    for (i = 0; i < n; i++) {
        if (i < nb) {
            out[i] = v & 0377;
            v = (v >> 8) | (fill << ((nb - 1) * 8));
        } else {
            out[i] = fill;
        }
    }
    return 0;
}

/* wn_u32i: zero-extend native `int v` into `out[0..n-1]`. */
int wn_u32i(out, v, n)
char *out;
int v;
int n;
{
    int i;  /* byte index */
    int nb; /* native int byte width (2 on PDP-11, 4 on modern GCC) */
    nb = sizeof i;
    for (i = 0; i < n; i++) {
        if (i < nb) {
            out[i] = v & 0377;
            v = v >> 8;
        } else {
            out[i] = 0;
        }
    }
    return 0;
}

/* wn_g16: return low 16 bits (or full 32 bits on 32/64-bit hosts) of little-endian `a`. */
int wn_g16(a)
char *a;
{
    int sz; /* sizeof(int) checked at runtime (no #ifdef) */
    int lo; /* low 16 bits */
    int hi; /* high 16 bits (used only when sizeof(int) >= 4) */
    lo = (a[0] & 0377) | ((a[1] & 0377) << 8);
    sz = sizeof sz;
    if (sz >= 4) {
        hi = (a[2] & 0377) | ((a[3] & 0377) << 8);
        return lo | (hi << 16);
    }
    return lo;
}

/* wn_isneg: return 1 if the sign bit (MSB) of `n`-byte `a` is set. */
int wn_isneg(a, n)
char *a;
int n;
{
    return ((a[n - 1] & 0200) != 0) ? 1 : 0;
}

/* wn_ismin: return 1 if `n`-byte `a` equals INT_MIN (0x8000...0000). */
int wn_ismin(a, n)
char *a;
int n;
{
    int i; /* byte index */
    if ((a[n - 1] & 0377) != 0200) return 0;
    for (i = 0; i < n - 1; i++) {
        if ((a[i] & 0377) != 0) return 0;
    }
    return 1;
}

/* wn_eqz: return 1 if all `n` bytes of `a` are zero. */
int wn_eqz(a, n)
char *a;
int n;
{
    int i; /* byte index */
    for (i = 0; i < n; i++) {
        if ((a[i] & 0377) != 0) return 0;
    }
    return 1;
}

/* wn_eq: return 1 if `a[0..n-1]` equals `b[0..n-1]`. */
int wn_eq(a, b, n)
char *a;
char *b;
int n;
{
    int i; /* byte index */
    for (i = 0; i < n; i++) {
        if ((a[i] & 0377) != (b[i] & 0377)) return 0;
    }
    return 1;
}

/* wn_ne: return 1 if `a[0..n-1]` differs from `b[0..n-1]`. */
int wn_ne(a, b, n)
char *a;
char *b;
int n;
{
    return wn_eq(a, b, n) ? 0 : 1;
}

/* wn_cmpu: unsigned compare of `n`-byte `a` and `b` (-1, 0, +1). */
int wn_cmpu(a, b, n)
char *a;
char *b;
int n;
{
    int i;  /* byte index from MSB down to LSB */
    int xa; /* unsigned byte from a */
    int xb; /* unsigned byte from b */
    for (i = n - 1; i >= 0; i--) {
        xa = a[i] & 0377;
        xb = b[i] & 0377;
        if (xa < xb) return -1;
        if (xa > xb) return 1;
    }
    return 0;
}

/* wn_cmps: signed two's-complement compare of `n`-byte `a` and `b` (-1, 0, +1). */
int wn_cmps(a, b, n)
char *a;
char *b;
int n;
{
    int sa; /* sign bit of a */
    int sb; /* sign bit of b */
    sa = wn_isneg(a, n);
    sb = wn_isneg(b, n);
    if (sa != sb) return sa ? -1 : 1;
    return wn_cmpu(a, b, n);
}

/* wn_add: `out = (a + b) mod 2^(8*n)`. Safe when `out` aliases `a` or `b`. */
int wn_add(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    int i;     /* byte index */
    int carry; /* carry into next byte */
    int sum;   /* intermediate sum of two bytes + carry */
    carry = 0;
    for (i = 0; i < n; i++) {
        sum = (a[i] & 0377) + (b[i] & 0377) + carry;
        out[i] = sum & 0377;
        carry = (sum >> 8) & 1;
    }
    return 0;
}

/* wn_sub: `out = (a - b) mod 2^(8*n)`. Safe when `out` aliases `a` or `b`. */
int wn_sub(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    int i;      /* byte index */
    int borrow; /* borrow from next byte */
    int diff;   /* intermediate difference */
    borrow = 0;
    for (i = 0; i < n; i++) {
        diff = (a[i] & 0377) - (b[i] & 0377) - borrow;
        if (diff < 0) {
            diff = diff + 256;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out[i] = diff & 0377;
    }
    return 0;
}

/* wn_neg: `out = (-a) mod 2^(8*n)`. */
int wn_neg(out, a, n)
char *out;
char *a;
int n;
{
    char z[8]; /* zero buffer */
    wn_zero(z, n);
    return wn_sub(out, z, a, n);
}

/* wn_and: bitwise AND `out = a & b` over `n` bytes. */
int wn_and(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    int i; /* byte index */
    for (i = 0; i < n; i++) out[i] = (a[i] & b[i]) & 0377;
    return 0;
}

/* wn_or: bitwise OR `out = a | b` over `n` bytes. */
int wn_or(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    int i; /* byte index */
    for (i = 0; i < n; i++) out[i] = (a[i] | b[i]) & 0377;
    return 0;
}

/* wn_xor: bitwise XOR `out = a ^ b` over `n` bytes. */
int wn_xor(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    int i; /* byte index */
    for (i = 0; i < n; i++) out[i] = (a[i] ^ b[i]) & 0377;
    return 0;
}

/*
 * wn_mul: `out = (a * b) mod 2^(8*n)` using byte-wise schoolbook multiply.
 * Maximum intermediate value is 255*255 + 255 + 255 = 65535 (fits safely in
 * 16-bit signed? No -- use nibble 4-bit multiply so max is 15*15+15+15=255!).
 */
int wn_mul(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    char res[8]; /* accumulator buffer (prevents aliasing bugs) */
    int na;      /* nibble index in a (0..2*n-1) */
    int nb;      /* nibble index in b (0..2*n-1) */
    int va;      /* 4-bit nibble from a */
    int vb;      /* 4-bit nibble from b */
    int k;       /* destination nibble index */
    int byte_k;  /* destination byte index */
    int cur;     /* current byte value being updated */
    int carry;   /* nibble carry */
    int prod;    /* 4x4+cur+carry <= 15*15+15+15 = 255 */
    int shift;   /* 0 for low nibble, 4 for high nibble */
    int rval;    /* nibble currently stored at k */
    wn_zero(res, n);
    for (na = 0; na < n * 2; na++) {
        va = (a[na >> 1] >> ((na & 1) << 2)) & 017;
        if (va == 0) continue;
        carry = 0;
        for (nb = 0; na + nb < n * 2; nb++) {
            vb = (b[nb >> 1] >> ((nb & 1) << 2)) & 017;
            k = na + nb;
            byte_k = k >> 1;
            shift = (k & 1) << 2;
            cur = res[byte_k] & 0377;
            rval = (cur >> shift) & 017;
            prod = va * vb + rval + carry;
            if (shift == 0) {
                res[byte_k] = ((cur & 0360) | (prod & 017)) & 0377;
            } else {
                res[byte_k] = ((cur & 017) | ((prod & 017) << 4)) & 0377;
            }
            carry = (prod >> 4) & 017;
        }
    }
    return wn_copy(out, res, n);
}

/* wn_shl: `out = a << (sh & (8*n - 1))` over `n` bytes. */
int wn_shl(out, a, sh, n)
char *out;
char *a;
int sh;
int n;
{
    char res[8]; /* result buffer */
    int bsh;     /* whole-byte shift count */
    int rsh;     /* intra-byte bit shift 0..7 */
    int i;       /* destination byte index */
    int src;     /* source byte index */
    int val;     /* shifted byte value */
    sh = sh & ((n << 3) - 1);
    bsh = sh >> 3;
    rsh = sh & 7;
    wn_zero(res, n);
    for (i = bsh; i < n; i++) {
        src = i - bsh;
        val = ((a[src] & 0377) << rsh) & 0377;
        if (rsh > 0 && src > 0) {
            val = val | (((a[src - 1] & 0377) >> (8 - rsh)) & 0377);
        }
        res[i] = val & 0377;
    }
    return wn_copy(out, res, n);
}

/* wn_shru: logical right shift `out = a >> (sh & (8*n - 1))` over `n` bytes. */
int wn_shru(out, a, sh, n)
char *out;
char *a;
int sh;
int n;
{
    char res[8]; /* result buffer */
    int bsh;     /* whole-byte shift count */
    int rsh;     /* intra-byte bit shift 0..7 */
    int i;       /* destination byte index */
    int src;     /* source byte index */
    int val;     /* shifted byte value */
    sh = sh & ((n << 3) - 1);
    bsh = sh >> 3;
    rsh = sh & 7;
    wn_zero(res, n);
    for (i = 0; i < n - bsh; i++) {
        src = i + bsh;
        val = ((a[src] & 0377) >> rsh) & 0377;
        if (rsh > 0 && src + 1 < n) {
            val = val | (((a[src + 1] & 0377) << (8 - rsh)) & 0377);
        }
        res[i] = val & 0377;
    }
    return wn_copy(out, res, n);
}

/* wn_shrs: arithmetic right shift `out = a >> (sh & (8*n - 1))` over `n` bytes. */
int wn_shrs(out, a, sh, n)
char *out;
char *a;
int sh;
int n;
{
    char res[8]; /* result buffer */
    int fill;    /* sign-extension fill byte: 0377 or 0 */
    int bsh;     /* whole-byte shift count */
    int rsh;     /* intra-byte bit shift 0..7 */
    int i;       /* destination byte index */
    int src;     /* source byte index */
    int val;     /* shifted byte value */
    int hi;      /* upper neighbor byte (or fill) */
    sh = sh & ((n << 3) - 1);
    fill = wn_isneg(a, n) ? 0377 : 0;
    bsh = sh >> 3;
    rsh = sh & 7;
    for (i = 0; i < n; i++) res[i] = fill;
    for (i = 0; i < n - bsh; i++) {
        src = i + bsh;
        val = ((a[src] & 0377) >> rsh) & 0377;
        if (rsh > 0) {
            hi = (src + 1 < n) ? (a[src + 1] & 0377) : fill;
            val = val | ((hi << (8 - rsh)) & 0377);
        }
        res[i] = val & 0377;
    }
    return wn_copy(out, res, n);
}

/* wn_rotl: rotate-left `a` by `(sh & (8*n - 1))` bits over `n` bytes. */
int wn_rotl(out, a, sh, n)
char *out;
char *a;
int sh;
int n;
{
    char l[8]; /* left-shifted half */
    char r[8]; /* right-shifted wrap half */
    int bits;  /* total bit width = 8*n */
    bits = n << 3;
    sh = sh & (bits - 1);
    if (sh == 0) return wn_copy(out, a, n);
    wn_shl(l, a, sh, n);
    wn_shru(r, a, bits - sh, n);
    return wn_or(out, l, r, n);
}

/* wn_rotr: rotate-right `a` by `(sh & (8*n - 1))` bits over `n` bytes. */
int wn_rotr(out, a, sh, n)
char *out;
char *a;
int sh;
int n;
{
    char r[8]; /* right-shifted half */
    char l[8]; /* left-shifted wrap half */
    int bits;  /* total bit width = 8*n */
    bits = n << 3;
    sh = sh & (bits - 1);
    if (sh == 0) return wn_copy(out, a, n);
    wn_shru(r, a, sh, n);
    wn_shl(l, a, bits - sh, n);
    return wn_or(out, r, l, n);
}

/* wn_clz: count leading zero bits in `n`-byte `a`. */
int wn_clz(a, n)
char *a;
int n;
{
    int i;   /* byte index from MSB down */
    int bit; /* bit index 7..0 within byte */
    int c;   /* running zero count */
    int v;   /* current unsigned byte */
    c = 0;
    for (i = n - 1; i >= 0; i--) {
        v = a[i] & 0377;
        for (bit = 7; bit >= 0; bit--) {
            if ((v >> bit) & 1) return c;
            c++;
        }
    }
    return c;
}

/* wn_ctz: count trailing zero bits in `n`-byte `a`. */
int wn_ctz(a, n)
char *a;
int n;
{
    int i;   /* byte index from LSB up */
    int bit; /* bit index 0..7 within byte */
    int c;   /* running zero count */
    int v;   /* current unsigned byte */
    c = 0;
    for (i = 0; i < n; i++) {
        v = a[i] & 0377;
        for (bit = 0; bit < 8; bit++) {
            if ((v >> bit) & 1) return c;
            c++;
        }
    }
    return c;
}

/* wn_popc: count set bits (population count) in `n`-byte `a`. */
int wn_popc(a, n)
char *a;
int n;
{
    int i;   /* byte index */
    int bit; /* bit index 0..7 */
    int c;   /* running set-bit count */
    int v;   /* current unsigned byte */
    c = 0;
    for (i = 0; i < n; i++) {
        v = a[i] & 0377;
        for (bit = 0; bit < 8; bit++) {
            if ((v >> bit) & 1) c++;
        }
    }
    return c;
}

/* wn_exts: sign-extend the lowest `sw` bytes of `a` into `n`-byte `out`. */
int wn_exts(out, a, sw, n)
char *out;
char *a;
int sw;
int n;
{
    int i;    /* byte index */
    int fill; /* sign-extension byte: 0377 if MSB of a[sw-1] is 1, else 0 */
    fill = ((a[sw - 1] & 0200) != 0) ? 0377 : 0;
    for (i = 0; i < sw && i < n; i++) out[i] = a[i];
    for (i = sw; i < n; i++) out[i] = fill;
    return 0;
}

/* wn_extu: zero-extend the lowest `sw` bytes of `a` into `n`-byte `out`. */
int wn_extu(out, a, sw, n)
char *out;
char *a;
int sw;
int n;
{
    int i; /* byte index */
    for (i = 0; i < sw && i < n; i++) out[i] = a[i];
    for (i = sw; i < n; i++) out[i] = 0;
    return 0;
}

/*
 * wn_drem: unsigned restoring binary division `a = q * b + r` over `n` bytes.
 * Returns -1 on division by zero, 0 on success. `q` or `r` may be C_NULL.
 */
int wn_drem(q, r, a, b, n)
char *q;
char *r;
char *a;
char *b;
int n;
{
    char qb[8]; /* quotient accumulator */
    char rb[8]; /* remainder accumulator */
    int bit;    /* current bit index from MSB (8*n - 1) down to 0 */
    int carry;  /* shifted-in bit from dividend a */
    int i;      /* byte index for 1-bit shift left */
    int v;      /* byte value during shift */
    int nc;     /* next carry bit */
    if (wn_eqz(b, n)) return -1;
    wn_zero(qb, n);
    wn_zero(rb, n);
    for (bit = (n << 3) - 1; bit >= 0; bit--) {
        carry = ((a[bit >> 3] & 0377) >> (bit & 7)) & 1;
        for (i = 0; i < n; i++) {
            v = rb[i] & 0377;
            nc = (v >> 7) & 1;
            rb[i] = ((v << 1) | carry) & 0377;
            carry = nc;
        }
        if (wn_cmpu(rb, b, n) >= 0) {
            wn_sub(rb, rb, b, n);
            qb[bit >> 3] = (qb[bit >> 3] | (1 << (bit & 7))) & 0377;
        }
    }
    if (q) wn_copy(q, qb, n);
    if (r) wn_copy(r, rb, n);
    return 0;
}

/*
 * wn_divs: signed two's-complement division `out = a / b` over `n` bytes.
 * Returns -1 on divide-by-zero or INT_MIN / -1 overflow, 0 on success.
 */
int wn_divs(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    char ua[8]; /* magnitude of a */
    char ub[8]; /* magnitude of b */
    char uq[8]; /* unsigned quotient */
    int sa;     /* sign of a */
    int sb;     /* sign of b */
    int i;      /* byte index for -1 check */
    int allff;  /* 1 if b == -1 */
    if (wn_eqz(b, n)) return -1;
    allff = 1;
    for (i = 0; i < n; i++) {
        if ((b[i] & 0377) != 0377) allff = 0;
    }
    if (allff && wn_ismin(a, n)) return -1;
    sa = wn_isneg(a, n);
    sb = wn_isneg(b, n);
    if (sa) wn_neg(ua, a, n); else wn_copy(ua, a, n);
    if (sb) wn_neg(ub, b, n); else wn_copy(ub, b, n);
    wn_drem(uq, C_NULL, ua, ub, n);
    if (sa != sb) wn_neg(out, uq, n); else wn_copy(out, uq, n);
    return 0;
}

/*
 * wn_rems: signed two's-complement remainder `out = a % b` over `n` bytes.
 * Returns -1 on divide-by-zero, 0 on success.
 */
int wn_rems(out, a, b, n)
char *out;
char *a;
char *b;
int n;
{
    char ua[8]; /* magnitude of a */
    char ub[8]; /* magnitude of b */
    char ur[8]; /* unsigned remainder */
    int sa;     /* sign of a (Wasm remainder takes sign of dividend) */
    int sb;     /* sign of b */
    if (wn_eqz(b, n)) return -1;
    sa = wn_isneg(a, n);
    sb = wn_isneg(b, n);
    if (sa) wn_neg(ua, a, n); else wn_copy(ua, a, n);
    if (sb) wn_neg(ub, b, n); else wn_copy(ub, b, n);
    wn_drem(C_NULL, ur, ua, ub, n);
    if (sa) wn_neg(out, ur, n); else wn_copy(out, ur, n);
    return 0;
}

/*
 * wn_fiti: check if unsigned 4-byte `a4` fits in a non-negative native `int`.
 * Returns `1` (storing `*out_int`) if `a4 <= INT_MAX`, else `0`.
 */
int wn_fiti(a4, out_int)
char *a4;
int *out_int;
{
    int sz;
    sz = sizeof sz;
    if (sz < 4) {
        if (a4[2] != 0 || a4[3] != 0 || (a4[1] & 0200) != 0) return 0;
        *out_int = (a4[0] & 0377) | ((a4[1] & 0177) << 8);
        return 1;
    }
    if ((a4[3] & 0200) != 0) return 0;
    *out_int = wn_g16(a4);
    return 1;
}
