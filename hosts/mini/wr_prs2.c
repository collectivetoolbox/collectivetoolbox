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
 * wr_prs2.c -- WebAssembly v1 binary section decoders (`wp_ptyp`..`wp_pdat`).
 */

int wp_ptyp(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    char *c_calloc();
    char *c_alloc();
    int n;
    int i;
    int j;
    int pc;
    int vt;
    if (wp_rulb(r, &n) != 0) return WR_EINV;
    if (n > 0) {
        mod->wm_typ = c_calloc(n, sizeof *mod->wm_typ);
        if (!mod->wm_typ) return WR_EOOM;
    }
    mod->wm_ntyp = n;
    for (i = 0; i < n; i++) {
        if (wp_rdu8(r, &vt) != 0 || vt != 0140) return WR_EINV;
        if (wp_rulb(r, &pc) != 0) return WR_EINV;
        mod->wm_typ[i].ft_npar = pc;
        if (pc > 0) {
            mod->wm_typ[i].ft_par = c_alloc(pc);
            if (!mod->wm_typ[i].ft_par) return WR_EOOM;
        }
        for (j = 0; j < pc; j++) {
            if (wp_rvtp(r, &vt) != 0) return WR_EINV;
            mod->wm_typ[i].ft_par[j] = vt;
        }
        if (wp_rulb(r, &pc) != 0 || pc > 8) return WR_EINV;
        mod->wm_typ[i].ft_nres = pc;
        for (j = 0; j < pc; j++) {
            if (wp_rvtp(r, &vt) != 0) return WR_EINV;
            mod->wm_typ[i].ft_res[j] = vt;
        }
    }
    return WR_OK;
}

int wp_grwf(mod, need)
struct wr_wmod *mod;
int need;
{
    char *c_calloc();
    char *c_mcpy();
    int ncap;
    struct wr_fdef *nbuf;
    if (need <= mod->wm_cfnc) return WR_OK;
    ncap = mod->wm_cfnc ? (mod->wm_cfnc * 2) : 16;
    while (ncap < need) ncap = ncap * 2;
    nbuf = c_calloc(ncap, sizeof *nbuf);
    if (!nbuf) return WR_EOOM;
    if (mod->wm_nfnc > 0) {
        c_mcpy(nbuf, mod->wm_fnc, mod->wm_nfnc * (sizeof *nbuf));
        c_free(mod->wm_fnc);
    }
    mod->wm_fnc = nbuf;
    mod->wm_cfnc = ncap;
    return WR_OK;
}

int wp_pimp(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    char *c_calloc();
    int n;
    int i;
    int k;
    if (wp_rulb(r, &n) != 0) return WR_EINV;
    if (n > 0) {
        mod->wm_imp = c_calloc(n, sizeof *mod->wm_imp);
        if (!mod->wm_imp) return WR_EOOM;
    }
    mod->wm_nimp = n;
    for (i = 0; i < n; i++) {
        if (wp_rnam(r, &mod->wm_imp[i].sy_mod) != 0) return WR_EINV;
        if (wp_rnam(r, &mod->wm_imp[i].sy_nam) != 0) return WR_EINV;
        if (wp_rdu8(r, &k) != 0 || k != 0) return WR_EINV;
        mod->wm_imp[i].sy_knd = k;
        if (wp_rulb(r, &k) != 0 || k < 0 || k >= mod->wm_ntyp) return WR_EINV;
        mod->wm_imp[i].sy_idx = k;
        if (wp_grwf(mod, mod->wm_nfnc + 1) != WR_OK) return WR_EOOM;
        mod->wm_fnc[mod->wm_nif].fd_tidx = k;
        mod->wm_nif++;
        mod->wm_nfnc++;
    }
    return WR_OK;
}

int wp_pfnc(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    int n;
    int i;
    int k;
    if (wp_rulb(r, &n) != 0) return WR_EINV;
    if (wp_grwf(mod, mod->wm_nif + n) != WR_OK) return WR_EOOM;
    for (i = 0; i < n; i++) {
        if (wp_rulb(r, &k) != 0 || k < 0 || k >= mod->wm_ntyp) return WR_EINV;
        mod->wm_fnc[mod->wm_nif + i].fd_tidx = k;
    }
    mod->wm_nfnc = mod->wm_nif + n;
    return WR_OK;
}

int wp_pexp(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    char *c_calloc();
    int n;
    int i;
    int k;
    if (wp_rulb(r, &n) != 0) return WR_EINV;
    if (n > 0) {
        mod->wm_exp = c_calloc(n, sizeof *mod->wm_exp);
        if (!mod->wm_exp) return WR_EOOM;
    }
    mod->wm_nexp = n;
    for (i = 0; i < n; i++) {
        if (wp_rnam(r, &mod->wm_exp[i].sy_nam) != 0) return WR_EINV;
        if (wp_rdu8(r, &k) != 0) return WR_EINV;
        mod->wm_exp[i].sy_knd = k;
        if (wp_rulb(r, &k) != 0) return WR_EINV;
        mod->wm_exp[i].sy_idx = k;
    }
    return WR_OK;
}

int wp_pglb(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    char *c_calloc();
    int n;
    int i;
    int k;
    int op;
    if (wp_rulb(r, &n) != 0) return WR_EINV;
    if (n > 0) {
        mod->wm_glb = c_calloc(n, sizeof *mod->wm_glb);
        if (!mod->wm_glb) return WR_EOOM;
    }
    mod->wm_nglb = n;
    for (i = 0; i < n; i++) {
        if (wp_rvtp(r, &k) != 0) return WR_EINV;
        mod->wm_glb[i].gb_typ = k;
        if (wp_rdu8(r, &k) != 0 || (k != 0 && k != 1)) return WR_EINV;
        mod->wm_glb[i].gb_mut = k;
        if (wp_rdu8(r, &op) != 0) return WR_EINV;
        if (op == 0101) {
            if (wp_r32l(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else if (op == 0102) {
            if (wp_r64l(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else if (op == 0320) {
            if (wp_rdu8(r, &k) != 0) return WR_EINV;
            wn_s32i(mod->wm_glb[i].gb_val, -1, 4);
        } else if (op == 0322) {
            if (wp_rulb(r, &k) != 0) return WR_EINV;
            wn_s32i(mod->wm_glb[i].gb_val, k, 4);
        } else if (op == 043) {
            if (wp_rulb(r, &k) != 0 || k < 0 || k >= i) return WR_EINV;
            wn_copy(mod->wm_glb[i].gb_val, mod->wm_glb[k].gb_val, 16);
        } else if (op == 0375) {
            if (wp_rulb(r, &k) != 0 || k != 014) return WR_EINV;
            if (wp_rv12(r, mod->wm_glb[i].gb_val) != 0) return WR_EINV;
        } else {
            return WR_EINV;
        }
        if (wp_rdu8(r, &k) != 0 || k != 013) return WR_EINV;
    }
    return WR_OK;
}

int wp_pmem(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    int n;
    int i;
    int fl;
    char min4[4];
    char max4[4];
    char lim4[4];

    if (wp_rulb(r, &n) != 0 || n > 1) return WR_EINV;
    lim4[0] = 0; lim4[1] = 0; lim4[2] = 1; lim4[3] = 0;
    for (i = 0; i < n; i++) {
        if (wp_rdu8(r, &fl) != 0 || (fl & ~1) != 0) return WR_EINV;
        if (wp_ru32(r, min4) != 0 || wn_cmpu(min4, lim4, 4) > 0) return WR_EINV;
        wn_copy(mod->wm_min4, min4, 4);
        if (fl & 1) {
            if (wp_ru32(r, max4) != 0 ||
                wn_cmpu(max4, lim4, 4) > 0 ||
                wn_cmpu(max4, min4, 4) < 0) return WR_EINV;
            wn_copy(mod->wm_max4, max4, 4);
        }
    }
    return WR_OK;
}

int wp_ptbl(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    int n;
    int i;
    int fl;
    int k;
    if (wp_rulb(r, &n) != 0 || n > 1) return WR_EINV;
    for (i = 0; i < n; i++) {
        if (wp_rdu8(r, &k) != 0 || (k != 0160 && k != 0157)) return WR_EINV;
        if (wp_rdu8(r, &fl) != 0 || (fl & ~1) != 0) return WR_EINV;
        if (wp_rulb(r, &k) != 0) return WR_EINV;
        mod->wm_tmin = k;
        if (fl & 1) {
            if (wp_rulb(r, &k) != 0 || k < mod->wm_tmin) return WR_EINV;
            mod->wm_tmax = k;
        }
    }
    return WR_OK;
}

int wp_pelm(inst, mod, r)
struct wr_wins *inst;
struct wr_wmod *mod;
struct wr_rdr *r;
{
    char *c_calloc();
    int n;
    int i;
    int j;
    int fl;
    int act;
    int uex;
    int tidx;
    int off;
    int op;
    int nelm;
    int fi;

    if (wp_rulb(r, &n) != 0) return WR_EINV;
    if (!inst && mod && n > 0) {
        mod->wm_eseg = c_calloc(n, sizeof *mod->wm_eseg);
        if (!mod->wm_eseg) return WR_EOOM;
        mod->wm_neseg = n;
    }
    for (i = 0; i < n; i++) {
        if (wp_rulb(r, &fl) != 0 || fl > 7) return WR_EINV;
        act = !(fl & 1);
        uex = (fl & 4) != 0;
        tidx = 0;
        if (act && (fl & 2) && wp_rulb(r, &tidx) != 0) return WR_EINV;
        off = 0;
        if (act) {
            if (wp_rdu8(r, &op) != 0) return WR_EINV;
            if (op == 0101) {
                if (wp_rslb(r, &off) != 0) return WR_EINV;
            } else if (op == 043) {
                if (wp_rulb(r, &fi) != 0) return WR_EINV;
                if (inst && fi >= 0 && fi < inst->wi_nglb) {
                    if (!wn_fiti(inst->wi_glb[fi].gb_val, &off)) return WR_ETRAP;
                }
            } else {
                return WR_EINV;
            }
            if (wp_rdu8(r, &op) != 0 || op != 013) return WR_EINV;
        }
        if (fl != 0 && fl != 4) {
            if (wp_rdu8(r, &op) != 0) return WR_EINV;
        }
        if (!inst && mod && i < mod->wm_neseg) {
            wn_copy(mod->wm_eseg[i].sg_off4, r->rd_pos4, 4);
            mod->wm_eseg[i].sg_pas = !act;
            mod->wm_eseg[i].sg_exp = uex;
        }
        if (wp_rulb(r, &nelm) != 0) return WR_EINV;
        if (!inst && mod && i < mod->wm_neseg) {
            mod->wm_eseg[i].sg_cnt = nelm;
        }
        if (act && inst) {
            if (tidx != 0 || off < 0 || off + nelm > inst->wi_ntbl) {
                return WR_ETRAP;
            }
        }
        for (j = 0; j < nelm; j++) {
            fi = -1;
            if (uex) {
                if (wp_rdu8(r, &op) != 0) return WR_EINV;
                if (op == 0322) {
                    if (wp_rulb(r, &fi) != 0) return WR_EINV;
                } else if (op == 0320) {
                    if (wp_rdu8(r, &op) != 0) return WR_EINV;
                } else {
                    return WR_EINV;
                }
                if (wp_rdu8(r, &op) != 0 || op != 013) return WR_EINV;
            } else {
                if (wp_rulb(r, &fi) != 0) return WR_EINV;
            }
            if (act && inst && tidx == 0) {
                inst->wi_tbl[off + j] = fi;
            }
        }
        if ((fl & 3) == 3 && inst && inst->wi_edrp && i < mod->wm_neseg) {
            inst->wi_edrp[i] = 1;
        }
    }
    return WR_OK;
}

int wp_pstr(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    int idx;
    if (wp_rulb(r, &idx) != 0 || idx < 0 || idx >= mod->wm_nfnc) return WR_EINV;
    mod->wm_strt = idx;
    return WR_OK;
}

int wp_pcod(mod, r)
struct wr_wmod *mod;
struct wr_rdr *r;
{
    char *c_alloc();
    int count;
    int i;
    int ldcnt;
    int fi;
    int lc;
    int tot;
    int j;
    int k;
    int n;
    int vt;
    char bsz4[4];
    char bst4[4];
    char bend[4];
    char psav[4];
    struct wr_ftyp *ft;

    if (wp_rulb(r, &count) != 0) return WR_EINV;
    if (mod->wm_nif + count != mod->wm_nfnc) return WR_EINV;
    for (i = 0; i < count; i++) {
        if (wp_ru32(r, bsz4) != 0) return WR_EINV;
        wn_copy(bst4, r->rd_pos4, 4);
        wn_add(bend, bst4, bsz4, 4);
        if (wn_cmpu(bend, bst4, 4) < 0 ||
            wn_cmpu(bend, r->rd_end4, 4) > 0) return WR_EINV;
        if (wp_rulb(r, &ldcnt) != 0) return WR_EINV;
        fi = mod->wm_nif + i;
        ft = &mod->wm_typ[mod->wm_fnc[fi].fd_tidx];
        wn_copy(psav, r->rd_pos4, 4);
        tot = ft->ft_npar;
        for (j = 0; j < ldcnt; j++) {
            if (wp_rulb(r, &n) != 0 || wp_rvtp(r, &vt) != 0) return WR_EINV;
            if (n < 0 || tot + n < tot || tot + n > 4096) return WR_EINV;
            tot = tot + n;
        }
        if (tot > 0) {
            mod->wm_fnc[fi].fd_loc = c_alloc(tot);
            if (!mod->wm_fnc[fi].fd_loc) return WR_EOOM;
        }
        lc = 0;
        for (k = 0; k < ft->ft_npar; k++) {
            mod->wm_fnc[fi].fd_loc[lc++] = ft->ft_par[k];
        }
        wn_copy(r->rd_pos4, psav, 4);
        for (j = 0; j < ldcnt; j++) {
            if (wp_rulb(r, &n) != 0 || wp_rvtp(r, &vt) != 0) return WR_EINV;
            for (k = 0; k < n; k++) {
                mod->wm_fnc[fi].fd_loc[lc++] = vt;
            }
        }
        mod->wm_fnc[fi].fd_nloc = lc;
        wn_copy(mod->wm_fnc[fi].fd_cof4, r->rd_pos4, 4);
        wn_sub(psav, r->rd_pos4, bst4, 4);
        if (wn_cmpu(bsz4, psav, 4) < 0) return WR_EINV;
        wn_sub(mod->wm_fnc[fi].fd_cln4, bsz4, psav, 4);
        wn_copy(r->rd_pos4, bend, 4);
    }
    return WR_OK;
}

int wp_pdat(inst, mod, r)
struct wr_wins *inst;
struct wr_wmod *mod;
struct wr_rdr *r;
{
    char *c_calloc();
    int n;
    int i;
    int fl;
    int pas;
    int op;
    char off4[4];
    char dln4[4];
    char dof4[4];
    char o8[8];
    char l8[8];
    char m8[8];

    if (wp_rulb(r, &n) != 0) return WR_EINV;
    if (!inst && n > 0) {
        mod->wm_dseg = c_calloc(n, sizeof *mod->wm_dseg);
        if (!mod->wm_dseg) return WR_EOOM;
        mod->wm_ndseg = n;
    }
    for (i = 0; i < n; i++) {
        if (wp_rulb(r, &fl) != 0 || fl > 2) return WR_EINV;
        pas = (fl == 1);
        if (fl == 2) {
            if (wp_rulb(r, &op) != 0 || op != 0) return WR_EINV;
        }
        wn_zero(off4, 4);
        if (!pas) {
            if (wp_rdu8(r, &op) != 0) return WR_EINV;
            if (op == 0101) {
                if (wp_r32l(r, off4) != 0) return WR_EINV;
            } else if (op == 043) {
                if (wp_rulb(r, &op) != 0) return WR_EINV;
                if (inst && op >= 0 && op < inst->wi_nglb) {
                    wn_copy(off4, inst->wi_glb[op].gb_val, 4);
                }
            } else {
                return WR_EINV;
            }
            if (wp_rdu8(r, &op) != 0 || op != 013) return WR_EINV;
        }
        if (wp_ru32(r, dln4) != 0) return WR_EINV;
        wn_copy(dof4, r->rd_pos4, 4);
        if (wp_skp4(r, dln4) != 0) return WR_EINV;
        if (!inst) {
            wn_copy(mod->wm_dseg[i].sg_off4, dof4, 4);
            wn_copy(mod->wm_dseg[i].sg_len4, dln4, 4);
            mod->wm_dseg[i].sg_pas = pas;
        } else if (!pas) {
            wn_zero(o8, 8); wn_copy(o8, off4, 4);
            wn_zero(l8, 8); wn_copy(l8, dln4, 4);
            wn_zero(m8, 8); wn_copy(m8, inst->wi_mem.vm_sz4, 4);
            wn_add(o8, o8, l8, 8);
            if (wn_cmpu(o8, m8, 8) > 0) return WR_ETRAP;
            if (!wn_eqz(dln4, 4)) {
                if (vm_vcpy(&inst->wi_mem, off4, &mod->wm_vbyt, dof4, dln4) != 0) {
                    return WR_EOOM;
                }
            }
        }
    }
    return WR_OK;
}
