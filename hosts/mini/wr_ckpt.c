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
 * wr_ckpt.c -- Suspended WebAssembly instance disk checkpoint & resume
 * serializer (`we_isav` / `we_ires`) for 16-bit UNIX V4/V5 multi-pass yields.
 */

/* we_w16: write 16-bit little-endian integer `v` into `p[0..1]`. */
int we_w16(p, v)
char *p;
int v;
{
    p[0] = v & 0377;
    p[1] = (v >> 8) & 0377;
    return 0;
}

/* we_r16s: read signed 16-bit little-endian integer from `p[0..1]`. */
int we_r16s(p)
char *p;
{
    int u;
    u = (p[0] & 0377) | ((p[1] & 0377) << 8);
    if ((u & 0100000) != 0) {
        return u - 32768 - 32768;
    }
    return u;
}

/*
 * we_isav: flush `inst->wi_mem` to disk shards (`vm_det`) and serialize full
 * suspended execution state (globals, table, dropped flags, and all active
 * `wi_frm` frames) to `path`.
 */
int we_isav(inst, path)
WR_wins *inst;
char *path;
{
    C_FILE *c_open();
    char *c_mcpy();
    char *c_mset();
    C_FILE *fp;
    WR_wmod *mod;
    WR_frm *f;
    char hdr[32];
    char rec[20];
    int i;
    int j;

    mod = inst->wi_wmod;
    if (vm_det(&inst->wi_mem) != 0) return WR_EOOM;

    fp = c_open(path, "wb");
    if (!fp) return WR_EOOM;

    c_mset(hdr, 0, 32);
    hdr[0] = 0127; hdr[1] = 0122; hdr[2] = 0123; hdr[3] = 0124;
    c_mcpy(hdr + 4, inst->wi_mpgs, 4);
    we_w16(hdr + 8, inst->wi_mem.vm_id);
    c_mcpy(hdr + 12, inst->wi_mem.vm_sz4, 4);
    we_w16(hdr + 16, inst->wi_mem.vm_msh);
    hdr[18] = (inst->wi_mem.vm_msh < 0) ? 0377 : 0;
    hdr[19] = hdr[18];
    we_w16(hdr + 20, inst->wi_nglb);
    we_w16(hdr + 22, inst->wi_ntbl);
    we_w16(hdr + 24, inst->wi_nfrm);
    we_w16(hdr + 26, mod ? mod->wm_ndseg : 0);
    we_w16(hdr + 28, mod ? mod->wm_neseg : 0);
    if (c_write(fp, hdr, 32) != 32) { c_close(fp); return WR_EOOM; }

    for (i = 0; i < inst->wi_nglb; i++) {
        rec[0] = inst->wi_glb[i].gb_typ & 0377;
        rec[1] = inst->wi_glb[i].gb_mut ? 1 : 0;
        c_mcpy(rec + 2, inst->wi_glb[i].gb_val, 16);
        if (c_write(fp, rec, 18) != 18) { c_close(fp); return WR_EOOM; }
    }
    for (i = 0; i < inst->wi_ntbl; i++) {
        wn_s32i(rec, inst->wi_tbl[i], 4);
        if (c_write(fp, rec, 4) != 4) { c_close(fp); return WR_EOOM; }
    }
    if (mod && mod->wm_ndseg > 0 && inst->wi_ddrp) {
        if (c_write(fp, inst->wi_ddrp, mod->wm_ndseg) != mod->wm_ndseg) {
            c_close(fp);
            return WR_EOOM;
        }
    }
    if (mod && mod->wm_neseg > 0 && inst->wi_edrp) {
        if (c_write(fp, inst->wi_edrp, mod->wm_neseg) != mod->wm_neseg) {
            c_close(fp);
            return WR_EOOM;
        }
    }

    for (i = 0; i < inst->wi_nfrm; i++) {
        f = inst->wi_frm[i];
        c_mset(rec, 0, 16);
        we_w16(rec + 0, f->fr_fidx);
        we_w16(rec + 2, f->fr_bd);
        we_w16(rec + 4, f->fr_nloc);
        we_w16(rec + 6, f->fr_sp);
        c_mcpy(rec + 8, f->fr_pc4, 4);
        if (c_write(fp, rec, 16) != 16) { c_close(fp); return WR_EOOM; }

        for (j = 0; j < f->fr_nloc; j++) {
            rec[0] = f->fr_loc[j].vl_typ & 0377;
            c_mcpy(rec + 1, f->fr_loc[j].vl_b, 16);
            if (c_write(fp, rec, 17) != 17) { c_close(fp); return WR_EOOM; }
        }
        for (j = 0; j < f->fr_sp; j++) {
            rec[0] = f->fr_stk[j].vl_typ & 0377;
            c_mcpy(rec + 1, f->fr_stk[j].vl_b, 16);
            if (c_write(fp, rec, 17) != 17) { c_close(fp); return WR_EOOM; }
        }
        for (j = 0; j <= f->fr_bd; j++) {
            we_w16(rec + 0, f->fr_blk[j].bk_typ);
            we_w16(rec + 2, f->fr_blk[j].bk_sp);
            we_w16(rec + 4, f->fr_blk[j].bk_ari);
            we_w16(rec + 6, f->fr_blk[j].bk_ear);
            c_mcpy(rec + 8, f->fr_blk[j].bk_cof4, 4);
            if (c_write(fp, rec, 12) != 12) { c_close(fp); return WR_EOOM; }
        }
    }

    c_close(fp);
    inst->wi_mem.vm_pgd = 0;
    inst->wi_mem.vm_ram = C_NULL;
    inst->wi_mem.vm_msh = -1;
    wn_zero(inst->wi_mem.vm_sz4, 4);
    wn_zero(inst->wi_mem.vm_cp4, 4);
    return WR_OK;
}

/*
 * we_ires: restore a checkpointed `WR_wins` from `path` against `mod` and
 * re-attach its sharded `wi_mem` on disk via `vm_att`.
 */
int we_ires(inst, mod, path)
WR_wins *inst;
WR_wmod *mod;
char *path;
{
    C_FILE *c_open();
    char *c_calloc();
    char *c_mcpy();
    char *c_mset();
    C_FILE *fp;
    WR_himp *saved_hi;
    int saved_nh;
    int saved_ch;
    int saved_yc;
    char hdr[32];
    char rec[20];
    int vmid;
    int msh;
    int nglb;
    int ntbl;
    int nfrm;
    int nds;
    int nes;
    int i;
    int j;
    int nloc;
    int sp;
    int bd;
    WR_frm *f;
    WR_val tv;

    fp = c_open(path, "rb");
    if (!fp) return WR_EINV;
    if (c_read(fp, hdr, 32) != 32 ||
        (hdr[0] & 0377) != 0127 || (hdr[1] & 0377) != 0122 ||
        (hdr[2] & 0377) != 0123 || (hdr[3] & 0377) != 0124) {
        c_close(fp);
        return WR_EINV;
    }

    saved_hi = inst->wi_himp;
    saved_nh = inst->wi_nhim;
    saved_ch = inst->wi_chim;
    saved_yc = inst->wi_ychn;
    c_mset(inst, 0, sizeof *inst);
    inst->wi_himp = saved_hi;
    inst->wi_nhim = saved_nh;
    inst->wi_chim = saved_ch;
    inst->wi_ychn = saved_yc;
    inst->wi_wmod = mod;

    c_mcpy(inst->wi_mpgs, hdr + 4, 4);
    vmid = we_r16s(hdr + 8);
    msh = ((hdr[18] & 0377) == 0377) ? -1 : we_r16s(hdr + 16);
    vm_att(&inst->wi_mem, vmid, hdr + 12, msh);

    nglb = we_r16s(hdr + 20);
    ntbl = we_r16s(hdr + 22);
    nfrm = we_r16s(hdr + 24);
    nds = we_r16s(hdr + 26);
    nes = we_r16s(hdr + 28);

    if (nglb > 0) {
        inst->wi_glb = c_calloc(nglb, sizeof *inst->wi_glb);
        if (!inst->wi_glb) { c_close(fp); return WR_EOOM; }
        inst->wi_nglb = nglb;
        for (i = 0; i < nglb; i++) {
            if (c_read(fp, rec, 18) != 18) { c_close(fp); return WR_EINV; }
            inst->wi_glb[i].gb_typ = rec[0] & 0377;
            inst->wi_glb[i].gb_mut = rec[1] & 0377;
            c_mcpy(inst->wi_glb[i].gb_val, rec + 2, 16);
        }
    }
    if (ntbl > 0) {
        inst->wi_tbl = c_calloc(ntbl, sizeof *inst->wi_tbl);
        if (!inst->wi_tbl) { c_close(fp); return WR_EOOM; }
        inst->wi_ntbl = ntbl;
        for (i = 0; i < ntbl; i++) {
            if (c_read(fp, rec, 4) != 4) { c_close(fp); return WR_EINV; }
            inst->wi_tbl[i] = wn_isneg(rec, 4) ? -1 : wn_g16(rec);
        }
    }
    if (nds > 0) {
        inst->wi_ddrp = c_calloc(nds, 1);
        if (!inst->wi_ddrp || c_read(fp, inst->wi_ddrp, nds) != nds) {
            c_close(fp);
            return WR_EINV;
        }
    }
    if (nes > 0) {
        inst->wi_edrp = c_calloc(nes, 1);
        if (!inst->wi_edrp || c_read(fp, inst->wi_edrp, nes) != nes) {
            c_close(fp);
            return WR_EINV;
        }
    }

    for (i = 0; i < nfrm; i++) {
        if (c_read(fp, rec, 16) != 16) { c_close(fp); return WR_EINV; }
        nloc = we_r16s(rec + 4);
        sp = we_r16s(rec + 6);
        bd = we_r16s(rec + 2);
        if (we_fgro(inst) != WR_OK || we_fget(&f, nloc) != WR_OK) {
            c_close(fp);
            return WR_EOOM;
        }
        f->fr_fidx = we_r16s(rec + 0);
        f->fr_bd = bd;
        c_mcpy(f->fr_pc4, rec + 8, 4);
        for (j = 0; j < nloc; j++) {
            if (c_read(fp, rec, 17) != 17) { we_fput(f); c_close(fp); return WR_EINV; }
            f->fr_loc[j].vl_typ = rec[0] & 0377;
            c_mcpy(f->fr_loc[j].vl_b, rec + 1, 16);
        }
        for (j = 0; j < sp; j++) {
            if (c_read(fp, rec, 17) != 17) { we_fput(f); c_close(fp); return WR_EINV; }
            tv.vl_typ = rec[0] & 0377;
            c_mcpy(tv.vl_b, rec + 1, 16);
            if (we_push(f, &tv) != WR_OK) { we_fput(f); c_close(fp); return WR_EOOM; }
        }
        if (bd >= 0 && we_bgro(f, bd) != WR_OK) {
            we_fput(f);
            c_close(fp);
            return WR_EOOM;
        }
        for (j = 0; j <= bd; j++) {
            if (c_read(fp, rec, 12) != 12) { we_fput(f); c_close(fp); return WR_EINV; }
            f->fr_blk[j].bk_typ = we_r16s(rec + 0);
            f->fr_blk[j].bk_sp = we_r16s(rec + 2);
            f->fr_blk[j].bk_ari = we_r16s(rec + 4);
            f->fr_blk[j].bk_ear = we_r16s(rec + 6);
            c_mcpy(f->fr_blk[j].bk_cof4, rec + 8, 4);
        }
        inst->wi_frm[inst->wi_nfrm++] = f;
    }

    c_close(fp);
    return WR_OK;
}
