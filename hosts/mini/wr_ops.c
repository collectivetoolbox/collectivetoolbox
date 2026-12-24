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
 * wr_ops.c -- Pure pre-ANSI K&R C handlers for all WebAssembly i32, i64,
 * sign-extension, and integer wrap/extend opcodes (backed by wr_num.c so
 * 32-bit and 64-bit semantics stay exact even on 16-bit PDP-11 UNIX V4/V5).
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wo_i32  - i32 comparisons (0105..0117), arith/bits (0147..0170), ext (0300..0301)
 *   wo_i64  - i64 comparisons (0120..0132), arith/bits (0171..0212), ext (0302..0304)
 *   wo_conv - i32.wrap_i64 (0247), i64.extend_i32_s (0254), i64.extend_i32_u (0255)
 */

/* wo_push: push WR_val `*v` onto frame `f`'s operand stack. */
int wo_push(f, v)
WR_frm *f;
WR_val *v;
{
    char *c_mcpy();
    if (f->fr_sp >= f->fr_cstk) return WR_ETRAP;
    c_mcpy(&f->fr_stk[f->fr_sp], v, sizeof *v);
    f->fr_sp++;
    return WR_OK;
}

/* wo_pop: pop top WR_val from frame `f`'s operand stack into `*out`. */
int wo_pop(f, out)
WR_frm *f;
WR_val *out;
{
    char *c_mcpy();
    if (f->fr_sp <= 0) return WR_ETRAP;
    f->fr_sp--;
    c_mcpy(out, &f->fr_stk[f->fr_sp], sizeof *out);
    return WR_OK;
}

/*
 * wo_i32: execute an i32 unary, binary, comparison, or sign-extend opcode `op`.
 * Covers:
 *   0105 (0x45) eqz
 *   0106..0117 (0x46..0x4F) eq, ne, lt_s, lt_u, gt_s, gt_u, le_s, le_u, ge_s, ge_u
 *   0147..0151 (0x67..0x69) clz, ctz, popcnt
 *   0152..0170 (0x6A..0x78) add, sub, mul, div_s, div_u, rem_s, rem_u,
 *                           and, or, xor, shl, shr_s, shr_u, rotl, rotr
 *   0300..0301 (0xC0..0xC1) extend8_s, extend16_s
 */
int wo_i32(f, op)
WR_frm *f;
int op;
{
    WR_val a;   /* first/left operand */
    WR_val b;   /* second/right operand */
    WR_val r;   /* result value */
    int cmp;    /* comparison result (-1, 0, +1) */
    int cond;   /* boolean comparison result (0 or 1) */
    int sh;     /* shift/rotate count */
    int cnt;    /* clz/ctz/popcnt result */

    wn_zero(r.vl_b, 16);
    r.vl_typ = WR_TI32;

    if (op == 0105) { /* i32.eqz */
        if (wo_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_s32i(r.vl_b, wn_eqz(a.vl_b, 4), 4);
        return wo_push(f, &r);
    }
    if (op >= 0106 && op <= 0117) { /* i32 comparisons */
        if (wo_pop(f, &b) != WR_OK || wo_pop(f, &a) != WR_OK) return WR_ETRAP;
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
        return wo_push(f, &r);
    }
    if (op == 0147 || op == 0150 || op == 0151) { /* clz, ctz, popcnt */
        if (wo_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 0147) cnt = wn_clz(a.vl_b, 4);
        else if (op == 0150) cnt = wn_ctz(a.vl_b, 4);
        else cnt = wn_popc(a.vl_b, 4);
        wn_s32i(r.vl_b, cnt, 4);
        return wo_push(f, &r);
    }
    if (op == 0300 || op == 0301) { /* i32.extend8_s, i32.extend16_s */
        if (wo_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_exts(r.vl_b, a.vl_b, (op == 0300) ? 1 : 2, 4);
        return wo_push(f, &r);
    }
    if (op >= 0152 && op <= 0170) { /* binary i32 arithmetic & bitwise */
        if (wo_pop(f, &b) != WR_OK || wo_pop(f, &a) != WR_OK) return WR_ETRAP;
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
        return wo_push(f, &r);
    }
    return WR_EINV;
}

/*
 * wo_i64: execute an i64 unary, binary, comparison, or sign-extend opcode `op`.
 * Covers:
 *   0120 (0x50) eqz
 *   0121..0132 (0x51..0x5A) eq, ne, lt_s, lt_u, gt_s, gt_u, le_s, le_u, ge_s, ge_u
 *   0171..0173 (0x79..0x7B) clz, ctz, popcnt
 *   0174..0212 (0x7C..0x8A) add, sub, mul, div_s, div_u, rem_s, rem_u,
 *                           and, or, xor, shl, shr_s, shr_u, rotl, rotr
 *   0302..0304 (0xC2..0xC4) extend8_s, extend16_s, extend32_s
 */
int wo_i64(f, op)
WR_frm *f;
int op;
{
    WR_val a;   /* first/left operand */
    WR_val b;   /* second/right operand */
    WR_val r;   /* result value */
    int cmp;    /* comparison result (-1, 0, +1) */
    int cond;   /* boolean result (0 or 1) */
    int sh;     /* shift/rotate count (0..63) */
    int cnt;    /* clz/ctz/popcnt result */
    int sw;     /* source width for extend*_s */

    wn_zero(r.vl_b, 16);

    if (op == 0120) { /* i64.eqz -> i32 */
        if (wo_pop(f, &a) != WR_OK) return WR_ETRAP;
        r.vl_typ = WR_TI32;
        wn_s32i(r.vl_b, wn_eqz(a.vl_b, 8), 4);
        return wo_push(f, &r);
    }
    if (op >= 0121 && op <= 0132) { /* i64 comparisons -> i32 */
        if (wo_pop(f, &b) != WR_OK || wo_pop(f, &a) != WR_OK) return WR_ETRAP;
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
        return wo_push(f, &r);
    }
    r.vl_typ = WR_TI64;
    if (op == 0171 || op == 0172 || op == 0173) { /* clz, ctz, popcnt */
        if (wo_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 0171) cnt = wn_clz(a.vl_b, 8);
        else if (op == 0172) cnt = wn_ctz(a.vl_b, 8);
        else cnt = wn_popc(a.vl_b, 8);
        wn_s32i(r.vl_b, cnt, 8);
        return wo_push(f, &r);
    }
    if (op == 0302 || op == 0303 || op == 0304) { /* extend8/16/32_s */
        if (wo_pop(f, &a) != WR_OK) return WR_ETRAP;
        sw = (op == 0302) ? 1 : ((op == 0303) ? 2 : 4);
        wn_exts(r.vl_b, a.vl_b, sw, 8);
        return wo_push(f, &r);
    }
    if (op >= 0174 && op <= 0212) { /* binary i64 arithmetic & bitwise */
        if (wo_pop(f, &b) != WR_OK || wo_pop(f, &a) != WR_OK) return WR_ETRAP;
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
        return wo_push(f, &r);
    }
    return WR_EINV;
}

/*
 * wo_conv: integer wrap/extend conversions:
 *   0247 (0xA7) i32.wrap_i64
 *   0254 (0xAC) i64.extend_i32_s
 *   0255 (0xAD) i64.extend_i32_u
 */
int wo_conv(f, op)
WR_frm *f;
int op;
{
    WR_val a; /* source integer value */
    WR_val r; /* converted integer value */
    if (wo_pop(f, &a) != WR_OK) return WR_ETRAP;
    wn_zero(r.vl_b, 16);
    if (op == 0247) {
        r.vl_typ = WR_TI32;
        wn_copy(r.vl_b, a.vl_b, 4);
        return wo_push(f, &r);
    }
    if (op == 0254) {
        r.vl_typ = WR_TI64;
        wn_exts(r.vl_b, a.vl_b, 4, 8);
        return wo_push(f, &r);
    }
    if (op == 0255) {
        r.vl_typ = WR_TI64;
        wn_extu(r.vl_b, a.vl_b, 4, 8);
        return wo_push(f, &r);
    }
    return WR_EINV;
}
