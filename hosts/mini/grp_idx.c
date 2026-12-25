#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
#include "grp_occ.h"
/* SPDX-License-Identifier: AGPL-3.0-or-later */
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
 * graph.c -- Streaming `.ctbnbdl` (v3/v4) loader, `vmem_t` table manager,
 * `O(1)`-RAM streaming node-token iterator, and pin-aware `Dc 591` / `Dc 592`
 * / `Dc 646` index builder.
 *
 * Query & expansion operations (`grp_rsrc`, `grp_gstr`, `grp_xwm`, `grp_xws`,
 * `grp_qry`, `grp_qbyt`) live in companion unit `grp_qry.c` so every `.c`
 * file stays comfortably within 1973/1974 UNIX V4/V5 `/lib/c0` limits.
 */

extern int wn_zero();
extern int wn_copy();

extern int gp_ensr();
extern int gp_roff();
extern int gp_rnod();
extern int gp_wnod();
extern int gp_soff();
extern int wn_u32i();
extern int wn_g16();
extern int wn_eqz();
extern int wn_eq();
extern int wn_cmpu();
extern int wn_add();
extern int wn_sub();
extern int wn_shl();
extern int wn_shru();

/* grp_oad: append 32-bit `node_idx` to `c`'s posting list in `gp_obks`. */
int grp_oad(g, c, node_idx)
graph_t *g;
cp_t *c;
int node_idx;
{
    char *c_calloc();
    char *c_reallc();
    int h;
    int h2;
    int idx;
    int ncap;
    int *nn;
    occ_entry_t **obks;
    occ_entry_t *e;
    if (!g->gp_obks || g->gp_onbk == 0) return 0;
    obks = g->gp_obks;
    h = grp_hsh(c);
    h2 = grp_ohs(c);
    idx = h % g->gp_onbk;
    for (e = obks[idx]; e; e = e->oc_next) {
        if (e->oc_hlo == h && e->oc_hhi == h2 && cp_eq(&e->oc_ch, c)) {
            if (e->oc_len > 0 && e->oc_nidx[e->oc_len - 1] == node_idx) return 0;
            break;
        }
    }
    if (!e) {
        e = c_calloc(1, sizeof *e);
        if (!e) return 0;
        cp_copy(&e->oc_ch, c);
        e->oc_hlo = h;
        e->oc_hhi = h2;
        e->oc_next = obks[idx];
        obks[idx] = e;
    }
    if (e->oc_len >= e->oc_cap) {
        ncap = e->oc_cap ? (e->oc_cap * 2) : 4;
        nn = c_reallc(e->oc_nidx, e->oc_cap * sizeof node_idx,
                      ncap * sizeof node_idx);
        if (!nn) return 0;
        e->oc_nidx = nn;
        e->oc_cap = ncap;
    }
    e->oc_nidx[e->oc_len++] = node_idx;
    return 0;
}

/* gp_sadd: append `(old_id, stmt_id, new_id)` 48-byte record to `gp_sup`. */
int gp_sadd(g, old_id, stmt_id, new_id)
graph_t *g;
cp_t *old_id;
cp_t *stmt_id;
cp_t *new_id;
{
    char *c_mcpy();
    char rec[48];
    char one4[4];
    char ncnt[4];
    char off4[4];
    char end4[4];

    c_mcpy(rec + 0, old_id->b, 16);
    c_mcpy(rec + 16, stmt_id->b, 16);
    c_mcpy(rec + 32, new_id->b, 16);
    wn_u32i(one4, 1, 4);
    wn_add(ncnt, g->gp_scnt, one4, 4);
    gp_soff(g->gp_scnt, off4);
    gp_soff(ncnt, end4);
    if (gp_ensr(&g->gp_sup, end4) != 0) return -1;
    if (vm_wr(&g->gp_sup, off4, rec, GP_SRSZ) != 0) return -1;
    wn_copy(g->gp_scnt, ncnt, 4);
    return 0;
}

/* gp_cadd: append `(target_id, ctx_stmt_id)` 32-byte record to `gp_ctx`. */
int gp_cadd(g, target_id, ctx_id)
graph_t *g;
cp_t *target_id;
cp_t *ctx_id;
{
    char *c_mcpy();
    char rec[32];
    char one4[4];
    char ncnt[4];
    char off4[4];
    char end4[4];

    c_mcpy(rec + 0, target_id->b, 16);
    c_mcpy(rec + 16, ctx_id->b, 16);
    wn_u32i(one4, 1, 4);
    wn_add(ncnt, g->gp_ccnt, one4, 4);
    wn_shl(off4, g->gp_ccnt, 5, 4);
    wn_shl(end4, ncnt, 5, 4);
    if (gp_ensr(&g->gp_ctx, end4) != 0) return -1;
    if (vm_wr(&g->gp_ctx, off4, rec, GP_CRSZ) != 0) return -1;
    wn_copy(g->gp_ccnt, ncnt, 4);
    return 0;
}

/* gp_scmp: compare two 48-byte `gp_sup` records by `(old_id, stmt_id)`. */
int gp_scmp(a, b)
char *a;
char *b;
{
    char *c_mcpy();
    cp_t ca;
    cp_t cb;
    int c;
    c_mcpy(ca.b, a, 16);
    c_mcpy(cb.b, b, 16);
    c = cp_cmp(&ca, &cb);
    if (c != 0) return c;
    c_mcpy(ca.b, a + 16, 16);
    c_mcpy(cb.b, b + 16, 16);
    return cp_cmp(&ca, &cb);
}

/* gp_ssrt: shell-sort `gp_sup` (48-byte records) ascending by `(old_id, stmt_id)`. */
int gp_ssrt(g)
graph_t *g;
{
    char gap4[4];
    char i4[4];
    char j4[4];
    char jm4[4];
    char one4[4];
    char offa[4];
    char offb[4];
    char tmp[48];
    char cur[48];

    wn_u32i(one4, 1, 4);
    wn_shru(gap4, g->gp_scnt, 1, 4);
    while (!wn_eqz(gap4, 4)) {
        wn_copy(i4, gap4, 4);
        while (wn_cmpu(i4, g->gp_scnt, 4) < 0) {
            gp_soff(i4, offa);
            if (vm_rd(&g->gp_sup, offa, tmp, GP_SRSZ) != 0) return -1;
            wn_copy(j4, i4, 4);
            while (wn_cmpu(j4, gap4, 4) >= 0) {
                wn_sub(jm4, j4, gap4, 4);
                gp_soff(jm4, offb);
                if (vm_rd(&g->gp_sup, offb, cur, GP_SRSZ) != 0) return -1;
                if (gp_scmp(cur, tmp) <= 0) break;
                gp_soff(j4, offa);
                if (vm_wr(&g->gp_sup, offa, cur, GP_SRSZ) != 0) return -1;
                wn_copy(j4, jm4, 4);
            }
            gp_soff(j4, offa);
            if (vm_wr(&g->gp_sup, offa, tmp, GP_SRSZ) != 0) return -1;
            wn_add(i4, i4, one4, 4);
        }
        wn_shru(gap4, gap4, 1, 4);
    }
    return 0;
}

/* gp_csrt: shell-sort `gp_ctx` (32-byte records) ascending by `(target_id, ctx_id)`. */
int gp_csrt(g)
graph_t *g;
{
    char gap4[4];
    char i4[4];
    char j4[4];
    char jm4[4];
    char one4[4];
    char offa[4];
    char offb[4];
    char tmp[32];
    char cur[32];

    wn_u32i(one4, 1, 4);
    wn_shru(gap4, g->gp_ccnt, 1, 4);
    while (!wn_eqz(gap4, 4)) {
        wn_copy(i4, gap4, 4);
        while (wn_cmpu(i4, g->gp_ccnt, 4) < 0) {
            wn_shl(offa, i4, 5, 4);
            if (vm_rd(&g->gp_ctx, offa, tmp, GP_CRSZ) != 0) return -1;
            wn_copy(j4, i4, 4);
            while (wn_cmpu(j4, gap4, 4) >= 0) {
                wn_sub(jm4, j4, gap4, 4);
                wn_shl(offb, jm4, 5, 4);
                if (vm_rd(&g->gp_ctx, offb, cur, GP_CRSZ) != 0) return -1;
                if (gp_scmp(cur, tmp) <= 0) break;
                wn_shl(offa, j4, 5, 4);
                if (vm_wr(&g->gp_ctx, offa, cur, GP_CRSZ) != 0) return -1;
                wn_copy(j4, jm4, 4);
            }
            wn_shl(offa, j4, 5, 4);
            if (vm_wr(&g->gp_ctx, offa, tmp, GP_CRSZ) != 0) return -1;
            wn_add(i4, i4, one4, 4);
        }
        wn_shru(gap4, gap4, 1, 4);
    }
    return 0;
}

/*
 * grp_obl: populate the fast 32/64-bit in-RAM inverted occurrence table
 * (`gp_obks`) when `!gp_nod.vm_pgd` and `sizeof(int) >= 4`.
 */
int grp_obl(g)
graph_t *g;
{
    char *c_calloc();
    int ws;
    int cnt;
    int i;
    char idx4[4];
    char rec[32];
    gnit_t it;
    cp_t tok;

    grp_ofr(g);
    ws = sizeof ws;
    if (ws < 4 || g->gp_nod.vm_pgd || g->gp_bod.vm_pgd) return 0;
    g->gp_onbk = 16381;
    g->gp_obks = c_calloc(g->gp_onbk, sizeof g->gp_obks);
    if (!g->gp_obks) {
        g->gp_onbk = 0;
        return 0;
    }
    cnt = wn_g16(g->gp_cnt4);
    for (i = 0; i < cnt; i++) {
        wn_u32i(idx4, i, 4);
        if (gp_rnod(g, idx4, rec) != 0) break;
        grp_nini(&it, g, rec + 16, rec + 20);
        while (grp_nnxt(&it, &tok) == 1) {
            grp_oad(g, &tok, i);
        }
    }
    return 0;
}

/*
 * grp_done: finalize `g` after all `.ctbnbdl` files/parts are loaded:
 *   1. Shell-sort `gp_nod` ascending by 128-bit node `id` and deduplicate.
 *   2. Populate `gp_sup` (`Dc 591` / `Dc 592`), `gp_ctx` (`Dc 646`), and
 *      4-node `gp_bblk` Bloom summaries in a single linear pass.
 *   3. Build `gp_obks` when running in the 32/64-bit RAM fast tier.
 */
int grp_done(g)
graph_t *g;
{
    char *c_mcpy();
    char *c_mset();
    char gap4[4];
    char i4[4];
    char j4[4];
    char jm4[4];
    char nxt4[4];
    char out4[4];
    char one4[4];
    char bidx[4];
    char boff[4];
    char bend[4];
    char tmp[32];
    char cur[32];
    char bsum[8];
    cp_t ida;
    cp_t idb;
    cp_t zcp;
    cp_t tk[3];
    int op;
    int k;
    int sub4;

    wn_u32i(one4, 1, 4);
    wn_shru(gap4, g->gp_cnt4, 1, 4);
    while (!wn_eqz(gap4, 4)) {
        wn_copy(i4, gap4, 4);
        while (wn_cmpu(i4, g->gp_cnt4, 4) < 0) {
            if (gp_rnod(g, i4, tmp) != 0) return -1;
            c_mcpy(idb.b, tmp, 16);
            wn_copy(j4, i4, 4);
            while (wn_cmpu(j4, gap4, 4) >= 0) {
                wn_sub(jm4, j4, gap4, 4);
                if (gp_rnod(g, jm4, cur) != 0) return -1;
                c_mcpy(ida.b, cur, 16);
                if (cp_cmp(&ida, &idb) <= 0) break;
                if (gp_wnod(g, j4, cur) != 0) return -1;
                wn_copy(j4, jm4, 4);
            }
            if (gp_wnod(g, j4, tmp) != 0) return -1;
            wn_add(i4, i4, one4, 4);
        }
        wn_shru(gap4, gap4, 1, 4);
    }

    /* Deduplicate identical node IDs (keep last occurrence). */
    if (wn_cmpu(g->gp_cnt4, one4, 4) > 0) {
        wn_zero(out4, 4);
        wn_zero(i4, 4);
        while (wn_cmpu(i4, g->gp_cnt4, 4) < 0) {
            if (gp_rnod(g, i4, cur) != 0) return -1;
            wn_add(nxt4, i4, one4, 4);
            if (wn_cmpu(nxt4, g->gp_cnt4, 4) < 0) {
                if (gp_rnod(g, nxt4, tmp) != 0) return -1;
                c_mcpy(ida.b, cur, 16);
                c_mcpy(idb.b, tmp, 16);
                if (cp_eq(&ida, &idb)) {
                    wn_copy(i4, nxt4, 4);
                    continue;
                }
            }
            if (!wn_eq(out4, i4, 4)) {
                if (gp_wnod(g, out4, cur) != 0) return -1;
            }
            wn_add(out4, out4, one4, 4);
            wn_copy(i4, nxt4, 4);
        }
        wn_copy(g->gp_cnt4, out4, 4);
    }

    g->gp_srtd = 1;
    if (!g->gp_hwm && !wn_eqz(g->gp_cnt4, 4)) {
        wn_sub(jm4, g->gp_cnt4, one4, 4);
        if (gp_rnod(g, jm4, cur) == 0) {
            c_mcpy(g->gp_wm.b, cur, 16);
            g->gp_hwm = 1;
        }
    }

    /* Linear pass: populate `gp_bblk` (4-node Bloom OR), `gp_sup`, and `gp_ctx`. */
    wn_zero(g->gp_scnt, 4);
    wn_zero(g->gp_ccnt, 4);
    cp_zero(&zcp);
    c_mset(bsum, 0, 8);
    wn_zero(i4, 4);
    while (wn_cmpu(i4, g->gp_cnt4, 4) < 0) {
        if (gp_rnod(g, i4, cur) != 0) return -1;
        for (k = 0; k < 8; k++) bsum[k] = (bsum[k] | cur[24 + k]) & 0377;
        sub4 = i4[0] & 3;
        wn_add(nxt4, i4, one4, 4);
        if (sub4 == 3 || wn_eq(nxt4, g->gp_cnt4, 4)) {
            wn_shru(bidx, i4, 2, 4);
            wn_shl(boff, bidx, 3, 4);
            wn_add(bend, bidx, one4, 4);
            wn_shl(bend, bend, 3, 4);
            if (gp_ensr(&g->gp_bblk, bend) != 0) return -1;
            if (vm_wr(&g->gp_bblk, boff, bsum, 8) != 0) return -1;
            c_mset(bsum, 0, 8);
        }
        if (grp_n3tk(g, cur + 16, cur + 20, tk) &&
            cp_is_short(&tk[0], &op)) {
            c_mcpy(ida.b, cur, 16);
            if (op == 591) {
                if (gp_sadd(g, &tk[2], &ida, &tk[1]) != 0) return -1;
            } else if (op == 592) {
                if (gp_sadd(g, &tk[2], &ida, &zcp) != 0) return -1;
            } else if (op == 646) {
                if (gp_cadd(g, &tk[1], &ida) != 0) return -1;
            }
        }
        wn_copy(i4, nxt4, 4);
    }

    if (gp_ssrt(g) != 0) return -1;
    if (gp_csrt(g) != 0) return -1;
    grp_obl(g);
    return 0;
}

/* gp_pvm: serialize one `vmem_t` descriptor (12 bytes) after `vm_det`. */
int gp_pvm(v, dst12)
vmem_t *v;
char *dst12;
{
    char *c_mcpy();
    int id;
    int msh;
    if (vm_det(v) != 0) return -1;
    id = v->vm_id;
    msh = v->vm_msh;
    dst12[0] = id & 0377;
    dst12[1] = (id >> 8) & 0377;
    dst12[2] = 0;
    dst12[3] = 0;
    c_mcpy(dst12 + 4, v->vm_sz4, 4);
    dst12[8] = msh & 0377;
    dst12[9] = (msh >> 8) & 0377;
    dst12[10] = (msh < 0) ? 0377 : 0;
    dst12[11] = (msh < 0) ? 0377 : 0;
    return 0;
}

/*
 * grp_save: flush all 5 `vmem_t` tables to disk shards (`vm_det`) and write a
 * 100-byte binary metadata header to `hdr_path` for `O(1)` multi-pass attach.
 */
int grp_save(g, hdr_path)
graph_t *g;
char *hdr_path;
{
    C_FILE *c_open();
    char *c_mcpy();
    char *c_mset();
    char hdr[100];
    C_FILE *fp;

    c_mset(hdr, 0, 100);
    hdr[0] = 0103;
    hdr[1] = 0124;
    hdr[2] = 0102;
    hdr[3] = 0107;
    c_mcpy(hdr + 4, g->gp_cnt4, 4);
    c_mcpy(hdr + 8, g->gp_bpos, 4);
    c_mcpy(hdr + 12, g->gp_scnt, 4);
    c_mcpy(hdr + 16, g->gp_ccnt, 4);
    c_mcpy(hdr + 20, g->gp_wm.b, 16);
    hdr[36] = g->gp_hwm ? 1 : 0;

    if (gp_pvm(&g->gp_nod, hdr + 40) != 0) return -1;
    if (gp_pvm(&g->gp_bod, hdr + 52) != 0) return -1;
    if (gp_pvm(&g->gp_bblk, hdr + 64) != 0) return -1;
    if (gp_pvm(&g->gp_sup, hdr + 76) != 0) return -1;
    if (gp_pvm(&g->gp_ctx, hdr + 88) != 0) return -1;

    fp = c_open(hdr_path, "wb");
    if (!fp) return -1;
    if (c_write(fp, hdr, 100) != 100) {
        c_close(fp);
        return -1;
    }
    c_close(fp);
    return 0;
}
