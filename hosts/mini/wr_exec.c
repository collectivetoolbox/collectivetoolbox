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
 * wr_exec.c -- Pure pre-ANSI K&R C WebAssembly interpreter loop, frame pool,
 * and instance lifecycle (we_init, we_free, we_call, we_exec).
 * Compiles cleanly on both modern GCC and 1973/1974 UNIX V4/V5 /bin/cc.
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   we_init - instantiate WR_wmod into WR_wins
 *   we_free - release WR_wins heap buffers
 *   we_call - invoke function by index with args/results
 *   we_exec - internal recursive function dispatcher
 *   we_mgro - grow instance linear memory by `delta` 64 KB pages
 */

static WR_frm *g_fpool[32];
static int g_fpsp;

/* we_push: push WR_val `*v` onto frame `f`'s operand stack. */
int we_push(f, v)
WR_frm *f;
WR_val *v;
{
    char *c_mcpy();
    if (f->fr_sp >= f->fr_cstk) return WR_ETRAP;
    c_mcpy(&f->fr_stk[f->fr_sp], v, sizeof *v);
    f->fr_sp++;
    return WR_OK;
}

/* we_pop: pop top WR_val from frame `f`'s operand stack into `*out`. */
int we_pop(f, out)
WR_frm *f;
WR_val *out;
{
    char *c_mcpy();
    if (f->fr_sp <= 0) return WR_ETRAP;
    f->fr_sp--;
    c_mcpy(out, &f->fr_stk[f->fr_sp], sizeof *out);
    return WR_OK;
}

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
    char *nm;  /* new zeroed memory buffer */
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
        f->fr_stk = c_calloc(WR_MXSTK, sizeof *f->fr_stk);
        f->fr_blk = c_calloc(WR_MXBLK, sizeof *f->fr_blk);
        if (!f->fr_stk || !f->fr_blk) {
            if (f->fr_stk) c_free(f->fr_stk);
            if (f->fr_blk) c_free(f->fr_blk);
            c_free(f);
            return WR_EOOM;
        }
        f->fr_cstk = WR_MXSTK;
        f->fr_cblk = WR_MXBLK;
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

/* we_inner: main bytecode interpreter loop for `fn` on `inst` using frame `f`. */
int we_inner(inst, fn, ft, args, argc, results, res_c, f)
WR_wins *inst;
WR_fdef *fn;
WR_ftyp *ft;
WR_val *args;
int argc;
WR_val *results;
int res_c;
WR_frm *f;
{
    char *c_mcpy();
    char *c_mset();
    WR_wmod *mod;  /* owning module */
    WR_rdr r;      /* instruction cursor */
    WR_rdr sr;     /* saved cursor for br_table / try scanning */
    WR_blk *blks;  /* block stack pointer (f->fr_blk) */
    int bd;        /* block depth (-1 when at top level) */
    int i;         /* loop index */
    int op;        /* current opcode */
    int bt;        /* block type immediate */
    int pc;        /* block/call param count */
    int rc;        /* block/call result count */
    int fe;        /* found_else flag */
    int d;         /* branch depth */
    int ti;        /* target block index */
    int ar;        /* arity copied across branch */
    int bcnt;      /* br_table entry count */
    int idx;       /* local/global/func/table/br_table index */
    int defd;      /* br_table default depth */
    int found;     /* br_table target found */
    int td;        /* br_table depth entry */
    int tfi;       /* call_indirect resolved func index */
    int tbli;      /* call_indirect table index */
    int al;        /* memarg alignment */
    int off;       /* memarg offset */
    int addr;      /* effective linear-memory address */
    int nb;        /* memory access width */
    int res_tag;   /* scan_to_catch result */
    int ctag;      /* caught tag index */
    int caught;    /* 1 if exception caught */
    int err;       /* call/opcode error code */
    int oldp;      /* memory.grow old pages */
    int tc;        /* select t type count */
    WR_val a;      /* popped operand a */
    WR_val b;      /* popped operand b */
    WR_val c;      /* popped operand c */
    WR_val v;      /* temporary WR_val */
    WR_val tmp[WR_MXRES]; /* branch/return value buffer */
    WR_val cargs[64];     /* call argument buffer */
    WR_val cres[WR_MXRES];/* call result buffer */
    WR_ftyp *cft;         /* callee function signature */
    WR_fdef *cfn;         /* callee function definition */
    int (*hfn)();         /* host function callback pointer */

    mod = inst->wi_mod;
    blks = f->fr_blk;
    bd = -1;
    if (fn->fd_nloc > 0) {
        c_mset(f->fr_loc, 0, fn->fd_nloc * (sizeof *f->fr_loc));
    }
    for (i = 0; i < argc && i < fn->fd_nloc; i++) {
        c_mcpy(&f->fr_loc[i], &args[i], sizeof *args);
    }
    r.rd_p = fn->fd_code;
    r.rd_end = fn->fd_code + fn->fd_clen;

    while (r.rd_p < r.rd_end) {
        if (wp_rdu8(&r, &op) != 0) break;
        if (op == 000) return WR_ETRAP; /* unreachable */
        else if (op == 001) continue;   /* nop */
        else if (op == 002 || op == 003) { /* block / loop */
            if (wp_rslb(&r, &bt) != 0) return WR_ETRAP;
            wx_btin(mod, bt, &pc, &rc);
            bd++;
            if (bd >= f->fr_cblk) return WR_ETRAP;
            blks[bd].bk_typ = op;
            blks[bd].bk_sp = f->fr_sp - pc;
            blks[bd].bk_ari = (op == 003) ? pc : rc;
            blks[bd].bk_ear = rc;
            blks[bd].bk_cnt = r.rd_p;
        } else if (op == 004) { /* if */
            if (wp_rslb(&r, &bt) != 0) return WR_ETRAP;
            wx_btin(mod, bt, &pc, &rc);
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            if (!wn_eqz(a.vl_b, 4)) {
                bd++;
                if (bd >= f->fr_cblk) return WR_ETRAP;
                blks[bd].bk_typ = 004;
                blks[bd].bk_sp = f->fr_sp - pc;
                blks[bd].bk_ari = rc;
                blks[bd].bk_ear = rc;
                blks[bd].bk_cnt = r.rd_p;
            } else {
                if (wx_send(&r, &fe) != 0) return WR_ETRAP;
                if (fe) {
                    bd++;
                    if (bd >= f->fr_cblk) return WR_ETRAP;
                    blks[bd].bk_typ = 004;
                    blks[bd].bk_sp = f->fr_sp - pc;
                    blks[bd].bk_ari = rc;
                    blks[bd].bk_ear = rc;
                    blks[bd].bk_cnt = r.rd_p;
                }
            }
        } else if (op == 005) { /* else */
            if (bd < 0) return WR_ETRAP;
            if (wx_send(&r, C_NULL) != 0) return WR_ETRAP;
            bd--;
        } else if (op == 013) { /* end */
            if (bd < 0) goto done;
            bd--;
        } else if (op == 014 || op == 015) { /* br / br_if */
            if (wp_rulb(&r, &d) != 0) return WR_ETRAP;
            if (op == 015) {
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                if (wn_eqz(a.vl_b, 4)) continue;
            }
            if (d > bd) goto done;
            ti = bd - d;
            ar = blks[ti].bk_ari;
            for (i = ar - 1; i >= 0; i--) {
                if (we_pop(f, &tmp[i]) != WR_OK) return WR_ETRAP;
            }
            f->fr_sp = blks[ti].bk_sp;
            for (i = 0; i < ar; i++) we_push(f, &tmp[i]);
            if (blks[ti].bk_typ == 003) {
                r.rd_p = blks[ti].bk_cnt;
                bd = ti;
            } else {
                sr.rd_p = blks[ti].bk_cnt;
                sr.rd_end = r.rd_end;
                if (wx_snes(&sr, 1) != 0) return WR_ETRAP;
                r.rd_p = sr.rd_p;
                bd = ti - 1;
            }
        } else if (op == 016) { /* br_table */
            if (wp_rulb(&r, &bcnt) != 0) return WR_ETRAP;
            sr.rd_p = r.rd_p;
            sr.rd_end = r.rd_end;
            for (i = 0; i < bcnt; i++) {
                if (wp_rulb(&sr, &td) != 0) return WR_ETRAP;
            }
            if (wp_rulb(&sr, &defd) != 0) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            idx = wn_g16(a.vl_b);
            if (idx < 0 || idx >= bcnt) d = defd;
            else {
                found = 0;
                for (i = 0; i < bcnt; i++) {
                    if (wp_rulb(&r, &td) != 0) return WR_ETRAP;
                    if (i == idx) { d = td; found = 1; }
                }
                if (!found) d = defd;
            }
            r.rd_p = sr.rd_p;
            if (d > bd) goto done;
            ti = bd - d;
            ar = blks[ti].bk_ari;
            for (i = ar - 1; i >= 0; i--) {
                if (we_pop(f, &tmp[i]) != WR_OK) return WR_ETRAP;
            }
            f->fr_sp = blks[ti].bk_sp;
            for (i = 0; i < ar; i++) we_push(f, &tmp[i]);
            if (blks[ti].bk_typ == 003) {
                r.rd_p = blks[ti].bk_cnt;
                bd = ti;
            } else {
                sr.rd_p = blks[ti].bk_cnt;
                sr.rd_end = r.rd_end;
                if (wx_snes(&sr, 1) != 0) return WR_ETRAP;
                r.rd_p = sr.rd_p;
                bd = ti - 1;
            }
        } else if (op == 017) { /* return */
            goto done;
        } else if (op == 020 || op == 021) { /* call / call_indirect */
            if (op == 020) {
                if (wp_rulb(&r, &idx) != 0) return WR_ETRAP;
            } else {
                if (wp_rulb(&r, &idx) != 0 || wp_rulb(&r, &tbli) != 0) return WR_ETRAP;
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                tfi = wn_g16(a.vl_b);
                if (tfi < 0 || tfi >= inst->wi_ntbl) return WR_ETRAP;
                idx = inst->wi_tbl[tfi];
                if (idx < 0 || idx >= mod->wm_nfnc) return WR_ETRAP;
            }
            if (idx < 0 || idx >= mod->wm_nfnc) return WR_ETRAP;
            cfn = &mod->wm_fnc[idx];
            cft = &mod->wm_typ[cfn->fd_tidx];
            for (i = cft->ft_npar - 1; i >= 0; i--) {
                if (we_pop(f, &cargs[i]) != WR_OK) return WR_ETRAP;
            }
            err = we_exec(inst, idx, cargs, cft->ft_npar, cres, cft->ft_nres);
            if (err == WR_ETHRW) goto do_throw;
            if (err != WR_OK) return err;
            for (i = 0; i < cft->ft_nres; i++) we_push(f, &cres[i]);
        } else if (op == 006) { /* try */
            if (wp_rslb(&r, &bt) != 0) return WR_ETRAP;
            wx_btin(mod, bt, &pc, &rc);
            bd++;
            if (bd >= f->fr_cblk) return WR_ETRAP;
            blks[bd].bk_typ = 006;
            blks[bd].bk_sp = f->fr_sp - pc;
            blks[bd].bk_ari = rc;
            blks[bd].bk_ear = rc;
            blks[bd].bk_cnt = r.rd_p;
        } else if (op == 010) { /* throw */
            if (wp_rulb(&r, &ctag) != 0) return WR_ETRAP;
            if (ctag < 0 || ctag >= mod->wm_ntag) return WR_ETRAP;
            cft = &mod->wm_typ[mod->wm_tag[ctag]];
            inst->wi_ttag = ctag;
            inst->wi_ntvl = cft->ft_npar;
            for (i = cft->ft_npar - 1; i >= 0; i--) {
                if (we_pop(f, &inst->wi_tval[i]) != WR_OK) return WR_ETRAP;
            }
            goto do_throw;
        } else if (op == 011) { /* rethrow */
            if (wp_rulb(&r, &d) != 0) return WR_ETRAP;
            goto do_throw;
        } else if (op == 032) { /* drop */
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        } else if (op == 033 || op == 034) { /* select / select t */
            if (op == 034) {
                if (wp_rulb(&r, &tc) != 0) return WR_ETRAP;
                if (tc < 0 || r.rd_p + tc > r.rd_end) return WR_ETRAP;
                r.rd_p = r.rd_p + tc;
            }
            if (we_pop(f, &c) != WR_OK || we_pop(f, &b) != WR_OK ||
                we_pop(f, &a) != WR_OK) return WR_ETRAP;
            we_push(f, wn_eqz(c.vl_b, 4) ? &b : &a);
        } else if (op == 040) { /* local.get */
            if (wp_rulb(&r, &idx) != 0 || idx >= f->fr_nloc) return WR_ETRAP;
            we_push(f, &f->fr_loc[idx]);
        } else if (op == 041) { /* local.set */
            if (wp_rulb(&r, &idx) != 0 || idx >= f->fr_nloc) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            c_mcpy(&f->fr_loc[idx], &a, sizeof a);
        } else if (op == 042) { /* local.tee */
            if (wp_rulb(&r, &idx) != 0 || idx >= f->fr_nloc) return WR_ETRAP;
            if (f->fr_sp <= 0) return WR_ETRAP;
            c_mcpy(&f->fr_loc[idx], &f->fr_stk[f->fr_sp - 1], sizeof a);
        } else if (op == 043) { /* global.get */
            if (wp_rulb(&r, &idx) != 0 || idx >= inst->wi_nglb) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = inst->wi_glb[idx].gb_typ;
            c_mcpy(v.vl_b, inst->wi_glb[idx].gb_val, 16);
            we_push(f, &v);
        } else if (op == 044) { /* global.set */
            if (wp_rulb(&r, &idx) != 0 || idx >= inst->wi_nglb) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            c_mcpy(inst->wi_glb[idx].gb_val, a.vl_b, 16);
        } else if (op >= 050 && op <= 065) { /* loads 0x28..0x35 */
            if (wp_rulb(&r, &al) != 0 || wp_rulb(&r, &off) != 0) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            addr = wn_g16(a.vl_b) + off;
            if (op == 050 || op == 052) nb = 4;
            else if (op == 051 || op == 053) nb = 8;
            else if (op == 054 || op == 055 || op == 060 || op == 061) nb = 1;
            else if (op == 056 || op == 057 || op == 062 || op == 063) nb = 2;
            else nb = 4;
            if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            if (op == 050 || op == 055 || op == 057) {
                v.vl_typ = WR_TI32;
                c_mcpy(v.vl_b, inst->wi_mem + addr, nb);
            } else if (op == 054 || op == 056) {
                v.vl_typ = WR_TI32;
                wn_exts(v.vl_b, inst->wi_mem + addr, nb, 4);
            } else if (op == 051 || op == 061 || op == 063 || op == 065) {
                v.vl_typ = WR_TI64;
                c_mcpy(v.vl_b, inst->wi_mem + addr, nb);
            } else if (op == 060 || op == 062 || op == 064) {
                v.vl_typ = WR_TI64;
                wn_exts(v.vl_b, inst->wi_mem + addr, nb, 8);
            } else if (op == 052) {
                v.vl_typ = WR_TF32;
                c_mcpy(v.vl_b, inst->wi_mem + addr, 4);
            } else {
                v.vl_typ = WR_TF64;
                c_mcpy(v.vl_b, inst->wi_mem + addr, 8);
            }
            we_push(f, &v);
        } else if (op >= 066 && op <= 076) { /* stores 0x36..0x3E */
            if (wp_rulb(&r, &al) != 0 || wp_rulb(&r, &off) != 0) return WR_ETRAP;
            if (we_pop(f, &b) != WR_OK || we_pop(f, &a) != WR_OK) return WR_ETRAP;
            addr = wn_g16(a.vl_b) + off;
            if (op == 066 || op == 070 || op == 076) nb = 4;
            else if (op == 067 || op == 071) nb = 8;
            else if (op == 072 || op == 074) nb = 1;
            else nb = 2;
            if (addr < 0 || addr + nb > inst->wi_msz) return WR_ETRAP;
            c_mcpy(inst->wi_mem + addr, b.vl_b, nb);
        } else if (op == 077) { /* memory.size */
            if (wp_rdu8(&r, &al) != 0) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, inst->wi_msz >> 16, 4);
            we_push(f, &v);
        } else if (op == 0100) { /* memory.grow */
            if (wp_rdu8(&r, &al) != 0) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            oldp = we_mgro(inst, wn_g16(a.vl_b));
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, oldp, 4);
            we_push(f, &v);
        } else if (op == 0101) { /* i32.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            if (wp_r32l(&r, v.vl_b) != 0) return WR_ETRAP;
            we_push(f, &v);
        } else if (op == 0102) { /* i64.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI64;
            if (wp_r64l(&r, v.vl_b) != 0) return WR_ETRAP;
            we_push(f, &v);
        } else if (op == 0103) { /* f32.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TF32;
            if (wp_rf32(&r, v.vl_b) != 0) return WR_ETRAP;
            we_push(f, &v);
        } else if (op == 0104) { /* f64.const */
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TF64;
            if (wp_rf64(&r, v.vl_b) != 0) return WR_ETRAP;
            we_push(f, &v);
        } else if ((op >= 0105 && op <= 0117) || (op >= 0147 && op <= 0170) ||
                   op == 0300 || op == 0301) {
            err = wo_i32(f, op);
            if (err != WR_OK) return err;
        } else if ((op >= 0120 && op <= 0132) || (op >= 0171 && op <= 0212) ||
                   (op >= 0302 && op <= 0304)) {
            err = wo_i64(f, op);
            if (err != WR_OK) return err;
        } else if (op == 0247 || op == 0254 || op == 0255) {
            err = wo_conv(f, op);
            if (err != WR_OK) return err;
        } else if ((op >= 0133 && op <= 0146) || (op >= 0213 && op <= 0246) ||
                   (op >= 0250 && op <= 0277)) {
            err = wf_op(f, op);
            if (err != WR_OK) return err;
        } else if (op == 0320) { /* ref.null */
            if (wp_rdu8(&r, &al) != 0) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, -1, 4);
            we_push(f, &v);
        } else if (op == 0321) { /* ref.is_null */
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, (wn_g16(a.vl_b) < 0) ? 1 : 0, 4);
            we_push(f, &v);
        } else if (op == 0322) { /* ref.func */
            if (wp_rulb(&r, &idx) != 0) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = WR_TI32;
            wn_s32i(v.vl_b, idx, 4);
            we_push(f, &v);
        } else if (op == 0374) { /* 0xFC */
            err = wx_xfc(inst, &r, f);
            if (err != WR_OK) return err;
        } else if (op == 0375) { /* 0xFD SIMD */
            err = ws_simd(inst, &r, f);
            if (err != WR_OK) return err;
        } else if (op == 0376) { /* 0xFE atomics */
            err = wx_xfe(inst, &r, f);
            if (err != WR_OK) return err;
        } else {
            return WR_EINV;
        }
        continue;

do_throw:
        caught = 0;
        for (ti = bd; ti >= 0; ti--) {
            if (blks[ti].bk_typ != 006) continue;
            sr.rd_p = blks[ti].bk_cnt;
            sr.rd_end = r.rd_end;
            res_tag = wx_scth(&sr, &ctag);
            if (res_tag == 1 && ctag == inst->wi_ttag) {
                r.rd_p = sr.rd_p;
                f->fr_sp = blks[ti].bk_sp;
                for (i = 0; i < inst->wi_ntvl; i++) we_push(f, &inst->wi_tval[i]);
                bd = ti;
                blks[ti].bk_typ = 031;
                inst->wi_ttag = -1;
                caught = 1;
                break;
            } else if (res_tag == 2) {
                r.rd_p = sr.rd_p;
                f->fr_sp = blks[ti].bk_sp;
                bd = ti;
                blks[ti].bk_typ = 031;
                inst->wi_ttag = -1;
                caught = 1;
                break;
            }
        }
        if (!caught) return WR_ETHRW;
    }

done:
    for (i = 0; i < res_c && i < ft->ft_nres; i++) {
        if (f->fr_sp >= ft->ft_nres - i) {
            c_mcpy(&results[i], &f->fr_stk[f->fr_sp - ft->ft_nres + i], sizeof *results);
        } else {
            wn_zero(results[i].vl_b, 16);
            results[i].vl_typ = ft->ft_res[i];
        }
    }
    (void)hfn;
    return WR_OK;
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

    mod = inst->wi_mod;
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
    inst->wi_mod = mod;
    inst->wi_ttag = -1;

    pages = (mod->wm_minp > 1) ? mod->wm_minp : 1;
    msz = pages << 16;
    if (msz <= 0) msz = 4096; /* 16-bit PDP-11 fallback when 65536 overflows int */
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
