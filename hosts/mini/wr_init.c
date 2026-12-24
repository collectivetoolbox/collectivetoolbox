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
 * wr_init.c -- Instance lifecycle and function dispatch (split from wr_exec.c
 * to stay comfortably inside UNIX V4/V5 /lib/c0 symbol table limits).
 */

WR_frm *g_fpool[32];
int g_fpsp;

/* we_mgro: grow `inst->wi_mem` by `delta` 64 KB pages (returns old pages or -1). */
int we_mgro(inst, delta)
WR_wins *inst;
int delta;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    int oldp;  /* old page count */
    int newp;  /* new page count */
    int newsz; /* new byte size (65536 * newp) */
    int sz;    /* native int byte width (no #ifdef) */
    char *nm;  /* new zeroed memory buffer */
    sz = sizeof sz;
    if (sz < 4) return -1; /* 16-bit PDP-11 cannot allocate >= 64 KB page */
    oldp = inst->wi_msz >> 16;
    if (delta == 0) return oldp;
    if (delta < 0) return -1;
    newp = oldp + delta;
    if (newp < oldp) return -1;
    newsz = newp << 16;
    if (newsz <= inst->wi_msz) return -1;
    nm = c_calloc(1, newsz);
    if (!nm) return -1;
    if (inst->wi_msz > 0 && inst->wi_mem) {
        c_mcpy(nm, inst->wi_mem, inst->wi_msz);
        c_free(inst->wi_mem);
    }
    inst->wi_mem = nm;
    inst->wi_msz = newsz;
    wn_u32i(inst->wi_msz4, newsz, 4);
    return oldp;
}

/* we_fget: borrow an execution frame with at least `nloc` locals. */
int we_fget(out, nloc)
WR_frm **out;
int nloc;
{
    char *c_calloc();
    WR_frm *f; /* borrowed or newly allocated frame */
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

/* we_exec: dispatch call to function `fidx` (host import or defined function). */
int we_exec(inst, fidx, args, argc, results, res_c)
WR_wins *inst;
int fidx;
WR_val *args;
int argc;
WR_val *results;
int res_c;
{
    WR_wmod *mod;  /* owning module */
    WR_imp *imp;   /* import descriptor */
    WR_himp *hi;   /* registered host import */
    WR_fdef *fn;   /* defined function metadata */
    WR_ftyp *ft;   /* function signature */
    WR_frm *f;     /* borrowed execution frame */
    int i;         /* host import loop index */
    int err;       /* return status code */
    int (*hfn)();  /* local function pointer for V4/V5 indirect call */

    mod = inst->wi_wmod;
    if (fidx < mod->wm_nif) {
        imp = &mod->wm_imp[fidx];
        for (i = 0; i < inst->wi_nhim; i++) {
            hi = &inst->wi_himp[i];
            if (c_scmp(hi->hi_mod, imp->im_mod) == 0 &&
                c_scmp(hi->hi_nam, imp->im_nam) == 0) {
                hfn = hi->hi_fn;
                return (*hfn)(inst, args, argc, results, res_c);
            }
        }
        return WR_ENF;
    }
    fn = &mod->wm_fnc[fidx];
    ft = &mod->wm_typ[fn->fd_tidx];
    err = we_fget(&f, fn->fd_nloc);
    if (err != WR_OK) {
        we_fput(f);
        return err;
    }
    err = we_inner(inst, fn, ft, args, argc, results, res_c, f);
    we_fput(f);
    return err;
}

/* we_init: instantiate parsed module `mod` into `inst`, preserving host imports. */
int we_init(inst, mod)
WR_wins *inst;
WR_wmod *mod;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    WR_himp *saved_hi; /* preserved host imports */
    int saved_nh;      /* preserved host import count */
    int saved_ch;      /* preserved host import capacity */
    int i;             /* loop index */
    int pages;         /* initial linear memory pages */
    int msz;           /* initial linear memory byte size */
    WR_rdr r;          /* module section cursor */
    WR_rdr sr;         /* section sub-reader */
    int id;            /* section id */
    int slen;          /* section byte length */
    char *send;        /* section end pointer */

    saved_hi = inst->wi_himp;
    saved_nh = inst->wi_nhim;
    saved_ch = inst->wi_chim;
    c_mset(inst, 0, sizeof *inst);
    inst->wi_himp = saved_hi;
    inst->wi_nhim = saved_nh;
    inst->wi_chim = saved_ch;
    inst->wi_wmod = mod;
    inst->wi_ttag = -1;

    pages = (mod->wm_minp > 1) ? mod->wm_minp : 1;
    if ((sizeof pages) >= 4) {
        msz = pages << 16;
    } else {
        msz = 512; /* 16-bit PDP-11 initial linear memory (grows on demand) */
    }
    if (msz <= 0) msz = 512;
    inst->wi_mem = c_calloc(1, msz);
    if (!inst->wi_mem) return WR_EOOM;
    inst->wi_msz = msz;
    wn_u32i(inst->wi_msz4, msz, 4);

    if (mod->wm_nglb > 0) {
        inst->wi_glb = c_calloc(mod->wm_nglb, sizeof *inst->wi_glb);
        if (!inst->wi_glb) return WR_EOOM;
        c_mcpy(inst->wi_glb, mod->wm_glb, mod->wm_nglb * (sizeof *inst->wi_glb));
        inst->wi_nglb = mod->wm_nglb;
    }
    if (mod->wm_ndseg > 0) {
        inst->wi_ddrp = c_calloc(mod->wm_ndseg, 1);
    }
    if (mod->wm_neseg > 0) {
        inst->wi_edrp = c_calloc(mod->wm_neseg, 1);
    }
    if (mod->wm_tmin > 0) {
        inst->wi_tbl = c_calloc(mod->wm_tmin, sizeof *inst->wi_tbl);
        if (!inst->wi_tbl) return WR_EOOM;
        inst->wi_ntbl = mod->wm_tmin;
        for (i = 0; i < inst->wi_ntbl; i++) inst->wi_tbl[i] = -1;
    }

    r.rd_p = mod->wm_byt + 8;
    r.rd_end = mod->wm_byt + mod->wm_blen;
    while (r.rd_p < r.rd_end) {
        if (wp_rdu8(&r, &id) != 0 || wp_rulb(&r, &slen) != 0) break;
        send = r.rd_p + slen;
        sr.rd_p = r.rd_p;
        sr.rd_end = send;
        if (id == WR_SDATA) wp_pdat(inst, mod, &sr);
        if (id == WR_SELEM) wp_pelm(inst, mod, &sr);
        r.rd_p = send;
    }

    if (mod->wm_hstr) {
        return we_exec(inst, mod->wm_strt, C_NULL, 0, C_NULL, 0);
    }
    return WR_OK;
}

/* we_free: release all heap buffers owned by `inst`. */
int we_free(inst)
WR_wins *inst;
{
    int i; /* host import loop index */
    if (inst->wi_mem) { c_free(inst->wi_mem); inst->wi_mem = C_NULL; }
    inst->wi_msz = 0;
    if (inst->wi_glb) { c_free(inst->wi_glb); inst->wi_glb = C_NULL; }
    if (inst->wi_ddrp) { c_free(inst->wi_ddrp); inst->wi_ddrp = C_NULL; }
    if (inst->wi_edrp) { c_free(inst->wi_edrp); inst->wi_edrp = C_NULL; }
    if (inst->wi_tbl) { c_free(inst->wi_tbl); inst->wi_tbl = C_NULL; }
    for (i = 0; i < inst->wi_nhim; i++) {
        if (inst->wi_himp[i].hi_mod) c_free(inst->wi_himp[i].hi_mod);
        if (inst->wi_himp[i].hi_nam) c_free(inst->wi_himp[i].hi_nam);
    }
    if (inst->wi_himp) { c_free(inst->wi_himp); inst->wi_himp = C_NULL; }
    inst->wi_nhim = 0;
    inst->wi_chim = 0;
    return 0;
}

/* we_call: public entry point to invoke function `fidx` on `inst`. */
int we_call(inst, fidx, args, argc, results, res_c)
WR_wins *inst;
int fidx;
WR_val *args;
int argc;
WR_val *results;
int res_c;
{
    return we_exec(inst, fidx, args, argc, results, res_c);
}


/* we_disp: dispatch memory, const, numeric, ref, and prefixed opcodes. */
int we_disp(inst, rp, f, op)
WR_wins *inst;
WR_rdr *rp;
WR_frm *f;
int op;
{
    char *c_mcpy();
    int t1;   /* scratch: align/type/old pages */
    int t2;   /* scratch: offset/index */
    int t3;   /* scratch: effective address */
    int t4;   /* scratch: width / status code */
    WR_val a; /* popped operand a */
    WR_val b; /* popped operand b */
    WR_val v; /* pushed result */
    if (op >= 050 && op <= 065) { /* loads 0x28..0x35 */
            if (wp_rulb(rp, &t1) != 0 || wp_rulb(rp, &t2) != 0) return WR_ETRAP;
            if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
            t3 = wn_g16(a.vl_b) + t2;
            if (op == 050 || op == 052) t4 = 4;
            else if (op == 051 || op == 053) t4 = 8;
            else if (op == 054 || op == 055 || op == 060 || op == 061) t4 = 1;
            else if (op == 056 || op == 057 || op == 062 || op == 063) t4 = 2;
            else t4 = 4;
            if (t3 < 0 || t3 + t4 > inst->wi_msz) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            if (op == 050 || op == 055 || op == 057) {
                v.vl_typ = WR_TI32;
                c_mcpy(v.vl_b, inst->wi_mem + t3, t4);
            } else if (op == 054 || op == 056) {
                v.vl_typ = WR_TI32;
                wn_exts(v.vl_b, inst->wi_mem + t3, t4, 4);
            } else if (op == 051 || op == 061 || op == 063 || op == 065) {
                v.vl_typ = WR_TI64;
                c_mcpy(v.vl_b, inst->wi_mem + t3, t4);
            } else if (op == 060 || op == 062 || op == 064) {
                v.vl_typ = WR_TI64;
                wn_exts(v.vl_b, inst->wi_mem + t3, t4, 8);
            } else if (op == 052) {
                v.vl_typ = WR_TF32;
                c_mcpy(v.vl_b, inst->wi_mem + t3, 4);
            } else {
                v.vl_typ = WR_TF64;
                c_mcpy(v.vl_b, inst->wi_mem + t3, 8);
            }
            wf_push(f, &v);
        } else if (op >= 066 && op <= 076) { /* stores 0x36..0x3E */
            if (wp_rulb(rp, &t1) != 0 || wp_rulb(rp, &t2) != 0) return WR_ETRAP;
            if (wf_pop(f, &b) != WR_OK || wf_pop(f, &a) != WR_OK) return WR_ETRAP;
            t3 = wn_g16(a.vl_b) + t2;
            if (op == 066 || op == 070 || op == 076) t4 = 4;
            else if (op == 067 || op == 071) t4 = 8;
            else if (op == 072 || op == 074) t4 = 1;
            else t4 = 2;
            if (t3 < 0 || t3 + t4 > inst->wi_msz) return WR_ETRAP;
            c_mcpy(inst->wi_mem + t3, b.vl_b, t4);
        } else if (op == 077) { /* memory.size */
            if (wp_rdu8(rp, &t1) != 0) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, ((sizeof t1) >= 4) ? (inst->wi_msz >> 16) : 1, 4);
            wf_push(f, &v);
        } else if (op == 0100) { /* memory.grow */
            if (wp_rdu8(rp, &t1) != 0) return WR_ETRAP;
            if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
            t1 = we_mgro(inst, wn_g16(a.vl_b));
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, t1, 4);
            wf_push(f, &v);
        } else if (op == 0101) { /* i32.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            if (wp_r32l(rp, v.vl_b) != 0) return WR_ETRAP;
            wf_push(f, &v);
        } else if (op == 0102) { /* i64.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI64;
            if (wp_r64l(rp, v.vl_b) != 0) return WR_ETRAP;
            wf_push(f, &v);
        } else if (op == 0103) { /* f32.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TF32;
            if (wp_rf32(rp, v.vl_b) != 0) return WR_ETRAP;
            wf_push(f, &v);
        } else if (op == 0104) { /* f64.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TF64;
            if (wp_rf64(rp, v.vl_b) != 0) return WR_ETRAP;
            wf_push(f, &v);
        } else if ((op >= 0105 && op <= 0117) || (op >= 0147 && op <= 0170) ||
                   op == 0300 || op == 0301) {
            t4 = wo_i32(f, op);
            if (t4 != WR_OK) return t4;
        } else if ((op >= 0120 && op <= 0132) || (op >= 0171 && op <= 0212) ||
                   (op >= 0302 && op <= 0304)) {
            t4 = wo_i64(f, op);
            if (t4 != WR_OK) return t4;
        } else if (op == 0247 || op == 0254 || op == 0255) {
            t4 = wo_conv(f, op);
            if (t4 != WR_OK) return t4;
        } else if ((op >= 0133 && op <= 0146) || (op >= 0213 && op <= 0246) ||
                   (op >= 0250 && op <= 0277)) {
            t4 = wf_op(f, op);
            if (t4 != WR_OK) return t4;
        } else if (op == 0320) { /* ref.null */
            if (wp_rdu8(rp, &t1) != 0) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, -1, 4);
            wf_push(f, &v);
        } else if (op == 0321) { /* ref.is_null */
            if (wf_pop(f, &a) != WR_OK) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, (wn_g16(a.vl_b) < 0) ? 1 : 0, 4);
            wf_push(f, &v);
        } else if (op == 0322) { /* ref.func */
            if (wp_rulb(rp, &t2) != 0) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, t2, 4);
            wf_push(f, &v);
        } else if (op == 0374) { /* 0xFC */
            t4 = wx_xfc(inst, rp, f);
            if (t4 != WR_OK) return t4;
        } else if (op == 0375) { /* 0xFD SIMD */
            t4 = ws_simd(inst, rp, f);
            if (t4 != WR_OK) return t4;
        } else if (op == 0376) { /* 0xFE atomics */
            t4 = wx_xfe(inst, rp, f);
            if (t4 != WR_OK) return t4;
        } else {
            return WR_EINV;
        }
    return WR_OK;
}
