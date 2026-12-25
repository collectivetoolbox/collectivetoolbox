#include "compat.h"
#include "vmem.h"
#include "wr_val.h"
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
 * wr_parse.c -- `vmem_t`-backed WebAssembly binary stream cursor (`WR_rdr`),
 * bounds-checked 1..10-byte LEB128 decoders, `memarg` reader, and float-free
 * deterministic value-type decoder (`wp_rvtp`).
 */

/* wp_eof: return `1` if reader `r` has reached or passed `r->rd_end4`. */
int wp_eof(r)
struct wr_rdr *r;
{
    return (wn_cmpu(r->rd_pos4, r->rd_end4, 4) >= 0) ? 1 : 0;
}

/* wp_rdu8: read one unsigned byte (0..255) from `r` into `*out`. */
int wp_rdu8(r, out)
struct wr_rdr *r;
int *out;
{
    char ch;
    char one4[4];
    int p;
    int e;

    /* Zero-call fast path on 32/64-bit hosts when module bytecode is in RAM. */
    if (!r->rd_vm->vm_pgd && (sizeof p) >= 4 &&
        (r->rd_end4[3] & 0200) == 0 && (r->rd_pos4[3] & 0200) == 0) {
        p = (r->rd_pos4[0] & 0377) | ((r->rd_pos4[1] & 0377) << 8) |
            (((r->rd_pos4[2] & 0377) << 8) << 8) |
            ((((r->rd_pos4[3] & 0377) << 8) << 8) << 8);
        e = (r->rd_end4[0] & 0377) | ((r->rd_end4[1] & 0377) << 8) |
            (((r->rd_end4[2] & 0377) << 8) << 8) |
            ((((r->rd_end4[3] & 0377) << 8) << 8) << 8);
        if (p >= e) return -1;
        *out = r->rd_vm->vm_ram[p] & 0377;
        p = p + 1;
        r->rd_pos4[0] = p & 0377;
        r->rd_pos4[1] = (p >> 8) & 0377;
        r->rd_pos4[2] = ((p >> 8) >> 8) & 0377;
        r->rd_pos4[3] = (((p >> 8) >> 8) >> 8) & 0377;
        return 0;
    }

    if (wn_cmpu(r->rd_pos4, r->rd_end4, 4) >= 0) return -1;
    if (!r->rd_vm->vm_pgd) {
        *out = r->rd_vm->vm_ram[wn_g16(r->rd_pos4)] & 0377;
    } else {
        if (vm_rd(r->rd_vm, r->rd_pos4, &ch, 1) != 0) return -1;
        *out = ch & 0377;
    }
    if ((r->rd_pos4[0] & 0377) != 0377) {
        r->rd_pos4[0] = (r->rd_pos4[0] + 1) & 0377;
    } else {
        one4[0] = 1;
        one4[1] = 0;
        one4[2] = 0;
        one4[3] = 0;
        wn_add(r->rd_pos4, r->rd_pos4, one4, 4);
    }
    return 0;
}

/* wp_skp4: advance `r->rd_pos4` by 32-bit `len4` (bounds-checked in 64 bits). */
int wp_skp4(r, len4)
struct wr_rdr *r;
char *len4;
{
    char p8[8];
    char l8[8];
    char s8[8];
    char e8[8];
    wn_zero(p8, 8);
    wn_zero(l8, 8);
    wn_zero(e8, 8);
    wn_copy(p8, r->rd_pos4, 4);
    wn_copy(l8, len4, 4);
    wn_copy(e8, r->rd_end4, 4);
    wn_add(s8, p8, l8, 8);
    if (wn_cmpu(s8, e8, 8) > 0) return -1;
    wn_copy(r->rd_pos4, s8, 4);
    return 0;
}

/* wp_skp: advance `r` by non-negative native `int n` bytes. */
int wp_skp(r, n)
struct wr_rdr *r;
int n;
{
    char n4[4];
    if (n < 0) return -1;
    wn_u32i(n4, n, 4);
    return wp_skp4(r, n4);
}

/*
 * wp_ru32: decode 1..5 byte unsigned LEB128 from `r` into 4-byte `out4`,
 * rejecting >5-byte encodings and bits 32..34 overflow.
 */
int wp_ru32(r, out4)
struct wr_rdr *r;
char *out4;
{
    char tmp[4];
    char part[4];
    int shift;
    int cnt;
    int b;
    int lo;
    int bp;
    int bt;

    if (wp_rdu8(r, &b) != 0) return -1;
    if ((b & 0200) == 0) {
        out4[0] = b;
        out4[1] = 0;
        out4[2] = 0;
        out4[3] = 0;
        return 0;
    }
    wn_zero(tmp, 4);
    tmp[0] = b & 0177;
    shift = 7;
    cnt = 1;
    do {
        if (cnt >= 5) return -1;
        if (wp_rdu8(r, &b) != 0) return -1;
        lo = b & 0177;
        if (cnt == 4 && (lo & 0160) != 0) return -1;
        wn_zero(part, 4);
        bp = shift >> 3;
        bt = shift & 7;
        part[bp] = (lo << bt) & 0377;
        if (bp + 1 < 4 && bt > 1) {
            part[bp + 1] = (lo >> (8 - bt)) & 0377;
        }
        wn_or(tmp, tmp, part, 4);
        shift = shift + 7;
        cnt++;
    } while (b & 0200);
    return wn_copy(out4, tmp, 4);
}

/* wp_rulb: decode unsigned LEB128 from `r` into validated native `int *out`. */
int wp_rulb(r, out)
struct wr_rdr *r;
int *out;
{
    char u4[4];
    int p;
    int e;
    int b;

    if (!r->rd_vm->vm_pgd && (sizeof p) >= 4 &&
        (r->rd_end4[3] & 0200) == 0 && (r->rd_pos4[3] & 0200) == 0) {
        p = (r->rd_pos4[0] & 0377) | ((r->rd_pos4[1] & 0377) << 8) |
            (((r->rd_pos4[2] & 0377) << 8) << 8) |
            ((((r->rd_pos4[3] & 0377) << 8) << 8) << 8);
        e = (r->rd_end4[0] & 0377) | ((r->rd_end4[1] & 0377) << 8) |
            (((r->rd_end4[2] & 0377) << 8) << 8) |
            ((((r->rd_end4[3] & 0377) << 8) << 8) << 8);
        if (p < e) {
            b = r->rd_vm->vm_ram[p] & 0377;
            if ((b & 0200) == 0) {
                *out = b;
                p = p + 1;
                r->rd_pos4[0] = p & 0377;
                r->rd_pos4[1] = (p >> 8) & 0377;
                r->rd_pos4[2] = ((p >> 8) >> 8) & 0377;
                r->rd_pos4[3] = (((p >> 8) >> 8) >> 8) & 0377;
                return 0;
            }
        }
    }

    if (wp_ru32(r, u4) != 0) return -1;
    if (!wn_fiti(u4, out)) return -1;
    return 0;
}

/* wp_r32l: decode 1..5 byte signed LEB128 from `r` into exact 4-byte `out4`. */
int wp_r32l(r, out4)
struct wr_rdr *r;
char *out4;
{
    char tmp[4];
    char part[4];
    int shift;
    int cnt;
    int b;
    int i;
    int bp;
    int bt;
    int lo;
    int sbit;

    if (wp_rdu8(r, &b) != 0) return -1;
    if ((b & 0200) == 0) {
        sbit = (b & 0100) ? 0377 : 0;
        out4[0] = (b | (sbit & 0200)) & 0377;
        out4[1] = sbit;
        out4[2] = sbit;
        out4[3] = sbit;
        return 0;
    }
    wn_zero(tmp, 4);
    tmp[0] = b & 0177;
    shift = 7;
    cnt = 1;
    do {
        if (cnt >= 5) return -1;
        if (wp_rdu8(r, &b) != 0) return -1;
        lo = b & 0177;
        if (cnt == 4) {
            sbit = (lo & 010) ? 0160 : 0;
            if ((lo & 0160) != sbit) return -1;
        }
        wn_zero(part, 4);
        bp = shift >> 3;
        bt = shift & 7;
        part[bp] = (lo << bt) & 0377;
        if (bp + 1 < 4 && bt > 1) {
            part[bp + 1] = (lo >> (8 - bt)) & 0377;
        }
        wn_or(tmp, tmp, part, 4);
        shift = shift + 7;
        cnt++;
    } while (b & 0200);
    if (shift < 32 && (b & 0100)) {
        bp = shift >> 3;
        bt = shift & 7;
        tmp[bp] = (tmp[bp] | (0377 << bt)) & 0377;
        for (i = bp + 1; i < 4; i++) tmp[i] = 0377;
    }
    return wn_copy(out4, tmp, 4);
}

/* wp_rslb: decode signed LEB128 into native `int *out` (checking 16-bit fit). */
int wp_rslb(r, out)
struct wr_rdr *r;
int *out;
{
    char s4[4];
    int sz;
    int fill;
    if (wp_r32l(r, s4) != 0) return -1;
    sz = sizeof sz;
    if (sz < 4) {
        fill = (s4[1] & 0200) ? 0377 : 0;
        if ((s4[2] & 0377) != fill || (s4[3] & 0377) != fill) return -1;
    }
    *out = wn_g16(s4);
    return 0;
}

/* wp_r64l: decode 1..10 byte signed LEB128 from `r` into exact 8-byte `out8`. */
int wp_r64l(r, out8)
struct wr_rdr *r;
char *out8;
{
    char tmp[8];
    char part[8];
    int shift;
    int cnt;
    int b;
    int i;
    int bp;
    int bt;
    int lo;
    int sbit;

    wn_zero(tmp, 8);
    shift = 0;
    cnt = 0;
    do {
        if (cnt >= 10) return -1;
        if (wp_rdu8(r, &b) != 0) return -1;
        lo = b & 0177;
        if (cnt == 9) {
            sbit = (lo & 1) ? 0176 : 0;
            if ((lo & 0176) != sbit) return -1;
        }
        wn_zero(part, 8);
        bp = shift >> 3;
        bt = shift & 7;
        part[bp] = (lo << bt) & 0377;
        if (bp + 1 < 8 && bt > 1) {
            part[bp + 1] = (lo >> (8 - bt)) & 0377;
        }
        wn_or(tmp, tmp, part, 8);
        shift = shift + 7;
        cnt++;
    } while (b & 0200);
    if (shift < 64 && (b & 0100)) {
        bp = shift >> 3;
        bt = shift & 7;
        tmp[bp] = (tmp[bp] | (0377 << bt)) & 0377;
        for (i = bp + 1; i < 8; i++) tmp[i] = 0377;
    }
    return wn_copy(out8, tmp, 8);
}

/* wp_rv12: read 16 raw SIMD v128 bytes from `r` into `out16`. */
int wp_rv12(r, out16)
struct wr_rdr *r;
char *out16;
{
    int i;
    int b;
    for (i = 0; i < 16; i++) {
        if (wp_rdu8(r, &b) != 0) return -1;
        out16[i] = b & 0377;
    }
    return 0;
}

/*
 * wp_rmem: decode Wasm `memarg` (`align[|0x40] [memidx] offset_u32`) from `r`.
 * Requires `memidx == 0` and stores 4-byte LE `offset` into `out_off4`.
 */
int wp_rmem(r, out_al, out_off4)
struct wr_rdr *r;
int *out_al;
char *out_off4;
{
    int al;
    int mi;
    if (wp_rulb(r, &al) != 0) return -1;
    if (al & 0100) {
        if (wp_rulb(r, &mi) != 0 || mi != 0) return -1;
        al = al & 077;
    }
    if (wp_ru32(r, out_off4) != 0) return -1;
    if (out_al) *out_al = al;
    return 0;
}

/* wp_rnam: read length-prefixed UTF-8 name into a newly allocated string. */
int wp_rnam(r, out)
struct wr_rdr *r;
char **out;
{
    char *c_alloc();
    int len;
    int i;
    int b;
    char *buf;
    if (wp_rulb(r, &len) != 0 || len < 0) return -1;
    buf = c_alloc(len + 1);
    if (!buf) return -1;
    for (i = 0; i < len; i++) {
        if (wp_rdu8(r, &b) != 0) {
            c_free(buf);
            return -1;
        }
        buf[i] = b & 0377;
    }
    buf[len] = 0;
    *out = buf;
    return 0;
}

/*
 * wp_rvtp: read one deterministic Wasm value-type byte (`i32`, `i64`, `v128`,
 * or `funcref`/`externref` -> `WR_TI32`). Rejects `f32`/`f64` (`0175`/`0174`)!
 */
int wp_rvtp(r, out)
struct wr_rdr *r;
int *out;
{
    int b;
    if (wp_rdu8(r, &b) != 0) return -1;
    if (b == WR_TI32 || b == WR_TI64 || b == WR_TV128) {
        *out = b;
        return 0;
    }
    if (b == 0160 || b == 0157) {
        *out = WR_TI32;
        return 0;
    }
    return -1;
}
