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
 * wr_simd.c -- Pure pre-ANSI K&R C WebAssembly v128 SIMD (0xFD) interpreter.
 * Uses byte-lane helpers backed by wr_num.c (wn_*) so all 16/8/4/2-byte lane
 * operations behave identically on 16-bit PDP-11 UNIX V4/V5 and 64-bit GCC.
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   ws_simd - top-level 0xFD instruction dispatcher
 *   ws_mem  - v128 loads, splat loads, extend loads, zero loads, stores, lanes
 *   ws_cmp  - lane-wise integer comparisons (i8x16, i16x8, i32x4, i64x2)
 *   ws_bit  - bitwise ops (not, and, andnot, or, xor, bitselect, any_true)
 */

/* ws_push: push WR_val `*v` onto frame `f`'s operand stack. */
int ws_push(f, v)
WR_frm *f;
WR_val *v;
{
    char *c_mcpy();
    if (f->fr_sp >= f->fr_cstk) return WR_ETRAP;
    c_mcpy(&f->fr_stk[f->fr_sp], v, sizeof *v);
    f->fr_sp++;
    return WR_OK;
}

/* ws_pop: pop top WR_val from frame `f`'s operand stack into `*out`. */
int ws_pop(f, out)
WR_frm *f;
WR_val *out;
{
    char *c_mcpy();
    if (f->fr_sp <= 0) return WR_ETRAP;
    f->fr_sp--;
    c_mcpy(out, &f->fr_stk[f->fr_sp], sizeof *out);
    return WR_OK;
}

/* ws_sat: clamp signed integer value in `b` (width 4) to signed/unsigned 8/16-bit. */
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
        wn_s32i(lo, -32768, 4);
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

/* ws_mem: handle 0xFD memory loads/stores (000..013, 0132..0143). */
int ws_mem(inst, r, f, sub)
WR_wins *inst;
WR_rdr *r;
WR_frm *f;
int sub;
{
    char *c_mcpy();
    int al;      /* memarg alignment */
    int off;     /* memarg offset */
    int addr;    /* effective linear-memory address */
    int lane;    /* lane immediate for load/store_lane */
    int nb;      /* access byte width */
    int i;       /* lane loop index */
    int sw;      /* source lane width for extend/splat loads */
    int dw;      /* dest lane width for extend loads */
    WR_val a;    /* popped address operand */
    WR_val v;    /* vector operand/result */

    if (wp_rulb(r, &al) != 0 || wp_rulb(r, &off) != 0) return WR_ETRAP;
    lane = 0;
    if (sub >= 0132 && sub <= 0141) {
        if (wp_rdu8(r, &lane) != 0) return WR_ETRAP;
        if (ws_pop(f, &v) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        addr = wn_g16(a.vl_b) + off;
        if (sub == 0132 || sub == 0136) nb = 1;
        else if (sub == 0133 || sub == 0137) nb = 2;
        else if (sub == 0134 || sub == 0140) nb = 4;
        else nb = 8;
        if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
        if (lane * nb + nb > 16) return WR_ETRAP;
        if (sub <= 0135) {
            c_mcpy(v.vl_b + lane * nb, inst->wi_mem + addr, nb);
            v.vl_typ = WR_TV128;
            return ws_push(f, &v);
        }
        c_mcpy(inst->wi_mem + addr, v.vl_b + lane * nb, nb);
        return WR_OK;
    }
    if (sub == 013) { /* v128.store */
        if (ws_pop(f, &v) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        addr = wn_g16(a.vl_b) + off;
        if (addr < 0 || addr + 16 > inst->wi_msz) return WR_ETRAP;
        c_mcpy(inst->wi_mem + addr, v.vl_b, 16);
        return WR_OK;
    }
    if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
    addr = wn_g16(a.vl_b) + off;
    wn_zero(v.vl_b, 16);
    v.vl_typ = WR_TV128;
    if (sub == 0) { /* v128.load */
        if (addr < 0 || addr + 16 > inst->wi_msz) return WR_ETRAP;
        c_mcpy(v.vl_b, inst->wi_mem + addr, 16);
    } else if (sub >= 1 && sub <= 6) { /* load{8x8,16x4,32x2}_{s,u} */
        if (addr < 0 || addr + 8 > inst->wi_msz) return WR_ETRAP;
        sw = (sub <= 2) ? 1 : ((sub <= 4) ? 2 : 4);
        dw = sw * 2;
        for (i = 0; i < 8 / sw; i++) {
            if (sub & 1) wn_exts(v.vl_b + i * dw, inst->wi_mem + addr + i * sw, sw, dw);
            else wn_extu(v.vl_b + i * dw, inst->wi_mem + addr + i * sw, sw, dw);
        }
    } else if (sub >= 7 && sub <= 012) { /* load{8,16,32,64}_splat */
        sw = (sub == 7) ? 1 : ((sub == 8) ? 2 : ((sub == 9) ? 4 : 8));
        if (addr < 0 || addr + sw > inst->wi_msz) return WR_ETRAP;
        for (i = 0; i < 16; i = i + sw) {
            c_mcpy(v.vl_b + i, inst->wi_mem + addr, sw);
        }
    } else if (sub == 0142 || sub == 0143) { /* load{32,64}_zero */
        nb = (sub == 0142) ? 4 : 8;
        if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
        c_mcpy(v.vl_b, inst->wi_mem + addr, nb);
    } else {
        return WR_EINV;
    }
    return ws_push(f, &v);
}

/* ws_cmp: handle lane-wise integer comparisons (0x23..0x40, 0xD6..0xDB). */
int ws_cmp(f, sub)
WR_frm *f;
int sub;
{
    WR_val a;   /* left vector */
    WR_val b;   /* right vector */
    WR_val r;   /* result mask vector */
    int lw;     /* lane byte width (1, 2, 4, or 8) */
    int op;     /* 0=eq, 1=ne, 2=lt_s, 3=lt_u, 4=gt_s, 5=gt_u, 6=le_s, 7=le_u, 8=ge_s, 9=ge_u */
    int i;      /* byte offset of current lane */
    int j;      /* byte index within lane for mask fill */
    int c;      /* three-way compare result */
    int ok;     /* boolean lane match */

    if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
    wn_zero(r.vl_b, 16);
    r.vl_typ = WR_TV128;
    if (sub >= 043 && sub <= 054) { lw = 1; op = sub - 043; }
    else if (sub >= 055 && sub <= 070) { lw = 2; op = sub - 055; }
    else if (sub >= 071 && sub <= 0100) { lw = 4; op = sub - 071; }
    else if (sub >= 0326 && sub <= 0333) { lw = 8; op = sub - 0326; }
    else return WR_EINV;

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
    return ws_push(f, &r);
}

/* ws_simd: top-level dispatcher for 0xFD-prefixed WebAssembly SIMD opcodes. */
int ws_simd(inst, r, f)
WR_wins *inst;
WR_rdr *r;
WR_frm *f;
{
    char *c_mcpy();
    int sub;     /* 0xFD sub-opcode */
    int lane;    /* lane immediate */
    int i;       /* loop index */
    int lw;      /* lane byte width */
    int nb;      /* width helper */
    int sw;      /* splat width */
    int s;       /* shuffle source index */
    int any;     /* any_true accumulator */
    WR_val a;    /* vector/scalar operand a */
    WR_val b;    /* vector/scalar operand b */
    WR_val c;    /* vector selector for bitselect */
    WR_val v;    /* vector/scalar result */

    if (wp_rulb(r, &sub) != 0) return WR_ETRAP;
    if (sub <= 013 || (sub >= 0132 && sub <= 0143)) {
        return ws_mem(inst, r, f, sub);
    }
    wn_zero(v.vl_b, 16);
    if (sub == 014) { /* v128.const */
        v.vl_typ = WR_TV128;
        if (wp_rv12(r, v.vl_b) != 0) return WR_ETRAP;
        return ws_push(f, &v);
    }
    if (sub == 015) { /* i8x16.shuffle */
        if (wp_rv12(r, c.vl_b) != 0) return WR_ETRAP;
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            s = c.vl_b[i] & 037;
            v.vl_b[i] = (s < 16) ? a.vl_b[s] : b.vl_b[s - 16];
        }
        return ws_push(f, &v);
    }
    if (sub == 016) { /* i8x16.swizzle */
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            s = b.vl_b[i] & 0377;
            v.vl_b[i] = (s < 16) ? a.vl_b[s] : 0;
        }
        return ws_push(f, &v);
    }
    if (sub >= 017 && sub <= 024) { /* splats */
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        if (sub == 017) sw = 1;
        else if (sub == 020) sw = 2;
        else if (sub == 021 || sub == 023) sw = 4;
        else sw = 8;
        for (i = 0; i < 16; i = i + sw) c_mcpy(v.vl_b + i, a.vl_b, sw);
        return ws_push(f, &v);
    }
    if (sub >= 025 && sub <= 042) { /* extract_lane / replace_lane */
        if (wp_rdu8(r, &lane) != 0) return WR_ETRAP;
        if (sub == 025 || sub == 026 || sub == 027) { /* i8x16 extract_s/u, replace */
            nb = 1;
            if (sub == 027) {
                if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
                c_mcpy(v.vl_b, a.vl_b, 16);
                v.vl_b[lane & 017] = b.vl_b[0];
                v.vl_typ = WR_TV128;
            } else {
                if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
                v.vl_typ = WR_TI32;
                if (sub == 025) wn_exts(v.vl_b, a.vl_b + (lane & 017), 1, 4);
                else wn_extu(v.vl_b, a.vl_b + (lane & 017), 1, 4);
            }
            return ws_push(f, &v);
        }
        if (sub == 030 || sub == 031 || sub == 032) { /* i16x8 */
            if (sub == 032) {
                if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
                c_mcpy(v.vl_b, a.vl_b, 16);
                c_mcpy(v.vl_b + ((lane & 7) * 2), b.vl_b, 2);
                v.vl_typ = WR_TV128;
            } else {
                if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
                v.vl_typ = WR_TI32;
                if (sub == 030) wn_exts(v.vl_b, a.vl_b + ((lane & 7) * 2), 2, 4);
                else wn_extu(v.vl_b, a.vl_b + ((lane & 7) * 2), 2, 4);
            }
            return ws_push(f, &v);
        }
        if (sub == 033 || sub == 034 || sub == 037 || sub == 040) { /* i32x4 / f32x4 */
            if (sub == 034 || sub == 040) {
                if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
                c_mcpy(v.vl_b, a.vl_b, 16);
                c_mcpy(v.vl_b + ((lane & 3) * 4), b.vl_b, 4);
                v.vl_typ = WR_TV128;
            } else {
                if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
                v.vl_typ = (sub == 033) ? WR_TI32 : WR_TF32;
                c_mcpy(v.vl_b, a.vl_b + ((lane & 3) * 4), 4);
            }
            return ws_push(f, &v);
        }
        if (sub == 036 || sub == 042) { /* i64x2 / f64x2 replace */
            if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
            c_mcpy(v.vl_b, a.vl_b, 16);
            c_mcpy(v.vl_b + ((lane & 1) * 8), b.vl_b, 8);
            v.vl_typ = WR_TV128;
            return ws_push(f, &v);
        }
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = (sub == 035) ? WR_TI64 : WR_TF64;
        c_mcpy(v.vl_b, a.vl_b + ((lane & 1) * 8), 8);
        return ws_push(f, &v);
    }
    if ((sub >= 043 && sub <= 0100) || (sub >= 0326 && sub <= 0333)) {
        return ws_cmp(f, sub);
    }
    if (sub == 0115) { /* v128.not */
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) v.vl_b[i] = (~a.vl_b[i]) & 0377;
        return ws_push(f, &v);
    }
    if (sub == 0116 || sub == 0117 || sub == 0120 || sub == 0121) { /* and/andnot/or/xor */
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            if (sub == 0116) v.vl_b[i] = (a.vl_b[i] & b.vl_b[i]) & 0377;
            else if (sub == 0117) v.vl_b[i] = (a.vl_b[i] & (~b.vl_b[i])) & 0377;
            else if (sub == 0120) v.vl_b[i] = (a.vl_b[i] | b.vl_b[i]) & 0377;
            else v.vl_b[i] = (a.vl_b[i] ^ b.vl_b[i]) & 0377;
        }
        return ws_push(f, &v);
    }
    if (sub == 0122) { /* v128.bitselect */
        if (ws_pop(f, &c) != WR_OK || ws_pop(f, &b) != WR_OK ||
            ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        v.vl_typ = WR_TV128;
        for (i = 0; i < 16; i++) {
            v.vl_b[i] = ((a.vl_b[i] & c.vl_b[i]) | (b.vl_b[i] & (~c.vl_b[i]))) & 0377;
        }
        return ws_push(f, &v);
    }
    if (sub == 0123) { /* v128.any_true */
        if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
        any = 0;
        for (i = 0; i < 16; i++) if ((a.vl_b[i] & 0377) != 0) any = 1;
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, any, 4);
        return ws_push(f, &v);
    }
    /* Lane integer add/sub/neg/abs/mul (i8x16, i16x8, i32x4, i64x2) */
    lw = 0;
    if (sub == 0156 || sub == 0161 || sub == 0140 || sub == 0141) lw = 1;
    else if (sub == 0216 || sub == 0221 || sub == 0225 || sub == 0200 || sub == 0201) lw = 2;
    else if (sub == 0256 || sub == 0261 || sub == 0265 || sub == 0240 || sub == 0241) lw = 4;
    else if (sub == 0316 || sub == 0321 || sub == 0325 || sub == 0300 || sub == 0301) lw = 8;
    if (lw > 0) {
        if (sub == 0140 || sub == 0141 || sub == 0200 || sub == 0201 ||
            sub == 0240 || sub == 0241 || sub == 0300 || sub == 0301) {
            if (ws_pop(f, &a) != WR_OK) return WR_ETRAP;
            v.vl_typ = WR_TV128;
            for (i = 0; i < 16; i = i + lw) {
                if ((sub & 1) || (wn_isneg(a.vl_b + i, lw))) wn_neg(v.vl_b + i, a.vl_b + i, lw);
                else wn_copy(v.vl_b + i, a.vl_b + i, lw);
            }
            return ws_push(f, &v);
        }
        if (ws_pop(f, &b) != WR_OK || ws_pop(f, &a) != WR_OK) return WR_ETRAP;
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
        return ws_push(f, &v);
    }
    return WR_EINV;
}
