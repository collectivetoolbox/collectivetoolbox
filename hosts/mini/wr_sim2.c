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
 * wr_sim2.c -- Complete deterministic integer WebAssembly `v128` SIMD (`0xFD`)
 * extended operations: `all_true`, `bitmask`, `popcnt`, shifts, `add_sat`/`sub_sat`,
 * `min`/`max`, 16-bit-safe `avgr_u`, `narrow`, `extadd_pairwise`, `q15mulr_sat_s`,
 * `extend_{low,high}`, `extmul_{low,high}`, and `i32x4.dot_i16x8_s`.
 *
 * All floating-point SIMD sub-opcodes fail closed with `WR_EINV`.
 */

/* ws_sadd: saturating `n`-byte (`1` or `2`) add (`is_sub=0`) or sub (`1`). */
int ws_sadd(out, a, b, n, is_sub, is_u)
char *out;
char *a;
char *b;
int n;
int is_sub;
int is_u;
{
    char wa[4];
    char wb[4];
    char wr[4];
    wn_zero(wa, 4);
    wn_zero(wb, 4);
    wn_zero(wr, 4);
    if (is_u) {
        wn_extu(wa, a, n, 4);
        wn_extu(wb, b, n, 4);
    } else {
        wn_exts(wa, a, n, 4);
        wn_exts(wb, b, n, 4);
    }
    if (is_sub) wn_sub(wr, wa, wb, 4);
    else wn_add(wr, wa, wb, 4);
    return ws_sat(out, wr, n, is_u);
}

/* ws_ext: handle remaining deterministic integer `0xFD` sub-opcodes. */
int ws_ext(f, sub)
struct wr_frm *f;
int sub;
{
    struct wr_val a;
    struct wr_val b;
    struct wr_val v;
    int lw;
    int dw;
    int base;
    int i;
    int lane;
    int mask;
    int ok;
    int sh;
    int is_u;
    int is_hi;
    char wa[8];
    char wb[8];
    char wc[8];
    char wd[8];
    char one4[4];

    wn_zero(v.vl_b, 16);

    /* all_true: i8x16=0143, i16x8=0203, i32x4=0243, i64x2=0303 */
    if (sub == 0143 || sub == 0203 || sub == 0243 || sub == 0303) {
        lw = (sub == 0143) ? 1 : ((sub == 0203) ? 2 : ((sub == 0243) ? 4 : 8));
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        ok = 1;
        for (i = 0; i < 16; i = i + lw) {
            if (wn_eqz(a.vl_b + i, lw)) ok = 0;
        }
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, ok, 4);
        return we_push(f, &v);
    }
    /* bitmask: i8x16=0144, i16x8=0204, i32x4=0244, i64x2=0304 */
    if (sub == 0144 || sub == 0204 || sub == 0244 || sub == 0304) {
        lw = (sub == 0144) ? 1 : ((sub == 0204) ? 2 : ((sub == 0244) ? 4 : 8));
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        mask = 0;
        lane = 0;
        for (i = 0; i < 16; i = i + lw) {
            if (wn_isneg(a.vl_b + i, lw)) mask = mask | (1 << lane);
            lane++;
        }
        v.vl_typ = WR_TI32;
        wn_u32i(v.vl_b, mask, 4);
        if (lw == 1 && (mask & 0100000) != 0) {
            v.vl_b[1] = (mask >> 8) & 0377;
            v.vl_b[2] = 0;
            v.vl_b[3] = 0;
        }
        return we_push(f, &v);
    }
    /* i8x16.popcnt (0142) */
    if (sub == 0142) {
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) v.vl_b[i] = wn_popc(a.vl_b + i, 1) & 0377;
        return we_push(f, &v);
    }
    /* narrow: i8x16.narrow_i16x8_{s,u} (0145, 0146); i16x8.narrow_i32x4_{s,u} (0205, 0206) */
    if (sub == 0145 || sub == 0146 || sub == 0205 || sub == 0206) {
        dw = (sub <= 0146) ? 1 : 2;
        lw = dw * 2;
        is_u = (sub == 0146 || sub == 0206);
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 8 / dw; i++) {
            wn_exts(wa, a.vl_b + i * lw, lw, 4);
            ws_sat(v.vl_b + i * dw, wa, dw, is_u);
            wn_exts(wb, b.vl_b + i * lw, lw, 4);
            ws_sat(v.vl_b + 8 + i * dw, wb, dw, is_u);
        }
        return we_push(f, &v);
    }
    /* shifts: i8x16 0153..0155, i16x8 0213..0215, i32x4 0253..0255, i64x2 0313..0315 */
    if ((sub >= 0153 && sub <= 0155) || (sub >= 0213 && sub <= 0215) ||
        (sub >= 0253 && sub <= 0255) || (sub >= 0313 && sub <= 0315)) {
        if (sub <= 0155) { lw = 1; lane = sub - 0153; }
        else if (sub <= 0215) { lw = 2; lane = sub - 0213; }
        else if (sub <= 0255) { lw = 4; lane = sub - 0253; }
        else { lw = 8; lane = sub - 0313; }
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        sh = (b.vl_b[0] & 0377) & ((lw * 8) - 1);
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            if (lane == 0) wn_shl(v.vl_b + i, a.vl_b + i, sh, lw);
            else if (lane == 1) wn_shrs(v.vl_b + i, a.vl_b + i, sh, lw);
            else wn_shru(v.vl_b + i, a.vl_b + i, sh, lw);
        }
        return we_push(f, &v);
    }
    /* saturating add/sub: i8x16 0157/0160/0162/0163, i16x8 0217/0220/0222/0223 */
    if (sub == 0157 || sub == 0160 || sub == 0162 || sub == 0163 ||
        sub == 0217 || sub == 0220 || sub == 0222 || sub == 0223) {
        lw = (sub <= 0163) ? 1 : 2;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        ok = (sub == 0162 || sub == 0163 || sub == 0222 || sub == 0223);
        is_u = (sub == 0160 || sub == 0163 || sub == 0220 || sub == 0223);
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            ws_sadd(v.vl_b + i, a.vl_b + i, b.vl_b + i, lw, ok, is_u);
        }
        return we_push(f, &v);
    }
    /* min/max: i8x16 0166..0171, i16x8 0226..0231, i32x4 0266..0271 */
    if ((sub >= 0166 && sub <= 0171) || (sub >= 0226 && sub <= 0231) ||
        (sub >= 0266 && sub <= 0271)) {
        if (sub <= 0171) { lw = 1; lane = sub - 0166; }
        else if (sub <= 0231) { lw = 2; lane = sub - 0226; }
        else { lw = 4; lane = sub - 0266; }
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            if (lane == 0) ok = (wn_cmps(a.vl_b + i, b.vl_b + i, lw) < 0);
            else if (lane == 1) ok = (wn_cmpu(a.vl_b + i, b.vl_b + i, lw) < 0);
            else if (lane == 2) ok = (wn_cmps(a.vl_b + i, b.vl_b + i, lw) > 0);
            else ok = (wn_cmpu(a.vl_b + i, b.vl_b + i, lw) > 0);
            wn_copy(v.vl_b + i, ok ? (a.vl_b + i) : (b.vl_b + i), lw);
        }
        return we_push(f, &v);
    }
    /* avgr_u: i8x16=0173, i16x8=0233 (4-byte arithmetic avoids 16-bit int overflow!) */
    if (sub == 0173 || sub == 0233) {
        lw = (sub == 0173) ? 1 : 2;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        wn_u32i(one4, 1, 4);
        for (i = 0; i < 16; i = i + lw) {
            wn_extu(wa, a.vl_b + i, lw, 4);
            wn_extu(wb, b.vl_b + i, lw, 4);
            wn_add(wc, wa, wb, 4);
            wn_add(wc, wc, one4, 4);
            wn_shru(wc, wc, 1, 4);
            wn_copy(v.vl_b + i, wc, lw);
        }
        return we_push(f, &v);
    }
    /* extadd_pairwise: 0174..0177 (i16x8<-i8x16_{s,u}, i32x4<-i16x8_{s,u}) */
    if (sub >= 0174 && sub <= 0177) {
        lw = (sub <= 0175) ? 1 : 2;
        dw = lw * 2;
        is_u = (sub & 1);
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16 / dw; i++) {
            if (is_u) {
                wn_extu(wa, a.vl_b + (i * 2) * lw, lw, dw);
                wn_extu(wb, a.vl_b + (i * 2 + 1) * lw, lw, dw);
            } else {
                wn_exts(wa, a.vl_b + (i * 2) * lw, lw, dw);
                wn_exts(wb, a.vl_b + (i * 2 + 1) * lw, lw, dw);
            }
            wn_add(v.vl_b + i * dw, wa, wb, dw);
        }
        return we_push(f, &v);
    }
    /* i16x8.q15mulr_sat_s (0202): sat16((i32(a) * i32(b) + 0x4000) >> 15) */
    if (sub == 0202) {
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        one4[0] = 0;
        one4[1] = 0100; /* 0x4000 = 16384 */
        one4[2] = 0;
        one4[3] = 0;
        for (i = 0; i < 16; i = i + 2) {
            wn_exts(wa, a.vl_b + i, 2, 4);
            wn_exts(wb, b.vl_b + i, 2, 4);
            wn_mul(wc, wa, wb, 4);
            wn_add(wc, wc, one4, 4);
            wn_shrs(wc, wc, 15, 4);
            ws_sat(v.vl_b + i, wc, 2, 0);
        }
        return we_push(f, &v);
    }
    /* extend_{low,high}: i16x8 0207..0212, i32x4 0247..0252, i64x2 0307..0312 */
    if ((sub >= 0207 && sub <= 0212) || (sub >= 0247 && sub <= 0252) ||
        (sub >= 0307 && sub <= 0312)) {
        if (sub <= 0212) { lw = 1; lane = sub - 0207; }
        else if (sub <= 0252) { lw = 2; lane = sub - 0247; }
        else { lw = 4; lane = sub - 0307; }
        dw = lw * 2;
        is_hi = (lane & 1);
        is_u = (lane >= 2);
        base = is_hi ? 8 : 0;
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 8 / lw; i++) {
            if (is_u) wn_extu(v.vl_b + i * dw, a.vl_b + base + i * lw, lw, dw);
            else wn_exts(v.vl_b + i * dw, a.vl_b + base + i * lw, lw, dw);
        }
        return we_push(f, &v);
    }
    /* extmul_{low,high}: i16x8 0234..0237, i32x4 0274..0277, i64x2 0334..0337 */
    if ((sub >= 0234 && sub <= 0237) || (sub >= 0274 && sub <= 0277) ||
        (sub >= 0334 && sub <= 0337)) {
        if (sub <= 0237) { lw = 1; lane = sub - 0234; }
        else if (sub <= 0277) { lw = 2; lane = sub - 0274; }
        else { lw = 4; lane = sub - 0334; }
        dw = lw * 2;
        is_hi = (lane & 1);
        is_u = (lane >= 2);
        base = is_hi ? 8 : 0;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 8 / lw; i++) {
            if (is_u) {
                wn_extu(wa, a.vl_b + base + i * lw, lw, dw);
                wn_extu(wb, b.vl_b + base + i * lw, lw, dw);
            } else {
                wn_exts(wa, a.vl_b + base + i * lw, lw, dw);
                wn_exts(wb, b.vl_b + base + i * lw, lw, dw);
            }
            wn_mul(v.vl_b + i * dw, wa, wb, dw);
        }
        return we_push(f, &v);
    }
    /* i32x4.dot_i16x8_s (0272): a[2i]*b[2i] + a[2i+1]*b[2i+1] */
    if (sub == 0272) {
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 4; i++) {
            wn_exts(wa, a.vl_b + i * 4, 2, 4);
            wn_exts(wb, b.vl_b + i * 4, 2, 4);
            wn_mul(wc, wa, wb, 4);
            wn_exts(wa, a.vl_b + i * 4 + 2, 2, 4);
            wn_exts(wb, b.vl_b + i * 4 + 2, 2, 4);
            wn_mul(wd, wa, wb, 4);
            wn_add(v.vl_b + i * 4, wc, wd, 4);
        }
        return we_push(f, &v);
    }

    return WR_EINV;
}
