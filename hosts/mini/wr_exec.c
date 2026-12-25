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
 * wr_exec.c -- Explicit call-frame stack WebAssembly interpreter (`we_run`,
 * `we_call`) with growing operand/block stacks (`we_push`, `we_pop`, `we_bgro`),
 * structured branches (`we_br`, including `br_on_null` / `br_on_non_null`),
 * structural `call_indirect`/`call_ref` type checks, true `O(1)` tail calls,
 * and yield-to-checkpoint suspension (`WR_EYLD`).
 */

/* we_push: push `WR_val *v` onto frame `f`'s operand stack (growing lazily). */
int we_push(f, v)
WR_frm *f;
WR_val *v;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    WR_val *nbuf;
    if (f->fr_sp >= f->fr_cstk) {
        if (f->fr_cstk >= WR_MXSTK) return WR_EOOM;
        ncap = f->fr_cstk ? (f->fr_cstk * 2) : 16;
        if (ncap > WR_MXSTK) ncap = WR_MXSTK;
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

/* we_pop: pop top `WR_val` from frame `f`'s operand stack into `*out`. */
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

/* we_bgro: grow `f->fr_blk` so block index `bd` is valid. */
int we_bgro(f, bd)
WR_frm *f;
int bd;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    WR_blk *nbuf;
    if (bd < f->fr_cblk) return WR_OK;
    if (bd >= WR_MXBLK) return WR_EOOM;
    ncap = f->fr_cblk ? (f->fr_cblk * 2) : 8;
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

/* we_fgro: ensure `inst->wi_frm` has room for at least `inst->wi_nfrm + 1` frames. */
int we_fgro(inst)
WR_wins *inst;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    WR_frm **nbuf;
    if (inst->wi_nfrm < inst->wi_cfrm) return WR_OK;
    if (inst->wi_cfrm >= 1024) return WR_ETRAP;
    ncap = inst->wi_cfrm ? (inst->wi_cfrm * 2) : 16;
    nbuf = c_calloc(ncap, sizeof *nbuf);
    if (!nbuf) return WR_EOOM;
    if (inst->wi_nfrm > 0) {
        c_mcpy(nbuf, inst->wi_frm, inst->wi_nfrm * (sizeof *nbuf));
        c_free(inst->wi_frm);
    }
    inst->wi_frm = nbuf;
    inst->wi_cfrm = ncap;
    return WR_OK;
}

/* we_unwf: pop and return all active frames on `inst` to `g_fpool`. */
int we_unwf(inst)
WR_wins *inst;
{
    while (inst->wi_nfrm > 0) {
        inst->wi_nfrm--;
        we_fput(inst->wi_frm[inst->wi_nfrm]);
    }
    return 0;
}

/*
 * we_br: execute structured branch of relative label `depth` on frame `f`.
 * Sets `*out_ret = 1` if branching out of the enclosing function (`depth > *bdp`),
 * or `*out_ret = 0` (updating `*bdp` and `rp->rd_pos4`) on intra-function branch.
 */
int we_br(f, rp, bdp, depth, out_ret)
WR_frm *f;
WR_rdr *rp;
int *bdp;
int depth;
int *out_ret;
{
    WR_blk *blks;
    WR_rdr sr;
    WR_val tmp[WR_MXRES];
    int trg;
    int ari;
    int i;

    if (depth < 0) return WR_ETRAP;
    if (depth > *bdp) {
        *out_ret = 1;
        return WR_OK;
    }
    *out_ret = 0;
    blks = f->fr_blk;
    trg = *bdp - depth;
    ari = blks[trg].bk_ari;
    for (i = ari - 1; i >= 0; i--) {
        if (we_pop(f, &tmp[i]) != WR_OK) return WR_ETRAP;
    }
    f->fr_sp = blks[trg].bk_sp;
    for (i = 0; i < ari; i++) {
        if (we_push(f, &tmp[i]) != WR_OK) return WR_EOOM;
    }
    if (blks[trg].bk_typ == 003) {
        wn_copy(rp->rd_pos4, blks[trg].bk_cof4, 4);
        *bdp = trg;
    } else {
        sr.rd_vm = rp->rd_vm;
        wn_copy(sr.rd_pos4, blks[trg].bk_cof4, 4);
        wn_copy(sr.rd_end4, rp->rd_end4, 4);
        if (wx_snes(&sr, 1) != 0) return WR_ETRAP;
        wn_copy(rp->rd_pos4, sr.rd_pos4, 4);
        *bdp = trg - 1;
    }
    return WR_OK;
}

/* we_hcal: invoke host import `fidx` (`< mod->wm_nif`) on `inst`. */
int we_hcal(inst, fidx, args, argc, results, res_c, is_yld)
WR_wins *inst;
int fidx;
WR_val *args;
int argc;
WR_val *results;
int res_c;
int *is_yld;
{
    WR_imp *imp;
    WR_himp *hi;
    int i;
    int (*hfn)();

    imp = &inst->wi_wmod->wm_imp[fidx];
    if (is_yld) {
        *is_yld = (c_scmp(imp->im_mod, "env") == 0 &&
                   c_scmp(imp->im_nam, "__ctb_capability_yield") == 0) ? 1 : 0;
        if (*is_yld && inst->wi_ychn) return WR_EYLD;
    }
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

/* we_inif: initialize frame `f` locals for defined function `fidx` + `args`. */
int we_inif(mod, f, fidx, args, argc)
WR_wmod *mod;
WR_frm *f;
int fidx;
WR_val *args;
int argc;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    WR_fdef *fn;
    int i;

    fn = &mod->wm_fnc[fidx];
    if (fn->fd_nloc > f->fr_cloc) {
        if (f->fr_loc) c_free(f->fr_loc);
        f->fr_loc = c_calloc(fn->fd_nloc, sizeof *f->fr_loc);
        if (!f->fr_loc) {
            f->fr_cloc = 0;
            return WR_EOOM;
        }
        f->fr_cloc = fn->fd_nloc;
    }
    if (fn->fd_nloc > 0) {
        c_mset(f->fr_loc, 0, fn->fd_nloc * (sizeof *f->fr_loc));
        for (i = 0; i < fn->fd_nloc; i++) {
            f->fr_loc[i].vl_typ = fn->fd_loc[i];
        }
    }
    for (i = 0; i < argc && i < fn->fd_nloc; i++) {
        c_mcpy(&f->fr_loc[i], &args[i], sizeof *args);
    }
    f->fr_nloc = fn->fd_nloc;
    f->fr_fidx = fidx;
    wn_copy(f->fr_pc4, fn->fd_cof4, 4);
    f->fr_bd = -1;
    f->fr_sp = 0;
    return WR_OK;
}

/*
 * we_run: explicit frame-stack execution loop over `inst->wi_frm[0..wi_nfrm-1]`.
 * Zero C-stack recursion; `return_call*` reuses the top frame in `O(1)`.
 */
int we_run(inst, results, res_c)
WR_wins *inst;
WR_val *results;
int res_c;
{
    char *c_calloc();
    char *c_mcpy();
    WR_wmod *mod;
    WR_frm *f;
    WR_frm *cf;
    WR_fdef *fn;
    WR_ftyp *ft;
    WR_fdef *cfn;
    WR_ftyp *cft;
    WR_blk *blks;
    WR_rdr r;
    WR_rdr sr;
    WR_val a;
    WR_val b;
    WR_val v;
    WR_val cres[WR_MXRES];
    WR_val sargs[16];
    WR_val *cargs;
    int hargs;
    int bd;
    int op;
    int t1;
    int t2;
    int t3;
    int t4;
    int i;
    int do_ret;
    int is_tail;
    int is_yld;
    int err;

    mod = inst->wi_wmod;

    while (inst->wi_nfrm > 0) {
        f = inst->wi_frm[inst->wi_nfrm - 1];
        fn = &mod->wm_fnc[f->fr_fidx];
        ft = &mod->wm_typ[fn->fd_tidx];
        blks = f->fr_blk;
        bd = f->fr_bd;
        r.rd_vm = &mod->wm_vbyt;
        wn_copy(r.rd_pos4, f->fr_pc4, 4);
        wn_add(r.rd_end4, fn->fd_cof4, fn->fd_cln4, 4);

        for (;;) {
            do_ret = 0;
            if (wp_eof(&r)) {
                do_ret = 1;
            } else {
                if (wp_rdu8(&r, &op) != 0) {
                    we_unwf(inst);
                    return WR_ETRAP;
                }
                if (op == 000) {
                    we_unwf(inst);
                    return WR_ETRAP;
                } else if (op == 001) {
                    continue;
                } else if (op == 002 || op == 003) { /* block / loop */
                    if (wp_rslb(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                    wx_btin(mod, t1, &t2, &t3);
                    bd++;
                    if (bd >= f->fr_cblk) {
                        if (we_bgro(f, bd) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                        blks = f->fr_blk;
                    }
                    blks[bd].bk_typ = op;
                    blks[bd].bk_sp = f->fr_sp - t2;
                    blks[bd].bk_ari = (op == 003) ? t2 : t3;
                    blks[bd].bk_ear = t3;
                    wn_copy(blks[bd].bk_cof4, r.rd_pos4, 4);
                    continue;
                } else if (op == 004) { /* if */
                    if (wp_rslb(&r, &t1) != 0 || we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    wx_btin(mod, t1, &t2, &t3);
                    if (!wn_eqz(a.vl_b, 4)) {
                        bd++;
                        if (bd >= f->fr_cblk) {
                            if (we_bgro(f, bd) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                            blks = f->fr_blk;
                        }
                        blks[bd].bk_typ = 004;
                        blks[bd].bk_sp = f->fr_sp - t2;
                        blks[bd].bk_ari = t3;
                        blks[bd].bk_ear = t3;
                        wn_copy(blks[bd].bk_cof4, r.rd_pos4, 4);
                    } else {
                        if (wx_send(&r, &t4) != 0) { we_unwf(inst); return WR_ETRAP; }
                        if (t4) {
                            bd++;
                            if (bd >= f->fr_cblk) {
                                if (we_bgro(f, bd) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                                blks = f->fr_blk;
                            }
                            blks[bd].bk_typ = 004;
                            blks[bd].bk_sp = f->fr_sp - t2;
                            blks[bd].bk_ari = t3;
                            blks[bd].bk_ear = t3;
                            wn_copy(blks[bd].bk_cof4, r.rd_pos4, 4);
                        }
                    }
                    continue;
                } else if (op == 005) { /* else */
                    if (bd < 0 || wx_send(&r, C_NULL) != 0) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    bd--;
                    continue;
                } else if (op == 013) { /* end */
                    if (bd < 0) {
                        do_ret = 1;
                    } else {
                        bd--;
                        continue;
                    }
                } else if (op == 014 || op == 015) { /* br / br_if */
                    if (wp_rulb(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                    if (op == 015) {
                        if (we_pop(f, &a) != WR_OK) { we_unwf(inst); return WR_ETRAP; }
                        if (wn_eqz(a.vl_b, 4)) continue;
                    }
                    err = we_br(f, &r, &bd, t1, &do_ret);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    if (!do_ret) continue;
                } else if (op == 016) { /* br_table */
                    if (wp_rulb(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                    sr.rd_vm = r.rd_vm;
                    wn_copy(sr.rd_pos4, r.rd_pos4, 4);
                    wn_copy(sr.rd_end4, r.rd_end4, 4);
                    for (i = 0; i < t1; i++) {
                        if (wp_rulb(&sr, &t4) != 0) { we_unwf(inst); return WR_ETRAP; }
                    }
                    if (wp_rulb(&sr, &t3) != 0 || we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    if (!wn_fiti(a.vl_b, &t2) || t2 >= t1) {
                        t1 = t3;
                    } else {
                        for (i = 0; i <= t2; i++) {
                            if (wp_rulb(&r, &t4) != 0) { we_unwf(inst); return WR_ETRAP; }
                        }
                        t1 = t4;
                    }
                    wn_copy(r.rd_pos4, sr.rd_pos4, 4);
                    err = we_br(f, &r, &bd, t1, &do_ret);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    if (!do_ret) continue;
                } else if (op == 0325 || op == 0326) { /* br_on_null / br_on_non_null */
                    if (wp_rulb(&r, &t1) != 0 || we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    if (op == 0325) {
                        if (!wn_isneg(a.vl_b, 4)) {
                            if (we_push(f, &a) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                            continue;
                        }
                    } else {
                        if (wn_isneg(a.vl_b, 4)) continue;
                        if (we_push(f, &a) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                    }
                    err = we_br(f, &r, &bd, t1, &do_ret);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    if (!do_ret) continue;
                } else if (op == 017) { /* return */
                    do_ret = 1;
                } else if (op >= 020 && op <= 025) {
                    /* 020 call, 021 call_indirect, 022 return_call,
                     * 023 return_call_indirect, 024 call_ref, 025 return_call_ref */
                    is_tail = (op == 022 || op == 023 || op == 025) ? 1 : 0;
                    if (op == 020 || op == 022) {
                        if (wp_rulb(&r, &t2) != 0) { we_unwf(inst); return WR_ETRAP; }
                    } else if (op == 021 || op == 023) {
                        if (wp_rulb(&r, &t1) != 0 || wp_rulb(&r, &t4) != 0 ||
                            t4 != 0 || we_pop(f, &a) != WR_OK) {
                            we_unwf(inst);
                            return WR_ETRAP;
                        }
                        if (!wn_fiti(a.vl_b, &t3) || t3 >= inst->wi_ntbl) {
                            we_unwf(inst);
                            return WR_ETRAP;
                        }
                        t2 = inst->wi_tbl[t3];
                        if (t2 < 0 || t2 >= mod->wm_nfnc ||
                            !we_teq(mod, t1, mod->wm_fnc[t2].fd_tidx)) {
                            we_unwf(inst);
                            return WR_ETRAP;
                        }
                    } else {
                        if (wp_rulb(&r, &t1) != 0 || we_pop(f, &a) != WR_OK) {
                            we_unwf(inst);
                            return WR_ETRAP;
                        }
                        if (wn_isneg(a.vl_b, 4) || !wn_fiti(a.vl_b, &t2) ||
                            t2 >= mod->wm_nfnc ||
                            !we_teq(mod, t1, mod->wm_fnc[t2].fd_tidx)) {
                            we_unwf(inst);
                            return WR_ETRAP;
                        }
                    }
                    if (t2 < 0 || t2 >= mod->wm_nfnc) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    cfn = &mod->wm_fnc[t2];
                    cft = &mod->wm_typ[cfn->fd_tidx];
                    cargs = sargs;
                    hargs = 0;
                    if (cft->ft_npar > 16) {
                        cargs = c_calloc(cft->ft_npar, sizeof *cargs);
                        if (!cargs) { we_unwf(inst); return WR_EOOM; }
                        hargs = 1;
                    }
                    for (i = cft->ft_npar - 1; i >= 0; i--) {
                        if (we_pop(f, &cargs[i]) != WR_OK) {
                            if (hargs) c_free(cargs);
                            we_unwf(inst);
                            return WR_ETRAP;
                        }
                    }

                    if (!is_tail) {
                        wn_copy(f->fr_pc4, r.rd_pos4, 4);
                        f->fr_bd = bd;
                        if (t2 < mod->wm_nif) {
                            err = we_hcal(inst, t2, cargs, cft->ft_npar,
                                          cres, cft->ft_nres, &is_yld);
                            if (hargs) c_free(cargs);
                            if (err == WR_EYLD) {
                                for (i = 0; i < cft->ft_nres; i++) {
                                    wn_zero(cres[i].vl_b, 16);
                                    cres[i].vl_typ = cft->ft_res[i];
                                    we_push(f, &cres[i]);
                                }
                                return WR_EYLD;
                            }
                            if (err != WR_OK) { we_unwf(inst); return err; }
                            for (i = 0; i < cft->ft_nres; i++) {
                                if (we_push(f, &cres[i]) != WR_OK) {
                                    we_unwf(inst);
                                    return WR_EOOM;
                                }
                            }
                            continue;
                        }
                        if (we_fgro(inst) != WR_OK ||
                            we_fget(&cf, cfn->fd_nloc) != WR_OK) {
                            if (hargs) c_free(cargs);
                            we_unwf(inst);
                            return WR_EOOM;
                        }
                        err = we_inif(mod, cf, t2, cargs, cft->ft_npar);
                        if (hargs) c_free(cargs);
                        if (err != WR_OK) {
                            we_fput(cf);
                            we_unwf(inst);
                            return err;
                        }
                        inst->wi_frm[inst->wi_nfrm++] = cf;
                        break;
                    }

                    /* True O(1) tail call: replace or pop current frame `f`! */
                    if (t2 < mod->wm_nif) {
                        inst->wi_nfrm--;
                        we_fput(f);
                        err = we_hcal(inst, t2, cargs, cft->ft_npar,
                                      cres, cft->ft_nres, &is_yld);
                        if (hargs) c_free(cargs);
                        if (err == WR_EYLD) {
                            if (inst->wi_nfrm > 0) {
                                cf = inst->wi_frm[inst->wi_nfrm - 1];
                                for (i = 0; i < cft->ft_nres; i++) {
                                    wn_zero(cres[i].vl_b, 16);
                                    cres[i].vl_typ = cft->ft_res[i];
                                    we_push(cf, &cres[i]);
                                }
                            }
                            return WR_EYLD;
                        }
                        if (err != WR_OK) { we_unwf(inst); return err; }
                        if (inst->wi_nfrm == 0) {
                            for (i = 0; i < res_c && i < cft->ft_nres; i++) {
                                c_mcpy(&results[i], &cres[i], sizeof *results);
                            }
                            return WR_OK;
                        }
                        cf = inst->wi_frm[inst->wi_nfrm - 1];
                        for (i = 0; i < cft->ft_nres; i++) {
                            if (we_push(cf, &cres[i]) != WR_OK) {
                                we_unwf(inst);
                                return WR_EOOM;
                            }
                        }
                        break;
                    }
                    err = we_inif(mod, f, t2, cargs, cft->ft_npar);
                    if (hargs) c_free(cargs);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    break;
                } else if (op == 032) { /* drop */
                    if (we_pop(f, &a) != WR_OK) { we_unwf(inst); return WR_ETRAP; }
                    continue;
                } else if (op == 033 || op == 034) { /* select / select t */
                    if (op == 034) {
                        if (wp_rulb(&r, &t1) != 0 || t1 != 1 ||
                            wp_rvtp(&r, &t2) != 0) {
                            we_unwf(inst);
                            return WR_EINV;
                        }
                    }
                    if (we_pop(f, &v) != WR_OK || we_pop(f, &b) != WR_OK ||
                        we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    if (we_push(f, wn_eqz(v.vl_b, 4) ? &b : &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_EOOM;
                    }
                    continue;
                } else if (op == 040) { /* local.get */
                    if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    if (we_push(f, &f->fr_loc[t2]) != WR_OK) {
                        we_unwf(inst);
                        return WR_EOOM;
                    }
                    continue;
                } else if (op == 041) { /* local.set */
                    if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc ||
                        we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    c_mcpy(&f->fr_loc[t2], &a, sizeof a);
                    continue;
                } else if (op == 042) { /* local.tee */
                    if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc ||
                        f->fr_sp <= 0) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    c_mcpy(&f->fr_loc[t2], &f->fr_stk[f->fr_sp - 1], sizeof a);
                    continue;
                } else if (op == 043) { /* global.get */
                    if (wp_rulb(&r, &t2) != 0 || t2 >= inst->wi_nglb) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    wn_zero(v.vl_b, 16);
                    v.vl_typ = inst->wi_glb[t2].gb_typ;
                    c_mcpy(v.vl_b, inst->wi_glb[t2].gb_val, 16);
                    if (we_push(f, &v) != WR_OK) {
                        we_unwf(inst);
                        return WR_EOOM;
                    }
                    continue;
                } else if (op == 044) { /* global.set */
                    if (wp_rulb(&r, &t2) != 0 || t2 >= inst->wi_nglb ||
                        !inst->wi_glb[t2].gb_mut || we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    c_mcpy(inst->wi_glb[t2].gb_val, a.vl_b, 16);
                    continue;
                } else {
                    err = we_disp(inst, &r, f, op);
                    if (err != WR_OK) {
                        we_unwf(inst);
                        return err;
                    }
                    continue;
                }
            }

            if (do_ret) {
                for (i = 0; i < ft->ft_nres; i++) {
                    if (f->fr_sp >= ft->ft_nres - i) {
                        c_mcpy(&cres[i],
                               &f->fr_stk[f->fr_sp - ft->ft_nres + i],
                               sizeof *cres);
                    } else {
                        wn_zero(cres[i].vl_b, 16);
                        cres[i].vl_typ = ft->ft_res[i];
                    }
                }
                inst->wi_nfrm--;
                we_fput(f);
                if (inst->wi_nfrm == 0) {
                    for (i = 0; i < res_c && i < ft->ft_nres; i++) {
                        c_mcpy(&results[i], &cres[i], sizeof *results);
                    }
                    return WR_OK;
                }
                cf = inst->wi_frm[inst->wi_nfrm - 1];
                for (i = 0; i < ft->ft_nres; i++) {
                    if (we_push(cf, &cres[i]) != WR_OK) {
                        we_unwf(inst);
                        return WR_EOOM;
                    }
                }
                break;
            }
        }
    }
    return WR_OK;
}

/* we_call: invoke function `fidx` on `inst` with `args[0..argc-1]`. */
int we_call(inst, fidx, args, argc, results, res_c)
WR_wins *inst;
int fidx;
WR_val *args;
int argc;
WR_val *results;
int res_c;
{
    WR_wmod *mod;
    WR_frm *f;
    int err;

    mod = inst->wi_wmod;
    if (fidx < 0 || fidx >= mod->wm_nfnc) return WR_ENF;
    if (fidx < mod->wm_nif) {
        return we_hcal(inst, fidx, args, argc, results, res_c, C_NULL);
    }
    we_unwf(inst);
    if (we_fgro(inst) != WR_OK) return WR_EOOM;
    if (we_fget(&f, mod->wm_fnc[fidx].fd_nloc) != WR_OK) {
        we_fput(f);
        return WR_EOOM;
    }
    err = we_inif(mod, f, fidx, args, argc);
    if (err != WR_OK) {
        we_fput(f);
        return err;
    }
    inst->wi_frm[inst->wi_nfrm++] = f;
    return we_run(inst, results, res_c);
}
