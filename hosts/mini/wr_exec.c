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

/* we_push: push WR_val `*v` onto frame `f`'s operand stack (growing lazily). */
int we_push(f, v)
WR_frm *f;
WR_val *v;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    WR_val *nbuf;
    if (f->fr_sp >= f->fr_cstk) {
        ncap = f->fr_cstk ? f->fr_cstk * 2 : 32;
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

/* we_bpush: ensure block stack `f->fr_blk` can hold index `bd`. */
int we_bgro(f, bd)
WR_frm *f;
int bd;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    WR_blk *nbuf;
    if (bd < f->fr_cblk) return WR_OK;
    ncap = f->fr_cblk ? f->fr_cblk * 2 : 16;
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
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    WR_wmod *mod;  /* owning module */
    WR_rdr r;      /* instruction cursor */
    WR_rdr sr;     /* saved cursor for br_table / try scanning */
    WR_blk *blks;  /* block stack pointer (f->fr_blk) */
    int bd;        /* block depth (-1 when at top level) */
    int i;         /* loop index / temp */
    int op;        /* current opcode */
    int t1;        /* scratch: bt, d, bcnt, al, ctag, res_tag, tc, oldp */
    int t2;        /* scratch: pc, ti, idx, off, caught, found */
    int t3;        /* scratch: rc, ar, defd, addr, td, tfi, tbli */
    int t4;        /* scratch: fe, nb, err */
    WR_val a;      /* popped operand a */
    WR_val b;      /* popped operand b */
    WR_val v;      /* temporary / operand c WR_val */
    WR_val tmp[WR_MXRES]; /* branch/return value buffer */
    WR_val *cargs;        /* dynamically allocated call arg buffer */
    WR_val cres[WR_MXRES];/* call result buffer */
    WR_ftyp *cft;         /* callee function signature */
    WR_fdef *cfn;         /* callee function definition */

    mod = inst->wi_wmod;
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
            if (wp_rslb(&r, &t1) != 0) return WR_ETRAP;
            wx_btin(mod, t1, &t2, &t3);
            bd++;
            if (bd >= f->fr_cblk) {
                if (we_bgro(f, bd) != WR_OK) return WR_EOOM;
                blks = f->fr_blk;
            }
            blks[bd].bk_typ = op;
            blks[bd].bk_sp = f->fr_sp - t2;
            blks[bd].bk_ari = (op == 003) ? t2 : t3;
            blks[bd].bk_ear = t3;
            blks[bd].bk_cnt = r.rd_p;
        } else if (op == 004) { /* if */
            if (wp_rslb(&r, &t1) != 0) return WR_ETRAP;
            wx_btin(mod, t1, &t2, &t3);
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            if (!wn_eqz(a.vl_b, 4)) {
                bd++;
                if (bd >= f->fr_cblk) {
                if (we_bgro(f, bd) != WR_OK) return WR_EOOM;
                blks = f->fr_blk;
            }
                blks[bd].bk_typ = 004;
                blks[bd].bk_sp = f->fr_sp - t2;
                blks[bd].bk_ari = t3;
                blks[bd].bk_ear = t3;
                blks[bd].bk_cnt = r.rd_p;
            } else {
                if (wx_send(&r, &t4) != 0) return WR_ETRAP;
                if (t4) {
                    bd++;
                    if (bd >= f->fr_cblk) {
                if (we_bgro(f, bd) != WR_OK) return WR_EOOM;
                blks = f->fr_blk;
            }
                    blks[bd].bk_typ = 004;
                    blks[bd].bk_sp = f->fr_sp - t2;
                    blks[bd].bk_ari = t3;
                    blks[bd].bk_ear = t3;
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
            if (wp_rulb(&r, &t1) != 0) return WR_ETRAP;
            if (op == 015) {
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                if (wn_eqz(a.vl_b, 4)) continue;
            }
            if (t1 > bd) goto done;
            t2 = bd - t1;
            t3 = blks[t2].bk_ari;
            for (i = t3 - 1; i >= 0; i--) {
                if (we_pop(f, &tmp[i]) != WR_OK) return WR_ETRAP;
            }
            f->fr_sp = blks[t2].bk_sp;
            for (i = 0; i < t3; i++) we_push(f, &tmp[i]);
            if (blks[t2].bk_typ == 003) {
                r.rd_p = blks[t2].bk_cnt;
                bd = t2;
            } else {
                sr.rd_p = blks[t2].bk_cnt;
                sr.rd_end = r.rd_end;
                if (wx_snes(&sr, 1) != 0) return WR_ETRAP;
                r.rd_p = sr.rd_p;
                bd = t2 - 1;
            }
        } else if (op == 016) { /* br_table */
            if (wp_rulb(&r, &t1) != 0) return WR_ETRAP;
            sr.rd_p = r.rd_p;
            sr.rd_end = r.rd_end;
            for (i = 0; i < t1; i++) {
                if (wp_rulb(&sr, &t4) != 0) return WR_ETRAP;
            }
            if (wp_rulb(&sr, &t3) != 0) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            t2 = wn_g16(a.vl_b);
            if (t2 < 0 || t2 >= t1) t1 = t3;
            else {
                for (i = 0; i < t1; i++) {
                    if (wp_rulb(&r, &t4) != 0) return WR_ETRAP;
                    if (i == t2) t3 = t4;
                }
                t1 = t3;
            }
            r.rd_p = sr.rd_p;
            if (t1 > bd) goto done;
            t2 = bd - t1;
            t3 = blks[t2].bk_ari;
            for (i = t3 - 1; i >= 0; i--) {
                if (we_pop(f, &tmp[i]) != WR_OK) return WR_ETRAP;
            }
            f->fr_sp = blks[t2].bk_sp;
            for (i = 0; i < t3; i++) we_push(f, &tmp[i]);
            if (blks[t2].bk_typ == 003) {
                r.rd_p = blks[t2].bk_cnt;
                bd = t2;
            } else {
                sr.rd_p = blks[t2].bk_cnt;
                sr.rd_end = r.rd_end;
                if (wx_snes(&sr, 1) != 0) return WR_ETRAP;
                r.rd_p = sr.rd_p;
                bd = t2 - 1;
            }
        } else if (op == 017) { /* return */
            goto done;
        } else if (op == 020 || op == 021) { /* call / call_indirect */
            if (op == 020) {
                if (wp_rulb(&r, &t2) != 0) return WR_ETRAP;
            } else {
                if (wp_rulb(&r, &t2) != 0 || wp_rulb(&r, &t3) != 0) return WR_ETRAP;
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                t3 = wn_g16(a.vl_b);
                if (t3 < 0 || t3 >= inst->wi_ntbl) return WR_ETRAP;
                t2 = inst->wi_tbl[t3];
                if (t2 < 0 || t2 >= mod->wm_nfnc) return WR_ETRAP;
            }
            if (t2 < 0 || t2 >= mod->wm_nfnc) return WR_ETRAP;
            cfn = &mod->wm_fnc[t2];
            cft = &mod->wm_typ[cfn->fd_tidx];
            cargs = C_NULL;
            if (cft->ft_npar > 0) {
                cargs = c_calloc(cft->ft_npar, sizeof *cargs);
                if (!cargs) return WR_EOOM;
            }
            for (i = cft->ft_npar - 1; i >= 0; i--) {
                if (we_pop(f, &cargs[i]) != WR_OK) {
                    if (cargs) c_free(cargs);
                    return WR_ETRAP;
                }
            }
            t4 = we_exec(inst, t2, cargs, cft->ft_npar, cres, cft->ft_nres);
            if (cargs) c_free(cargs);
            if (t4 == WR_ETHRW) goto do_throw;
            if (t4 != WR_OK) return t4;
            for (i = 0; i < cft->ft_nres; i++) we_push(f, &cres[i]);
        } else if (op == 022 || op == 023) { /* return_call / return_call_indirect */
            if (op == 022) {
                if (wp_rulb(&r, &t2) != 0) return WR_ETRAP;
            } else {
                if (wp_rulb(&r, &t2) != 0 || wp_rulb(&r, &t3) != 0) return WR_ETRAP;
                if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
                t3 = wn_g16(a.vl_b);
                if (t3 < 0 || t3 >= inst->wi_ntbl) return WR_ETRAP;
                t2 = inst->wi_tbl[t3];
                if (t2 < 0 || t2 >= mod->wm_nfnc) return WR_ETRAP;
            }
            if (t2 < 0 || t2 >= mod->wm_nfnc) return WR_ETRAP;
            cfn = &mod->wm_fnc[t2];
            cft = &mod->wm_typ[cfn->fd_tidx];
            cargs = C_NULL;
            if (cft->ft_npar > 0) {
                cargs = c_calloc(cft->ft_npar, sizeof *cargs);
                if (!cargs) return WR_EOOM;
            }
            for (i = cft->ft_npar - 1; i >= 0; i--) {
                if (we_pop(f, &cargs[i]) != WR_OK) {
                    if (cargs) c_free(cargs);
                    return WR_ETRAP;
                }
            }
            t4 = we_exec(inst, t2, cargs, cft->ft_npar, cres, cft->ft_nres);
            if (cargs) c_free(cargs);
            if (t4 == WR_ETHRW) goto do_throw;
            if (t4 != WR_OK) return t4;
            for (i = 0; i < res_c && i < cft->ft_nres; i++) {
                c_mcpy(&results[i], &cres[i], sizeof *results);
            }
            return WR_OK;
        } else if (op == 006) { /* try */
            if (wp_rslb(&r, &t1) != 0) return WR_ETRAP;
            wx_btin(mod, t1, &t2, &t3);
            bd++;
            if (bd >= f->fr_cblk) {
                if (we_bgro(f, bd) != WR_OK) return WR_EOOM;
                blks = f->fr_blk;
            }
            blks[bd].bk_typ = 006;
            blks[bd].bk_sp = f->fr_sp - t2;
            blks[bd].bk_ari = t3;
            blks[bd].bk_ear = t3;
            blks[bd].bk_cnt = r.rd_p;
        } else if (op == 010) { /* throw */
            if (wp_rulb(&r, &t1) != 0) return WR_ETRAP;
            if (t1 < 0 || t1 >= mod->wm_ntag) return WR_ETRAP;
            cft = &mod->wm_typ[mod->wm_tag[t1]];
            inst->wi_ttag = t1;
            inst->wi_ntvl = cft->ft_npar;
            for (i = cft->ft_npar - 1; i >= 0; i--) {
                if (we_pop(f, &inst->wi_tval[i]) != WR_OK) return WR_ETRAP;
            }
            goto do_throw;
        } else if (op == 011) { /* rethrow */
            if (wp_rulb(&r, &t1) != 0) return WR_ETRAP;
            goto do_throw;
        } else if (op == 032) { /* drop */
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
        } else if (op == 033 || op == 034) { /* select / select t */
            if (op == 034) {
                if (wp_rulb(&r, &t1) != 0) return WR_ETRAP;
                if (t1 < 0 || r.rd_p + t1 > r.rd_end) return WR_ETRAP;
                r.rd_p = r.rd_p + t1;
            }
            if (we_pop(f, &v) != WR_OK || we_pop(f, &b) != WR_OK ||
                we_pop(f, &a) != WR_OK) return WR_ETRAP;
            we_push(f, wn_eqz(v.vl_b, 4) ? &b : &a);
        } else if (op == 040) { /* local.get */
            if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc) return WR_ETRAP;
            we_push(f, &f->fr_loc[t2]);
        } else if (op == 041) { /* local.set */
            if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            c_mcpy(&f->fr_loc[t2], &a, sizeof a);
        } else if (op == 042) { /* local.tee */
            if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc) return WR_ETRAP;
            if (f->fr_sp <= 0) return WR_ETRAP;
            c_mcpy(&f->fr_loc[t2], &f->fr_stk[f->fr_sp - 1], sizeof a);
        } else if (op == 043) { /* global.get */
            if (wp_rulb(&r, &t2) != 0 || t2 >= inst->wi_nglb) return WR_ETRAP;
            wn_zero(v.vl_b, 16);
            v.vl_typ = inst->wi_glb[t2].gb_typ;
            c_mcpy(v.vl_b, inst->wi_glb[t2].gb_val, 16);
            we_push(f, &v);
        } else if (op == 044) { /* global.set */
            if (wp_rulb(&r, &t2) != 0 || t2 >= inst->wi_nglb) return WR_ETRAP;
            if (we_pop(f, &a) != WR_OK) return WR_ETRAP;
            c_mcpy(inst->wi_glb[t2].gb_val, a.vl_b, 16);
        } else {
            t4 = we_disp(inst, &r, f, op);
            if (t4 != WR_OK) return t4;
        }
        continue;

do_throw:
        t2 = 0;
        for (t3 = bd; t3 >= 0; t3--) {
            if (blks[t3].bk_typ != 006) continue;
            sr.rd_p = blks[t3].bk_cnt;
            sr.rd_end = r.rd_end;
            t1 = 1;
            while (t1 == 1) {
                t1 = wx_scth(&sr, &t4);
                if (t1 == 1 && t4 == inst->wi_ttag) {
                    r.rd_p = sr.rd_p;
                    f->fr_sp = blks[t3].bk_sp;
                    for (i = 0; i < inst->wi_ntvl; i++) we_push(f, &inst->wi_tval[i]);
                    bd = t3;
                    blks[t3].bk_typ = 031;
                    inst->wi_ttag = -1;
                    t2 = 1;
                    break;
                } else if (t1 == 2) {
                    r.rd_p = sr.rd_p;
                    f->fr_sp = blks[t3].bk_sp;
                    bd = t3;
                    blks[t3].bk_typ = 031;
                    inst->wi_ttag = -1;
                    t2 = 1;
                    break;
                } else if (t1 == 3) {
                    /* delegate: skip t4 enclosing blocks outward */
                    t3 = t3 - t4;
                    break;
                }
            }
            if (t2) break;
        }
        if (!t2) return WR_ETHRW;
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
    return WR_OK;
}

