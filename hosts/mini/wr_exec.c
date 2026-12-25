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
 * wr_exec.c -- Explicit frame-stack WebAssembly bytecode execution loop
 * (`we_run`, `we_br`, `we_bend`), cross-checked against upstream `wasmrt.h`.
 */

/* we_bend: pop `end_arity` results, restore `bk_sp`, pop block, push results. */
int we_bend(f, bdp)
struct wr_frm *f;
int *bdp;
{
    struct wr_val tmp[8];
    int bd;
    int ea;
    int i;

    bd = *bdp;
    ea = f->fr_blk[bd].bk_ear;
    for (i = ea - 1; i >= 0; i--) {
        if (we_pop(f, &tmp[i]) != WR_OK) return WR_ETRAP;
    }
    f->fr_sp = f->fr_blk[bd].bk_sp;
    *bdp = bd - 1;
    for (i = 0; i < ea; i++) {
        if (we_push(f, &tmp[i]) != WR_OK) return WR_EOOM;
    }
    return WR_OK;
}

/* we_br: execute structured branch of relative label `depth` on frame `f`. */
int we_br(f, rp, bdp, depth, out_ret)
struct wr_frm *f;
struct wr_rdr *rp;
int *bdp;
int depth;
int *out_ret;
{
    struct wr_blk *blks;
    struct wr_val tmp[8];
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
    if (blks[trg].bk_typ == 003) {
        f->fr_sp = blks[trg].bk_sp;
        for (i = 0; i < ari; i++) {
            if (we_push(f, &tmp[i]) != WR_OK) return WR_EOOM;
        }
        wn_copy(rp->rd_pos4, blks[trg].bk_cof4, 4);
        *bdp = trg;
    } else {
        if (wx_snes(rp, depth + 1) != 0) return WR_ETRAP;
        f->fr_sp = blks[trg].bk_sp;
        *bdp = trg - 1;
        for (i = 0; i < ari; i++) {
            if (we_push(f, &tmp[i]) != WR_OK) return WR_EOOM;
        }
    }
    return WR_OK;
}

/* we_run: explicit frame-stack execution loop over `inst->wi_frm`. */
int we_run(inst, results, res_c)
struct wr_wins *inst;
struct wr_val *results;
int res_c;
{
    char *c_mcpy();
    struct wr_wmod *mod;
    struct wr_frm *f;
    struct wr_frm *cf;
    struct wr_fdef *fn;
    struct wr_ftyp *ft;
    struct wr_blk *blks;
    struct wr_rdr r;
    struct wr_rdr sr;
    struct wr_val a;
    struct wr_val b;
    struct wr_val v;
    struct wr_val cres[8];
    int bd;
    int op;
    int t1;
    int t2;
    int t3;
    int i;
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
            t3 = 0;
            if (wp_eof(&r)) {
                t3 = 1;
            } else {
                if (wp_rdu8(&r, &op) != 0) { we_unwf(inst); return WR_ETRAP; }
                if (op == 000) {
                    we_unwf(inst);
                    return WR_ETRAP;
                } else if (op == 001) {
                    continue;
                } else if (op == 002 || op == 003) {
                    if (wp_rslb(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                    wx_btin(mod, t1, &t2, &i);
                    bd++;
                    if (bd >= f->fr_cblk) {
                        if (we_bgro(f, bd) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                        blks = f->fr_blk;
                    }
                    blks[bd].bk_typ = op;
                    blks[bd].bk_sp = f->fr_sp - t2;
                    blks[bd].bk_ari = (op == 003) ? t2 : i;
                    blks[bd].bk_ear = i;
                    wn_copy(blks[bd].bk_cof4, r.rd_pos4, 4);
                    continue;
                } else if (op == 004) {
                    if (wp_rslb(&r, &t1) != 0 || we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    wx_btin(mod, t1, &t2, &i);
                    if (!wn_eqz(a.vl_b, 4)) {
                        bd++;
                        if (bd >= f->fr_cblk) {
                            if (we_bgro(f, bd) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                            blks = f->fr_blk;
                        }
                        blks[bd].bk_typ = 004;
                        blks[bd].bk_sp = f->fr_sp - t2;
                        blks[bd].bk_ari = i;
                        blks[bd].bk_ear = i;
                        wn_copy(blks[bd].bk_cof4, r.rd_pos4, 4);
                    } else {
                        if (wx_send(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                        if (t1) {
                            bd++;
                            if (bd >= f->fr_cblk) {
                                if (we_bgro(f, bd) != WR_OK) { we_unwf(inst); return WR_EOOM; }
                                blks = f->fr_blk;
                            }
                            blks[bd].bk_typ = 004;
                            blks[bd].bk_sp = f->fr_sp - t2;
                            blks[bd].bk_ari = i;
                            blks[bd].bk_ear = i;
                            wn_copy(blks[bd].bk_cof4, r.rd_pos4, 4);
                        }
                    }
                    continue;
                } else if (op == 005) {
                    if (bd < 0 || wx_send(&r, C_NULL) != 0) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    err = we_bend(f, &bd);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    continue;
                } else if (op == 013) {
                    if (bd < 0) {
                        t3 = 1;
                    } else {
                        err = we_bend(f, &bd);
                        if (err != WR_OK) { we_unwf(inst); return err; }
                        continue;
                    }
                } else if (op == 014 || op == 015) {
                    if (wp_rulb(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                    if (op == 015) {
                        if (we_pop(f, &a) != WR_OK) { we_unwf(inst); return WR_ETRAP; }
                        if (wn_eqz(a.vl_b, 4)) continue;
                    }
                    err = we_br(f, &r, &bd, t1, &t3);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    if (!t3) continue;
                } else if (op == 016) {
                    if (wp_rulb(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                    sr.rd_vm = r.rd_vm;
                    wn_copy(sr.rd_pos4, r.rd_pos4, 4);
                    wn_copy(sr.rd_end4, r.rd_end4, 4);
                    for (i = 0; i < t1; i++) {
                        if (wp_rulb(&sr, &t2) != 0) { we_unwf(inst); return WR_ETRAP; }
                    }
                    if (wp_rulb(&sr, &t2) != 0 || we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    if (!wn_fiti(a.vl_b, &i) || i >= t1) {
                        t1 = t2;
                    } else {
                        for (t1 = 0; t1 <= i; t1++) {
                            if (wp_rulb(&r, &t2) != 0) { we_unwf(inst); return WR_ETRAP; }
                        }
                        t1 = t2;
                    }
                    wn_copy(r.rd_pos4, sr.rd_pos4, 4);
                    err = we_br(f, &r, &bd, t1, &t3);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    if (!t3) continue;
                } else if (op == 0325 || op == 0326) {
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
                    err = we_br(f, &r, &bd, t1, &t3);
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    if (!t3) continue;
                } else if (op == 017) {
                    t3 = 1;
                } else if (op >= 020 && op <= 025) {
                    err = we_clop(inst, f, &r, bd, op, results, res_c, &t1);
                    if (err == WR_EYLD) return WR_EYLD;
                    if (err != WR_OK) { we_unwf(inst); return err; }
                    if (t1 == 2) return WR_OK;
                    if (t1 == 1) break;
                    continue;
                } else if (op == 032) {
                    if (we_pop(f, &a) != WR_OK) { we_unwf(inst); return WR_ETRAP; }
                    continue;
                } else if (op == 033 || op == 034) {
                    if (op == 034) {
                        if (wp_rulb(&r, &t1) != 0) { we_unwf(inst); return WR_ETRAP; }
                        while (t1 > 0) {
                            if (wp_rvtp(&r, &t2) != 0) { we_unwf(inst); return WR_EINV; }
                            t1--;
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
                } else if (op == 040) {
                    if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    if (we_push(f, &f->fr_loc[t2]) != WR_OK) {
                        we_unwf(inst);
                        return WR_EOOM;
                    }
                    continue;
                } else if (op == 041) {
                    if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc ||
                        we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    c_mcpy(&f->fr_loc[t2], &a, sizeof a);
                    continue;
                } else if (op == 042) {
                    if (wp_rulb(&r, &t2) != 0 || t2 >= f->fr_nloc ||
                        f->fr_sp <= 0) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    c_mcpy(&f->fr_loc[t2], &f->fr_stk[f->fr_sp - 1], sizeof a);
                    continue;
                } else if (op == 043) {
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
                } else if (op == 044) {
                    if (wp_rulb(&r, &t2) != 0 || t2 >= inst->wi_nglb ||
                        !inst->wi_glb[t2].gb_mut || we_pop(f, &a) != WR_OK) {
                        we_unwf(inst);
                        return WR_ETRAP;
                    }
                    c_mcpy(inst->wi_glb[t2].gb_val, a.vl_b, 16);
                    continue;
                } else {
                    err = we_disp(inst, &r, f, op);
                    if (err == WR_EXOP) {
                        wn_u32i(cres[0].vl_b, 1, 4);
                        wn_sub(f->fr_pc4, r.rd_pos4, cres[0].vl_b, 4);
                        f->fr_bd = bd;
                        return WR_EXOP;
                    }
                    if (err != WR_OK) {
                        we_unwf(inst);
                        return err;
                    }
                    continue;
                }
            }

            if (t3) {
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
