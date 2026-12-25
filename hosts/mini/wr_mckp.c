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
 * wr_mckp.c -- `O(1)`-attach WebAssembly module metadata serializer (`we_msav`,
 * `we_mres`, `we_mdet`, `we_mdrp`) for 16-bit Research UNIX V4/V5 multi-pass
 * cooperating execution (`dc-wini`, `dc-wrun`, `dc-wxop`).
 */

int wm_wstr(fp, s)
C_FILE *fp;
char *s;
{
    char b2[2];
    int len;
    len = s ? c_slen(s) : 0;
    we_w16(b2, len);
    if (c_write(fp, b2, 2) != 2) return -1;
    if (len > 0 && c_write(fp, s, len) != len) return -1;
    return 0;
}

int wm_rstr(fp, out)
C_FILE *fp;
char **out;
{
    char *c_alloc();
    char b2[2];
    int len;
    char *buf;
    if (c_read(fp, b2, 2) != 2) return -1;
    len = we_r16s(b2);
    if (len < 0) return -1;
    buf = c_alloc(len + 1);
    if (!buf) return -1;
    if (len > 0 && c_read(fp, buf, len) != len) {
        c_free(buf);
        return -1;
    }
    buf[len] = 0;
    *out = buf;
    return 0;
}

int we_mdet(mod)
struct wr_wmod *mod;
{
    int i;
    if (mod->wm_vbyt.vm_id > 0) {
        vm_det(&mod->wm_vbyt);
    }
    mod->wm_vbyt.vm_id = 0;
    mod->wm_vbyt.vm_pgd = 0;
    mod->wm_vbyt.vm_msh = -1;
    for (i = 0; i < mod->wm_ntyp; i++) {
        if (mod->wm_typ[i].ft_par) c_free(mod->wm_typ[i].ft_par);
    }
    if (mod->wm_typ) c_free(mod->wm_typ);
    for (i = 0; i < mod->wm_nfnc; i++) {
        if (mod->wm_fnc[i].fd_loc) c_free(mod->wm_fnc[i].fd_loc);
    }
    if (mod->wm_fnc) c_free(mod->wm_fnc);
    for (i = 0; i < mod->wm_nexp; i++) {
        if (mod->wm_exp[i].sy_nam) c_free(mod->wm_exp[i].sy_nam);
    }
    if (mod->wm_exp) c_free(mod->wm_exp);
    for (i = 0; i < mod->wm_nimp; i++) {
        if (mod->wm_imp[i].sy_mod) c_free(mod->wm_imp[i].sy_mod);
        if (mod->wm_imp[i].sy_nam) c_free(mod->wm_imp[i].sy_nam);
    }
    if (mod->wm_imp) c_free(mod->wm_imp);
    if (mod->wm_glb) c_free(mod->wm_glb);
    if (mod->wm_dseg) c_free(mod->wm_dseg);
    if (mod->wm_eseg) c_free(mod->wm_eseg);
    return 0;
}

int we_msav(mod, path)
struct wr_wmod *mod;
char *path;
{
    C_FILE *c_open();
    char *c_mcpy();
    char *c_mset();
    C_FILE *fp;
    char hdr[48];
    int i;
    int n;

    if (vm_det(&mod->wm_vbyt) != 0) return WR_EOOM;
    fp = c_open(path, "wb");
    if (!fp) return WR_EOOM;

    c_mset(hdr, 0, 48);
    hdr[0] = 0127; hdr[1] = 0122; hdr[2] = 0115; hdr[3] = 0104;
    we_w16(hdr + 4,  mod->wm_ntyp);
    we_w16(hdr + 6,  mod->wm_nfnc);
    we_w16(hdr + 8,  mod->wm_nif);
    we_w16(hdr + 10, mod->wm_nexp);
    we_w16(hdr + 12, mod->wm_nimp);
    we_w16(hdr + 14, mod->wm_strt);
    we_w16(hdr + 16, mod->wm_tmin);
    we_w16(hdr + 18, mod->wm_tmax);
    we_w16(hdr + 20, mod->wm_ndseg);
    we_w16(hdr + 22, mod->wm_neseg);
    c_mcpy(hdr + 24, mod->wm_min4, 4);
    c_mcpy(hdr + 28, mod->wm_max4, 4);
    we_w16(hdr + 32, mod->wm_vbyt.vm_id);
    c_mcpy(hdr + 34, mod->wm_vbyt.vm_sz4, 4);
    we_w16(hdr + 38, mod->wm_vbyt.vm_msh);
    hdr[40] = (mod->wm_vbyt.vm_msh < 0) ? 0377 : 0;
    hdr[41] = hdr[40];
    if (c_write(fp, hdr, 48) != 48) { c_close(fp); return WR_EOOM; }

    for (i = 0; i < mod->wm_ntyp; i++) {
        n = mod->wm_typ[i].ft_npar;
        we_w16(hdr + 0, n);
        we_w16(hdr + 2, mod->wm_typ[i].ft_nres);
        c_mcpy(hdr + 4, mod->wm_typ[i].ft_res, 8);
        if (c_write(fp, hdr, 12) != 12) { c_close(fp); return WR_EOOM; }
        if (n > 0 && c_write(fp, mod->wm_typ[i].ft_par, n) != n) {
            c_close(fp);
            return WR_EOOM;
        }
    }
    for (i = 0; i < mod->wm_nfnc; i++) {
        n = mod->wm_fnc[i].fd_nloc;
        c_mcpy(hdr + 0, mod->wm_fnc[i].fd_cof4, 4);
        c_mcpy(hdr + 4, mod->wm_fnc[i].fd_cln4, 4);
        we_w16(hdr + 8, mod->wm_fnc[i].fd_tidx);
        we_w16(hdr + 10, n);
        if (c_write(fp, hdr, 12) != 12) { c_close(fp); return WR_EOOM; }
        if (n > 0 && c_write(fp, mod->wm_fnc[i].fd_loc, n) != n) {
            c_close(fp);
            return WR_EOOM;
        }
    }
    for (i = 0; i < mod->wm_nexp; i++) {
        we_w16(hdr + 0, mod->wm_exp[i].sy_knd);
        we_w16(hdr + 2, mod->wm_exp[i].sy_idx);
        if (c_write(fp, hdr, 4) != 4 ||
            wm_wstr(fp, mod->wm_exp[i].sy_nam) != 0) {
            c_close(fp);
            return WR_EOOM;
        }
    }
    for (i = 0; i < mod->wm_nimp; i++) {
        we_w16(hdr + 0, mod->wm_imp[i].sy_knd);
        we_w16(hdr + 2, mod->wm_imp[i].sy_idx);
        if (c_write(fp, hdr, 4) != 4 ||
            wm_wstr(fp, mod->wm_imp[i].sy_mod) != 0 ||
            wm_wstr(fp, mod->wm_imp[i].sy_nam) != 0) {
            c_close(fp);
            return WR_EOOM;
        }
    }
    for (i = 0; i < mod->wm_ndseg; i++) {
        c_mcpy(hdr + 0, mod->wm_dseg[i].sg_off4, 4);
        c_mcpy(hdr + 4, mod->wm_dseg[i].sg_len4, 4);
        we_w16(hdr + 8, mod->wm_dseg[i].sg_cnt);
        hdr[10] = mod->wm_dseg[i].sg_pas ? 1 : 0;
        hdr[11] = mod->wm_dseg[i].sg_exp ? 1 : 0;
        if (c_write(fp, hdr, 12) != 12) { c_close(fp); return WR_EOOM; }
    }
    for (i = 0; i < mod->wm_neseg; i++) {
        c_mcpy(hdr + 0, mod->wm_eseg[i].sg_off4, 4);
        c_mcpy(hdr + 4, mod->wm_eseg[i].sg_len4, 4);
        we_w16(hdr + 8, mod->wm_eseg[i].sg_cnt);
        hdr[10] = mod->wm_eseg[i].sg_pas ? 1 : 0;
        hdr[11] = mod->wm_eseg[i].sg_exp ? 1 : 0;
        if (c_write(fp, hdr, 12) != 12) { c_close(fp); return WR_EOOM; }
    }
    c_close(fp);
    return WR_OK;
}

int we_mres(mod, path)
struct wr_wmod *mod;
char *path;
{
    C_FILE *c_open();
    char *c_calloc();
    char *c_alloc();
    char *c_mcpy();
    char *c_mset();
    C_FILE *fp;
    char hdr[48];
    int i;
    int n;

    c_mset(mod, 0, sizeof *mod);
    fp = c_open(path, "rb");
    if (!fp) return WR_EINV;
    if (c_read(fp, hdr, 48) != 48 ||
        (hdr[0] & 0377) != 0127 || (hdr[1] & 0377) != 0122 ||
        (hdr[2] & 0377) != 0115 || (hdr[3] & 0377) != 0104) {
        c_close(fp);
        return WR_EINV;
    }
    mod->wm_ntyp  = we_r16s(hdr + 4);
    mod->wm_nfnc  = we_r16s(hdr + 6);
    mod->wm_cfnc  = mod->wm_nfnc;
    mod->wm_nif   = we_r16s(hdr + 8);
    mod->wm_nexp  = we_r16s(hdr + 10);
    mod->wm_nimp  = we_r16s(hdr + 12);
    mod->wm_strt  = we_r16s(hdr + 14);
    mod->wm_tmin  = we_r16s(hdr + 16);
    mod->wm_tmax  = we_r16s(hdr + 18);
    mod->wm_ndseg = we_r16s(hdr + 20);
    mod->wm_neseg = we_r16s(hdr + 22);
    c_mcpy(mod->wm_min4, hdr + 24, 4);
    c_mcpy(mod->wm_max4, hdr + 28, 4);
    i = we_r16s(hdr + 32);
    n = ((hdr[40] & 0377) == 0377) ? -1 : we_r16s(hdr + 38);
    vm_att(&mod->wm_vbyt, i, hdr + 34, n);

    if (mod->wm_ntyp > 0) {
        mod->wm_typ = c_calloc(mod->wm_ntyp, sizeof *mod->wm_typ);
        if (!mod->wm_typ) { c_close(fp); return WR_EOOM; }
        for (i = 0; i < mod->wm_ntyp; i++) {
            if (c_read(fp, hdr, 12) != 12) { c_close(fp); return WR_EINV; }
            n = we_r16s(hdr + 0);
            mod->wm_typ[i].ft_npar = n;
            mod->wm_typ[i].ft_nres = we_r16s(hdr + 2);
            c_mcpy(mod->wm_typ[i].ft_res, hdr + 4, 8);
            if (n > 0) {
                mod->wm_typ[i].ft_par = c_alloc(n);
                if (!mod->wm_typ[i].ft_par ||
                    c_read(fp, mod->wm_typ[i].ft_par, n) != n) {
                    c_close(fp);
                    return WR_EINV;
                }
            }
        }
    }
    if (mod->wm_nfnc > 0) {
        mod->wm_fnc = c_calloc(mod->wm_nfnc, sizeof *mod->wm_fnc);
        if (!mod->wm_fnc) { c_close(fp); return WR_EOOM; }
        for (i = 0; i < mod->wm_nfnc; i++) {
            if (c_read(fp, hdr, 12) != 12) { c_close(fp); return WR_EINV; }
            c_mcpy(mod->wm_fnc[i].fd_cof4, hdr + 0, 4);
            c_mcpy(mod->wm_fnc[i].fd_cln4, hdr + 4, 4);
            mod->wm_fnc[i].fd_tidx = we_r16s(hdr + 8);
            n = we_r16s(hdr + 10);
            mod->wm_fnc[i].fd_nloc = n;
            if (n > 0) {
                mod->wm_fnc[i].fd_loc = c_alloc(n);
                if (!mod->wm_fnc[i].fd_loc ||
                    c_read(fp, mod->wm_fnc[i].fd_loc, n) != n) {
                    c_close(fp);
                    return WR_EINV;
                }
            }
        }
    }
    if (mod->wm_nexp > 0) {
        mod->wm_exp = c_calloc(mod->wm_nexp, sizeof *mod->wm_exp);
        if (!mod->wm_exp) { c_close(fp); return WR_EOOM; }
        for (i = 0; i < mod->wm_nexp; i++) {
            if (c_read(fp, hdr, 4) != 4 ||
                wm_rstr(fp, &mod->wm_exp[i].sy_nam) != 0) {
                c_close(fp);
                return WR_EINV;
            }
            mod->wm_exp[i].sy_knd = we_r16s(hdr + 0);
            mod->wm_exp[i].sy_idx = we_r16s(hdr + 2);
        }
    }
    if (mod->wm_nimp > 0) {
        mod->wm_imp = c_calloc(mod->wm_nimp, sizeof *mod->wm_imp);
        if (!mod->wm_imp) { c_close(fp); return WR_EOOM; }
        for (i = 0; i < mod->wm_nimp; i++) {
            if (c_read(fp, hdr, 4) != 4 ||
                wm_rstr(fp, &mod->wm_imp[i].sy_mod) != 0 ||
                wm_rstr(fp, &mod->wm_imp[i].sy_nam) != 0) {
                c_close(fp);
                return WR_EINV;
            }
            mod->wm_imp[i].sy_knd = we_r16s(hdr + 0);
            mod->wm_imp[i].sy_idx = we_r16s(hdr + 2);
        }
    }
    if (mod->wm_ndseg > 0) {
        mod->wm_dseg = c_calloc(mod->wm_ndseg, sizeof *mod->wm_dseg);
        if (!mod->wm_dseg) { c_close(fp); return WR_EOOM; }
        for (i = 0; i < mod->wm_ndseg; i++) {
            if (c_read(fp, hdr, 12) != 12) { c_close(fp); return WR_EINV; }
            c_mcpy(mod->wm_dseg[i].sg_off4, hdr + 0, 4);
            c_mcpy(mod->wm_dseg[i].sg_len4, hdr + 4, 4);
            mod->wm_dseg[i].sg_cnt = we_r16s(hdr + 8);
            mod->wm_dseg[i].sg_pas = hdr[10] & 0377;
            mod->wm_dseg[i].sg_exp = hdr[11] & 0377;
        }
    }
    if (mod->wm_neseg > 0) {
        mod->wm_eseg = c_calloc(mod->wm_neseg, sizeof *mod->wm_eseg);
        if (!mod->wm_eseg) { c_close(fp); return WR_EOOM; }
        for (i = 0; i < mod->wm_neseg; i++) {
            if (c_read(fp, hdr, 12) != 12) { c_close(fp); return WR_EINV; }
            c_mcpy(mod->wm_eseg[i].sg_off4, hdr + 0, 4);
            c_mcpy(mod->wm_eseg[i].sg_len4, hdr + 4, 4);
            mod->wm_eseg[i].sg_cnt = we_r16s(hdr + 8);
            mod->wm_eseg[i].sg_pas = hdr[10] & 0377;
            mod->wm_eseg[i].sg_exp = hdr[11] & 0377;
        }
    }
    c_close(fp);
    return WR_OK;
}

int we_mdrp(mod_f, st_f)
char *mod_f;
char *st_f;
{
    C_FILE *c_open();
    C_FILE *fp;
    char hdr[48];
    vmem_t v;
    int id;
    int msh;

    fp = c_open(mod_f, "rb");
    if (fp) {
        if (c_read(fp, hdr, 48) == 48 &&
            (hdr[0] & 0377) == 0127 && (hdr[2] & 0377) == 0115) {
            id = we_r16s(hdr + 32);
            msh = ((hdr[40] & 0377) == 0377) ? -1 : we_r16s(hdr + 38);
            vm_att(&v, id, hdr + 34, msh);
            vm_free(&v);
        }
        c_close(fp);
        c_unl(mod_f);
    }
    fp = c_open(st_f, "rb");
    if (fp) {
        if (c_read(fp, hdr, 32) == 32 &&
            (hdr[0] & 0377) == 0127 && (hdr[2] & 0377) == 0123) {
            id = we_r16s(hdr + 8);
            msh = ((hdr[18] & 0377) == 0377) ? -1 : we_r16s(hdr + 16);
            vm_att(&v, id, hdr + 12, msh);
            vm_free(&v);
        }
        c_close(fp);
        c_unl(st_f);
    }
    return 0;
}
