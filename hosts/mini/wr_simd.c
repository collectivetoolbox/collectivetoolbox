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
 * wr_simd.c -- Float-free deterministic WebAssembly `v128` SIMD (`0xFD`)
 * primary dispatcher: loads/stores (`000..013`, `0124..0135` via `we_ea` +
 * `vmem_t`), `const`, `shuffle`, `swizzle`, integer `splat`, `extract_lane` /
 * `replace_lane`, lane comparisons (`i8x16`, `i16x8`, `i32x4`, `i64x2`),
 * bitwise ops, and lane `abs` / `neg` / `add` / `sub` / `mul`.
 */

/* ws_sat: clamp signed 4-byte integer `b` into signed/unsigned 1- or 2-byte `out`. */
int ws_sat(out, b, dw, is_u)
char *out;
char *b;
int dw;
int is_u;
{
    char lo[4];
    char hi[4];
    wn_zero(lo, 4);
    wn_zero(hi, 4);
    if (dw == 1 && !is_u) {
        wn_s32i(lo, -128, 4);
        wn_s32i(hi, 127, 4);
    } else if (dw == 1 && is_u) {
        wn_s32i(lo, 0, 4);
        wn_s32i(hi, 255, 4);
    } else if (dw == 2 && !is_u) {
        wn_s32i(lo, -32767 - 1, 4);
        wn_s32i(hi, 32767, 4);
    } else {
        wn_s32i(lo, 0, 4);
        hi[0] = 0377;
        hi[1] = 0377;
    }
    if (wn_cmps(b, lo, 4) < 0) return wn_copy(out, lo, dw);
    if (wn_cmps(b, hi, 4) > 0) return wn_copy(out, hi, dw);
    return wn_copy(out, b, dw);
}

/* ws_mem: handle `0xFD` memory loads/stores (`000..013`, `0124..0135`). */
int ws_mem(mem, r, f, sub)
vmem_t *mem;
struct wr_rdr *r;
struct wr_frm *f;
int sub;
{
    char *c_mcpy();
    char off4[4];
    char ea4[4];
    char buf[16];
    int al;
    int lane;
    int nb;
    int i;
    int sw;
    int dw;
    struct wr_val a;
    struct wr_val v;

    if (wp_rmem(r, &al, off4) != 0) return WR_ETRAP;

    /* 0124..0133 (`84..91`): `v128.load{8,16,32,64}_lane` & `store{8,16,32,64}_lane` */
    if (sub >= 0124 && sub <= 0133) {
        if (wp_rdu8(r, &lane) != 0) return WR_ETRAP;
        if (we_pop(f, &v) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (sub == 0124 || sub == 0130) nb = 1;
        else if (sub == 0125 || sub == 0131) nb = 2;
        else if (sub == 0126 || sub == 0132) nb = 4;
        else nb = 8;
        if (lane < 0 || lane * nb + nb > 16) return WR_EINV;
        if (we_ea(mem, a.vl_b, off4, nb, ea4) != 0) return WR_ETRAP;
        if (sub <= 0127) {
            if (vm_rd(mem, ea4, v.vl_b + lane * nb, nb) != 0) {
                return WR_ETRAP;
            }
            v.vl_typ = WR_TV128;
            return we_push(f, &v);
        }
        if (vm_wr(mem, ea4, v.vl_b + lane * nb, nb) != 0) {
            return WR_ETRAP;
        }
        return WR_OK;
    }

    if (sub == 013) { /* v128.store */
        if (we_pop(f, &v) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (we_ea(mem, a.vl_b, off4, 16, ea4) != 0) return WR_ETRAP;
        if (vm_wr(mem, ea4, v.vl_b, 16) != 0) return WR_ETRAP;
        return WR_OK;
    }

    if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
    wn_zero(v.vl_b, 16);
    v.vl_typ = WR_TV128;

    if (sub == 0) { /* v128.load */
        if (we_ea(mem, a.vl_b, off4, 16, ea4) != 0 ||
            vm_rd(mem, ea4, v.vl_b, 16) != 0) return WR_ETRAP;
    } else if (sub >= 1 && sub <= 6) { /* load{8x8,16x4,32x2}_{s,u} */
        if (we_ea(mem, a.vl_b, off4, 8, ea4) != 0 ||
            vm_rd(mem, ea4, buf, 8) != 0) return WR_ETRAP;
        sw = (sub <= 2) ? 1 : ((sub <= 4) ? 2 : 4);
        dw = sw * 2;
        for (i = 0; i < 8 / sw; i++) {
            if (sub & 1) wn_exts(v.vl_b + i * dw, buf + i * sw, sw, dw);
            else wn_extu(v.vl_b + i * dw, buf + i * sw, sw, dw);
        }
    } else if (sub >= 7 && sub <= 012) { /* load{8,16,32,64}_splat */
        sw = (sub == 7) ? 1 : ((sub == 8) ? 2 : ((sub == 9) ? 4 : 8));
        if (we_ea(mem, a.vl_b, off4, sw, ea4) != 0 ||
            vm_rd(mem, ea4, buf, sw) != 0) return WR_ETRAP;
        for (i = 0; i < 16; i = i + sw) c_mcpy(v.vl_b + i, buf, sw);
    } else if (sub == 0134 || sub == 0135) { /* load{32,64}_zero */
        nb = (sub == 0134) ? 4 : 8;
        if (we_ea(mem, a.vl_b, off4, nb, ea4) != 0 ||
            vm_rd(mem, ea4, v.vl_b, nb) != 0) return WR_ETRAP;
    } else {
        return WR_EINV;
    }
    return we_push(f, &v);
}

/*
 * ws_cmp: lane-wise integer comparisons:
 *   `i8x16`  : `043..054` (`35..44`, 10 ops)
 *   `i16x8`  : `055..066` (`45..54`, 10 ops)
 *   `i32x4`  : `067..0100` (`55..64`, 10 ops)
 *   `i64x2`  : `0326..0333` (`214..219`, 6 signed ops: eq, ne, lt_s, gt_s, le_s, ge_s)
 */
int ws_cmp(f, sub)
struct wr_frm *f;
int sub;
{
    struct wr_val a;
    struct wr_val b;
    struct wr_val r;
    int lw;
    int op;
    int i;
    int j;
    int c;
    int ok;

    if (sub >= 043 && sub <= 054) { lw = 1; op = sub - 043; }
    else if (sub >= 055 && sub <= 066) { lw = 2; op = sub - 055; }
    else if (sub >= 067 && sub <= 0100) { lw = 4; op = sub - 067; }
    else if (sub >= 0326 && sub <= 0333) {
        lw = 8;
        if (sub == 0326) op = 0;
        else if (sub == 0327) op = 1;
        else if (sub == 0330) op = 2;
        else if (sub == 0331) op = 4;
        else if (sub == 0332) op = 6;
        else op = 8;
    } else {
        return WR_EINV;
    }

    if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
    wn_zero(r.vl_b, 16);
    r.vl_typ = WR_TV128;

    for (i = 0; i < 16; i = i + lw) {
        ok = 0;
        if (op == 0) ok = wn_eq(a.vl_b + i, b.vl_b + i, lw);
        else if (op == 1) ok = wn_ne(a.vl_b + i, b.vl_b + i, lw);
        else if (op == 2) { c = wn_cmps(a.vl_b + i, b.vl_b + i, lw); ok = (c < 0); }
        else if (op == 3) { c = wn_cmpu(a.vl_b + i, b.vl_b + i, lw); ok = (c < 0); }
        else if (op == 4) { c = wn_cmps(a.vl_b + i, b.vl_b + i, lw); ok = (c > 0); }
        else if (op == 5) { c = wn_cmpu(a.vl_b + i, b.vl_b + i, lw); ok = (c > 0); }
        else if (op == 6) { c = wn_cmps(a.vl_b + i, b.vl_b + i, lw); ok = (c <= 0); }
        else if (op == 7) { c = wn_cmpu(a.vl_b + i, b.vl_b + i, lw); ok = (c <= 0); }
        else if (op == 8) { c = wn_cmps(a.vl_b + i, b.vl_b + i, lw); ok = (c >= 0); }
        else if (op == 9) { c = wn_cmpu(a.vl_b + i, b.vl_b + i, lw); ok = (c >= 0); }
        if (ok) {
            for (j = 0; j < lw; j++) r.vl_b[i + j] = 0377;
        }
    }
    return we_push(f, &r);
}

/* ws_simd: top-level dispatcher for deterministic `0xFD` SIMD instructions. */
int ws_simd(mem, r, f)
vmem_t *mem;
struct wr_rdr *r;
struct wr_frm *f;
{
    char *c_mcpy();
    int sub;
    int lane;
    int i;
    int lw;
    int sw;
    int s;
    int any;
    struct wr_val a;
    struct wr_val b;
    struct wr_val c;
    struct wr_val v;

    if (wp_rulb(r, &sub) != 0) return WR_ETRAP;
    if (sub <= 013 || (sub >= 0124 && sub <= 0135)) {
        return ws_mem(mem, r, f, sub);
    }
    wn_zero(v.vl_b, 16);
    if (sub == 014) { /* v128.const */
        v.vl_typ = WR_TV128;
        if (wp_rv12(r, v.vl_b) != 0) return WR_ETRAP;
        return we_push(f, &v);
    }
    if (sub == 015) { /* i8x16.shuffle */
        if (wp_rv12(r, c.vl_b) != 0) return WR_ETRAP;
        for (i = 0; i < 16; i++) {
            if ((c.vl_b[i] & 0377) >= 32) return WR_EINV;
        }
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            s = c.vl_b[i] & 037;
            v.vl_b[i] = (s < 16) ? a.vl_b[s] : b.vl_b[s - 16];
        }
        return we_push(f, &v);
    }
    if (sub == 016) { /* i8x16.swizzle */
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            s = b.vl_b[i] & 0377;
            v.vl_b[i] = (s < 16) ? a.vl_b[s] : 0;
        }
        return we_push(f, &v);
    }
    if (sub >= 017 && sub <= 022) { /* i8x16..i64x2.splat (023/024 float rejected!) */
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        sw = 1 << (sub - 017);
        for (i = 0; i < 16; i = i + sw) c_mcpy(v.vl_b + i, a.vl_b, sw);
        return we_push(f, &v);
    }
    if (sub >= 025 && sub <= 036) { /* integer extract_lane / replace_lane */
        if (wp_rdu8(r, &lane) != 0) return WR_ETRAP;
        if (sub <= 027) {
            if (lane >= 16) return WR_EINV;
            if (sub == 027) {
                if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
                c_mcpy(v.vl_b, a.vl_b, 16);
                v.vl_b[lane] = b.vl_b[0];
                v.vl_typ = WR_TV128;
            } else {
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                v.vl_typ = WR_TI32;
                if (sub == 025) wn_exts(v.vl_b, a.vl_b + lane, 1, 4);
                else wn_extu(v.vl_b, a.vl_b + lane, 1, 4);
            }
            return we_push(f, &v);
        }
        if (sub <= 032) {
            if (lane >= 8) return WR_EINV;
            if (sub == 032) {
                if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
                c_mcpy(v.vl_b, a.vl_b, 16);
                c_mcpy(v.vl_b + lane * 2, b.vl_b, 2);
                v.vl_typ = WR_TV128;
            } else {
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                v.vl_typ = WR_TI32;
                if (sub == 030) wn_exts(v.vl_b, a.vl_b + lane * 2, 2, 4);
                else wn_extu(v.vl_b, a.vl_b + lane * 2, 2, 4);
            }
            return we_push(f, &v);
        }
        if (sub <= 034) {
            if (lane >= 4) return WR_EINV;
            if (sub == 034) {
                if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
                c_mcpy(v.vl_b, a.vl_b, 16);
                c_mcpy(v.vl_b + lane * 4, b.vl_b, 4);
                v.vl_typ = WR_TV128;
            } else {
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                v.vl_typ = WR_TI32;
                c_mcpy(v.vl_b, a.vl_b + lane * 4, 4);
            }
            return we_push(f, &v);
        }
        if (lane >= 2) return WR_EINV;
        if (sub == 036) {
            if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
            c_mcpy(v.vl_b, a.vl_b, 16);
            c_mcpy(v.vl_b + lane * 8, b.vl_b, 8);
            v.vl_typ = WR_TV128;
            return we_push(f, &v);
        }
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TI64;
        c_mcpy(v.vl_b, a.vl_b + lane * 8, 8);
        return we_push(f, &v);
    }
    if ((sub >= 043 && sub <= 0100) || (sub >= 0326 && sub <= 0333)) {
        return ws_cmp(f, sub);
    }
    if (sub == 0115) { /* v128.not */
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) v.vl_b[i] = (~a.vl_b[i]) & 0377;
        return we_push(f, &v);
    }
    if (sub >= 0116 && sub <= 0121) { /* v128.and / andnot / or / xor */
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            if (sub == 0116) v.vl_b[i] = (a.vl_b[i] & b.vl_b[i]) & 0377;
            else if (sub == 0117) v.vl_b[i] = (a.vl_b[i] & (~b.vl_b[i])) & 0377;
            else if (sub == 0120) v.vl_b[i] = (a.vl_b[i] | b.vl_b[i]) & 0377;
            else v.vl_b[i] = (a.vl_b[i] ^ b.vl_b[i]) & 0377;
        }
        return we_push(f, &v);
    }
    if (sub == 0122) { /* v128.bitselect */
        if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
            we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            v.vl_b[i] = ((a.vl_b[i] & c.vl_b[i]) |
                         (b.vl_b[i] & (~c.vl_b[i]))) & 0377;
        }
        return we_push(f, &v);
    }
    if (sub == 0123) { /* v128.any_true */
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        any = 0;
        for (i = 0; i < 16; i++) {
            if ((a.vl_b[i] & 0377) != 0) any = 1;
        }
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, any, 4);
        return we_push(f, &v);
    }

    lw = 0;
    if (sub == 0156 || sub == 0161 || sub == 0140 || sub == 0141) lw = 1;
    else if (sub == 0216 || sub == 0221 || sub == 0225 ||
             sub == 0200 || sub == 0201) lw = 2;
    else if (sub == 0256 || sub == 0261 || sub == 0265 ||
             sub == 0240 || sub == 0241) lw = 4;
    else if (sub == 0316 || sub == 0321 || sub == 0325 ||
             sub == 0300 || sub == 0301) lw = 8;
    if (lw > 0) {
        if (sub == 0140 || sub == 0141 || sub == 0200 || sub == 0201 ||
            sub == 0240 || sub == 0241 || sub == 0300 || sub == 0301) {
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            v.vl_typ = WR_TV128;
            for (i = 0; i < 16; i = i + lw) {
                if ((sub & 1) || wn_isneg(a.vl_b + i, lw)) {
                    wn_neg(v.vl_b + i, a.vl_b + i, lw);
                } else {
                    wn_copy(v.vl_b + i, a.vl_b + i, lw);
                }
            }
            return we_push(f, &v);
        }
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i = i + lw) {
            if (sub == 0156 || sub == 0216 || sub == 0256 || sub == 0316) {
                wn_add(v.vl_b + i, a.vl_b + i, b.vl_b + i, lw);
            } else if (sub == 0161 || sub == 0221 || sub == 0261 || sub == 0321) {
                wn_sub(v.vl_b + i, a.vl_b + i, b.vl_b + i, lw);
            } else {
                wn_mul(v.vl_b + i, a.vl_b + i, b.vl_b + i, lw);
            }
        }
        return we_push(f, &v);
    }
    return ws_ext(f, sub);
}
