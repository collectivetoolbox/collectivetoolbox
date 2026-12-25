#include "compat.h"
#include "vmem.h"
#include "wr_val.h"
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
 * wr_init.c -- `vmem_t`-paged WebAssembly instance lifecycle (`we_init`,
 * `we_free`), 64-bit effective-address bounds checker (`we_ea`), `memory.grow`
 * (`we_mgr4`/`we_mgro`), structural type matcher (`we_teq`), and frame pool.
 */

struct wr_frm *g_fpool[32];
int g_fpsp;

int we_ea(mem, base4, off4, width, out4)
vmem_t *mem;
char *base4;
char *off4;
int width;
char *out4;
{
    char b8[8];
    char o8[8];
    char w8[8];
    char ea8[8];
    char m8[8];

    wn_zero(b8, 8); wn_copy(b8, base4, 4);
    wn_zero(o8, 8); wn_copy(o8, off4, 4);
    wn_zero(w8, 8); wn_u32i(w8, width, 4);
    wn_zero(m8, 8); wn_copy(m8, mem->vm_sz4, 4);

    wn_add(ea8, b8, o8, 8);
    wn_copy(out4, ea8, 4);
    wn_add(ea8, ea8, w8, 8);
    if (wn_cmpu(ea8, m8, 8) > 0) return -1;
    return 0;
}

int we_mgr4(inst, delta4, out_old4)
struct wr_wins *inst;
char *delta4;
char *out_old4;
{
    struct wr_wmod *mod;
    char cur8[8];
    char dlt8[8];
    char npg8[8];
    char max8[8];
    char nsz4[4];

    mod = inst->wi_wmod;
    wn_zero(cur8, 8); wn_copy(cur8, inst->wi_mpgs, 4);
    wn_zero(dlt8, 8); wn_copy(dlt8, delta4, 4);
    wn_add(npg8, cur8, dlt8, 8);

    wn_zero(max8, 8);
    if (mod && (mod->wm_max4[3] & 0200) == 0) {
        wn_copy(max8, mod->wm_max4, 4);
        if (max8[2] != 0 || max8[3] != 0) {
            max8[0] = 0377; max8[1] = 0377; max8[2] = 0; max8[3] = 0;
        }
    } else {
        max8[0] = 0377; max8[1] = 0377;
    }

    if (wn_cmpu(npg8, max8, 8) > 0) {
        wn_s32i(out_old4, -1, 4);
        return -1;
    }
    if (wn_eqz(delta4, 4)) {
        wn_copy(out_old4, inst->wi_mpgs, 4);
        return 0;
    }
    wn_shl(nsz4, npg8, 16, 4);
    if (vm_grow(&inst->wi_mem, nsz4) != 0) {
        wn_s32i(out_old4, -1, 4);
        return -1;
    }
    wn_copy(out_old4, inst->wi_mpgs, 4);
    wn_copy(inst->wi_mpgs, npg8, 4);
    return 0;
}

int we_mgro(inst, delta)
struct wr_wins *inst;
int delta;
{
    char d4[4];
    char o4[4];
    if (delta < 0) return -1;
    wn_u32i(d4, delta, 4);
    if (we_mgr4(inst, d4, o4) != 0) return -1;
    return wn_g16(o4);
}

int we_teq(mod, ta, tb)
struct wr_wmod *mod;
int ta;
int tb;
{
    struct wr_ftyp *a;
    struct wr_ftyp *b;
    if (ta < 0 || ta >= mod->wm_ntyp || tb < 0 || tb >= mod->wm_ntyp) return 0;
    if (ta == tb) return 1;
    a = &mod->wm_typ[ta];
    b = &mod->wm_typ[tb];
    if (a->ft_npar != b->ft_npar || a->ft_nres != b->ft_nres) return 0;
    if (a->ft_npar > 0 && c_mcmp(a->ft_par, b->ft_par, a->ft_npar) != 0) {
        return 0;
    }
    if (a->ft_nres > 0 && c_mcmp(a->ft_res, b->ft_res, a->ft_nres) != 0) {
        return 0;
    }
    return 1;
}

int we_fget(out, nloc)
struct wr_frm **out;
int nloc;
{
    char *c_calloc();
    struct wr_frm *f;
    *out = C_NULL;
    if (g_fpsp > 0) {
        g_fpsp--;
        f = g_fpool[g_fpsp];
    } else {
        f = c_calloc(1, sizeof *f);
        if (!f) return WR_EOOM;
        f->fr_stk = c_calloc(8, sizeof *f->fr_stk);
        f->fr_blk = c_calloc(4, sizeof *f->fr_blk);
        if (!f->fr_stk || !f->fr_blk) {
            if (f->fr_stk) c_free(f->fr_stk);
            if (f->fr_blk) c_free(f->fr_blk);
            c_free(f);
            return WR_EOOM;
        }
        f->fr_cstk = 8;
        f->fr_cblk = 4;
    }
    if (nloc > f->fr_cloc) {
        if (f->fr_loc) c_free(f->fr_loc);
        f->fr_loc = c_calloc(nloc, sizeof *f->fr_loc);
        if (!f->fr_loc) {
            f->fr_cloc = 0;
            *out = f;
            return WR_EOOM;
        }
        f->fr_cloc = nloc;
    }
    f->fr_fidx = 0;
    wn_zero(f->fr_pc4, 4);
    f->fr_bd = -1;
    f->fr_sp = 0;
    f->fr_nloc = nloc;
    *out = f;
    return WR_OK;
}

int we_fput(f)
struct wr_frm *f;
{
    if (!f) return 0;
    if (g_fpsp < 32) {
        g_fpool[g_fpsp++] = f;
    } else {
        if (f->fr_stk) c_free(f->fr_stk);
        if (f->fr_loc) c_free(f->fr_loc);
        if (f->fr_blk) c_free(f->fr_blk);
        c_free(f);
    }
    return 0;
}

int we_init(inst, mod)
struct wr_wins *inst;
struct wr_wmod *mod;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    struct wr_sym *shi;
    int snh;
    int syc;
    int i;
    int id;
    int err;
    char slen4[4];
    char cap4[4];
    struct wr_rdr r;
    struct wr_rdr sr;

    shi = inst->wi_himp;
    snh = inst->wi_nhim;
    syc = inst->wi_ychn;
    c_mset(inst, 0, sizeof *inst);
    inst->wi_himp = shi;
    inst->wi_nhim = snh;
    inst->wi_ychn = syc;
    inst->wi_wmod = mod;

    vm_init(&inst->wi_mem);
    wn_copy(inst->wi_mpgs, mod->wm_min4, 4);
    cap4[0] = 0377; cap4[1] = 0377; cap4[2] = 0; cap4[3] = 0;
    if (wn_cmpu(inst->wi_mpgs, cap4, 4) > 0) return WR_EOOM;
    if (!wn_eqz(inst->wi_mpgs, 4)) {
        wn_shl(slen4, inst->wi_mpgs, 16, 4);
        if (vm_grow(&inst->wi_mem, slen4) != 0) return WR_EOOM;
    }

    if (mod->wm_nglb > 0) {
        inst->wi_glb = c_calloc(mod->wm_nglb, sizeof *inst->wi_glb);
        if (!inst->wi_glb) return WR_EOOM;
        c_mcpy(inst->wi_glb, mod->wm_glb,
               mod->wm_nglb * (sizeof *inst->wi_glb));
        inst->wi_nglb = mod->wm_nglb;
    }
    if (mod->wm_ndseg > 0) {
        inst->wi_ddrp = c_calloc(mod->wm_ndseg, 1);
        if (!inst->wi_ddrp) return WR_EOOM;
    }
    if (mod->wm_neseg > 0) {
        inst->wi_edrp = c_calloc(mod->wm_neseg, 1);
        if (!inst->wi_edrp) return WR_EOOM;
    }
    if (mod->wm_tmin > 0) {
        inst->wi_tbl = c_calloc(mod->wm_tmin, sizeof *inst->wi_tbl);
        if (!inst->wi_tbl) return WR_EOOM;
        inst->wi_ntbl = mod->wm_tmin;
        for (i = 0; i < inst->wi_ntbl; i++) inst->wi_tbl[i] = -1;
    }

    wn_u32i(cap4, 8, 4);
    r.rd_vm = &mod->wm_vbyt;
    wn_copy(r.rd_pos4, cap4, 4);
    wn_copy(r.rd_end4, mod->wm_vbyt.vm_sz4, 4);
    while (!wp_eof(&r)) {
        if (wp_rdu8(&r, &id) != 0 || wp_ru32(&r, slen4) != 0) break;
        wn_copy(sr.rd_pos4, r.rd_pos4, 4);
        if (wp_skp4(&r, slen4) != 0) break;
        sr.rd_vm = &mod->wm_vbyt;
        wn_copy(sr.rd_end4, r.rd_pos4, 4);
        err = WR_OK;
        if (id == 11) err = wp_pdat(inst, mod, &sr);
        else if (id == 9) err = wp_pelm(inst, mod, &sr);
        if (err != WR_OK) return err;
    }

    if (mod->wm_strt >= 0) {
        return we_call(inst, mod->wm_strt, C_NULL, 0, C_NULL, 0);
    }
    return WR_OK;
}

int we_free(inst)
struct wr_wins *inst;
{
    int i;
    if (!inst) return 0;
    for (i = 0; i < inst->wi_nfrm; i++) {
        we_fput(inst->wi_frm[i]);
    }
    if (inst->wi_frm) {
        c_free(inst->wi_frm);
        inst->wi_frm = C_NULL;
    }
    inst->wi_nfrm = 0;
    inst->wi_cfrm = 0;
    vm_free(&inst->wi_mem);
    wn_zero(inst->wi_mpgs, 4);
    if (inst->wi_glb) { c_free(inst->wi_glb); inst->wi_glb = C_NULL; }
    inst->wi_nglb = 0;
    if (inst->wi_ddrp) { c_free(inst->wi_ddrp); inst->wi_ddrp = C_NULL; }
    if (inst->wi_edrp) { c_free(inst->wi_edrp); inst->wi_edrp = C_NULL; }
    if (inst->wi_tbl) { c_free(inst->wi_tbl); inst->wi_tbl = C_NULL; }
    inst->wi_ntbl = 0;
    for (i = 0; i < inst->wi_nhim; i++) {
        if (inst->wi_himp[i].sy_mod) c_free(inst->wi_himp[i].sy_mod);
        if (inst->wi_himp[i].sy_nam) c_free(inst->wi_himp[i].sy_nam);
    }
    if (inst->wi_himp) { c_free(inst->wi_himp); inst->wi_himp = C_NULL; }
    inst->wi_nhim = 0;
    return 0;
}
