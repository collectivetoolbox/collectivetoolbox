#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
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
extern int wn_u32i();
extern int wn_g16();
extern int wn_eqz();
extern int wn_eq();
extern int wn_cmpu();
extern int wn_add();
extern int wn_sub();
extern int wn_shl();
extern int wn_shru();

/* 29-byte CTBNBDL v4 (DcMixed3) and legacy v3 (DcMixed2) file headers. */
char ctb_mg4[29];
char ctb_mg3[29];
int ctb_mgo;

/*
 * struct gp_stm:
 * 1024-byte sliding-window byte stream over 1 or more `.ctbnbdl` part files,
 * allowing seamless parsing across `<= 512 KiB` byte-sliced shards on V4/V5.
 */
struct gp_stm {
    char **st_pths;
    int st_npth;
    int st_ipth;
    C_FILE *st_fp;
    char st_buf[1024];
    int st_pos;
    int st_len;
    int st_eof;
};

/* grp_mgi: populate 29-byte v3/v4 magic headers at runtime (no K&R `= {...}`). */
int grp_mgi()
{
    if (ctb_mgo) return 0;
    ctb_mg4[0] = 0103;  ctb_mg4[1] = 0124;  ctb_mg4[2] = 0102;  ctb_mg4[3] = 0116;
    ctb_mg4[4] = 0102;  ctb_mg4[5] = 0104;  ctb_mg4[6] = 0114;  ctb_mg4[7] = 0004;
    ctb_mg4[8] = 0104;  ctb_mg4[9] = 0143;  ctb_mg4[10] = 0115; ctb_mg4[11] = 0115;
    ctb_mg4[12] = 0000; ctb_mg4[13] = 0327; ctb_mg4[14] = 0344; ctb_mg4[15] = 0370;
    ctb_mg4[16] = 0075; ctb_mg4[17] = 0377; ctb_mg4[18] = 0175; ctb_mg4[19] = 0100;
    ctb_mg4[20] = 0101; ctb_mg4[21] = 0202; ctb_mg4[22] = 0316; ctb_mg4[23] = 0032;
    ctb_mg4[24] = 0032; ctb_mg4[25] = 0262; ctb_mg4[26] = 0052; ctb_mg4[27] = 0363;
    ctb_mg4[28] = 0272;

    ctb_mg3[0] = 0103;  ctb_mg3[1] = 0124;  ctb_mg3[2] = 0102;  ctb_mg3[3] = 0116;
    ctb_mg3[4] = 0102;  ctb_mg3[5] = 0104;  ctb_mg3[6] = 0114;  ctb_mg3[7] = 0003;
    ctb_mg3[8] = 0104;  ctb_mg3[9] = 0143;  ctb_mg3[10] = 0115; ctb_mg3[11] = 0115;
    ctb_mg3[12] = 0000; ctb_mg3[13] = 0260; ctb_mg3[14] = 0062; ctb_mg3[15] = 0172;
    ctb_mg3[16] = 0204; ctb_mg3[17] = 0267; ctb_mg3[18] = 0105; ctb_mg3[19] = 0111;
    ctb_mg3[20] = 0054; ctb_mg3[21] = 0263; ctb_mg3[22] = 0235; ctb_mg3[23] = 0167;
    ctb_mg3[24] = 0302; ctb_mg3[25] = 0202; ctb_mg3[26] = 0176; ctb_mg3[27] = 0072;
    ctb_mg3[28] = 0157;
    ctb_mgo = 1;
    return 0;
}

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

/* grp_ofr: free optional 32/64-bit RAM inverted occurrence index. */
int grp_ofr(g)
graph_t *g;
{
    int i;
    occ_entry_t *e;
    occ_entry_t *nxt;
    if (!g->gp_obks) return 0;
    for (i = 0; i < g->gp_onbk; i++) {
        e = g->gp_obks[i];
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
    occ_entry_t *e;
    if (!g->gp_obks || g->gp_onbk == 0) return C_NULL;
    h = grp_hsh(c);
    idx = h % g->gp_onbk;
    for (e = g->gp_obks[idx]; e; e = e->oc_next) {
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
    occ_entry_t *e;
    if (!g->gp_obks || g->gp_onbk == 0) return 0;
    h = grp_hsh(c);
    h2 = grp_ohs(c);
    idx = h % g->gp_onbk;
    for (e = g->gp_obks[idx]; e; e = e->oc_next) {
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
        e->oc_next = g->gp_obks[idx];
        g->gp_obks[idx] = e;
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

/*
 * gp_ensr: grow `v` so at least `need4` bytes are addressable, using geometric
 * capacity doubling (`cur + cur/2 + 4096`) while in RAM so 176k appends perform
 * ~20 reallocs total instead of 176k, and exact growth when disk-paged.
 */
int gp_ensr(v, need4)
vmem_t *v;
char *need4;
{
    char half4[4];
    char pad4[4];
    char cap4[4];
    if (wn_cmpu(need4, v->vm_sz4, 4) <= 0) return 0;
    if (v->vm_pgd) return vm_grow(v, need4);
    wn_shru(half4, v->vm_sz4, 1, 4);
    wn_add(cap4, v->vm_sz4, half4, 4);
    if (wn_cmpu(cap4, v->vm_sz4, 4) < 0) return vm_grow(v, need4);
    wn_u32i(pad4, 4096, 4);
    wn_add(cap4, cap4, pad4, 4);
    if (wn_cmpu(cap4, need4, 4) < 0) wn_copy(cap4, need4, 4);
    if ((cap4[3] & 0200) != 0) wn_copy(cap4, need4, 4);
    return vm_grow(v, cap4);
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

/* gp_wnod: write 32-byte node record `rec32` at 32-bit index `idx4`. */
int gp_wnod(g, idx4, rec32)
graph_t *g;
char *idx4;
char *rec32;
{
    char off4[4];
    gp_roff(idx4, off4);
    return vm_wr(&g->gp_nod, off4, rec32, GP_NRSZ);
}

/* gp_bapp: append `len` raw bytes from `src` to `g->gp_bod`, advancing `gp_bpos`. */
int gp_bapp(g, src, len)
graph_t *g;
char *src;
int len;
{
    char len4[4];
    char npos[4];
    if (len <= 0) return 0;
    wn_u32i(len4, len, 4);
    wn_add(npos, g->gp_bpos, len4, 4);
    if (wn_cmpu(npos, g->gp_bpos, 4) < 0) return -1;
    if (gp_ensr(&g->gp_bod, npos) != 0) return -1;
    if (vm_wr(&g->gp_bod, g->gp_bpos, src, len) != 0) return -1;
    wn_copy(g->gp_bpos, npos, 4);
    return 0;
}

/* gp_addn: append one 32-byte node record `(id, boff4, blen4, bloom)` to `gp_nod`. */
int gp_addn(g, id, boff4, blen4, bloom)
graph_t *g;
cp_t *id;
char *boff4;
char *blen4;
char *bloom;
{
    char *c_mcpy();
    char rec[32];
    char one4[4];
    char ncnt[4];
    char end4[4];

    c_mcpy(rec + 0, id->b, 16);
    c_mcpy(rec + 16, boff4, 4);
    c_mcpy(rec + 20, blen4, 4);
    c_mcpy(rec + 24, bloom, 8);

    wn_u32i(one4, 1, 4);
    wn_add(ncnt, g->gp_cnt4, one4, 4);
    gp_roff(ncnt, end4);
    if (gp_ensr(&g->gp_nod, end4) != 0) return -1;
    if (gp_wnod(g, g->gp_cnt4, rec) != 0) return -1;
    wn_copy(g->gp_cnt4, ncnt, 4);
    g->gp_srtd = 0;
    return 0;
}

/* gs_init: open multi-part `.ctbnbdl` stream `pths[0..npth-1]`. */
int gs_init(st, pths, npth)
struct gp_stm *st;
char **pths;
int npth;
{
    C_FILE *c_open();
    if (npth <= 0) return -1;
    st->st_pths = pths;
    st->st_npth = npth;
    st->st_ipth = 0;
    st->st_pos = 0;
    st->st_len = 0;
    st->st_eof = 0;
    st->st_fp = c_open(pths[0], "rb");
    if (!st->st_fp) return -1;
    return 0;
}

/* gs_clos: close any active file handle in `st`. */
int gs_clos(st)
struct gp_stm *st;
{
    if (st->st_fp) {
        c_close(st->st_fp);
        st->st_fp = C_NULL;
    }
    return 0;
}

/*
 * gs_fill: ensure at least `need` (`<= 512`) contiguous bytes are buffered at
 * `st->st_buf + st->st_pos`, seamlessly crossing byte-sliced shard boundaries.
 * Returns available byte count (`0..1024`), or `< 0` on read/open error.
 */
int gs_fill(st, need)
struct gp_stm *st;
int need;
{
    C_FILE *c_open();
    char *c_mcpy();
    int avail;
    int space;
    int nr;

    avail = st->st_len - st->st_pos;
    if (avail >= need || st->st_eof) return avail;
    if (st->st_pos > 0) {
        if (avail > 0) c_mcpy(st->st_buf, st->st_buf + st->st_pos, avail);
        st->st_pos = 0;
        st->st_len = avail;
    }
    while (st->st_len < need && !st->st_eof) {
        if (!st->st_fp) {
            st->st_ipth++;
            if (st->st_ipth >= st->st_npth) {
                st->st_eof = 1;
                break;
            }
            st->st_fp = c_open(st->st_pths[st->st_ipth], "rb");
            if (!st->st_fp) return -1;
        }
        space = 1024 - st->st_len;
        nr = c_read(st->st_fp, st->st_buf + st->st_len, space);
        if (nr < 0) return -1;
        if (nr == 0) {
            c_close(st->st_fp);
            st->st_fp = C_NULL;
        } else {
            st->st_len = st->st_len + nr;
        }
    }
    return st->st_len - st->st_pos;
}

/* gs_read: read exactly `n` (`<= 512`) bytes from `st` into `dst`. */
int gs_read(st, dst, n)
struct gp_stm *st;
char *dst;
int n;
{
    char *c_mcpy();
    if (n <= 0) return 0;
    if (gs_fill(st, n) < n) return -1;
    c_mcpy(dst, st->st_buf + st->st_pos, n);
    st->st_pos = st->st_pos + n;
    return 0;
}

/* gs_skip: skip 32-bit unsigned `len4` bytes from `st`. */
int gs_skip(st, len4)
struct gp_stm *st;
char *len4;
{
    char rem4[4];
    char c4[4];
    int chunk;
    char hi_zero;
    wn_copy(rem4, len4, 4);
    while (!wn_eqz(rem4, 4)) {
        hi_zero = (rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0) ? 1 : 0;
        chunk = hi_zero ? (rem4[0] & 0377) : 256;
        if (gs_fill(st, chunk) < chunk) return -1;
        st->st_pos = st->st_pos + chunk;
        wn_u32i(c4, chunk, 4);
        wn_sub(rem4, rem4, c4, 4);
    }
    return 0;
}

/* gs_dec1: decode 1 `DcTF` codepoint from `st` (advancing `st` iff `adv != 0`). */
int gs_dec1(st, out_cp, adv)
struct gp_stm *st;
cp_t *out_cp;
int adv;
{
    int av;
    int p;
    av = gs_fill(st, 24);
    if (av <= 0) return -1;
    p = st->st_pos;
    if (dt_dec1(st->st_buf, st->st_len, &p, out_cp) != 0) return -1;
    if (adv) st->st_pos = p;
    return 0;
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

/* gs_ftyp: return 1 if byte `b` after `Dc 203` starts a v4/v3 raw binary frame. */
int gs_ftyp(b, is_v4)
int b;
int is_v4;
{
    if (is_v4) return ((b & 0300) == 0200) && ((b & 0177) <= 4);
    return (b & 0377) <= 4;
}

/*
 * gs_rbin: stream a `.ctbnbdl` raw binary frame (immediately after `Dc 203`).
 * When `keep_body != 0`, streams normalized `DcMixed3` bytes (`Dc 203` +
 * `(btype | 0200)` + header + payload) directly into `g->gp_bod` in 255-byte
 * chunks (O(1) RAM even on 372 KiB payloads!) and sets exact Bloom bits for
 * `Dc 203`, `Dc 204`, metadata tokens, `[number:plen]`, and Base64 Dcs.
 */
int gs_rbin(st, is_v4, keep_body, g, bloom)
struct gp_stm *st;
int is_v4;
int keep_body;
graph_t *g;
char *bloom;
{
    char *c_mset();
    char hdr[33];
    char plen4[4];
    char mlen4[4];
    char rem4[4];
    char c4[4];
    char chunk[255];
    char seen[65];
    int btype;
    int chunk_n;
    int i;
    int b0;
    int b1;
    int b2;
    bytebuf_t tbb;
    cpbuf_t ncb;
    cp_t mc;
    cp_t pcp;
    int p0;

    if (gs_read(st, hdr, 17) != 0) return -1;
    btype = hdr[0] & 0377;
    if (is_v4) {
        if ((btype & 0300) != 0200) return -1;
        btype = btype & 0177;
    }
    if (btype > 4) return -1;
    if (gs_rbe4(hdr + 1, plen4) != 0) return -1;

    if (keep_body) {
        bb_init(&tbb);
        cp_short(203, &mc);
        grp_bst(bloom, &mc);
        if (dt_enc1(&mc, &tbb) != 0) {
            bb_free(&tbb);
            return -1;
        }
        hdr[0] = (btype | 0200) & 0377;
        if (gp_bapp(g, tbb.data, tbb.len) != 0 ||
            gp_bapp(g, hdr, 17) != 0) {
            bb_free(&tbb);
            return -1;
        }
        bb_free(&tbb);
    }

    if (btype == 2) {
        if (gs_read(st, hdr, 16) != 0) return -1;
        if (gs_rbe4(hdr, mlen4) != 0) return -1;
        if (keep_body && gp_bapp(g, hdr, 16) != 0) return -1;
        wn_copy(rem4, mlen4, 4);
        while (!wn_eqz(rem4, 4)) {
            if (gs_fill(st, 24) <= 0) return -1;
            p0 = st->st_pos;
            if (dt_dec1(st->st_buf, st->st_len, &st->st_pos, &mc) != 0) return -1;
            chunk_n = st->st_pos - p0;
            wn_u32i(c4, chunk_n, 4);
            if (wn_cmpu(c4, rem4, 4) > 0) return -1;
            wn_sub(rem4, rem4, c4, 4);
            if (keep_body) {
                grp_bst(bloom, &mc);
                if (gp_bapp(g, st->st_buf + p0, chunk_n) != 0) return -1;
            }
        }
    } else if (btype == 3 || btype == 4) {
        if (gs_read(st, hdr, 32) != 0) return -1;
        if (keep_body && gp_bapp(g, hdr, 32) != 0) return -1;
    }

    if (!keep_body) return gs_skip(st, plen4);

    /* Stream payload in multiples of 3 bytes (`255 = 85 * 3`) so Base64 sextet
     * alignment never drifts across chunk boundaries. */
    c_mset(seen, 0, 65);
    wn_copy(rem4, plen4, 4);
    while (!wn_eqz(rem4, 4)) {
        if (rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0 &&
            (rem4[0] & 0377) < 255) {
            chunk_n = rem4[0] & 0377;
        } else {
            chunk_n = 255;
        }
        if (gs_read(st, chunk, chunk_n) != 0) return -1;
        if (gp_bapp(g, chunk, chunk_n) != 0) return -1;
        for (i = 0; i < chunk_n; i = i + 3) {
            b0 = chunk[i] & 0377;
            b1 = (i + 1 < chunk_n) ? (chunk[i + 1] & 0377) : 0;
            b2 = (i + 2 < chunk_n) ? (chunk[i + 2] & 0377) : 0;
            seen[(b0 >> 2) & 63] = 1;
            seen[((b0 & 3) << 4) | ((b1 >> 4) & 15)] = 1;
            if (i + 1 < chunk_n) seen[((b1 & 15) << 2) | ((b2 >> 6) & 3)] = 1;
            else seen[64] = 1;
            if (i + 2 < chunk_n) seen[b2 & 63] = 1;
            else seen[64] = 1;
        }
        wn_u32i(c4, chunk_n, 4);
        wn_sub(rem4, rem4, c4, 4);
    }

    /* Record Bloom bits for `[number:plen]`, seen Base64 Dcs, and `Dc 204`. */
    cp_f32(plen4, &pcp);
    cb_init(&ncb);
    if (dc_wnum(&pcp, 0, &ncb) != 0) {
        cb_free(&ncb);
        return -1;
    }
    for (i = 0; i < ncb.clen; i++) grp_bst(bloom, &ncb.cdata[i]);
    cb_free(&ncb);
    for (i = 0; i < 64; i++) {
        if (seen[i]) {
            cp_short(127 + i, &mc);
            grp_bst(bloom, &mc);
        }
    }
    if (seen[64]) {
        cp_short(195, &mc);
        grp_bst(bloom, &mc);
    }
    cp_short(204, &mc);
    grp_bst(bloom, &mc);
    return 0;
}

/* gs_skdg: skip `Dc 545 Dc 203 <digest_frame>` after `Dc 544`. */
int gs_skdg(st, is_v4)
struct gp_stm *st;
int is_v4;
{
    cp_t c;
    int n;
    if (gs_dec1(st, &c, 1) != 0) return -1;
    if (!cp_is_short(&c, &n) || n != 545) return -1;
    if (gs_dec1(st, &c, 1) != 0) return -1;
    if (!cp_is_short(&c, &n) || n != 203) return -1;
    return gs_rbin(st, is_v4, 0, C_NULL, C_NULL);
}

/* gs_psec: stream-parse one `Dc 543 .. Dc 544` checksummed bundle section. */
int gs_psec(g, st, is_v4, dep)
graph_t *g;
struct gp_stm *st;
int is_v4;
int dep;
{
    char *c_mset();
    cp_t c;
    cp_t nid;
    cp_t ch;
    cp_t nxt;
    char boff4[4];
    char blen4[4];
    char bloom[8];
    bytebuf_t wbb;
    int n;
    int sn;

    if (dep > 16) return -1;
    if (gs_dec1(st, &c, 1) != 0) return -1;
    if (!cp_is_short(&c, &n) || n != 543) return -1;

    if (gs_dec1(st, &c, 0) != 0) return -1;
    if (cp_is_short(&c, &n) && n == 1964) {
        gs_dec1(st, &c, 1);
        if (gs_dec1(st, &c, 1) != 0) return -1;
        if (!cp_is_short(&c, &n) || n != 203) return -1;
        if (gs_rbin(st, is_v4, 0, C_NULL, C_NULL) != 0) return -1;
        if (gs_dec1(st, &c, 0) != 0) return -1;
    }

    if (cp_is_short(&c, &n) && n == 617) {
        gs_dec1(st, &c, 1);
        if (gs_dec1(st, &nid, 1) != 0) return -1;
        wn_copy(boff4, g->gp_bpos, 4);
        c_mset(bloom, 0, 8);
        bb_init(&wbb);

        for (;;) {
            if (gs_dec1(st, &ch, 1) != 0) {
                bb_free(&wbb);
                return -1;
            }
            if (cp_is_short(&ch, &sn) && sn == 255) {
                if (gs_dec1(st, &nxt, 1) != 0) {
                    bb_free(&wbb);
                    return -1;
                }
                grp_bst(bloom, &nxt);
                if (dt_enc1(&nxt, &wbb) != 0) {
                    bb_free(&wbb);
                    return -1;
                }
            } else if (cp_is_short(&ch, &sn) && sn == 203 &&
                       gs_fill(st, 1) >= 1 &&
                       gs_ftyp(st->st_buf[st->st_pos], is_v4)) {
                if (wbb.len > 0) {
                    if (gp_bapp(g, wbb.data, wbb.len) != 0) {
                        bb_free(&wbb);
                        return -1;
                    }
                    bb_clear(&wbb);
                }
                if (gs_rbin(st, is_v4, 1, g, bloom) != 0) {
                    bb_free(&wbb);
                    return -1;
                }
            } else if (cp_is_short(&ch, &sn) && sn == 618) {
                break;
            } else {
                grp_bst(bloom, &ch);
                if (dt_enc1(&ch, &wbb) != 0) {
                    bb_free(&wbb);
                    return -1;
                }
            }
            if (wbb.len >= 256) {
                if (gp_bapp(g, wbb.data, wbb.len) != 0) {
                    bb_free(&wbb);
                    return -1;
                }
                bb_clear(&wbb);
            }
        }
        if (wbb.len > 0 && gp_bapp(g, wbb.data, wbb.len) != 0) {
            bb_free(&wbb);
            return -1;
        }
        bb_free(&wbb);

        wn_sub(blen4, g->gp_bpos, boff4, 4);
        if (gp_addn(g, &nid, boff4, blen4, bloom) != 0) return -1;

        /* Optional timestamp: `Dc 1941 Dc 390 f487 [number] Dc 391`. */
        if (gs_dec1(st, &c, 0) != 0) return -1;
        if (cp_is_short(&c, &n) && n == 1941) {
            gs_dec1(st, &c, 1);
            for (;;) {
                if (gs_dec1(st, &c, 1) != 0) return -1;
                if (cp_is_short(&c, &n) && n == 391) break;
            }
        }
        if (gs_dec1(st, &c, 1) != 0) return -1;
        if (!cp_is_short(&c, &n) || n != 544) return -1;
        return gs_skdg(st, is_v4);
    }

    /* Outer container section wrapping nested `Dc 543 .. Dc 544` sections. */
    for (;;) {
        if (gs_dec1(st, &c, 0) != 0) return -1;
        if (cp_fits_int(&c) && cp_to_int(&c) == 10) {
            gs_dec1(st, &c, 1);
            continue;
        }
        if (cp_is_short(&c, &n) && n == 544) {
            gs_dec1(st, &c, 1);
            return gs_skdg(st, is_v4);
        }
        if (gs_psec(g, st, is_v4, dep + 1) != 0) return -1;
    }
}

/*
 * grp_ldps: stream-load one or more `.ctbnbdl` (v3 or v4) bundles split or
 * concatenated across `pths[0..npth-1]` (`npth >= 1`), requiring `< 2 KiB` of
 * transient buffer RAM.
 */
int grp_ldps(g, pths, npth, verbose)
graph_t *g;
char **pths;
int npth;
int verbose;
{
    struct gp_stm st;
    int nbnd;
    int found;
    int is_v4;
    int av;
    int n;
    cp_t c;
    cp_t wm;

    if (gs_init(&st, pths, npth) != 0) {
        c_eputs("error: cannot open bundle\n");
        return -1;
    }
    grp_mgi();
    nbnd = 0;

    for (;;) {
        found = 0;
        is_v4 = 0;
        while (gs_fill(&st, 29) >= 29) {
            if (c_mcmp(st.st_buf + st.st_pos, ctb_mg4, 29) == 0) {
                st.st_pos = st.st_pos + 29;
                found = 1;
                is_v4 = 1;
                break;
            }
            if (c_mcmp(st.st_buf + st.st_pos, ctb_mg3, 29) == 0) {
                st.st_pos = st.st_pos + 29;
                found = 1;
                is_v4 = 0;
                break;
            }
            st.st_pos++;
        }
        if (!found) {
            if (nbnd == 0) {
                c_eputs("error: CTBNBDL magic not found\n");
                gs_clos(&st);
                return -1;
            }
            break;
        }
        nbnd++;

        /* Skip preamble before `Dc 641` (f4 90 8a 81) or `Dc 543` (f4 90 88 9f). */
        while (gs_fill(&st, 4) >= 4) {
            if ((st.st_buf[st.st_pos] & 0377) == 0364 &&
                (st.st_buf[st.st_pos + 1] & 0377) == 0220 &&
                (((st.st_buf[st.st_pos + 2] & 0377) == 0212 &&
                  (st.st_buf[st.st_pos + 3] & 0377) == 0201) ||
                 ((st.st_buf[st.st_pos + 2] & 0377) == 0210 &&
                  (st.st_buf[st.st_pos + 3] & 0377) == 0237))) {
                break;
            }
            st.st_pos++;
        }

        if (gs_fill(&st, 4) >= 4 && gs_dec1(&st, &c, 0) == 0 &&
            cp_is_short(&c, &n) && n == 641) {
            gs_dec1(&st, &c, 1);
            if (gs_dec1(&st, &wm, 1) != 0) {
                gs_clos(&st);
                return -1;
            }
            if (!g->gp_hwm || cp_cmp(&wm, &g->gp_wm) > 0) {
                cp_copy(&g->gp_wm, &wm);
                g->gp_hwm = 1;
            }
        }

        for (;;) {
            av = gs_fill(&st, 4);
            if (av <= 0) break;
            if (gs_dec1(&st, &c, 0) != 0) {
                c_eputs("error: decode failed in bundle\n");
                gs_clos(&st);
                return -1;
            }
            if (cp_fits_int(&c) && cp_to_int(&c) == 10) {
                gs_dec1(&st, &c, 1);
                continue;
            }
            if (cp_is_short(&c, &n) && n == 543) {
                if (gs_psec(g, &st, is_v4, 0) != 0) {
                    c_eputs("error: section parse failed in bundle\n");
                    gs_clos(&st);
                    return -1;
                }
            } else {
                break;
            }
        }
    }
    gs_clos(&st);
    if (verbose) c_eputs("[graph] loaded bundle\n");
    return 0;
}

/* grp_load: convenience wrapper around `grp_ldps` for a single `.ctbnbdl` file. */
int grp_load(g, path, verbose)
graph_t *g;
char *path;
int verbose;
{
    char *pths[1];
    pths[0] = path;
    return grp_ldps(g, pths, 1, verbose);
}

/*
 * grp_llst: load newline-separated bundle/shard file paths from `list_path`
 * (ignoring blank lines and `#` comments) and stream them via `grp_ldps`.
 * Keeps `argv` tiny (`< 80` bytes) on 16-bit UNIX V4/V5 (`NCARGS = 512`).
 */
int grp_llst(g, list_path, verbose)
graph_t *g;
char *list_path;
int verbose;
{
    C_FILE *c_open();
    C_FILE *fp;
    bytebuf_t txt;
    char tmp[256];
    char *pths[256];
    int npth;
    int nr;
    int i;
    int s;
    int rc;

    fp = c_open(list_path, "rb");
    if (!fp) {
        c_eputs("error: cannot open part-list\n");
        return -1;
    }
    bb_init(&txt);
    while ((nr = c_read(fp, tmp, 256)) > 0) {
        if (bb_app(&txt, tmp, nr) != 0) {
            c_close(fp);
            bb_free(&txt);
            return -1;
        }
    }
    c_close(fp);
    if (bb_push(&txt, 0) != 0) {
        bb_free(&txt);
        return -1;
    }

    npth = 0;
    i = 0;
    while (i + 1 < txt.len) {
        while (i + 1 < txt.len &&
               (txt.data[i] == ' ' || txt.data[i] == '\t' ||
                txt.data[i] == '\r' || txt.data[i] == '\n')) {
            i++;
        }
        if (i + 1 >= txt.len) break;
        s = i;
        while (i + 1 < txt.len &&
               txt.data[i] != '\r' && txt.data[i] != '\n') {
            i++;
        }
        txt.data[i] = 0;
        i++;
        if (txt.data[s] != '#' && txt.data[s] != 0) {
            if (npth >= 256) {
                bb_free(&txt);
                return -1;
            }
            pths[npth++] = txt.data + s;
        }
    }
    if (npth == 0) {
        bb_free(&txt);
        return -1;
    }
    rc = grp_ldps(g, pths, npth, verbose);
    bb_free(&txt);
    return rc;
}

