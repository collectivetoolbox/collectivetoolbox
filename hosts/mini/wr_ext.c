#include "compat.h"
#include "vmem.h"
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
 * wr_ext.c -- Float-free deterministic Wasm bytecode scanners (`wx_skip`,
 * `wx_send`, `wx_snes`, `wx_btin`) and `0xFC` bulk memory/table instructions
 * (`wx_xfc`) backed by `vmem_t` with 64-bit overflow-proof bounds checking.
 */

/* wx_chk8: return `0` iff `u32(off4) + u32(len4) <= u32(lim4)` in 64-bit math. */
int wx_chk8(off4, len4, lim4)
char *off4;
char *len4;
char *lim4;
{
    char o8[8];
    char l8[8];
    char e8[8];
    char m8[8];
    wn_zero(o8, 8); wn_copy(o8, off4, 4);
    wn_zero(l8, 8); wn_copy(l8, len4, 4);
    wn_zero(m8, 8); wn_copy(m8, lim4, 4);
    wn_add(e8, o8, l8, 8);
    return (wn_cmpu(e8, m8, 8) <= 0) ? 0 : -1;
}

/* wx_skip: advance bytecode reader `r` past immediate(s) of deterministic `op`. */
int wx_skip(r, op)
WR_rdr *r;
int op;
{
    int u;
    int bt;
    int k;
    int tc;
    int b;
    char u4[4];
    char tmp8[8];

    if (op == 000 || op == 001 || op == 005 || op == 017 || op == 032 ||
        op == 033 || op == 0321 || op == 0323 || op == 0324) {
        return 0;
    }
    if (op == 002 || op == 003 || op == 004) {
        return wp_rslb(r, &bt);
    }
    if (op == 014 || op == 015 || op == 020 || op == 022 || op == 024 ||
        op == 025 || op == 040 || op == 041 || op == 042 || op == 043 ||
        op == 044 || op == 045 || op == 046 || op == 077 || op == 0100 ||
        op == 0320 || op == 0322 || op == 0325 || op == 0326) {
        return wp_ru32(r, u4);
    }
    if (op == 016) {
        if (wp_rulb(r, &u) != 0) return -1;
        for (k = 0; k <= u; k++) {
            if (wp_ru32(r, u4) != 0) return -1;
        }
        return 0;
    }
    if (op == 021 || op == 023) {
        if (wp_ru32(r, u4) != 0 || wp_ru32(r, u4) != 0) return -1;
        return 0;
    }
    if (op >= 050 && op <= 076) {
        if (op == 052 || op == 053 || op == 070 || op == 071) return -1;
        return wp_rmem(r, C_NULL, u4);
    }
    if (op == 034) {
        if (wp_rulb(r, &tc) != 0) return -1;
        return wp_skp(r, tc);
    }
    if (op == 0101) return wp_r32l(r, tmp8);
    if (op == 0102) return wp_r64l(r, tmp8);
    if ((op >= 0105 && op <= 0132) || (op >= 0147 && op <= 0212) ||
        op == 0247 || op == 0254 || op == 0255 ||
        (op >= 0300 && op <= 0304)) {
        return 0;
    }
    if (op == 0374) {
        if (wp_rulb(r, &u) != 0) return -1;
        if (u < 010 || u > 021) return -1;
        if (u == 010 || u == 012 || u == 014 || u == 016) {
            if (wp_ru32(r, u4) != 0 || wp_ru32(r, u4) != 0) return -1;
            return 0;
        }
        return wp_ru32(r, u4);
    }
    if (op == 0375) {
        if (wp_rulb(r, &u) != 0) return -1;
        if (u == 014 || u == 015) return wp_skp(r, 16);
        if (u <= 013 || u == 0134 || u == 0135) return wp_rmem(r, C_NULL, u4);
        if (u >= 0124 && u <= 0133) {
            if (wp_rmem(r, C_NULL, u4) != 0) return -1;
            return wp_rdu8(r, &b);
        }
        if (u >= 025 && u <= 036) return wp_rdu8(r, &b);
        return 0;
    }
    return -1;
}

/* wx_send: scan forward to matching `else` (`005`) or `end` (`013`). */
struct wx_brc {
    int bc_vid;
    int bc_n;
    char bc_end4[4];
    char bc_src4[4];
    char bc_dst4[4];
    int bc_els;
};

struct wx_brc g_wxbc[256];

int wx_bhsh(r, n)
WR_rdr *r;
int n;
{
    int h;
    h = (r->rd_pos4[0] & 0377) ^ ((r->rd_pos4[1] & 0377) << 2) ^
        ((r->rd_pos4[2] & 0377) << 4) ^ (n << 5) ^ r->rd_vm->vm_id;
    return h & 255;
}

int wx_send(r, found_else)
WR_rdr *r;
int *found_else;
{
    struct wx_brc *ce;
    char src4[4];
    int h;
    int depth;
    int op;
    int bt;

    h = wx_bhsh(r, 0);
    ce = &g_wxbc[h];
    if (ce->bc_vid == r->rd_vm->vm_id && ce->bc_n == 0 &&
        wn_eq(ce->bc_src4, r->rd_pos4, 4) &&
        wn_eq(ce->bc_end4, r->rd_end4, 4)) {
        wn_copy(r->rd_pos4, ce->bc_dst4, 4);
        if (found_else) *found_else = ce->bc_els;
        return 0;
    }
    wn_copy(src4, r->rd_pos4, 4);

    depth = 1;
    while (!wp_eof(r)) {
        if (wp_rdu8(r, &op) != 0) return -1;
        if (op == 002 || op == 003 || op == 004) {
            depth++;
            if (wp_rslb(r, &bt) != 0) return -1;
        } else if (op == 013) {
            depth--;
            if (depth == 0) {
                ce->bc_vid = r->rd_vm->vm_id;
                ce->bc_n = 0;
                wn_copy(ce->bc_end4, r->rd_end4, 4);
                wn_copy(ce->bc_src4, src4, 4);
                wn_copy(ce->bc_dst4, r->rd_pos4, 4);
                ce->bc_els = 0;
                if (found_else) *found_else = 0;
                return 0;
            }
        } else if (op == 005 && depth == 1) {
            ce->bc_vid = r->rd_vm->vm_id;
            ce->bc_n = 0;
            wn_copy(ce->bc_end4, r->rd_end4, 4);
            wn_copy(ce->bc_src4, src4, 4);
            wn_copy(ce->bc_dst4, r->rd_pos4, 4);
            ce->bc_els = 1;
            if (found_else) *found_else = 1;
            return 0;
        } else {
            if (wx_skip(r, op) != 0) return -1;
        }
    }
    return -1;
}

/* wx_snes: scan forward past `n` unmatched `end` (`013`) opcodes. */
int wx_snes(r, n)
WR_rdr *r;
int n;
{
    struct wx_brc *ce;
    char src4[4];
    int h;
    int depth;
    int op;
    int bt;

    if (n <= 0) return 0;
    h = wx_bhsh(r, n);
    ce = &g_wxbc[h];
    if (ce->bc_vid == r->rd_vm->vm_id && ce->bc_n == n &&
        wn_eq(ce->bc_src4, r->rd_pos4, 4) &&
        wn_eq(ce->bc_end4, r->rd_end4, 4)) {
        wn_copy(r->rd_pos4, ce->bc_dst4, 4);
        return 0;
    }
    wn_copy(src4, r->rd_pos4, 4);

    depth = n;
    while (!wp_eof(r) && depth > 0) {
        if (wp_rdu8(r, &op) != 0) return -1;
        if (op == 002 || op == 003 || op == 004) {
            depth++;
            if (wp_rslb(r, &bt) != 0) return -1;
        } else if (op == 013) {
            depth--;
        } else {
            if (wx_skip(r, op) != 0) return -1;
        }
    }
    if (depth != 0) return -1;
    ce->bc_vid = r->rd_vm->vm_id;
    ce->bc_n = n;
    wn_copy(ce->bc_end4, r->rd_end4, 4);
    wn_copy(ce->bc_src4, src4, 4);
    wn_copy(ce->bc_dst4, r->rd_pos4, 4);
    ce->bc_els = 0;
    return 0;
}

/* wx_btin: decode block-type immediate `bt` into `(*pc, *rc)`. */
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

/* wx_xfc: execute deterministic `0xFC` bulk memory/table instructions (`8..17`). */
int wx_xfc(inst, r, f)
WR_wins *inst;
WR_rdr *r;
WR_frm *f;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mmov();
    int sub;
    int seg;
    int mi;
    int ti;
    int ti2;
    int n;
    int s;
    int d;
    int k;
    int val;
    int oldsz;
    int newsz;
    int delta;
    int fidx;
    int op;
    int ht;
    int endb;
    int *ntbl;
    char z4[4];
    char src4[4];
    WR_val a;
    WR_val b;
    WR_val c;
    WR_val v;
    WR_dseg *ds;
    WR_eseg *es;
    WR_rdr er;

    if (wp_rulb(r, &sub) != 0) return WR_ETRAP;
    if (sub < 010 || sub > 021) return WR_EINV;
    wn_zero(z4, 4);

    if (sub == 010) { /* memory.init */
        if (wp_rulb(r, &seg) != 0 || wp_rulb(r, &mi) != 0) return WR_ETRAP;
        if (mi != 0 || seg < 0 || seg >= inst->wi_wmod->wm_ndseg) return WR_ETRAP;
        if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
            we_pop(f, &a) != WR_OK) return WR_ETRAP;
        ds = &inst->wi_wmod->wm_dseg[seg];
        if (inst->wi_ddrp && inst->wi_ddrp[seg]) {
            if (!wn_eqz(c.vl_b, 4) || !wn_eqz(b.vl_b, 4)) return WR_ETRAP;
            if (wx_chk8(a.vl_b, z4, inst->wi_mem.vm_sz4) != 0) return WR_ETRAP;
            return WR_OK;
        }
        if (wx_chk8(b.vl_b, c.vl_b, ds->ds_dln4) != 0 ||
            wx_chk8(a.vl_b, c.vl_b, inst->wi_mem.vm_sz4) != 0) return WR_ETRAP;
        if (!wn_eqz(c.vl_b, 4)) {
            wn_add(src4, ds->ds_dof4, b.vl_b, 4);
            if (vm_copy(&inst->wi_mem, a.vl_b, &inst->wi_wmod->wm_vbyt,
                        src4, c.vl_b) != 0) return WR_ETRAP;
        }
        return WR_OK;
    }
    if (sub == 011) { /* data.drop */
        if (wp_rulb(r, &seg) != 0) return WR_ETRAP;
        if (seg < 0 || seg >= inst->wi_wmod->wm_ndseg) return WR_ETRAP;
        if (inst->wi_ddrp) inst->wi_ddrp[seg] = 1;
        return WR_OK;
    }
    if (sub == 012) { /* memory.copy */
        if (wp_rulb(r, &ti) != 0 || wp_rulb(r, &ti2) != 0) return WR_ETRAP;
        if (ti != 0 || ti2 != 0) return WR_ETRAP;
        if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
            we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (wx_chk8(b.vl_b, c.vl_b, inst->wi_mem.vm_sz4) != 0 ||
            wx_chk8(a.vl_b, c.vl_b, inst->wi_mem.vm_sz4) != 0) return WR_ETRAP;
        if (!wn_eqz(c.vl_b, 4)) {
            if (vm_copy(&inst->wi_mem, a.vl_b, &inst->wi_mem,
                        b.vl_b, c.vl_b) != 0) return WR_ETRAP;
        }
        return WR_OK;
    }
    if (sub == 013) { /* memory.fill */
        if (wp_rulb(r, &mi) != 0 || mi != 0) return WR_ETRAP;
        if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
            we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (wx_chk8(a.vl_b, c.vl_b, inst->wi_mem.vm_sz4) != 0) return WR_ETRAP;
        val = b.vl_b[0] & 0377;
        if (!wn_eqz(c.vl_b, 4)) {
            if (vm_fill(&inst->wi_mem, a.vl_b, val, c.vl_b) != 0) return WR_ETRAP;
        }
        return WR_OK;
    }
    if (sub == 014) { /* table.init */
        if (wp_rulb(r, &seg) != 0 || wp_rulb(r, &ti) != 0) return WR_ETRAP;
        if (ti != 0 || seg < 0 || seg >= inst->wi_wmod->wm_neseg) return WR_ETRAP;
        if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
            we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(c.vl_b, &n) || !wn_fiti(b.vl_b, &s) ||
            !wn_fiti(a.vl_b, &d)) return WR_ETRAP;
        if (inst->wi_edrp && inst->wi_edrp[seg]) {
            if (n != 0 || s != 0 || d > inst->wi_ntbl) return WR_ETRAP;
            return WR_OK;
        }
        es = &inst->wi_wmod->wm_eseg[seg];
        if (s + n < s || d + n < d || s + n > es->es_cnt ||
            d + n > inst->wi_ntbl) return WR_ETRAP;
        er.rd_vm = &inst->wi_wmod->wm_vbyt;
        wn_copy(er.rd_pos4, es->es_pof4, 4);
        wn_copy(er.rd_end4, inst->wi_wmod->wm_vbyt.vm_sz4, 4);
        if (wp_rulb(&er, &val) != 0) return WR_ETRAP;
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
        if (seg < 0 || seg >= inst->wi_wmod->wm_neseg) return WR_ETRAP;
        if (inst->wi_edrp) inst->wi_edrp[seg] = 1;
        return WR_OK;
    }
    if (sub == 016) { /* table.copy */
        if (wp_rulb(r, &ti) != 0 || wp_rulb(r, &ti2) != 0) return WR_ETRAP;
        if (ti != 0 || ti2 != 0) return WR_ETRAP;
        if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
            we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(c.vl_b, &n) || !wn_fiti(b.vl_b, &s) ||
            !wn_fiti(a.vl_b, &d)) return WR_ETRAP;
        if (s + n < s || d + n < d || s + n > inst->wi_ntbl ||
            d + n > inst->wi_ntbl) return WR_ETRAP;
        if (n > 0) {
            c_mmov(inst->wi_tbl + d, inst->wi_tbl + s,
                   n * (sizeof *inst->wi_tbl));
        }
        return WR_OK;
    }
    if (sub == 017) { /* table.grow */
        if (wp_rulb(r, &ti) != 0 || ti != 0) return WR_ETRAP;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        oldsz = inst->wi_ntbl;
        if (!wn_fiti(b.vl_b, &delta) || oldsz + delta < oldsz ||
            (inst->wi_wmod->wm_htmx && oldsz + delta > inst->wi_wmod->wm_tmax)) {
            wn_s32i(v.vl_b, -1, 4);
            return we_push(f, &v);
        }
        if (delta == 0) {
            wn_s32i(v.vl_b, oldsz, 4);
            return we_push(f, &v);
        }
        newsz = oldsz + delta;
        ntbl = c_calloc(newsz, sizeof *ntbl);
        if (!ntbl) {
            wn_s32i(v.vl_b, -1, 4);
            return we_push(f, &v);
        }
        if (oldsz > 0) {
            c_mcpy(ntbl, inst->wi_tbl, oldsz * (sizeof *ntbl));
            c_free(inst->wi_tbl);
        }
        fidx = wn_isneg(a.vl_b, 4) ? -1 : wn_g16(a.vl_b);
        for (k = oldsz; k < newsz; k++) ntbl[k] = fidx;
        inst->wi_tbl = ntbl;
        inst->wi_ntbl = newsz;
        wn_s32i(v.vl_b, oldsz, 4);
        return we_push(f, &v);
    }
    if (sub == 020) { /* table.size */
        if (wp_rulb(r, &ti) != 0 || ti != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, inst->wi_ntbl, 4);
        return we_push(f, &v);
    }
    if (sub == 021) { /* table.fill */
        if (wp_rulb(r, &ti) != 0 || ti != 0) return WR_ETRAP;
        if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
            we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(c.vl_b, &n) || !wn_fiti(a.vl_b, &d)) return WR_ETRAP;
        if (d + n < d || d + n > inst->wi_ntbl) return WR_ETRAP;
        fidx = wn_isneg(b.vl_b, 4) ? -1 : wn_g16(b.vl_b);
        for (k = 0; k < n; k++) inst->wi_tbl[d + k] = fidx;
        return WR_OK;
    }
    return WR_EINV;
}
