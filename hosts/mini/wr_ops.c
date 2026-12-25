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
 * wr_ops.c -- Pure pre-ANSI K&R C handlers for all WebAssembly i32, i64,
 * sign-extension, and integer wrap/extend opcodes (backed by wr_num.c and
 * shared growing operand-stack helpers `we_push` / `we_pop`).
 */

/* wo_i32: execute i32 unary, binary, comparison, or sign-extend opcode `op`. */
int wo_i32(f, op)
struct wr_frm *f;
int op;
{
    struct wr_val a;
    struct wr_val b;
    struct wr_val r;
    int cmp;
    int cond;
    int sh;
    int cnt;
    int err;

    wn_zero(r.vl_b, 16);
    r.vl_typ = WR_TI32;

    if (op == 0105) {
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_s32i(r.vl_b, wn_eqz(a.vl_b, 4), 4);
        return we_push(f, &r);
    }
    if (op >= 0106 && op <= 0117) {
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        cond = 0;
        if (op == 0106) cond = wn_eq(a.vl_b, b.vl_b, 4);
        else if (op == 0107) cond = wn_ne(a.vl_b, b.vl_b, 4);
        else if (op == 0110) { cmp = wn_cmps(a.vl_b, b.vl_b, 4); cond = (cmp < 0); }
        else if (op == 0111) { cmp = wn_cmpu(a.vl_b, b.vl_b, 4); cond = (cmp < 0); }
        else if (op == 0112) { cmp = wn_cmps(a.vl_b, b.vl_b, 4); cond = (cmp > 0); }
        else if (op == 0113) { cmp = wn_cmpu(a.vl_b, b.vl_b, 4); cond = (cmp > 0); }
        else if (op == 0114) { cmp = wn_cmps(a.vl_b, b.vl_b, 4); cond = (cmp <= 0); }
        else if (op == 0115) { cmp = wn_cmpu(a.vl_b, b.vl_b, 4); cond = (cmp <= 0); }
        else if (op == 0116) { cmp = wn_cmps(a.vl_b, b.vl_b, 4); cond = (cmp >= 0); }
        else if (op == 0117) { cmp = wn_cmpu(a.vl_b, b.vl_b, 4); cond = (cmp >= 0); }
        wn_s32i(r.vl_b, cond, 4);
        return we_push(f, &r);
    }
    if (op == 0147 || op == 0150 || op == 0151) {
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 0147) cnt = wn_clz(a.vl_b, 4);
        else if (op == 0150) cnt = wn_ctz(a.vl_b, 4);
        else cnt = wn_popc(a.vl_b, 4);
        wn_s32i(r.vl_b, cnt, 4);
        return we_push(f, &r);
    }
    if (op == 0300 || op == 0301) {
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_exts(r.vl_b, a.vl_b, (op == 0300) ? 1 : 2, 4);
        return we_push(f, &r);
    }
    if (op >= 0152 && op <= 0170) {
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        sh = b.vl_b[0] & 037;
        if (op == 0152) wn_add(r.vl_b, a.vl_b, b.vl_b, 4);
        else if (op == 0153) wn_sub(r.vl_b, a.vl_b, b.vl_b, 4);
        else if (op == 0154) wn_mul(r.vl_b, a.vl_b, b.vl_b, 4);
        else if (op == 0155) { if (wn_divs(r.vl_b, a.vl_b, b.vl_b, 4) != 0) return WR_ETRAP; }
        else if (op == 0156) { if (wn_drem(r.vl_b, C_NULL, a.vl_b, b.vl_b, 4) != 0) return WR_ETRAP; }
        else if (op == 0157) { if (wn_rems(r.vl_b, a.vl_b, b.vl_b, 4) != 0) return WR_ETRAP; }
        else if (op == 0160) { if (wn_drem(C_NULL, r.vl_b, a.vl_b, b.vl_b, 4) != 0) return WR_ETRAP; }
        else if (op == 0161) wn_and(r.vl_b, a.vl_b, b.vl_b, 4);
        else if (op == 0162) wn_or(r.vl_b, a.vl_b, b.vl_b, 4);
        else if (op == 0163) wn_xor(r.vl_b, a.vl_b, b.vl_b, 4);
        else if (op == 0164) wn_shl(r.vl_b, a.vl_b, sh, 4);
        else if (op == 0165) wn_shrs(r.vl_b, a.vl_b, sh, 4);
        else if (op == 0166) wn_shru(r.vl_b, a.vl_b, sh, 4);
        else if (op == 0167) wn_rotl(r.vl_b, a.vl_b, sh, 4);
        else if (op == 0170) wn_rotr(r.vl_b, a.vl_b, sh, 4);
        err = we_push(f, &r);
        return err;
    }
    return WR_EINV;
}

/* wo_i64: execute i64 unary, binary, comparison, or sign-extend opcode `op`. */
int wo_i64(f, op)
struct wr_frm *f;
int op;
{
    struct wr_val a;
    struct wr_val b;
    struct wr_val r;
    int cmp;
    int cond;
    int sh;
    int cnt;
    int sw;

    wn_zero(r.vl_b, 16);

    if (op == 0120) {
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        r.vl_typ = WR_TI32;
        wn_s32i(r.vl_b, wn_eqz(a.vl_b, 8), 4);
        return we_push(f, &r);
    }
    if (op >= 0121 && op <= 0132) {
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        r.vl_typ = WR_TI32;
        cond = 0;
        if (op == 0121) cond = wn_eq(a.vl_b, b.vl_b, 8);
        else if (op == 0122) cond = wn_ne(a.vl_b, b.vl_b, 8);
        else if (op == 0123) { cmp = wn_cmps(a.vl_b, b.vl_b, 8); cond = (cmp < 0); }
        else if (op == 0124) { cmp = wn_cmpu(a.vl_b, b.vl_b, 8); cond = (cmp < 0); }
        else if (op == 0125) { cmp = wn_cmps(a.vl_b, b.vl_b, 8); cond = (cmp > 0); }
        else if (op == 0126) { cmp = wn_cmpu(a.vl_b, b.vl_b, 8); cond = (cmp > 0); }
        else if (op == 0127) { cmp = wn_cmps(a.vl_b, b.vl_b, 8); cond = (cmp <= 0); }
        else if (op == 0130) { cmp = wn_cmpu(a.vl_b, b.vl_b, 8); cond = (cmp <= 0); }
        else if (op == 0131) { cmp = wn_cmps(a.vl_b, b.vl_b, 8); cond = (cmp >= 0); }
        else if (op == 0132) { cmp = wn_cmpu(a.vl_b, b.vl_b, 8); cond = (cmp >= 0); }
        wn_s32i(r.vl_b, cond, 4);
        return we_push(f, &r);
    }
    r.vl_typ = WR_TI64;
    if (op == 0171 || op == 0172 || op == 0173) {
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 0171) cnt = wn_clz(a.vl_b, 8);
        else if (op == 0172) cnt = wn_ctz(a.vl_b, 8);
        else cnt = wn_popc(a.vl_b, 8);
        wn_s32i(r.vl_b, cnt, 8);
        return we_push(f, &r);
    }
    if (op == 0302 || op == 0303 || op == 0304) {
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        sw = (op == 0302) ? 1 : ((op == 0303) ? 2 : 4);
        wn_exts(r.vl_b, a.vl_b, sw, 8);
        return we_push(f, &r);
    }
    if (op >= 0174 && op <= 0212) {
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        sh = b.vl_b[0] & 077;
        if (op == 0174) wn_add(r.vl_b, a.vl_b, b.vl_b, 8);
        else if (op == 0175) wn_sub(r.vl_b, a.vl_b, b.vl_b, 8);
        else if (op == 0176) wn_mul(r.vl_b, a.vl_b, b.vl_b, 8);
        else if (op == 0177) { if (wn_divs(r.vl_b, a.vl_b, b.vl_b, 8) != 0) return WR_ETRAP; }
        else if (op == 0200) { if (wn_drem(r.vl_b, C_NULL, a.vl_b, b.vl_b, 8) != 0) return WR_ETRAP; }
        else if (op == 0201) { if (wn_rems(r.vl_b, a.vl_b, b.vl_b, 8) != 0) return WR_ETRAP; }
        else if (op == 0202) { if (wn_drem(C_NULL, r.vl_b, a.vl_b, b.vl_b, 8) != 0) return WR_ETRAP; }
        else if (op == 0203) wn_and(r.vl_b, a.vl_b, b.vl_b, 8);
        else if (op == 0204) wn_or(r.vl_b, a.vl_b, b.vl_b, 8);
        else if (op == 0205) wn_xor(r.vl_b, a.vl_b, b.vl_b, 8);
        else if (op == 0206) wn_shl(r.vl_b, a.vl_b, sh, 8);
        else if (op == 0207) wn_shrs(r.vl_b, a.vl_b, sh, 8);
        else if (op == 0210) wn_shru(r.vl_b, a.vl_b, sh, 8);
        else if (op == 0211) wn_rotl(r.vl_b, a.vl_b, sh, 8);
        else if (op == 0212) wn_rotr(r.vl_b, a.vl_b, sh, 8);
        return we_push(f, &r);
    }
    return WR_EINV;
}

/* wo_conv: i32.wrap_i64 (0247), i64.extend_i32_s (0254), i64.extend_i32_u (0255). */
int wo_conv(f, op)
struct wr_frm *f;
int op;
{
    struct wr_val a;
    struct wr_val r;
    if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
    wn_zero(r.vl_b, 16);
    if (op == 0247) {
        r.vl_typ = WR_TI32;
        wn_copy(r.vl_b, a.vl_b, 4);
        return we_push(f, &r);
    }
    if (op == 0254) {
        r.vl_typ = WR_TI64;
        wn_exts(r.vl_b, a.vl_b, 4, 8);
        return we_push(f, &r);
    }
    if (op == 0255) {
        r.vl_typ = WR_TI64;
        wn_extu(r.vl_b, a.vl_b, 4, 8);
        return we_push(f, &r);
    }
    return WR_EINV;
}

/* we_push: push `WR_val *v` onto frame `f`'s operand stack (growing lazily). */
int we_push(f, v)
struct wr_frm *f;
struct wr_val *v;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    struct wr_val *nbuf;
    if (f->fr_sp >= f->fr_cstk) {
        if (f->fr_cstk >= 4096) return WR_EOOM;
        ncap = f->fr_cstk ? (f->fr_cstk * 2) : 16;
        if (ncap > 4096) ncap = 4096;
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

/* we_pop: pop top `WR_val` from frame `f`'s operand stack into `*out`. */
int we_pop(f, out)
struct wr_frm *f;
struct wr_val *out;
{
    char *c_mcpy();
    if (f->fr_sp <= 0) return WR_ETRAP;
    f->fr_sp--;
    c_mcpy(out, &f->fr_stk[f->fr_sp], sizeof *out);
    return WR_OK;
}

/* we_bgro: grow `f->fr_blk` so block index `bd` is valid. */
int we_bgro(f, bd)
struct wr_frm *f;
int bd;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    struct wr_blk *nbuf;
    if (bd < f->fr_cblk) return WR_OK;
    if (bd >= 256) return WR_EOOM;
    ncap = f->fr_cblk ? (f->fr_cblk * 2) : 8;
    while (ncap <= bd) ncap = ncap * 2;
    nbuf = c_calloc(ncap, sizeof *nbuf);
    if (!nbuf) return WR_EOOM;
    if (f->fr_cblk > 0) {
        c_mcpy(nbuf, f->fr_blk, f->fr_cblk * (sizeof *nbuf));
        c_free(f->fr_blk);
    }
    f->fr_blk = nbuf;
    f->fr_cblk = ncap;
    return WR_OK;
}
