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
 * wr_xfc.c -- Block-type resolver (`wx_btin`) and deterministic `0xFC` bulk
 * memory/table instructions (`wx_xfc`) backed by `vmem_t` with 64-bit bounds.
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
            if (vm_vcpy(&inst->wi_mem, a.vl_b, &inst->wi_wmod->wm_vbyt,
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
            if (vm_vcpy(&inst->wi_mem, a.vl_b, &inst->wi_mem,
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
        for (k = oldsz = 0; k < n; k++) inst->wi_tbl[d + k] = fidx;
        return WR_OK;
    }
    return WR_EINV;
}
