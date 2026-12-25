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
 * wr_cal.c -- Call-frame stack management (`we_fgro`, `we_unwf`, `we_inif`),
 * host import dispatch (`we_hcal`), `O(1)` tail-call / indirect-call handler
 * (`we_clop`), and entry-point `we_call`.
 */

int we_fgro(inst)
struct wr_wins *inst;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    struct wr_frm **nbuf;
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

int we_unwf(inst)
struct wr_wins *inst;
{
    while (inst->wi_nfrm > 0) {
        inst->wi_nfrm--;
        we_fput(inst->wi_frm[inst->wi_nfrm]);
    }
    return 0;
}

int we_hcal(inst, fidx, args, argc, results, res_c, is_yld)
struct wr_wins *inst;
int fidx;
struct wr_val *args;
int argc;
struct wr_val *results;
int res_c;
int *is_yld;
{
    struct wr_sym *imp;
    struct wr_sym *hi;
    int i;
    int (*hfn)();

    imp = &inst->wi_wmod->wm_imp[fidx];
    if (is_yld) {
        *is_yld = (c_scmp(imp->sy_mod, "env") == 0 &&
                   c_scmp(imp->sy_nam, "__ctb_capability_yield") == 0) ? 1 : 0;
        if (*is_yld && inst->wi_ychn) return WR_EYLD;
    }
    for (i = 0; i < inst->wi_nhim; i++) {
        hi = &inst->wi_himp[i];
        if (c_scmp(hi->sy_mod, imp->sy_mod) == 0 &&
            c_scmp(hi->sy_nam, imp->sy_nam) == 0) {
            hfn = hi->sy_fn;
            return (*hfn)(inst, args, argc, results, res_c);
        }
    }
    return 4;
}

int we_inif(mod, f, fidx, args, argc)
struct wr_wmod *mod;
struct wr_frm *f;
int fidx;
struct wr_val *args;
int argc;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    struct wr_fdef *fn;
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

int we_clop(inst, f, rp, bd, op, results, res_c, act)
struct wr_wins *inst;
struct wr_frm *f;
struct wr_rdr *rp;
int bd;
int op;
struct wr_val *results;
int res_c;
int *act;
{
    char *c_calloc();
    char *c_mcpy();
    struct wr_wmod *mod;
    struct wr_frm *cf;
    struct wr_fdef *cfn;
    struct wr_ftyp *cft;
    struct wr_val a;
    struct wr_val cres[8];
    struct wr_val sargs[16];
    struct wr_val *cargs;
    int t1;
    int t2;
    int t3;
    int i;
    int hargs;
    int err;

    mod = inst->wi_wmod;
    if (op == 020 || op == 022) {
        if (wp_rulb(rp, &t2) != 0) return WR_ETRAP;
    } else if (op == 021 || op == 023) {
        if (wp_rulb(rp, &t1) != 0 || wp_rulb(rp, &t3) != 0 ||
            t3 != 0 || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (!wn_fiti(a.vl_b, &t3) || t3 >= inst->wi_ntbl) return WR_ETRAP;
        t2 = inst->wi_tbl[t3];
        if (t2 < 0 || t2 >= mod->wm_nfnc ||
            !we_teq(mod, t1, mod->wm_fnc[t2].fd_tidx)) return WR_ETRAP;
    } else {
        if (wp_rulb(rp, &t1) != 0 || we_pop(f, &a) != WR_OK) return WR_ETRAP;
        if (wn_isneg(a.vl_b, 4) || !wn_fiti(a.vl_b, &t2) ||
            t2 >= mod->wm_nfnc ||
            !we_teq(mod, t1, mod->wm_fnc[t2].fd_tidx)) return WR_ETRAP;
    }
    if (t2 < 0 || t2 >= mod->wm_nfnc) return WR_ETRAP;

    cfn = &mod->wm_fnc[t2];
    cft = &mod->wm_typ[cfn->fd_tidx];
    cargs = sargs;
    hargs = 0;
    if (cft->ft_npar > 16) {
        cargs = c_calloc(cft->ft_npar, sizeof *cargs);
        if (!cargs) return WR_EOOM;
        hargs = 1;
    }
    for (i = cft->ft_npar - 1; i >= 0; i--) {
        if (we_pop(f, &cargs[i]) != WR_OK) {
            if (hargs) c_free(cargs);
            return WR_ETRAP;
        }
    }

    if (op != 022 && op != 023 && op != 025) {
        wn_copy(f->fr_pc4, rp->rd_pos4, 4);
        f->fr_bd = bd;
        if (t2 < mod->wm_nif) {
            err = we_hcal(inst, t2, cargs, cft->ft_npar,
                          cres, cft->ft_nres, &t3);
            if (hargs) c_free(cargs);
            if (err == WR_EYLD) {
                for (i = 0; i < cft->ft_nres; i++) {
                    wn_zero(cres[i].vl_b, 16);
                    cres[i].vl_typ = cft->ft_res[i];
                    we_push(f, &cres[i]);
                }
                return WR_EYLD;
            }
            if (err != WR_OK) return err;
            for (i = 0; i < cft->ft_nres; i++) {
                if (we_push(f, &cres[i]) != WR_OK) return WR_EOOM;
            }
            *act = 0;
            return WR_OK;
        }
        if (we_fgro(inst) != WR_OK || we_fget(&cf, cfn->fd_nloc) != WR_OK) {
            if (hargs) c_free(cargs);
            return WR_EOOM;
        }
        err = we_inif(mod, cf, t2, cargs, cft->ft_npar);
        if (hargs) c_free(cargs);
        if (err != WR_OK) {
            we_fput(cf);
            return err;
        }
        inst->wi_frm[inst->wi_nfrm++] = cf;
        *act = 1;
        return WR_OK;
    }

    /* True O(1) tail call: reuse or pop current frame `f`. */
    if (t2 < mod->wm_nif) {
        inst->wi_nfrm--;
        we_fput(f);
        err = we_hcal(inst, t2, cargs, cft->ft_npar,
                      cres, cft->ft_nres, &t3);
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
        if (err != WR_OK) return err;
        if (inst->wi_nfrm == 0) {
            for (i = 0; i < res_c && i < cft->ft_nres; i++) {
                c_mcpy(&results[i], &cres[i], sizeof *results);
            }
            *act = 2;
            return WR_OK;
        }
        cf = inst->wi_frm[inst->wi_nfrm - 1];
        for (i = 0; i < cft->ft_nres; i++) {
            if (we_push(cf, &cres[i]) != WR_OK) return WR_EOOM;
        }
        *act = 1;
        return WR_OK;
    }
    err = we_inif(mod, f, t2, cargs, cft->ft_npar);
    if (hargs) c_free(cargs);
    if (err != WR_OK) return err;
    *act = 1;
    return WR_OK;
}

int we_call(inst, fidx, args, argc, results, res_c)
struct wr_wins *inst;
int fidx;
struct wr_val *args;
int argc;
struct wr_val *results;
int res_c;
{
    struct wr_wmod *mod;
    struct wr_frm *f;
    int err;

    mod = inst->wi_wmod;
    if (fidx < 0 || fidx >= mod->wm_nfnc) return 4;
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
