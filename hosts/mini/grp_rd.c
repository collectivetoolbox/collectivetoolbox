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
 * grp_rd.c -- Read-only System-graph accessors, `O(1)`-RAM streaming node-token
 * iterator (`grp_nini` / `grp_nnxt`), binary-search lookup (`grp_fnd4`),
 * pin-aware `Dc 591` / `Dc 592` / `Dc 646` activity & supersession predicates,
 * and `O(1)` multi-pass index attach (`grp_open`).
 */

extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_eqz();
extern int wn_cmpu();
extern int wn_add();
extern int wn_sub();
extern int wn_shl();
extern int wn_shru();

/* grp_hsh: primary 15-bit non-negative hash of 128-bit `cp_t` (16-bit safe). */
int grp_hsh(c)
cp_t *c;
{
    int h;
    int i;
    h = 5381;
    for (i = 0; i < 16; i++) {
        h = ((h << 5) + h) ^ (c->b[i] & 0377);
    }
    return h & 077777;
}

/* grp_ohs: secondary independent 15-bit hash of 128-bit `cp_t`. */
int grp_ohs(c)
cp_t *c;
{
    int h;
    int i;
    h = 13154;
    for (i = 0; i < 16; i++) {
        h = (h * 31 + (c->b[i] & 0377)) & 077777;
    }
    return h;
}

/* grp_bst: set both 64-bit Bloom filter bits for token `c` in `bloom[8]`. */
int grp_bst(bloom, c)
char *bloom;
cp_t *c;
{
    int h1;
    int h2;
    h1 = grp_hsh(c) & 63;
    h2 = grp_ohs(c) & 63;
    bloom[h1 >> 3] = (bloom[h1 >> 3] | (1 << (h1 & 7))) & 0377;
    bloom[h2 >> 3] = (bloom[h2 >> 3] | (1 << (h2 & 7))) & 0377;
    return 0;
}

/* gq_bchk: return `1` if all bits of `qblm[8]` are set in `blm[8]`, else `0`. */
int gq_bchk(blm, qblm)
char *blm;
char *qblm;
{
    int i;
    for (i = 0; i < 8; i++) {
        if (((blm[i] & qblm[i]) & 0377) != (qblm[i] & 0377)) return 0;
    }
    return 1;
}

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

/* grp_init: zero-initialize an empty `graph_t` and its 5 `vmem_t` arenas. */
int grp_init(g)
graph_t *g;
{
    vm_init(&g->gp_nod);
    vm_init(&g->gp_bod);
    vm_init(&g->gp_bblk);
    vm_init(&g->gp_sup);
    vm_init(&g->gp_ctx);
    wn_zero(g->gp_cnt4, 4);
    wn_zero(g->gp_bpos, 4);
    wn_zero(g->gp_scnt, 4);
    wn_zero(g->gp_ccnt, 4);
    cp_zero(&g->gp_wm);
    g->gp_hwm = 0;
    g->gp_srtd = 0;
    g->gp_obks = C_NULL;
    g->gp_onbk = 0;
    return 0;
}

/* grp_free: release all RAM allocations and unlink any disk shards of `g`. */
int grp_free(g)
graph_t *g;
{
    grp_ofr(g);
    vm_free(&g->gp_nod);
    vm_free(&g->gp_bod);
    vm_free(&g->gp_bblk);
    vm_free(&g->gp_sup);
    vm_free(&g->gp_ctx);
    grp_init(g);
    return 0;
}

/* grp_gwm: copy the active graph watermark `cp_t` into `out`. */
int grp_gwm(g, out)
graph_t *g;
cp_t *out;
{
    cp_copy(out, &g->gp_wm);
    return 0;
}

/* gp_roff: compute 32-byte record byte offset `off4 = idx4 * 32` in `gp_nod`. */
int gp_roff(idx4, off4)
char *idx4;
char *off4;
{
    return wn_shl(off4, idx4, 5, 4);
}

/* gp_rnod: read 32-byte node record at 32-bit index `idx4` into `rec32`. */
int gp_rnod(g, idx4, rec32)
graph_t *g;
char *idx4;
char *rec32;
{
    char off4[4];
    gp_roff(idx4, off4);
    return vm_rd(&g->gp_nod, off4, rec32, GP_NRSZ);
}

/* gs_rbe4: parse 16-byte big-endian unsigned integer into 4-byte LE `out4`. */
int gs_rbe4(be16, out4)
char *be16;
char *out4;
{
    int i;
    for (i = 0; i < 12; i++) {
        if (be16[i] != 0) return -1;
    }
    out4[0] = be16[15];
    out4[1] = be16[14];
    out4[2] = be16[13];
    out4[3] = be16[12];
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
                    hit = 2;
                } else if (!lim || cp_cmp(&rnew, lim) <= 0) {
                    cp_copy(&best_new, &rnew);
                    hit = 1;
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
