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
 * wr_prs3.c -- `vmem_t`-backed WebAssembly module loader (`wp_pmod`, `wp_load`,
 * `wp_ldfl`), destructor (`wp_free`), export lookup (`wp_fexp`), and host
 * import binder (`wp_ahst`).
 */

int wp_pmod(mod)
struct wr_wmod *mod;
{
    struct wr_rdr r;
    struct wr_rdr sr;
    char hdr[8];
    char z4[4];
    char min8[4];
    char slen4[4];
    int id;
    int err;

    wn_zero(z4, 4);
    wn_u32i(min8, 8, 4);
    if (wn_cmpu(mod->wm_vbyt.vm_sz4, min8, 4) < 0) return WR_EINV;
    if (vm_rd(&mod->wm_vbyt, z4, hdr, 8) != 0) return WR_EINV;
    if ((hdr[0] & 0377) != 0 || (hdr[1] & 0377) != 0141 ||
        (hdr[2] & 0377) != 0163 || (hdr[3] & 0377) != 0155 ||
        (hdr[4] & 0377) != 1 || hdr[5] != 0 || hdr[6] != 0 || hdr[7] != 0) {
        return WR_EINV;
    }

    r.rd_vm = &mod->wm_vbyt;
    wn_copy(r.rd_pos4, min8, 4);
    wn_copy(r.rd_end4, mod->wm_vbyt.vm_sz4, 4);

    while (!wp_eof(&r)) {
        if (wp_rdu8(&r, &id) != 0 || wp_ru32(&r, slen4) != 0) return WR_EINV;
        wn_copy(sr.rd_pos4, r.rd_pos4, 4);
        if (wp_skp4(&r, slen4) != 0) return WR_EINV;
        sr.rd_vm = &mod->wm_vbyt;
        wn_copy(sr.rd_end4, r.rd_pos4, 4);

        err = WR_OK;
        if (id == 0) {
            /* Section 0: custom section ignored */
        } else if (id == 1) err = wp_ptyp(mod, &sr);
        else if (id == 2) err = wp_pimp(mod, &sr);
        else if (id == 3) err = wp_pfnc(mod, &sr);
        else if (id == 4) err = wp_ptbl(mod, &sr);
        else if (id == 5) err = wp_pmem(mod, &sr);
        else if (id == 6) err = wp_pglb(mod, &sr);
        else if (id == 7) err = wp_pexp(mod, &sr);
        else if (id == 8) err = wp_pstr(mod, &sr);
        else if (id == 9) err = wp_pelm(C_NULL, mod, &sr);
        else if (id == 10) err = wp_pcod(mod, &sr);
        else if (id == 11) err = wp_pdat(C_NULL, mod, &sr);
        else if (id == 12) {
            if (wp_rulb(&sr, &err) != 0 || !wp_eof(&sr)) err = WR_EINV;
            else err = WR_OK;
        } else {
            err = WR_EINV;
        }
        if (err != WR_OK) return err;
        if (id != 0 && !wp_eof(&sr)) return WR_EINV;
    }
    return WR_OK;
}

int wp_free(mod)
struct wr_wmod *mod;
{
    int i;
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
    if (mod->wm_vbyt.vm_id > 0) {
        vm_free(&mod->wm_vbyt);
    }
    mod->wm_typ = C_NULL;  mod->wm_ntyp = 0;
    mod->wm_fnc = C_NULL;  mod->wm_nfnc = 0; mod->wm_cfnc = 0;
    mod->wm_exp = C_NULL;  mod->wm_nexp = 0;
    mod->wm_imp = C_NULL;  mod->wm_nimp = 0;
    mod->wm_glb = C_NULL;  mod->wm_nglb = 0;
    mod->wm_dseg = C_NULL; mod->wm_ndseg = 0;
    mod->wm_eseg = C_NULL; mod->wm_neseg = 0;
    return 0;
}

int wp_load(mod, bytes, len)
struct wr_wmod *mod;
char *bytes;
int len;
{
    char *c_mset();
    char len4[4];
    char z4[4];
    int err;

    c_mset(mod, 0, sizeof *mod);
    mod->wm_strt = -1;
    mod->wm_tmax = -1;
    wn_s32i(mod->wm_max4, -1, 4);
    if (len < 8) return WR_EINV;
    vm_init(&mod->wm_vbyt);
    wn_u32i(len4, len, 4);
    wn_zero(z4, 4);
    if (vm_grow(&mod->wm_vbyt, len4) != 0 ||
        vm_wr(&mod->wm_vbyt, z4, bytes, len) != 0) {
        vm_free(&mod->wm_vbyt);
        return WR_EOOM;
    }
    err = wp_pmod(mod);
    if (err != WR_OK) wp_free(mod);
    return err;
}

int wp_ldfl(mod, path)
struct wr_wmod *mod;
char *path;
{
    C_FILE *c_open();
    char *c_mset();
    C_FILE *fp;
    char buf[512];
    char pos4[4];
    char npos[4];
    char nr4[4];
    int nr;
    int err;

    fp = c_open(path, "rb");
    if (!fp) return WR_EINV;
    c_mset(mod, 0, sizeof *mod);
    mod->wm_strt = -1;
    mod->wm_tmax = -1;
    wn_s32i(mod->wm_max4, -1, 4);
    vm_init(&mod->wm_vbyt);
    wn_zero(pos4, 4);
    for (;;) {
        nr = c_read(fp, buf, 512);
        if (nr < 0) {
            c_close(fp);
            vm_free(&mod->wm_vbyt);
            return WR_EINV;
        }
        if (nr == 0) break;
        wn_u32i(nr4, nr, 4);
        wn_add(npos, pos4, nr4, 4);
        if (vm_grow(&mod->wm_vbyt, npos) != 0 ||
            vm_wr(&mod->wm_vbyt, pos4, buf, nr) != 0) {
            c_close(fp);
            vm_free(&mod->wm_vbyt);
            return WR_EOOM;
        }
        wn_copy(pos4, npos, 4);
    }
    c_close(fp);
    err = wp_pmod(mod);
    if (err != WR_OK) wp_free(mod);
    return err;
}

int wp_fexp(mod, name, kind)
struct wr_wmod *mod;
char *name;
int kind;
{
    int i;
    for (i = 0; i < mod->wm_nexp; i++) {
        if (mod->wm_exp[i].sy_knd == kind &&
            c_scmp(mod->wm_exp[i].sy_nam, name) == 0) {
            return mod->wm_exp[i].sy_idx;
        }
    }
    return -1;
}

int wp_ahst(inst, module, name, fn, tidx)
struct wr_wins *inst;
char *module;
char *name;
int (*fn)();
int tidx;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_alloc();
    int len;
    struct wr_sym *hi;
    if (!inst->wi_himp) {
        inst->wi_himp = c_calloc(8, sizeof *inst->wi_himp);
        if (!inst->wi_himp) return WR_EOOM;
    }
    if (inst->wi_nhim >= 8) return WR_EOOM;
    hi = &inst->wi_himp[inst->wi_nhim++];
    len = c_slen(module);
    hi->sy_mod = c_alloc(len + 1);
    if (!hi->sy_mod) return WR_EOOM;
    c_mcpy(hi->sy_mod, module, len + 1);
    len = c_slen(name);
    hi->sy_nam = c_alloc(len + 1);
    if (!hi->sy_nam) return WR_EOOM;
    c_mcpy(hi->sy_nam, name, len + 1);
    hi->sy_fn = fn;
    hi->sy_idx = tidx;
    return WR_OK;
}
