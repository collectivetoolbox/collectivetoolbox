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
extern int gs_rbe4();
extern int wn_shl();
extern int wn_shru();

/* grp_ofr: free optional 32/64-bit RAM inverted occurrence index. */
int grp_ofr(g)
graph_t *g;
{
    int i;
    occ_entry_t **obks;
    occ_entry_t *e;
    occ_entry_t *nxt;
    if (!g->gp_obks) return 0;
    obks = g->gp_obks;
    for (i = 0; i < g->gp_onbk; i++) {
        e = obks[i];
        while (e) {
            nxt = e->oc_next;
            if (e->oc_nidx) c_free(e->oc_nidx);
            c_free(e);
            e = nxt;
        }
    }
    c_free(g->gp_obks);
    g->gp_obks = C_NULL;
    g->gp_onbk = 0;
    return 0;
}

/* grp_ofn: look up token `c` in the optional RAM inverted occurrence index. */
occ_entry_t *grp_ofn(g, c)
graph_t *g;
cp_t *c;
{
    int h;
    int idx;
    occ_entry_t **obks;
    occ_entry_t *e;
    if (!g->gp_obks || g->gp_onbk == 0) return C_NULL;
    obks = g->gp_obks;
    h = grp_hsh(c);
    idx = h % g->gp_onbk;
    for (e = obks[idx]; e; e = e->oc_next) {
        if (e->oc_hlo == h && cp_eq(&e->oc_ch, c)) return e;
    }
    return C_NULL;
}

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

/* gn_fill: ensure `>= need` (`<= 64`) bytes are buffered in `it->ni_buf`. */
int gn_fill(it, need)
gnit_t *it;
int need;
{
    char *c_mcpy();
    char rem4[4];
    char c4[4];
    int avail;
    int space;
    int to_rd;

    avail = it->ni_blen - it->ni_bpos;
    if (avail >= need) return avail;
    if (it->ni_bpos > 0) {
        if (avail > 0) {
            c_mcpy(it->ni_buf, it->ni_buf + it->ni_bpos, avail);
        }
        it->ni_bpos = 0;
        it->ni_blen = avail;
    }
    wn_sub(rem4, it->ni_end4, it->ni_cur4, 4);
    if (wn_eqz(rem4, 4)) return it->ni_blen;
    space = 128 - it->ni_blen;
    if (rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0 &&
        (rem4[0] & 0377) < space) {
        to_rd = rem4[0] & 0377;
    } else {
        to_rd = space;
    }
    if (vm_rd(it->ni_vm, it->ni_cur4, it->ni_buf + it->ni_blen, to_rd) != 0) {
        return -1;
    }
    it->ni_blen = it->ni_blen + to_rd;
    wn_u32i(c4, to_rd, 4);
    wn_add(it->ni_cur4, it->ni_cur4, c4, 4);
    return it->ni_blen - it->ni_bpos;
}

/* gn_rbts: read exact `n` (`<= 64`) bytes from `it` into `dst`. */
int gn_rbts(it, dst, n)
gnit_t *it;
char *dst;
int n;
{
    char *c_mcpy();
    if (gn_fill(it, n) < n) return -1;
    c_mcpy(dst, it->ni_buf + it->ni_bpos, n);
    it->ni_bpos = it->ni_bpos + n;
    return 0;
}

/* gn_wnm4: queue `Dc 6 f199 digit+ Dc 7` for 32-bit `val4` into `it->ni_q`. */
int gn_wnm4(it, val4)
gnit_t *it;
char *val4;
{
    cp_t mag;
    char digs[10];
    int nd;
    int i;

    it->ni_qpos = 0;
    it->ni_qlen = 0;
    cp_short(6, &it->ni_q[it->ni_qlen++]);
    cp_fmt(199, &it->ni_q[it->ni_qlen++]);
    cp_f32(val4, &mag);
    if (cp_is_zero(&mag)) {
        cp_short(127, &it->ni_q[it->ni_qlen++]);
    } else {
        nd = 0;
        while (!cp_is_zero(&mag) && nd < 10) {
            digs[nd++] = mag.b[0] & 077;
            cp_shr6(&mag);
        }
        for (i = nd - 1; i >= 0; i--) {
            cp_short(127 + (digs[i] & 0377), &it->ni_q[it->ni_qlen++]);
        }
    }
    cp_short(7, &it->ni_q[it->ni_qlen++]);
    return 0;
}

/* grp_nini: initialize streaming token decoder `it` over `[boff4, +blen4)`. */
int grp_nini(it, g, boff4, blen4)
gnit_t *it;
graph_t *g;
char *boff4;
char *blen4;
{
    it->ni_vm = &g->gp_bod;
    wn_copy(it->ni_cur4, boff4, 4);
    wn_add(it->ni_end4, boff4, blen4, 4);
    it->ni_bpos = 0;
    it->ni_blen = 0;
    it->ni_mode = 0;
    wn_zero(it->ni_mrm4, 4);
    wn_zero(it->ni_drm4, 4);
    wn_zero(it->ni_dln4, 4);
    it->ni_qpos = 0;
    it->ni_qlen = 0;
    return 0;
}

/*
 * grp_nnxt: decode the next `cp_t` token from `it` into `*out_cp`.
 * Returns `1` on token produced, `0` on clean end-of-node, `-1` on error.
 */
int grp_nnxt(it, out_cp)
gnit_t *it;
cp_t *out_cp;
{
    char hdr[32];
    char c4[4];
    int av;
    int p0;
    int sn;
    int tb;
    int tn;
    int k;
    int b0;
    int b1;
    int b2;

    for (;;) {
        if (it->ni_mode == 2) {
            cp_copy(out_cp, &it->ni_q[it->ni_qpos++]);
            if (it->ni_qpos >= it->ni_qlen) {
                it->ni_mode = wn_eqz(it->ni_drm4, 4) ? 0 : 3;
            }
            return 1;
        }
        if (it->ni_mode == 3) {
            if (it->ni_drm4[1] == 0 && it->ni_drm4[2] == 0 &&
                it->ni_drm4[3] == 0 && (it->ni_drm4[0] & 0377) < 3) {
                k = it->ni_drm4[0] & 0377;
            } else {
                k = 3;
            }
            if (gn_rbts(it, hdr, k) != 0) return -1;
            b0 = hdr[0] & 0377;
            b1 = (k >= 2) ? (hdr[1] & 0377) : 0;
            b2 = (k >= 3) ? (hdr[2] & 0377) : 0;
            it->ni_qpos = 0;
            it->ni_qlen = 0;
            cp_short(127 + ((b0 >> 2) & 63), &it->ni_q[it->ni_qlen++]);
            cp_short(127 + (((b0 & 3) << 4) | ((b1 >> 4) & 15)),
                     &it->ni_q[it->ni_qlen++]);
            if (k >= 2) {
                cp_short(127 + (((b1 & 15) << 2) | ((b2 >> 6) & 3)),
                         &it->ni_q[it->ni_qlen++]);
            } else {
                cp_short(195, &it->ni_q[it->ni_qlen++]);
            }
            if (k >= 3) {
                cp_short(127 + (b2 & 63), &it->ni_q[it->ni_qlen++]);
            } else {
                cp_short(195, &it->ni_q[it->ni_qlen++]);
            }
            wn_u32i(c4, k, 4);
            wn_sub(it->ni_drm4, it->ni_drm4, c4, 4);
            if (wn_eqz(it->ni_drm4, 4)) {
                cp_short(204, &it->ni_q[it->ni_qlen++]);
            }
            it->ni_mode = 2;
            continue;
        }
        if (it->ni_mode == 1) {
            if (!wn_eqz(it->ni_mrm4, 4)) {
                if (gn_fill(it, 24) <= 0) return -1;
                p0 = it->ni_bpos;
                if (dt_dec1(it->ni_buf, it->ni_blen, &it->ni_bpos, out_cp) != 0) {
                    return -1;
                }
                wn_u32i(c4, it->ni_bpos - p0, 4);
                if (wn_cmpu(c4, it->ni_mrm4, 4) > 0) return -1;
                wn_sub(it->ni_mrm4, it->ni_mrm4, c4, 4);
                return 1;
            }
            gn_wnm4(it, it->ni_dln4);
            if (wn_eqz(it->ni_drm4, 4)) {
                cp_short(204, &it->ni_q[it->ni_qlen++]);
            }
            it->ni_mode = 2;
            continue;
        }

        av = gn_fill(it, 24);
        if (av < 0) return -1;
        if (av == 0) return 0;
        if (dt_dec1(it->ni_buf, it->ni_blen, &it->ni_bpos, out_cp) != 0) {
            return -1;
        }
        if (cp_is_short(out_cp, &sn) && sn == 203 && gn_fill(it, 1) >= 1) {
            tb = it->ni_buf[it->ni_bpos] & 0377;
            if ((tb & 0300) == 0200 && (tb & 0177) <= 4) {
                if (gn_rbts(it, hdr, 17) != 0) return -1;
                if (gs_rbe4(hdr + 1, it->ni_dln4) != 0) return -1;
                wn_copy(it->ni_drm4, it->ni_dln4, 4);
                wn_zero(it->ni_mrm4, 4);
                tn = tb & 0177;
                if (tn == 2) {
                    if (gn_rbts(it, hdr, 16) != 0) return -1;
                    if (gs_rbe4(hdr, it->ni_mrm4) != 0) return -1;
                } else if (tn == 3 || tn == 4) {
                    if (gn_rbts(it, hdr, 32) != 0) return -1;
                }
                it->ni_mode = 1;
            }
        }
        return 1;
    }
}

/*
 * grp_n3tk: return `1` (filling `out3[0..2]`) iff `[boff4, +blen4)` is an
 * exact 3-token statement; skips any body `> 69` bytes (`3 * 23`) in O(1).
 */
int grp_n3tk(g, boff4, blen4, out3)
graph_t *g;
char *boff4;
char *blen4;
cp_t *out3;
{
    gnit_t it;
    cp_t extra;
    if (blen4[1] != 0 || blen4[2] != 0 || blen4[3] != 0) return 0;
    if ((blen4[0] & 0377) < 3 || (blen4[0] & 0377) > 69) return 0;
    grp_nini(&it, g, boff4, blen4);
    if (grp_nnxt(&it, &out3[0]) != 1) return 0;
    if (grp_nnxt(&it, &out3[1]) != 1) return 0;
    if (grp_nnxt(&it, &out3[2]) != 1) return 0;
    if (grp_nnxt(&it, &extra) != 0) return 0;
    return 1;
}

/*
 * grp_fnd4: binary-search sorted `gp_nod` for `id` (requiring `id <= *pin` when
 * `pin != C_NULL`). Returns `1` if found (filling `out_idx4` and `out_rec32` if
 * non-NULL), or `0` if absent / above `pin`.
 */
int grp_fnd4(g, id, pin, out_idx4, out_rec32)
graph_t *g;
cp_t *id;
cp_t *pin;
char *out_idx4;
char *out_rec32;
{
    char *c_mcpy();
    char lo4[4];
    char hi4[4];
    char mid4[4];
    char d4[4];
    char h4[4];
    char one4[4];
    char rec[32];
    cp_t rid;
    int cmp;

    if (pin && cp_cmp(id, pin) > 0) return 0;
    wn_zero(lo4, 4);
    wn_copy(hi4, g->gp_cnt4, 4);
    wn_u32i(one4, 1, 4);
    while (wn_cmpu(lo4, hi4, 4) < 0) {
        wn_sub(d4, hi4, lo4, 4);
        wn_shru(h4, d4, 1, 4);
        wn_add(mid4, lo4, h4, 4);
        if (gp_rnod(g, mid4, rec) != 0) return 0;
        c_mcpy(rid.b, rec, 16);
        cmp = cp_cmp(&rid, id);
        if (cmp == 0) {
            if (out_idx4) wn_copy(out_idx4, mid4, 4);
            if (out_rec32) c_mcpy(out_rec32, rec, 32);
            return 1;
        }
        if (cmp < 0) wn_add(lo4, mid4, one4, 4);
        else wn_copy(hi4, mid4, 4);
    }
    return 0;
}

/* grp_nbts: copy raw `DcMixed3` body bytes of node `id` into `out_bb`. */
int grp_nbts(g, id, pin, out_bb)
graph_t *g;
cp_t *id;
cp_t *pin;
bytebuf_t *out_bb;
{
    char rec[32];
    char cur4[4];
    char rem4[4];
    char c4[4];
    char buf[256];
    int chunk;

    if (!grp_fnd4(g, id, pin, C_NULL, rec)) return -1;
    wn_copy(cur4, rec + 16, 4);
    wn_copy(rem4, rec + 20, 4);
    while (!wn_eqz(rem4, 4)) {
        if (rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0 &&
            (rem4[0] & 0377) < 256) {
            chunk = rem4[0] & 0377;
        } else {
            chunk = 256;
        }
        if (vm_rd(&g->gp_bod, cur4, buf, chunk) != 0) return -1;
        if (bb_app(out_bb, buf, chunk) != 0) return -1;
        wn_u32i(c4, chunk, 4);
        wn_add(cur4, cur4, c4, 4);
        wn_sub(rem4, rem4, c4, 4);
    }
    return 0;
}

/* gp_soff: compute 48-byte record byte offset `off4 = idx4 * 48` in `gp_sup`. */
int gp_soff(idx4, off4)
char *idx4;
char *off4;
{
    char a4[4];
    char b4[4];
    wn_shl(a4, idx4, 5, 4);
    wn_shl(b4, idx4, 4, 4);
    return wn_add(off4, a4, b4, 4);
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

/* gp_sfnd: lower-bound binary search in `gp_sup` for `old_id`. */
int gp_sfnd(g, old_id, out_idx4)
graph_t *g;
cp_t *old_id;
char *out_idx4;
{
    char *c_mcpy();
    char lo4[4];
    char hi4[4];
    char mid4[4];
    char d4[4];
    char h4[4];
    char one4[4];
    char off4[4];
    char rec[48];
    cp_t rid;

    wn_zero(lo4, 4);
    wn_copy(hi4, g->gp_scnt, 4);
    wn_u32i(one4, 1, 4);
    while (wn_cmpu(lo4, hi4, 4) < 0) {
        wn_sub(d4, hi4, lo4, 4);
        wn_shru(h4, d4, 1, 4);
        wn_add(mid4, lo4, h4, 4);
        gp_soff(mid4, off4);
        if (vm_rd(&g->gp_sup, off4, rec, GP_SRSZ) != 0) break;
        c_mcpy(rid.b, rec, 16);
        if (cp_cmp(&rid, old_id) < 0) wn_add(lo4, mid4, one4, 4);
        else wn_copy(hi4, mid4, 4);
    }
    wn_copy(out_idx4, lo4, 4);
    return 0;
}

/*
 * grp_isac: return `1` if statement `id` is active at pin `lim` (C_NULL = HEAD),
 * or `0` if superseded/retracted by an active `Dc 591`/`Dc 592` statement `<= lim`.
 */
int grp_isac(g, id, lim, dep)
graph_t *g;
cp_t *id;
cp_t *lim;
int dep;
{
    char *c_mcpy();
    char idx4[4];
    char one4[4];
    char off4[4];
    char rec[48];
    cp_t rold;
    cp_t rstm;

    if (dep > 32) return 1;
    wn_u32i(one4, 1, 4);
    gp_sfnd(g, id, idx4);
    while (wn_cmpu(idx4, g->gp_scnt, 4) < 0) {
        gp_soff(idx4, off4);
        if (vm_rd(&g->gp_sup, off4, rec, GP_SRSZ) != 0) break;
        c_mcpy(rold.b, rec + 0, 16);
        if (!cp_eq(&rold, id)) break;
        c_mcpy(rstm.b, rec + 16, 16);
        if ((!lim || cp_cmp(&rstm, lim) <= 0) && !cp_eq(&rstm, id)) {
            if (grp_isac(g, &rstm, lim, dep + 1)) return 0;
        }
        wn_add(idx4, idx4, one4, 4);
    }
    return 1;
}

/*
 * grp_rlat: follow any active `Dc 591 "Supersedes"` chain `<= lim` from `id`
 * to its latest active node ID in `*out_id`. Returns `0` on active target,
 * or `-1` if retracted by an active `Dc 592 "Retracts"` statement `<= lim`.
 */
int grp_rlat(g, id, lim, out_id)
graph_t *g;
cp_t *id;
cp_t *lim;
cp_t *out_id;
{
    char *c_mcpy();
    cp_t cur;
    cp_t best_new;
    cp_t rold;
    cp_t rstm;
    cp_t rnew;
    char idx4[4];
    char one4[4];
    char off4[4];
    char rec[48];
    int hop;
    int hit;

    cp_copy(&cur, id);
    wn_u32i(one4, 1, 4);
    for (hop = 0; hop < 32; hop++) {
        hit = 0;
        cp_zero(&best_new);
        gp_sfnd(g, &cur, idx4);
        while (wn_cmpu(idx4, g->gp_scnt, 4) < 0) {
            gp_soff(idx4, off4);
            if (vm_rd(&g->gp_sup, off4, rec, GP_SRSZ) != 0) break;
            c_mcpy(rold.b, rec + 0, 16);
            if (!cp_eq(&rold, &cur)) break;
            c_mcpy(rstm.b, rec + 16, 16);
            c_mcpy(rnew.b, rec + 32, 16);
            if ((!lim || cp_cmp(&rstm, lim) <= 0) &&
                !cp_eq(&rstm, &cur) &&
                grp_isac(g, &rstm, lim, 0)) {
                if (cp_is_zero(&rnew)) {
                    hit = 2; /* Dc 592 retraction */
                } else if (!lim || cp_cmp(&rnew, lim) <= 0) {
                    cp_copy(&best_new, &rnew);
                    hit = 1; /* Dc 591 supersession */
                }
            }
            wn_add(idx4, idx4, one4, 4);
        }
        if (hit == 2) return -1;
        if (hit == 0 || cp_eq(&best_new, &cur)) {
            cp_copy(out_id, &cur);
            return 0;
        }
        cp_copy(&cur, &best_new);
    }
    cp_copy(out_id, &cur);
    return 0;
}

/*
 * grp_hctx: return `1` if statement `id` has any active `Dc 646 "In context of"`
 * qualifier `<= lim`, else `0`.
 */
int grp_hctx(g, id, lim)
graph_t *g;
cp_t *id;
cp_t *lim;
{
    char *c_mcpy();
    char lo4[4];
    char hi4[4];
    char mid4[4];
    char d4[4];
    char h4[4];
    char one4[4];
    char off4[4];
    char rec[32];
    cp_t rtrg;
    cp_t rctx;

    wn_zero(lo4, 4);
    wn_copy(hi4, g->gp_ccnt, 4);
    wn_u32i(one4, 1, 4);
    while (wn_cmpu(lo4, hi4, 4) < 0) {
        wn_sub(d4, hi4, lo4, 4);
        wn_shru(h4, d4, 1, 4);
        wn_add(mid4, lo4, h4, 4);
        wn_shl(off4, mid4, 5, 4);
        if (vm_rd(&g->gp_ctx, off4, rec, GP_CRSZ) != 0) break;
        c_mcpy(rtrg.b, rec, 16);
        if (cp_cmp(&rtrg, id) < 0) wn_add(lo4, mid4, one4, 4);
        else wn_copy(hi4, mid4, 4);
    }
    while (wn_cmpu(lo4, g->gp_ccnt, 4) < 0) {
        wn_shl(off4, lo4, 5, 4);
        if (vm_rd(&g->gp_ctx, off4, rec, GP_CRSZ) != 0) break;
        c_mcpy(rtrg.b, rec + 0, 16);
        if (!cp_eq(&rtrg, id)) break;
        c_mcpy(rctx.b, rec + 16, 16);
        if ((!lim || cp_cmp(&rctx, lim) <= 0) && grp_isac(g, &rctx, lim, 0)) {
            return 1;
        }
        wn_add(lo4, lo4, one4, 4);
    }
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

/* gp_uvm: unpack a 12-byte `vmem_t` descriptor and re-attach via `vm_att`. */
int gp_uvm(v, src12)
vmem_t *v;
char *src12;
{
    int id;
    int msh;
    id = (src12[0] & 0377) | ((src12[1] & 0177) << 8);
    if ((src12[10] & 0377) == 0377) {
        msh = -1;
    } else {
        msh = (src12[8] & 0377) | ((src12[9] & 0177) << 8);
    }
    return vm_att(v, id, src12 + 4, msh);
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

/* grp_open: re-attach an indexed on-disk graph in O(1) from `hdr_path`. */
int grp_open(g, hdr_path)
graph_t *g;
char *hdr_path;
{
    C_FILE *c_open();
    char *c_mcpy();
    char hdr[100];
    C_FILE *fp;

    fp = c_open(hdr_path, "rb");
    if (!fp) return -1;
    if (c_read(fp, hdr, 100) != 100) {
        c_close(fp);
        return -1;
    }
    c_close(fp);
    if ((hdr[0] & 0377) != 0103 || (hdr[1] & 0377) != 0124 ||
        (hdr[2] & 0377) != 0102 || (hdr[3] & 0377) != 0107) {
        return -1;
    }
    g->gp_obks = C_NULL;
    g->gp_onbk = 0;
    c_mcpy(g->gp_cnt4, hdr + 4, 4);
    c_mcpy(g->gp_bpos, hdr + 8, 4);
    c_mcpy(g->gp_scnt, hdr + 12, 4);
    c_mcpy(g->gp_ccnt, hdr + 16, 4);
    c_mcpy(g->gp_wm.b, hdr + 20, 16);
    g->gp_hwm = hdr[36] ? 1 : 0;
    g->gp_srtd = 1;

    gp_uvm(&g->gp_nod, hdr + 40);
    gp_uvm(&g->gp_bod, hdr + 52);
    gp_uvm(&g->gp_bblk, hdr + 64);
    gp_uvm(&g->gp_sup, hdr + 76);
    gp_uvm(&g->gp_ctx, hdr + 88);
    return 0;
}
