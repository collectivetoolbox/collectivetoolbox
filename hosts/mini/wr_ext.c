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
 * wr_ext.c -- Pure pre-ANSI K&R C extended Wasm bytecode scanners and
 * 0xFC (saturating float-to-int, bulk memory/table) / 0xFE (atomics) handlers.
 * Compiles cleanly on both modern GCC and 1973/1974 UNIX V4/V5 /bin/cc.
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wx_skip  - advance reader past immediate operand(s) of opcode
 *   wx_send  - scan forward to matching else (005) or end (013)
 *   wx_snes  - scan forward past `n` unmatched end (013) opcodes
 *   wx_scth  - scan forward in try body to catch/catch_all/delegate/end
 *   wx_btin  - decode block-type immediate into (param_count, result_count)
 *   wx_xfc   - execute 0xFC-prefixed instruction
 *   wx_xfe   - execute 0xFE-prefixed atomic instruction (single-threaded)
 */

/* wx_push: push WR_val `*v` onto execution frame `f`'s operand stack. */
int wx_push(f, v)
WR_frm *f;
WR_val *v;
{
    char *c_mcpy();
    if (f->fr_sp >= f->fr_cstk) return WR_ETRAP;
    c_mcpy(&f->fr_stk[f->fr_sp], v, sizeof *v);
    f->fr_sp++;
    return WR_OK;
}

/* wx_pop: pop top WR_val from frame `f`'s operand stack into `*out`. */
int wx_pop(f, out)
WR_frm *f;
WR_val *out;
{
    char *c_mcpy();
    if (f->fr_sp <= 0) return WR_ETRAP;
    f->fr_sp--;
    c_mcpy(out, &f->fr_stk[f->fr_sp], sizeof *out);
    return WR_OK;
}

/* wx_skip: advance bytecode reader `r` past the immediate(s) of opcode `op`. */
int wx_skip(r, op)
WR_rdr *r;
int op;
{
    int u;      /* temporary unsigned LEB128 immediate */
    int bt;     /* block type immediate */
    int k;      /* br_table loop index */
    int t;      /* br_table target index */
    int tc;     /* select t byte count */
    int b;      /* single-byte immediate */
    char tmp8[8]; /* 8-byte buffer for i64/f64 immediates */

    if (op == 002 || op == 003 || op == 004 || op == 006) {
        return wp_rslb(r, &bt);
    }
    if (op == 007 || op == 010 || op == 011 || op == 022 || op == 030 ||
        op == 014 || op == 015 || op == 020 || op == 040 || op == 041 ||
        op == 042 || op == 043 || op == 044 || op == 045 || op == 046 ||
        op == 0322) {
        return wp_rulb(r, &u);
    }
    if (op == 016) { /* br_table */
        if (wp_rulb(r, &u) != 0) return -1;
        for (k = 0; k <= u; k++) {
            if (wp_rulb(r, &t) != 0) return -1;
        }
        return 0;
    }
    if (op == 021 || (op >= 050 && op <= 076)) { /* call_indirect, load/store */
        if (wp_rulb(r, &u) != 0 || wp_rulb(r, &u) != 0) return -1;
        return 0;
    }
    if (op == 034) { /* select t */
        if (wp_rulb(r, &tc) != 0) return -1;
        if (tc < 0 || r->rd_p + tc > r->rd_end) return -1;
        r->rd_p = r->rd_p + tc;
        return 0;
    }
    if (op == 077 || op == 0100 || op == 0320) {
        return wp_rdu8(r, &b);
    }
    if (op == 0375) { /* 0xFD SIMD */
        if (wp_rulb(r, &u) != 0) return -1;
        if (u == 014 || u == 015) {
            if (r->rd_p + 16 > r->rd_end) return -1;
            r->rd_p = r->rd_p + 16;
            return 0;
        }
        if (u <= 013 || u == 0142 || u == 0143) {
            if (wp_rulb(r, &u) != 0 || wp_rulb(r, &u) != 0) return -1;
            return 0;
        }
        if (u >= 0132 && u <= 0141) {
            if (wp_rulb(r, &u) != 0 || wp_rulb(r, &u) != 0 ||
                wp_rdu8(r, &b) != 0) return -1;
            return 0;
        }
        if (u >= 025 && u <= 042) {
            return wp_rdu8(r, &b);
        }
        return 0;
    }
    if (op == 0376) { /* 0xFE atomics */
        if (wp_rulb(r, &u) != 0) return -1;
        if (u == 3) return wp_rdu8(r, &b);
        if (wp_rulb(r, &u) != 0 || wp_rulb(r, &u) != 0) return -1;
        return 0;
    }
    if (op == 0101) return wp_r32l(r, tmp8); /* i32.const */
    if (op == 0102) return wp_r64l(r, tmp8); /* i64.const */
    if (op == 0103) return wp_rf32(r, tmp8); /* f32.const */
    if (op == 0104) return wp_rf64(r, tmp8); /* f64.const */
    if (op == 0374) { /* 0xFC misc */
        if (wp_rulb(r, &u) != 0) return -1;
        if (u == 010 || u == 012 || u == 014 || u == 016) {
            if (wp_rulb(r, &u) != 0 || wp_rulb(r, &u) != 0) return -1;
            return 0;
        }
        if (u >= 011) return wp_rulb(r, &u);
        return 0;
    }
    return 0;
}

/*
 * wx_send: scan forward to matching `else` (005) or `end` (013).
 * Sets `*found_else` to 1 for else, 0 for end. Returns 0 on success.
 */
int wx_send(r, found_else)
WR_rdr *r;
int *found_else;
{
    int depth; /* structured block nesting depth */
    int op;    /* current opcode */
    int bt;    /* block type immediate */
    depth = 1;
    while (r->rd_p < r->rd_end) {
        if (wp_rdu8(r, &op) != 0) return -1;
        if (op == 002 || op == 003 || op == 004 || op == 006) {
            depth++;
            if (wp_rslb(r, &bt) != 0) return -1;
        } else if (op == 013) {
            depth--;
            if (depth == 0) {
                if (found_else) *found_else = 0;
                return 0;
            }
        } else if (op == 005 && depth == 1) {
            if (found_else) *found_else = 1;
            return 0;
        } else {
            if (wx_skip(r, op) != 0) return -1;
        }
    }
    return -1;
}

/* wx_snes: scan forward past `n` unmatched `end` (013) opcodes. */
int wx_snes(r, n)
WR_rdr *r;
int n;
{
    int depth; /* remaining unmatched end count */
    int op;    /* current opcode */
    int bt;    /* block type immediate */
    depth = n;
    while (r->rd_p < r->rd_end && depth > 0) {
        if (wp_rdu8(r, &op) != 0) return -1;
        if (op == 002 || op == 003 || op == 004 || op == 006) {
            depth++;
            if (wp_rslb(r, &bt) != 0) return -1;
        } else if (op == 013) {
            depth--;
        } else {
            if (wx_skip(r, op) != 0) return -1;
        }
    }
    return (depth == 0) ? 0 : -1;
}

/*
 * wx_scth: scan forward through a try body for catch (007), catch_all (031),
 * delegate (030), or end (013) at depth 1.
 * Returns 0=end, 1=catch, 2=catch_all, 3=delegate, -1=error.
 */
int wx_scth(r, tag_out)
WR_rdr *r;
int *tag_out;
{
    int depth; /* block nesting depth */
    int op;    /* current opcode */
    int bt;    /* block type immediate */
    int ti;    /* tag or delegate depth immediate */
    depth = 1;
    while (r->rd_p < r->rd_end) {
        if (wp_rdu8(r, &op) != 0) return -1;
        if (op == 002 || op == 003 || op == 004 || op == 006) {
            depth++;
            if (wp_rslb(r, &bt) != 0) return -1;
        } else if (op == 013) {
            depth--;
            if (depth == 0) return 0;
        } else if (depth == 1 && op == 007) {
            if (wp_rulb(r, &ti) != 0) return -1;
            if (tag_out) *tag_out = ti;
            return 1;
        } else if (depth == 1 && op == 031) {
            return 2;
        } else if (depth == 1 && op == 030) {
            if (wp_rulb(r, &ti) != 0) return -1;
            if (tag_out) *tag_out = ti;
            return 3;
        } else {
            if (wx_skip(r, op) != 0) return -1;
        }
    }
    return -1;
}

/* wx_btin: decode block-type immediate `bt` into param count `*pc` and result count `*rc`. */
int wx_btin(mod, bt, pc, rc)
WR_wmod *mod;
int bt;
int *pc;
int *rc;
{
    if (bt < 0) {
        *pc = 0;
        *rc = (bt == -64) ? 0 : 1;
    } else if (bt < mod->wm_ntyp) {
        *pc = mod->wm_typ[bt].ft_npar;
        *rc = mod->wm_typ[bt].ft_nres;
    } else {
        *pc = 0;
        *rc = 0;
    }
    return 0;
}

/*
 * wx_satf: pure-integer IEEE-754 saturating float-to-int truncation.
 *   is_f64: 0 for f32 (4 bytes), 1 for f64 (8 bytes)
 *   is_i64: 0 for i32 output (4 bytes), 1 for i64 output (8 bytes)
 *   is_uns: 0 for signed, 1 for unsigned
 */
int wx_satf(src, out, is_f64, is_i64, is_uns)
char *src;
char *out;
int is_f64;
int is_i64;
int is_uns;
{
    int ow;      /* output byte width: 4 or 8 */
    int sign;    /* sign bit (0 or 1) */
    int exp;     /* unbiased IEEE-754 exponent */
    int i;       /* byte index */
    int maxb;    /* maximum representable unbiased exponent+1 */
    char man[8]; /* 53-bit/24-bit significand with implicit leading 1 */
    int sh;      /* bit shift from significand LSB to integer LSB */
    int b0;      /* top byte */
    int b1;      /* second top byte */

    ow = is_i64 ? 8 : 4;
    wn_zero(out, ow);
    wn_zero(man, 8);

    if (is_f64) {
        b0 = src[7] & 0377;
        b1 = src[6] & 0377;
        sign = (b0 >> 7) & 1;
        exp = (((b0 & 0177) << 4) | ((b1 >> 4) & 017));
        if (exp == 2047) {
            /* NaN -> 0; Inf -> clamp min/max */
            for (i = 0; i < 6; i++) {
                if ((src[i] & 0377) != 0) return 0;
            }
            if ((b1 & 017) != 0) return 0;
            if (is_uns) {
                if (!sign) for (i = 0; i < ow; i++) out[i] = 0377;
            } else if (sign) {
                out[ow - 1] = 0200;
            } else {
                for (i = 0; i < ow - 1; i++) out[i] = 0377;
                out[ow - 1] = 0177;
            }
            return 0;
        }
        exp = exp - 1023;
        for (i = 0; i < 6; i++) man[i] = src[i] & 0377;
        man[6] = ((b1 & 017) | 020) & 0377;
        sh = exp - 52;
    } else {
        b0 = src[3] & 0377;
        b1 = src[2] & 0377;
        sign = (b0 >> 7) & 1;
        exp = (((b0 & 0177) << 1) | ((b1 >> 7) & 1));
        if (exp == 255) {
            if ((src[0] & 0377) != 0 || (src[1] & 0377) != 0 ||
                (b1 & 0177) != 0) return 0;
            if (is_uns) {
                if (!sign) for (i = 0; i < ow; i++) out[i] = 0377;
            } else if (sign) {
                out[ow - 1] = 0200;
            } else {
                for (i = 0; i < ow - 1; i++) out[i] = 0377;
                out[ow - 1] = 0177;
            }
            return 0;
        }
        exp = exp - 127;
        man[0] = src[0] & 0377;
        man[1] = src[1] & 0377;
        man[2] = ((b1 & 0177) | 0200) & 0377;
        sh = exp - 23;
    }

    if (exp < 0) return 0;
    if (is_uns && sign) return 0;

    maxb = is_uns ? (ow * 8) : (ow * 8 - 1);
    if (exp >= maxb) {
        if (is_uns) {
            for (i = 0; i < ow; i++) out[i] = 0377;
        } else if (sign) {
            out[ow - 1] = 0200;
        } else {
            for (i = 0; i < ow - 1; i++) out[i] = 0377;
            out[ow - 1] = 0177;
        }
        return 0;
    }

    if (sh >= 0) {
        wn_shl(out, man, sh, ow);
    } else {
        wn_shru(out, man, -sh, 8);
    }
    if (!is_uns && sign) {
        wn_neg(out, out, ow);
    }
    return 0;
}

/* wx_xfc: execute a 0xFC-prefixed instruction (sat trunc, bulk memory/table). */
int wx_xfc(inst, r, f)
WR_wins *inst;
WR_rdr *r;
WR_frm *f;
{
    char *c_mmov();
    char *c_mset();
    int sub;    /* 0xFC sub-opcode */
    int seg;    /* data/elem segment index */
    int mi;     /* memory/table index */
    int ti;     /* table index */
    int n;      /* element/byte count */
    int s;      /* source offset */
    int d;      /* destination offset */
    int k;      /* loop index */
    int val;    /* fill byte value */
    int oldsz;  /* old table size */
    int newsz;  /* new table size */
    int delta;  /* table grow delta */
    int fidx;   /* elem segment function index */
    int op;     /* elem expr opcode */
    int ht;     /* ref.null heap type */
    int endb;   /* elem expr end byte */
    int cnt;    /* elem segment count */
    int *ntbl;  /* grown table buffer */
    char *c_calloc();
    char *c_mcpy();
    WR_val a;   /* popped operand 1 */
    WR_val b;   /* popped operand 2 */
    WR_val c;   /* popped operand 3 */
    WR_val v;   /* pushed result */
    WR_dseg *ds;/* data segment pointer */
    WR_eseg *es;/* elem segment pointer */
    WR_rdr er;  /* elem segment reader */

    if (wp_rulb(r, &sub) != 0) return WR_ETRAP;

    if (sub >= 0 && sub <= 7) {
        if (wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = (sub >= 4) ? WR_TI64 : WR_TI32;
        wx_satf(a.vl_b, v.vl_b, (sub & 2) != 0, sub >= 4, (sub & 1) != 0);
        return wx_push(f, &v);
    }
    if (sub == 010) { /* memory.init */
        if (wp_rulb(r, &seg) != 0 || wp_rulb(r, &mi) != 0) return WR_ETRAP;
        if (wx_pop(f, &c) != WR_OK || wx_pop(f, &b) != WR_OK ||
            wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        n = wn_g16(c.vl_b);
        s = wn_g16(b.vl_b);
        d = wn_g16(a.vl_b);
        if (seg < 0 || seg >= inst->wi_wmod->wm_ndseg) return WR_ETRAP;
        if (inst->wi_ddrp && inst->wi_ddrp[seg]) return WR_ETRAP;
        ds = &inst->wi_wmod->wm_dseg[seg];
        if (s < 0 || d < 0 || n < 0 || s + n > ds->ds_len ||
            d + n > inst->wi_msz) return WR_ETRAP;
        if (n > 0) c_mmov(inst->wi_mem + d, ds->ds_dat + s, n);
        return WR_OK;
    }
    if (sub == 011) { /* data.drop */
        if (wp_rulb(r, &seg) != 0) return WR_ETRAP;
        if (inst->wi_ddrp && seg >= 0 && seg < inst->wi_wmod->wm_ndseg) {
            inst->wi_ddrp[seg] = 1;
        }
        return WR_OK;
    }
    if (sub == 012) { /* memory.copy */
        if (wp_rulb(r, &d) != 0 || wp_rulb(r, &s) != 0) return WR_ETRAP;
        if (wx_pop(f, &c) != WR_OK || wx_pop(f, &b) != WR_OK ||
            wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        n = wn_g16(c.vl_b);
        s = wn_g16(b.vl_b);
        d = wn_g16(a.vl_b);
        if (s < 0 || d < 0 || n < 0 || s + n > inst->wi_msz ||
            d + n > inst->wi_msz) return WR_ETRAP;
        if (n > 0) c_mmov(inst->wi_mem + d, inst->wi_mem + s, n);
        return WR_OK;
    }
    if (sub == 013) { /* memory.fill */
        if (wp_rulb(r, &mi) != 0) return WR_ETRAP;
        if (wx_pop(f, &c) != WR_OK || wx_pop(f, &b) != WR_OK ||
            wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        n = wn_g16(c.vl_b);
        val = b.vl_b[0] & 0377;
        d = wn_g16(a.vl_b);
        if (d < 0 || n < 0 || d + n > inst->wi_msz) return WR_ETRAP;
        if (n > 0) c_mset(inst->wi_mem + d, val, n);
        return WR_OK;
    }
    if (sub == 014) { /* table.init */
        if (wp_rulb(r, &seg) != 0 || wp_rulb(r, &ti) != 0) return WR_ETRAP;
        if (wx_pop(f, &c) != WR_OK || wx_pop(f, &b) != WR_OK ||
            wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        n = wn_g16(c.vl_b);
        s = wn_g16(b.vl_b);
        d = wn_g16(a.vl_b);
        if (seg < 0 || seg >= inst->wi_wmod->wm_neseg) return WR_ETRAP;
        if (inst->wi_edrp && inst->wi_edrp[seg]) return WR_ETRAP;
        es = &inst->wi_wmod->wm_eseg[seg];
        if (s < 0 || d < 0 || n < 0 || s + n > es->es_cnt ||
            d + n > inst->wi_ntbl) return WR_ETRAP;
        er.rd_p = es->es_pay;
        er.rd_end = inst->wi_wmod->wm_byt + inst->wi_wmod->wm_blen;
        if (wp_rulb(&er, &cnt) != 0) return WR_ETRAP;
        for (k = 0; k < s + n; k++) {
            fidx = -1;
            if (es->es_exp) {
                if (wp_rdu8(&er, &op) != 0) return WR_ETRAP;
                if (op == 0322) {
                    if (wp_rulb(&er, &fidx) != 0) return WR_ETRAP;
                } else if (op == 0320) {
                    if (wp_rdu8(&er, &ht) != 0) return WR_ETRAP;
                }
                if (wp_rdu8(&er, &endb) != 0) return WR_ETRAP;
            } else {
                if (wp_rulb(&er, &fidx) != 0) return WR_ETRAP;
            }
            if (k >= s) inst->wi_tbl[d + k - s] = fidx;
        }
        return WR_OK;
    }
    if (sub == 015) { /* elem.drop */
        if (wp_rulb(r, &seg) != 0) return WR_ETRAP;
        if (inst->wi_edrp && seg >= 0 && seg < inst->wi_wmod->wm_neseg) {
            inst->wi_edrp[seg] = 1;
        }
        return WR_OK;
    }
    if (sub == 016) { /* table.copy */
        if (wp_rulb(r, &d) != 0 || wp_rulb(r, &s) != 0) return WR_ETRAP;
        if (wx_pop(f, &c) != WR_OK || wx_pop(f, &b) != WR_OK ||
            wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        n = wn_g16(c.vl_b);
        s = wn_g16(b.vl_b);
        d = wn_g16(a.vl_b);
        if (s < 0 || d < 0 || n < 0 || s + n > inst->wi_ntbl ||
            d + n > inst->wi_ntbl) return WR_ETRAP;
        if (n > 0) c_mmov(inst->wi_tbl + d, inst->wi_tbl + s, n * (sizeof *inst->wi_tbl));
        return WR_OK;
    }
    if (sub == 017) { /* table.grow */
        if (wp_rulb(r, &ti) != 0) return WR_ETRAP;
        if (wx_pop(f, &b) != WR_OK || wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        delta = wn_g16(b.vl_b);
        oldsz = inst->wi_ntbl;
        newsz = oldsz + delta;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        if (delta >= 0 && newsz >= oldsz) {
            ntbl = c_calloc(newsz, sizeof *ntbl);
            if (ntbl) {
                if (oldsz > 0) {
                    c_mcpy(ntbl, inst->wi_tbl, oldsz * (sizeof *ntbl));
                    c_free(inst->wi_tbl);
                }
                for (k = oldsz; k < newsz; k++) ntbl[k] = wn_g16(a.vl_b);
                inst->wi_tbl = ntbl;
                inst->wi_ntbl = newsz;
                wn_s32i(v.vl_b, oldsz, 4);
            } else {
                wn_s32i(v.vl_b, -1, 4);
            }
        } else {
            wn_s32i(v.vl_b, -1, 4);
        }
        return wx_push(f, &v);
    }
    if (sub == 020) { /* table.size */
        if (wp_rulb(r, &ti) != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, inst->wi_ntbl, 4);
        return wx_push(f, &v);
    }
    if (sub == 021) { /* table.fill */
        if (wp_rulb(r, &ti) != 0) return WR_ETRAP;
        if (wx_pop(f, &c) != WR_OK || wx_pop(f, &b) != WR_OK ||
            wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        n = wn_g16(c.vl_b);
        d = wn_g16(a.vl_b);
        if (d < 0 || n < 0 || d + n > inst->wi_ntbl) return WR_ETRAP;
        for (k = 0; k < n; k++) inst->wi_tbl[d + k] = wn_g16(b.vl_b);
        return WR_OK;
    }
    return WR_EINV;
}

/* wx_xfe: execute a 0xFE-prefixed atomic instruction (single-threaded equivalent). */
int wx_xfe(inst, r, f)
WR_wins *inst;
WR_rdr *r;
WR_frm *f;
{
    char *c_mcpy();
    int sub;    /* 0xFE sub-opcode */
    int b;      /* atomic.fence reserved byte */
    int align;  /* memarg alignment */
    int offs;   /* memarg offset */
    int addr;   /* effective linear-memory address */
    int w;      /* RMW width index 0..6 */
    int op;     /* RMW op index 0..6 */
    int is64;   /* 1 if RMW produces i64 */
    int nb;     /* access byte width (1, 2, 4, or 8) */
    int i;      /* byte loop index */
    char old[8];/* previous value read from memory */
    char val[8];/* operand value masked to nb bytes */
    char rep[8];/* cmpxchg replacement value */
    char nw[8]; /* new value written back to memory */
    WR_val a;   /* popped operand 1 */
    WR_val bv;  /* popped operand 2 */
    WR_val cv;  /* popped operand 3 */
    WR_val res; /* pushed result */

    if (wp_rulb(r, &sub) != 0) return WR_ETRAP;
    if (sub == 3) {
        return (wp_rdu8(r, &b) != 0) ? WR_ETRAP : WR_OK;
    }
    if (wp_rulb(r, &align) != 0 || wp_rulb(r, &offs) != 0) return WR_ETRAP;
    wn_zero(res.vl_b, 16);
    if (sub == 0) { /* atomic.notify */
        if (wx_pop(f, &a) != WR_OK || wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        res.vl_typ = WR_TI32;
        return wx_push(f, &res);
    }
    if (sub == 1 || sub == 2) { /* wait32 / wait64 */
        nb = (sub == 1) ? 4 : 8;
        if (wx_pop(f, &cv) != WR_OK || wx_pop(f, &bv) != WR_OK ||
            wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        addr = wn_g16(a.vl_b) + offs;
        if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
        res.vl_typ = WR_TI32;
        wn_s32i(res.vl_b, wn_eq(inst->wi_mem + addr, bv.vl_b, nb) ? 2 : 1, 4);
        return wx_push(f, &res);
    }
    if (sub >= 020 && sub <= 026) { /* atomic loads */
        if (wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        addr = wn_g16(a.vl_b) + offs;
        is64 = (sub == 021 || sub >= 024);
        if (sub == 020 || sub == 026) nb = 4;
        else if (sub == 021) nb = 8;
        else if (sub == 022 || sub == 024) nb = 1;
        else nb = 2;
        if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
        res.vl_typ = is64 ? WR_TI64 : WR_TI32;
        c_mcpy(res.vl_b, inst->wi_mem + addr, nb);
        return wx_push(f, &res);
    }
    if (sub >= 027 && sub <= 035) { /* atomic stores */
        if (wx_pop(f, &bv) != WR_OK || wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        addr = wn_g16(a.vl_b) + offs;
        if (sub == 027 || sub == 035) nb = 4;
        else if (sub == 030) nb = 8;
        else if (sub == 031 || sub == 033) nb = 1;
        else nb = 2;
        if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
        c_mcpy(inst->wi_mem + addr, bv.vl_b, nb);
        return WR_OK;
    }
    if (sub >= 036 && sub <= 0116) { /* RMW ops 0x1E..0x4E */
        w = (sub - 036) % 7;
        op = (sub - 036) / 7;
        is64 = (w == 1 || w >= 4);
        if (w == 0 || w == 6) nb = 4;
        else if (w == 1) nb = 8;
        else if (w == 2 || w == 4) nb = 1;
        else nb = 2;
        wn_zero(cv.vl_b, 16);
        if (op == 6 && wx_pop(f, &cv) != WR_OK) return WR_ETRAP;
        if (wx_pop(f, &bv) != WR_OK || wx_pop(f, &a) != WR_OK) return WR_ETRAP;
        addr = wn_g16(a.vl_b) + offs;
        if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
        wn_zero(old, 8);
        wn_zero(val, 8);
        wn_zero(rep, 8);
        wn_zero(nw, 8);
        c_mcpy(old, inst->wi_mem + addr, nb);
        c_mcpy(val, bv.vl_b, nb);
        c_mcpy(rep, cv.vl_b, nb);
        if (op == 0) wn_add(nw, old, val, nb);
        else if (op == 1) wn_sub(nw, old, val, nb);
        else if (op == 2) wn_and(nw, old, val, nb);
        else if (op == 3) wn_or(nw, old, val, nb);
        else if (op == 4) wn_xor(nw, old, val, nb);
        else if (op == 5) wn_copy(nw, val, nb);
        else if (wn_eq(old, val, nb)) wn_copy(nw, rep, nb);
        else wn_copy(nw, old, nb);
        for (i = 0; i < nb; i++) inst->wi_mem[addr + i] = nw[i];
        res.vl_typ = is64 ? WR_TI64 : WR_TI32;
        c_mcpy(res.vl_b, old, nb);
        return wx_push(f, &res);
    }
    return WR_EINV;
}
