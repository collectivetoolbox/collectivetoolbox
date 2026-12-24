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
 * wr_flt.c -- Pure pre-ANSI K&R C handlers for WebAssembly f32 and f64
 * comparisons (0133..0146), arithmetic (0213..0246), and conversions
 * (0250..0277). Uses K&R `float`/`double` (supported since 1973 UNIX V4/V5
 * /bin/cc on PDP-11/45) with zero typedef/enum/const/void/unsigned/long/0x.
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wf_push - push WR_val onto frame stack
 *   wf_pop  - pop WR_val from frame stack
 *   wf_op   - execute any f32/f64 opcode (cmp, arith, conv, reinterpret)
 */

/* wf_push: push WR_val `*v` onto frame `f`'s operand stack (growing lazily). */
int wf_push(f, v)
WR_frm *f;
WR_val *v;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    WR_val *nbuf;
    if (f->fr_sp >= f->fr_cstk) {
        ncap = f->fr_cstk ? f->fr_cstk * 2 : 32;
        nbuf = c_calloc(ncap, sizeof *nbuf);
        if (!nbuf) return WR_EOOM;
        if (f->fr_sp > 0) {
            c_mcpy(nbuf, f->fr_stk, f->fr_sp * (sizeof *nbuf));
            c_free(f->fr_stk);
        }
        f->fr_stk = nbuf;
        f->fr_cstk = ncap;
    }
    c_mcpy(&f->fr_stk[f->fr_sp], v, sizeof *v);
    f->fr_sp++;
    return WR_OK;
}

/* wf_pop: pop top WR_val from frame `f`'s operand stack into `*out`. */
int wf_pop(f, out)
WR_frm *f;
WR_val *out;
{
    char *c_mcpy();
    if (f->fr_sp <= 0) return WR_ETRAP;
    f->fr_sp--;
    c_mcpy(out, &f->fr_stk[f->fr_sp], sizeof *out);
    return WR_OK;
}

/* wf_sqrt: pure-K&R Newton-Raphson square root (no libm dependency). */
double wf_sqrt(x)
double x;
{
    double g; /* current guess */
    int i;    /* iteration count */
    if (x != x || x < 0.0) return 0.0 / 0.0;
    if (x == 0.0) return x;
    g = x > 1.0 ? x : 1.0;
    for (i = 0; i < 64; i++) {
        g = 0.5 * (g + x / g);
    }
    return g;
}

/* wf_flr: pure-K&R floor() without libm. */
double wf_flr(x)
double x;
{
    int i; /* integer part when within range */
    if (x != x || x >= 32767.0 || x <= -32768.0) return x;
    i = x;
    if (x < 0.0 && x != i) return i - 1.0;
    return i;
}

/* wf_ceil: pure-K&R ceil() without libm. */
double wf_ceil(x)
double x;
{
    int i; /* integer part when within range */
    if (x != x || x >= 32767.0 || x <= -32768.0) return x;
    i = x;
    if (x > 0.0 && x != i) return i + 1.0;
    return i;
}

/* wf_trnc: pure-K&R trunc() toward zero without libm. */
double wf_trnc(x)
double x;
{
    int i; /* integer part when within range */
    if (x != x || x >= 32767.0 || x <= -32768.0) return x;
    i = x;
    return i;
}

/* wf_near: pure-K&R round-to-nearest-even without libm. */
double wf_near(x)
double x;
{
    double f;  /* floor(x) */
    double d;  /* fractional part x - f */
    int fi;    /* integer floor for even check */
    if (x != x || x >= 32767.0 || x <= -32768.0) return x;
    f = wf_flr(x);
    d = x - f;
    if (d < 0.5) return f;
    if (d > 0.5) return f + 1.0;
    fi = f;
    return (fi & 1) ? (f + 1.0) : f;
}

/* wf_i2d: convert n-byte signed/unsigned two's-complement int to double. */
double wf_i2d(b, n, is_u)
char *b;
int n;
int is_u;
{
    char mag[8]; /* magnitude buffer */
    double d;    /* accumulated double value */
    int neg;     /* sign flag */
    int i;       /* byte index from MSB down */
    neg = (!is_u) && wn_isneg(b, n);
    if (neg) wn_neg(mag, b, n);
    else wn_copy(mag, b, n);
    d = 0.0;
    for (i = n - 1; i >= 0; i--) {
        d = d * 256.0 + (mag[i] & 0377);
    }
    return neg ? -d : d;
}

/*
 * wf_op: execute WebAssembly f32/f64 opcode `op`.
 *   0133..0140 (0x5B..0x60) f32 eq/ne/lt/gt/le/ge
 *   0141..0146 (0x61..0x66) f64 eq/ne/lt/gt/le/ge
 *   0213..0230 (0x8B..0x98) f32 unary/binary math
 *   0231..0246 (0x99..0xA6) f64 unary/binary math
 *   0250..0277 (0xA8..0xBF) float<->int, demote/promote, reinterpret
 */
int wf_op(f, op)
WR_frm *f;
int op;
{
    char *c_mcpy();
    WR_val a;    /* first operand */
    WR_val b;    /* second operand */
    WR_val r;    /* result value */
    float fa;    /* f32 operand a */
    float fb;    /* f32 operand b */
    float fr;    /* f32 result */
    double da;   /* f64 operand a */
    double db;   /* f64 operand b */
    double dr;   /* f64 result */
    int cond;    /* boolean comparison result */

    wn_zero(r.vl_b, 16);

    /* f32 comparisons 0133..0140 (0x5B..0x60) */
    if (op >= 0133 && op <= 0140) {
        if (wf_pop(f, &b) != WR_OK || wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&fa, a.vl_b, 4);
        c_mcpy(&fb, b.vl_b, 4);
        cond = 0;
        if (op == 0133) cond = (fa == fb);
        else if (op == 0134) cond = (fa != fb);
        else if (op == 0135) cond = (fa < fb);
        else if (op == 0136) cond = (fa > fb);
        else if (op == 0137) cond = (fa <= fb);
        else if (op == 0140) cond = (fa >= fb);
        r.vl_typ = WR_TI32;
        wn_s32i(r.vl_b, cond, 4);
        return wf_push(f, &r);
    }
    /* f64 comparisons 0141..0146 (0x61..0x66) */
    if (op >= 0141 && op <= 0146) {
        if (wf_pop(f, &b) != WR_OK || wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&da, a.vl_b, 8);
        c_mcpy(&db, b.vl_b, 8);
        cond = 0;
        if (op == 0141) cond = (da == db);
        else if (op == 0142) cond = (da != db);
        else if (op == 0143) cond = (da < db);
        else if (op == 0144) cond = (da > db);
        else if (op == 0145) cond = (da <= db);
        else if (op == 0146) cond = (da >= db);
        r.vl_typ = WR_TI32;
        wn_s32i(r.vl_b, cond, 4);
        return wf_push(f, &r);
    }
    /* f32 unary/binary 0213..0230 (0x8B..0x98) */
    if (op >= 0213 && op <= 0221) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&fa, a.vl_b, 4);
        da = fa;
        if (op == 0213) dr = (da < 0.0) ? -da : da;
        else if (op == 0214) dr = -da;
        else if (op == 0215) dr = wf_ceil(da);
        else if (op == 0216) dr = wf_flr(da);
        else if (op == 0217) dr = wf_trnc(da);
        else if (op == 0220) dr = wf_near(da);
        else dr = wf_sqrt(da);
        fr = dr;
        r.vl_typ = WR_TF32;
        c_mcpy(r.vl_b, &fr, 4);
        return wf_push(f, &r);
    }
    if (op >= 0222 && op <= 0230) {
        if (wf_pop(f, &b) != WR_OK || wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&fa, a.vl_b, 4);
        c_mcpy(&fb, b.vl_b, 4);
        if (op == 0222) fr = fa + fb;
        else if (op == 0223) fr = fa - fb;
        else if (op == 0224) fr = fa * fb;
        else if (op == 0225) fr = fa / fb;
        else if (op == 0226) fr = (fa != fa || fb != fb) ? (0.0 / 0.0) : (fa < fb ? fa : fb);
        else if (op == 0227) fr = (fa != fa || fb != fb) ? (0.0 / 0.0) : (fa > fb ? fa : fb);
        else {
            fr = (fa < 0.0) ? -fa : fa;
            if (fb < 0.0) fr = -fr;
        }
        r.vl_typ = WR_TF32;
        c_mcpy(r.vl_b, &fr, 4);
        return wf_push(f, &r);
    }
    /* f64 unary/binary 0231..0246 (0x99..0xA6) */
    if (op >= 0231 && op <= 0237) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&da, a.vl_b, 8);
        if (op == 0231) dr = (da < 0.0) ? -da : da;
        else if (op == 0232) dr = -da;
        else if (op == 0233) dr = wf_ceil(da);
        else if (op == 0234) dr = wf_flr(da);
        else if (op == 0235) dr = wf_trnc(da);
        else if (op == 0236) dr = wf_near(da);
        else dr = wf_sqrt(da);
        r.vl_typ = WR_TF64;
        c_mcpy(r.vl_b, &dr, 8);
        return wf_push(f, &r);
    }
    if (op >= 0240 && op <= 0246) {
        if (wf_pop(f, &b) != WR_OK || wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&da, a.vl_b, 8);
        c_mcpy(&db, b.vl_b, 8);
        if (op == 0240) dr = da + db;
        else if (op == 0241) dr = da - db;
        else if (op == 0242) dr = da * db;
        else if (op == 0243) dr = da / db;
        else if (op == 0244) dr = (da != da || db != db) ? (0.0 / 0.0) : (da < db ? da : db);
        else if (op == 0245) dr = (da != da || db != db) ? (0.0 / 0.0) : (da > db ? da : db);
        else {
            dr = (da < 0.0) ? -da : da;
            if (db < 0.0) dr = -dr;
        }
        r.vl_typ = WR_TF64;
        c_mcpy(r.vl_b, &dr, 8);
        return wf_push(f, &r);
    }
    /* truncations 0250..0253 (i32.trunc_*), 0256..0261 (i64.trunc_*) */
    if ((op >= 0250 && op <= 0253) || (op >= 0256 && op <= 0261)) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op >= 0250 && op <= 0253) {
            r.vl_typ = WR_TI32;
            wx_satf(a.vl_b, r.vl_b, (op == 0252 || op == 0253), 0, (op == 0251 || op == 0253));
        } else {
            r.vl_typ = WR_TI64;
            wx_satf(a.vl_b, r.vl_b, (op == 0260 || op == 0261), 1, (op == 0257 || op == 0261));
        }
        return wf_push(f, &r);
    }
    /* converts 0262..0265 (f32.convert_*), 0267..0272 (f64.convert_*) */
    if (op >= 0262 && op <= 0265) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        dr = wf_i2d(a.vl_b, (op >= 0264) ? 8 : 4, (op == 0263 || op == 0265));
        fr = dr;
        r.vl_typ = WR_TF32;
        c_mcpy(r.vl_b, &fr, 4);
        return wf_push(f, &r);
    }
    if (op >= 0267 && op <= 0272) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        dr = wf_i2d(a.vl_b, (op >= 0271) ? 8 : 4, (op == 0270 || op == 0272));
        r.vl_typ = WR_TF64;
        c_mcpy(r.vl_b, &dr, 8);
        return wf_push(f, &r);
    }
    /* f32.demote_f64 (0266), f64.promote_f32 (0273) */
    if (op == 0266) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&da, a.vl_b, 8);
        fr = da;
        r.vl_typ = WR_TF32;
        c_mcpy(r.vl_b, &fr, 4);
        return wf_push(f, &r);
    }
    if (op == 0273) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        c_mcpy(&fa, a.vl_b, 4);
        dr = fa;
        r.vl_typ = WR_TF64;
        c_mcpy(r.vl_b, &dr, 8);
        return wf_push(f, &r);
    }
    /* reinterpretations 0274..0277 (0xBC..0xBF) */
    if (op >= 0274 && op <= 0277) {
        if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 0274) { r.vl_typ = WR_TI32; c_mcpy(r.vl_b, a.vl_b, 4); }
        else if (op == 0275) { r.vl_typ = WR_TI64; c_mcpy(r.vl_b, a.vl_b, 8); }
        else if (op == 0276) { r.vl_typ = WR_TF32; c_mcpy(r.vl_b, a.vl_b, 4); }
        else { r.vl_typ = WR_TF64; c_mcpy(r.vl_b, a.vl_b, 8); }
        return wf_push(f, &r);
    }
    return WR_EINV;
}
