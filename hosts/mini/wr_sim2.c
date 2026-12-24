#include "compat.h"
#include "wasmrt.h"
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
 * wr_sim2.c -- Extended pure pre-ANSI K&R C WebAssembly v128 SIMD (0xFD) ops:
 * all_true, bitmask, popcnt, shifts, min/max, avgr_u, add_sat/sub_sat,
 * f32x4/f64x2 arithmetic, and trunc_sat/convert (split from wr_simd.c to
 * stay comfortably within UNIX V4/V5 /lib/c0 symbol table limits).
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   ws_ext - extended 0xFD SIMD dispatcher called by ws_simd()
 */

/* ws_sadd: saturating n-byte add (sub_op=0) or sub (sub_op=1), signed/unsigned. */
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

/* ws_flt: handle f32x4 (0340..0354) and f64x2 (0355..0367) math/cmp ops. */
int ws_flt(f, sub)
WR_frm *f;
int sub;
{
    char *c_mcpy();
    double wf_sqrt();
    WR_val a;
    WR_val b;
    WR_val v;
    int i;
    int is_f64;
    int lw;
    float fa;
    float fb;
    float fr;
    double da;
    double db;
    double dr;
    int lop;

    is_f64 = (sub >= 0354);
    lw = is_f64 ? 8 : 4;
    wn_zero(v.vl_b, 16);
    v.vl_typ = WR_TV128;

    /* unary: f32x4 abs/neg/sqrt = 0340/0341/0343; f64x2 = 0354/0355/0357 */
    if (sub == 0340 || sub == 0341 || sub == 0343 ||
        sub == 0354 || sub == 0355 || sub == 0357) {
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        for (i = 0; i < 16; i = i + lw) {
            if (is_f64) {
                c_mcpy(&da, a.vl_b + i, 8);
                if (sub == 0354) dr = (da < 0.0) ? -da : da;
                else if (sub == 0355) dr = -da;
                else dr = wf_sqrt(da);
                c_mcpy(v.vl_b + i, &dr, 8);
            } else {
                c_mcpy(&fa, a.vl_b + i, 4);
                da = fa;
                if (sub == 0340) dr = (da < 0.0) ? -da : da;
                else if (sub == 0341) dr = -da;
                else dr = wf_sqrt(da);
                fr = dr;
                c_mcpy(v.vl_b + i, &fr, 4);
            }
        }
        return ws_push(f, &v);
    }

    /* binary: add/sub/mul/div/min/max/pmin/pmax */
    if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
    lop = is_f64 ? (sub - 0360) : (sub - 0344);
    for (i = 0; i < 16; i = i + lw) {
        if (is_f64) {
            c_mcpy(&da, a.vl_b + i, 8);
            c_mcpy(&db, b.vl_b + i, 8);
            if (lop == 0) dr = da + db;
            else if (lop == 1) dr = da - db;
            else if (lop == 2) dr = da * db;
            else if (lop == 3) dr = da / db;
            else if (lop == 4) dr = (da != da || db != db) ? (0.0 / 0.0) : (da < db ? da : db);
            else if (lop == 5) dr = (da != da || db != db) ? (0.0 / 0.0) : (da > db ? da : db);
            else if (lop == 6) dr = (db < da) ? db : da;
            else dr = (db > da) ? db : da;
            c_mcpy(v.vl_b + i, &dr, 8);
        } else {
            c_mcpy(&fa, a.vl_b + i, 4);
            c_mcpy(&fb, b.vl_b + i, 4);
            if (lop == 0) fr = fa + fb;
            else if (lop == 1) fr = fa - fb;
            else if (lop == 2) fr = fa * fb;
            else if (lop == 3) fr = fa / fb;
            else if (lop == 4) fr = (fa != fa || fb != fb) ? (0.0 / 0.0) : (fa < fb ? fa : fb);
            else if (lop == 5) fr = (fa != fa || fb != fb) ? (0.0 / 0.0) : (fa > fb ? fa : fb);
            else if (lop == 6) fr = (fb < fa) ? fb : fa;
            else fr = (fb > fa) ? fb : fa;
            c_mcpy(v.vl_b + i, &fr, 4);
        }
    }
    return ws_push(f, &v);
}

/* ws_ext: handle extended 0xFD SIMD sub-opcodes not handled in wr_simd.c. */
int ws_ext(f, sub)
WR_frm *f;
int sub;
{
    char *c_mcpy();
    double wf_i2d();
    WR_val a;
    WR_val b;
    WR_val v;
    int lw;
    int i;
    int lane;
    int mask;
    int ok;
    int sh;
    int avg;
    int is_u;
    float fr;
    double dr;

    wn_zero(v.vl_b, 16);

    /* all_true: i8x16=0143, i16x8=0203, i32x4=0243, i64x2=0303 */
    if (sub == 0143 || sub == 0203 || sub == 0243 || sub == 0303) {
        lw = (sub == 0143) ? 1 : ((sub == 0203) ? 2 : ((sub == 0243) ? 4 : 8));
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        ok = 1;
        for (i = 0; i < 16; i = i + lw) {
            if (wn_eqz(a.vl_b + i, lw)) ok = 0;
        }
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, ok, 4);
        return ws_push(f, &v);
    }
    /* bitmask: i8x16=0144, i16x8=0204, i32x4=0244, i64x2=0304 */
    if (sub == 0144 || sub == 0204 || sub == 0244 || sub == 0304) {
        lw = (sub == 0144) ? 1 : ((sub == 0204) ? 2 : ((sub == 0244) ? 4 : 8));
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        mask = 0;
        lane = 0;
        for (i = 0; i < 16; i = i + lw) {
            if (wn_isneg(a.vl_b + i, lw)) mask = mask | (1 << lane);
            lane++;
        }
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, mask, 4);
        return ws_push(f, &v);
    }
    /* i8x16.popcnt (0142) */
    if (sub == 0142) {
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) v.vl_b[i] = wn_popc(a.vl_b + i, 1) & 0377;
        return ws_push(f, &v);
    }
    /* shifts: i8x16 0153..0155, i16x8 0213..0215, i32x4 0253..0255, i64x2 0313..0315 */
    if ((sub >= 0153 && sub <= 0155) || (sub >= 0213 && sub <= 0215) ||
        (sub >= 0253 && sub <= 0255) || (sub >= 0313 && sub <= 0315)) {
        if (sub <= 0155) { lw = 1; lane = sub - 0153; }
        else if (sub <= 0215) { lw = 2; lane = sub - 0213; }
        else if (sub <= 0255) { lw = 4; lane = sub - 0253; }
        else { lw = 8; lane = sub - 0313; }
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        sh = wn_g16(b.vl_b) & ((lw * 8) - 1);
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            if (lane == 0) wn_shl(v.vl_b + i, a.vl_b + i, sh, lw);
            else if (lane == 1) wn_shrs(v.vl_b + i, a.vl_b + i, sh, lw);
            else wn_shru(v.vl_b + i, a.vl_b + i, sh, lw);
        }
        return ws_push(f, &v);
    }
    /* saturating add/sub: i8x16 0157/0160/0162/0163, i16x8 0217/0220/0222/0223 */
    if (sub == 0157 || sub == 0160 || sub == 0162 || sub == 0163 ||
        sub == 0217 || sub == 0220 || sub == 0222 || sub == 0223) {
        lw = (sub <= 0163) ? 1 : 2;
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        ok = (sub == 0162 || sub == 0163 || sub == 0222 || sub == 0223);
        is_u = (sub == 0160 || sub == 0163 || sub == 0220 || sub == 0223);
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            ws_sadd(v.vl_b + i, a.vl_b + i, b.vl_b + i, lw, ok, is_u);
        }
        return ws_push(f, &v);
    }
    /* min/max: i8x16 0166..0171, i16x8 0226..0231, i32x4 0266..0271 */
    if ((sub >= 0166 && sub <= 0171) || (sub >= 0226 && sub <= 0231) ||
        (sub >= 0266 && sub <= 0271)) {
        if (sub <= 0171) { lw = 1; lane = sub - 0166; }
        else if (sub <= 0231) { lw = 2; lane = sub - 0226; }
        else { lw = 4; lane = sub - 0266; }
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            if (lane == 0) ok = (wn_cmps(a.vl_b + i, b.vl_b + i, lw) < 0);
            else if (lane == 1) ok = (wn_cmpu(a.vl_b + i, b.vl_b + i, lw) < 0);
            else if (lane == 2) ok = (wn_cmps(a.vl_b + i, b.vl_b + i, lw) > 0);
            else ok = (wn_cmpu(a.vl_b + i, b.vl_b + i, lw) > 0);
            wn_copy(v.vl_b + i, ok ? (a.vl_b + i) : (b.vl_b + i), lw);
        }
        return ws_push(f, &v);
    }
    /* avgr_u: i8x16=0173, i16x8=0233 */
    if (sub == 0173 || sub == 0233) {
        lw = (sub == 0173) ? 1 : 2;
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            if (lw == 1) {
                avg = ((a.vl_b[i] & 0377) + (b.vl_b[i] & 0377) + 1) >> 1;
                v.vl_b[i] = avg & 0377;
            } else {
                avg = ((a.vl_b[i] & 0377) | ((a.vl_b[i + 1] & 0377) << 8)) +
                      ((b.vl_b[i] & 0377) | ((b.vl_b[i + 1] & 0377) << 8)) + 1;
                avg = (avg >> 1) & 0177777;
                v.vl_b[i] = avg & 0377;
                v.vl_b[i + 1] = (avg >> 8) & 0377;
            }
        }
        return ws_push(f, &v);
    }
    /* f32x4 / f64x2 math (0340..0367) */
    if (sub >= 0340 && sub <= 0367) {
        return ws_flt(f, sub);
    }
    /* trunc_sat & convert: 0370..0377 (0xF8..0xFF) */
    if (sub >= 0370 && sub <= 0377) {
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        if (sub == 0370 || sub == 0371) {
            for (i = 0; i < 16; i = i + 4) {
                wx_satf(a.vl_b + i, v.vl_b + i, 0, 0, sub == 0371);
            }
        } else if (sub == 0372 || sub == 0373) {
            for (i = 0; i < 16; i = i + 4) {
                dr = wf_i2d(a.vl_b + i, 4, sub == 0373);
                fr = dr;
                c_mcpy(v.vl_b + i, &fr, 4);
            }
        } else if (sub == 0374 || sub == 0375) {
            for (i = 0; i < 2; i++) {
                wx_satf(a.vl_b + i * 8, v.vl_b + i * 4, 1, 0, sub == 0375);
            }
        } else {
            for (i = 0; i < 2; i++) {
                dr = wf_i2d(a.vl_b + i * 4, 4, sub == 0377);
                c_mcpy(v.vl_b + i * 8, &dr, 8);
            }
        }
        return ws_push(f, &v);
    }
    return WR_EINV;
}
