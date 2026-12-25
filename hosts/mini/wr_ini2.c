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
 * wr_ini2.c -- `we_pini`: WebAssembly instance memory, global, table, and
 * active data/element segment initializer (pushing any `start` frame onto
 * `inst->wi_frm` without pulling `we_run` into `dc-wini`).
 */

int we_pini(inst, mod)
struct wr_wins *inst;
struct wr_wmod *mod;
{
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    struct wr_sym *shi;
    struct wr_frm *f;
    int snh;
    int syc;
    int i;
    int id;
    int err;
    char slen4[4];
    char cap4[4];
    struct wr_rdr r;
    struct wr_rdr sr;

    shi = inst->wi_himp;
    snh = inst->wi_nhim;
    syc = inst->wi_ychn;
    c_mset(inst, 0, sizeof *inst);
    inst->wi_himp = shi;
    inst->wi_nhim = snh;
    inst->wi_ychn = syc;
    inst->wi_wmod = mod;

    vm_init(&inst->wi_mem);
    wn_copy(inst->wi_mpgs, mod->wm_min4, 4);
    cap4[0] = 0377; cap4[1] = 0377; cap4[2] = 0; cap4[3] = 0;
    if (wn_cmpu(inst->wi_mpgs, cap4, 4) > 0) return WR_EOOM;
    if (!wn_eqz(inst->wi_mpgs, 4)) {
        wn_shl(slen4, inst->wi_mpgs, 16, 4);
        if (vm_grow(&inst->wi_mem, slen4) != 0) return WR_EOOM;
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

    wn_u32i(cap4, 8, 4);
    r.rd_vm = &mod->wm_vbyt;
    wn_copy(r.rd_pos4, cap4, 4);
    wn_copy(r.rd_end4, mod->wm_vbyt.vm_sz4, 4);
    while (!wp_eof(&r)) {
        if (wp_rdu8(&r, &id) != 0 || wp_ru32(&r, slen4) != 0) break;
        wn_copy(sr.rd_pos4, r.rd_pos4, 4);
        if (wp_skp4(&r, slen4) != 0) break;
        sr.rd_vm = &mod->wm_vbyt;
        wn_copy(sr.rd_end4, r.rd_pos4, 4);
        err = WR_OK;
        if (id == 11) err = wp_pdat(inst, mod, &sr);
        else if (id == 9) err = wp_pelm(inst, mod, &sr);
        if (err != WR_OK) return err;
    }

    if (mod->wm_strt >= 0) {
        if (mod->wm_strt >= mod->wm_nfnc) return 4;
        if (mod->wm_strt < mod->wm_nif) return 4;
        if (we_fgro(inst) != WR_OK) return WR_EOOM;
        if (we_fget(&f, mod->wm_fnc[mod->wm_strt].fd_nloc) != WR_OK) {
            we_fput(f);
            return WR_EOOM;
        }
        err = we_inif(mod, f, mod->wm_strt, C_NULL, 0);
        if (err != WR_OK) {
            we_fput(f);
            return err;
        }
        inst->wi_frm[inst->wi_nfrm++] = f;
    }
    return WR_OK;
}
