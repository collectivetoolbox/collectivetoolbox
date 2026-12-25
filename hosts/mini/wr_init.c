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
 * wr_init.c -- Float-free, `vmem_t`-paged WebAssembly instance lifecycle,
 * 64-bit effective-address bounds checker (`we_ea`), structural function-type
 * matcher (`we_teq`), non-control-flow instruction dispatcher (`we_disp`), and
 * disk checkpoint/resume serializer (`we_isav` / `we_ires`).
 */

WR_frm *g_fpool[32];
int g_fpsp;

/*
 * we_ea: compute exact 64-bit unsigned effective address
 * `ea = u32(base4) + u32(off4)` and verify `ea + width <= u32(mem->vm_sz4)`.
 * Prevents `0xFFFFFFFF + 16 -> 15` 32-bit wraparound and 16-bit truncation.
 */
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
    char end8[8];
    char m8[8];

    wn_zero(b8, 8); wn_copy(b8, base4, 4);
    wn_zero(o8, 8); wn_copy(o8, off4, 4);
    wn_zero(w8, 8); wn_u32i(w8, width, 4);
    wn_zero(m8, 8); wn_copy(m8, mem->vm_sz4, 4);

    wn_add(ea8, b8, o8, 8);
    wn_add(end8, ea8, w8, 8);
    if (wn_cmpu(end8, m8, 8) > 0) return -1;
    wn_copy(out4, ea8, 4);
    return 0;
}

/*
 * we_mgr4: grow `inst->wi_mem` by `delta4` 64 KiB pages, enforcing both the
 * wasm32 65,535-page (`< 4 GiB`) ceiling and `mod->wm_max4` (when `wm_hmax`).
 * Writes previous page count (or `-1` on failure) into `out_old4`.
 */
int we_mgr4(inst, delta4, out_old4)
WR_wins *inst;
char *delta4;
char *out_old4;
{
    WR_wmod *mod;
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
    if (mod && mod->wm_hmax) {
        wn_copy(max8, mod->wm_max4, 4);
        /* Cap at 65535 pages so byte size fits in 32-bit `vm_sz4`. */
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

/* we_mgro: `int` wrapper around `we_mgr4` returning old page count or `-1`. */
int we_mgro(inst, delta)
WR_wins *inst;
int delta;
{
    char d4[4];
    char o4[4];
    if (delta < 0) return -1;
    wn_u32i(d4, delta, 4);
    if (we_mgr4(inst, d4, o4) != 0) return -1;
    return wn_g16(o4);
}

/* we_teq: return `1` iff function types `ta` and `tb` are structurally equal. */
int we_teq(mod, ta, tb)
WR_wmod *mod;
int ta;
int tb;
{
    WR_ftyp *a;
    WR_ftyp *b;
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

/* we_fget: borrow an execution frame from `g_fpool` with `>= nloc` locals. */
int we_fget(out, nloc)
WR_frm **out;
int nloc;
{
    char *c_calloc();
    WR_frm *f;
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

/* we_fput: return execution frame `f` to `g_fpool` (or free if full). */
int we_fput(f)
WR_frm *f;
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

/* we_init: instantiate parsed module `mod` into `inst`, preserving host imports. */
int we_init(inst, mod)
WR_wins *inst;
WR_wmod *mod;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    WR_himp *saved_hi;
    int saved_nh;
    int saved_ch;
    int saved_yc;
    int i;
    int id;
    int err;
    char min8[4];
    char slen4[4];
    char send4[4];
    char msz4[4];
    char cap4[4];
    WR_rdr r;
    WR_rdr sr;

    saved_hi = inst->wi_himp;
    saved_nh = inst->wi_nhim;
    saved_ch = inst->wi_chim;
    saved_yc = inst->wi_ychn;
    c_mset(inst, 0, sizeof *inst);
    inst->wi_himp = saved_hi;
    inst->wi_nhim = saved_nh;
    inst->wi_chim = saved_ch;
    inst->wi_ychn = saved_yc;
    inst->wi_wmod = mod;

    vm_init(&inst->wi_mem);
    wn_copy(inst->wi_mpgs, mod->wm_min4, 4);
    cap4[0] = 0377; cap4[1] = 0377; cap4[2] = 0; cap4[3] = 0;
    if (wn_cmpu(inst->wi_mpgs, cap4, 4) > 0) return WR_EOOM;
    if (!wn_eqz(inst->wi_mpgs, 4)) {
        wn_shl(msz4, inst->wi_mpgs, 16, 4);
        if (vm_grow(&inst->wi_mem, msz4) != 0) return WR_EOOM;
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

    wn_u32i(min8, 8, 4);
    r.rd_vm = &mod->wm_vbyt;
    wn_copy(r.rd_pos4, min8, 4);
    wn_copy(r.rd_end4, mod->wm_vbyt.vm_sz4, 4);
    while (!wp_eof(&r)) {
        if (wp_rdu8(&r, &id) != 0 || wp_ru32(&r, slen4) != 0) break;
        wn_copy(sr.rd_pos4, r.rd_pos4, 4);
        if (wp_skp4(&r, slen4) != 0) break;
        wn_copy(send4, r.rd_pos4, 4);
        sr.rd_vm = &mod->wm_vbyt;
        wn_copy(sr.rd_end4, send4, 4);
        err = WR_OK;
        if (id == 11) err = wp_pdat(inst, mod, &sr);
        else if (id == 9) err = wp_pelm(inst, mod, &sr);
        if (err != WR_OK) return err;
    }

    if (mod->wm_hstr) {
        return we_call(inst, mod->wm_strt, C_NULL, 0, C_NULL, 0);
    }
    return WR_OK;
}

/* we_free: release all heap buffers, active frames, and `vmem_t` shards. */
int we_free(inst)
WR_wins *inst;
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
        if (inst->wi_himp[i].hi_mod) c_free(inst->wi_himp[i].hi_mod);
        if (inst->wi_himp[i].hi_nam) c_free(inst->wi_himp[i].hi_nam);
    }
    if (inst->wi_himp) { c_free(inst->wi_himp); inst->wi_himp = C_NULL; }
    inst->wi_nhim = 0;
    inst->wi_chim = 0;
    return 0;
}

/* we_disp: dispatch memory, table, const, integer, ref, and `0xFC`/`0xFD` ops. */
int we_disp(inst, rp, f, op)
WR_wins *inst;
WR_rdr *rp;
WR_frm *f;
int op;
{
    char *c_mcpy();
    int al;
    int idx;
    int w;
    int err;
    char off4[4];
    char ea4[4];
    char buf[8];
    WR_val a;
    WR_val b;
    WR_val v;

    if (op == 045) { /* table.get */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(a.vl_b, &idx) || idx >= inst->wi_ntbl) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, inst->wi_tbl[idx], 4);
        return we_push(f, &v);
    }
    if (op == 046) { /* table.set */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(a.vl_b, &idx) || idx >= inst->wi_ntbl) return WR_ETRAP;
        inst->wi_tbl[idx] = wn_isneg(b.vl_b, 4) ? -1 : wn_g16(b.vl_b);
        return WR_OK;
    }
    if (op >= 050 && op <= 065) { /* integer loads 0x28..0x35 (reject 052/053 float!) */
        if (op == 052 || op == 053) return WR_EINV;
        if (wp_rmem(rp, &al, off4) != 0) return WR_ETRAP;
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 050 || op == 064 || op == 065) w = 4;
        else if (op == 051) w = 8;
        else if (op == 054 || op == 055 || op == 060 || op == 061) w = 1;
        else w = 2;
        if (we_ea(&inst->wi_mem, a.vl_b, off4, w, ea4) != 0 ||
            vm_rd(&inst->wi_mem, ea4, buf, w) != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        if (op == 050 || op == 055 || op == 057) {
            v.vl_typ = WR_TI32;
            c_mcpy(v.vl_b, buf, w);
        } else if (op == 054 || op == 056) {
            v.vl_typ = WR_TI32;
            wn_exts(v.vl_b, buf, w, 4);
        } else if (op == 051 || op == 061 || op == 063 || op == 065) {
            v.vl_typ = WR_TI64;
            c_mcpy(v.vl_b, buf, w);
        } else {
            v.vl_typ = WR_TI64;
            wn_exts(v.vl_b, buf, w, 8);
        }
        return we_push(f, &v);
    }
    if (op >= 066 && op <= 076) { /* integer stores 0x36..0x3E (reject 070/071 float!) */
        if (op == 070 || op == 071) return WR_EINV;
        if (wp_rmem(rp, &al, off4) != 0) return WR_ETRAP;
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (op == 066 || op == 076) w = 4;
        else if (op == 067) w = 8;
        else if (op == 072 || op == 074) w = 1;
        else w = 2;
        if (we_ea(&inst->wi_mem, a.vl_b, off4, w, ea4) != 0 ||
            vm_wr(&inst->wi_mem, ea4, b.vl_b, w) != 0) return WR_ETRAP;
        return WR_OK;
    }
    if (op == 077) { /* memory.size */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_copy(v.vl_b, inst->wi_mpgs, 4);
        return we_push(f, &v);
    }
    if (op == 0100) { /* memory.grow */
        if (wp_rulb(rp, &al) != 0 || al != 0) return WR_ETRAP;
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        we_mgr4(inst, a.vl_b, v.vl_b);
        return we_push(f, &v);
    }
    if (op == 0101) { /* i32.const */
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        if (wp_r32l(rp, v.vl_b) != 0) return WR_ETRAP;
        return we_push(f, &v);
    }
    if (op == 0102) { /* i64.const */
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI64;
        if (wp_r64l(rp, v.vl_b) != 0) return WR_ETRAP;
        return we_push(f, &v);
    }
    if ((op >= 0105 && op <= 0117) || (op >= 0147 && op <= 0170) ||
        op == 0300 || op == 0301) {
        return wo_i32(f, op);
    }
    if ((op >= 0120 && op <= 0132) || (op >= 0171 && op <= 0212) ||
        (op >= 0302 && op <= 0304)) {
        return wo_i64(f, op);
    }
    if (op == 0247 || op == 0254 || op == 0255) {
        return wo_conv(f, op);
    }
    if (op == 0320) { /* ref.null */
        if (wp_ru32(rp, off4) != 0) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, -1, 4);
        return we_push(f, &v);
    }
    if (op == 0321) { /* ref.is_null */
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, wn_isneg(a.vl_b, 4) ? 1 : 0, 4);
        return we_push(f, &v);
    }
    if (op == 0322) { /* ref.func */
        if (wp_rulb(rp, &idx) != 0 || idx < 0 ||
            idx >= inst->wi_wmod->wm_nfnc) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, idx, 4);
        return we_push(f, &v);
    }
    if (op == 0323) { /* ref.eq */
        if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        wn_zero(v.vl_b, 16);
        v.vl_typ = WR_TI32;
        wn_s32i(v.vl_b, wn_eq(a.vl_b, b.vl_b, 4), 4);
        return we_push(f, &v);
    }
    if (op == 0324) { /* ref.as_non_null */
        if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (wn_isneg(a.vl_b, 4)) return WR_ETRAP;
        return we_push(f, &a);
    }
    if (op == 0374) return wx_xfc(inst, rp, f);
    if (op == 0375) {
        err = ws_simd(&inst->wi_mem, rp, f);
        return err;
    }
    return WR_EINV;
}
