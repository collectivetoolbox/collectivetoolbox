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
 * grp_qry.c -- Pin-aware decomposition resolver (`grp_rsrc`), interned string
 * resolver (`grp_gstr`), Dc-WASM macro/string expander (`grp_xwm` / `grp_xws`),
 * and exact `Dc 1961 "Direct raw query of System block of global graph"`
 * query processor (`grp_qry` / `grp_qbyt`).
 */

extern int gp_rnod();
extern int gq_bchk();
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

/* gq_beq: return `1` if raw node `[boff4, +blen4)` equals `trg[0..tlen-1]`. */
int gq_beq(g, boff4, blen4, trg, tlen)
graph_t *g;
char *boff4;
char *blen4;
cp_t *trg;
int tlen;
{
    gnit_t it;
    cp_t tok;
    int i;

    grp_nini(&it, g, boff4, blen4);
    for (i = 0; i < tlen; i++) {
        if (grp_nnxt(&it, &tok) != 1) return 0;
        if (!cp_eq(&tok, &trg[i])) return 0;
    }
    return (grp_nnxt(&it, &tok) == 0) ? 1 : 0;
}

/* gq_ball: return `1` if raw node `[boff4, +blen4)` contains all `req[0..rlen-1]`. */
int gq_ball(g, boff4, blen4, req, rlen)
graph_t *g;
char *boff4;
char *blen4;
cp_t *req;
int rlen;
{
    char *c_alloc();
    char *c_mset();
    gnit_t it;
    cp_t tok;
    char sstk[64];
    char *seen;
    int rem;
    int i;
    int j;
    int dup;
    int r;

    if (rlen <= 0) return 1;
    if (rlen <= 64) {
        seen = sstk;
    } else {
        seen = c_alloc(rlen);
        if (!seen) return 0;
    }
    c_mset(seen, 0, rlen);
    rem = rlen;
    for (i = 0; i < rlen; i++) {
        dup = 0;
        for (j = 0; j < i; j++) {
            if (cp_eq(&req[i], &req[j])) {
                dup = 1;
                break;
            }
        }
        if (dup) {
            seen[i] = 1;
            rem--;
        }
    }

    grp_nini(&it, g, boff4, blen4);
    while (rem > 0) {
        r = grp_nnxt(&it, &tok);
        if (r != 1) break;
        for (i = 0; i < rlen; i++) {
            if (!seen[i] && cp_eq(&tok, &req[i])) {
                seen[i] = 1;
                rem--;
            }
        }
    }
    if (seen != sstk) c_free(seen);
    return (rem == 0) ? 1 : 0;
}

/*
 * gq_nwst: stream-encode raw node `[boff4, +blen4)` as `Dc 260 262 264 263
 * <escaped tokens> Dc 261` directly into `out_bb` in O(1) transient RAM.
 */
int gq_nwst(g, boff4, blen4, out_bb)
graph_t *g;
char *boff4;
char *blen4;
bytebuf_t *out_bb;
{
    gnit_t it;
    cp_t tok;
    cp_t esc;
    cp_t tag;
    int hdr[4];
    int i;
    int r;
    int sn;

    hdr[0] = 260;
    hdr[1] = 262;
    hdr[2] = 264;
    hdr[3] = 263;
    for (i = 0; i < 4; i++) {
        cp_short(hdr[i], &tag);
        if (dt_enc1(&tag, out_bb) != 0) return -1;
    }
    cp_short(255, &esc);
    grp_nini(&it, g, boff4, blen4);
    for (;;) {
        r = grp_nnxt(&it, &tok);
        if (r < 0) return -1;
        if (r == 0) break;
        if (cp_is_short(&tok, &sn) &&
            (sn == 255 || sn == 261 || sn == 2239)) {
            if (dt_enc1(&esc, out_bb) != 0) return -1;
        }
        if (dt_enc1(&tok, out_bb) != 0) return -1;
    }
    cp_short(261, &tag);
    return dt_enc1(&tag, out_bb);
}

/* gq_p196: return `1` iff zero raw nodes `<= *pin` contain `Dc 1965`. */
int gq_p196(g, pin)
graph_t *g;
cp_t *pin;
{
    occ_entry_t *grp_ofn();
    char *c_mcpy();
    char *c_mset();
    cp_t c1965;
    cp_t nid;
    occ_entry_t *e;
    char idx4[4];
    char one4[4];
    char f4[4];
    char bidx[4];
    char boff[4];
    char rec[32];
    char qblm[8];
    char bsum[8];

    cp_short(1965, &c1965);
    if (g->gp_obks) {
        e = grp_ofn(g, &c1965);
        if (!e || e->oc_len == 0) return 1;
        wn_u32i(idx4, e->oc_nidx[0], 4);
        if (gp_rnod(g, idx4, rec) != 0) return 1;
        c_mcpy(nid.b, rec, 16);
        return (cp_cmp(&nid, pin) > 0) ? 1 : 0;
    }

    c_mset(qblm, 0, 8);
    grp_bst(qblm, &c1965);
    wn_u32i(one4, 1, 4);
    wn_u32i(f4, 4, 4);
    wn_zero(idx4, 4);
    while (wn_cmpu(idx4, g->gp_cnt4, 4) < 0) {
        if ((idx4[0] & 3) == 0) {
            wn_shru(bidx, idx4, 2, 4);
            wn_shl(boff, bidx, 3, 4);
            if (vm_rd(&g->gp_bblk, boff, bsum, 8) == 0 &&
                !gq_bchk(bsum, qblm)) {
                wn_add(idx4, idx4, f4, 4);
                continue;
            }
        }
        if (gp_rnod(g, idx4, rec) != 0) break;
        c_mcpy(nid.b, rec, 16);
        if (cp_cmp(&nid, pin) > 0) break;
        if (gq_bchk(rec + 24, qblm) &&
            gq_ball(g, rec + 16, rec + 20, &c1965, 1)) {
            return 0;
        }
        wn_add(idx4, idx4, one4, 4);
    }
    return 1;
}

/* gq_ratm: parse raw `[atom_dc]` (`Dc 255 <x>` allowed; `Dc 616` rejected). */
int gq_ratm(cps, len, pos, allow_q, out_cp)
cp_t *cps;
int len;
int *pos;
int allow_q;
cp_t *out_cp;
{
    int p;
    int n;
    p = *pos;
    if (p >= len) return -1;
    if (allow_q && cp_is_short(&cps[p], &n) && n == 2239) {
        p++;
        if (p >= len) return -1;
        if (cp_is_short(&cps[p], &n) && n == 255) {
            p++;
            if (p >= len) return -1;
        }
        cp_copy(out_cp, &cps[p]);
        *pos = p + 1;
        return 0;
    }
    if (cp_is_short(&cps[p], &n) && n == 255) {
        p++;
        if (p >= len) return -1;
        cp_copy(out_cp, &cps[p]);
        *pos = p + 1;
        return 0;
    }
    if (cp_is_short(&cps[p], &n) && n == 616) return -1;
    cp_copy(out_cp, &cps[p]);
    *pos = p + 1;
    return 0;
}

/*
 * gq_plim: parse non-negative `[number]` page limit, clamping at `4096` as
 * Base64 digits accumulate so values `>= 2^15` / `>= 2^32` behave identically
 * across 16-bit, 32-bit, and 64-bit hosts.
 */
int gq_plim(cps, len, pos, out_lim)
cp_t *cps;
int len;
int *pos;
int *out_lim;
{
    int p;
    int n;
    int acc;
    int saw;
    p = *pos;
    if (p + 3 > len) return -1;
    if (!cp_is_short(&cps[p], &n) || n != 6) return -1;
    p++;
    if (!cp_is_fmt(&cps[p], C_NULL)) return -1;
    p++;
    acc = 0;
    saw = 0;
    while (p < len) {
        if (cp_is_short(&cps[p], &n) && n == 7) {
            if (!saw) return -1;
            *out_lim = acc;
            *pos = p + 1;
            return 0;
        }
        if (!cp_is_short(&cps[p], &n) || n < 127 || n > 190) return -1;
        if (acc < 4096) {
            acc = (acc << 6) + (n - 127);
            if (acc > 4096) acc = 4096;
        }
        saw = 1;
        p++;
    }
    return -1;
}

/* gq_psht: append `DcTF(Short Dc n)` to `bb`. */
int gq_psht(bb, n)
bytebuf_t *bb;
int n;
{
    cp_t c;
    cp_short(n, &c);
    return dt_enc1(&c, bb);
}

/* gq_rvlk: execute `Dc 617 Dc 600 <tokens...> Dc 618` reverse exact lookup. */
int gq_rvlk(g, pinp, toks, tlen, resp_bb)
graph_t *g;
cp_t *pinp;
cp_t *toks;
int tlen;
bytebuf_t *resp_bb;
{
    occ_entry_t *grp_ofn();
    char *c_mcpy();
    char *c_mset();
    occ_entry_t *best;
    occ_entry_t *e;
    char qblm[8];
    char bsum[8];
    char rec[32];
    char idx4[4];
    char one4[4];
    char f4[4];
    char bidx[4];
    char boff[4];
    cp_t nid;
    int r;
    int miss;
    int first;
    int k;

    if (gq_psht(resp_bb, 310) != 0) return -1;
    c_mset(qblm, 0, 8);
    best = C_NULL;
    miss = 0;
    for (r = 0; r < tlen; r++) {
        grp_bst(qblm, &toks[r]);
        if (g->gp_obks) {
            e = grp_ofn(g, &toks[r]);
            if (!e) {
                miss = 1;
                break;
            }
            if (!best || e->oc_len < best->oc_len) best = e;
        }
    }
    first = 1;
    if (!miss && best) {
        for (k = 0; k < best->oc_len; k++) {
            wn_u32i(idx4, best->oc_nidx[k], 4);
            if (gp_rnod(g, idx4, rec) != 0) break;
            c_mcpy(nid.b, rec, 16);
            if (pinp && cp_cmp(&nid, pinp) > 0) break;
            if (!gq_bchk(rec + 24, qblm)) continue;
            if (gq_beq(g, rec + 16, rec + 20, toks, tlen)) {
                if (!first && gq_psht(resp_bb, 312) != 0) return -1;
                if (dt_enc1(&nid, resp_bb) != 0) return -1;
                first = 0;
            }
        }
    } else if (!miss) {
        wn_u32i(one4, 1, 4);
        wn_u32i(f4, 4, 4);
        wn_zero(idx4, 4);
        while (wn_cmpu(idx4, g->gp_cnt4, 4) < 0) {
            if ((idx4[0] & 3) == 0) {
                wn_shru(bidx, idx4, 2, 4);
                wn_shl(boff, bidx, 3, 4);
                if (vm_rd(&g->gp_bblk, boff, bsum, 8) == 0 &&
                    !gq_bchk(bsum, qblm)) {
                    wn_add(idx4, idx4, f4, 4);
                    continue;
                }
            }
            if (gp_rnod(g, idx4, rec) != 0) break;
            c_mcpy(nid.b, rec, 16);
            if (pinp && cp_cmp(&nid, pinp) > 0) break;
            if (gq_bchk(rec + 24, qblm) &&
                gq_beq(g, rec + 16, rec + 20, toks, tlen)) {
                if (!first && gq_psht(resp_bb, 312) != 0) return -1;
                if (dt_enc1(&nid, resp_bb) != 0) return -1;
                first = 0;
            }
            wn_add(idx4, idx4, one4, 4);
        }
    }
    return gq_psht(resp_bb, 311);
}

/* gq_pexc: execute cursor-paginated `310 640 ... 311` posting query scan. */
int gq_pexc(g, pinp, aft_p, limit, rchs, rlen, resp_bb)
graph_t *g;
cp_t *pinp;
cp_t *aft_p;
int limit;
cp_t *rchs;
int rlen;
bytebuf_t *resp_bb;
{
    occ_entry_t *grp_ofn();
    char *c_mcpy();
    char *c_mset();
    occ_entry_t *best;
    occ_entry_t *e;
    char qblm[8];
    char bsum[8];
    char rec[32];
    char idx4[4];
    char lo4[4];
    char hi4[4];
    char mid4[4];
    char d4[4];
    char one4[4];
    char f4[4];
    cp_t nid;
    int r;
    int miss;
    int found;
    int first;
    int k;
    int lo;
    int hi;
    int mid;

    if (gq_psht(resp_bb, 310) != 0) return -1;
    c_mset(qblm, 0, 8);
    best = C_NULL;
    miss = 0;
    for (r = 0; r < rlen; r++) {
        grp_bst(qblm, &rchs[r]);
        if (g->gp_obks) {
            e = grp_ofn(g, &rchs[r]);
            if (!e) {
                miss = 1;
                break;
            }
            if (!best || e->oc_len < best->oc_len) best = e;
        }
    }
    found = 0;
    first = 1;
    if (!miss && limit > 0 && best) {
        k = 0;
        if (aft_p) {
            lo = 0;
            hi = best->oc_len;
            while (lo < hi) {
                mid = lo + (hi - lo) / 2;
                wn_u32i(idx4, best->oc_nidx[mid], 4);
                if (gp_rnod(g, idx4, rec) != 0) break;
                c_mcpy(nid.b, rec, 16);
                if (cp_cmp(&nid, aft_p) <= 0) lo = mid + 1;
                else hi = mid;
            }
            k = lo;
        }
        for (; k < best->oc_len && found < limit; k++) {
            wn_u32i(idx4, best->oc_nidx[k], 4);
            if (gp_rnod(g, idx4, rec) != 0) break;
            c_mcpy(nid.b, rec, 16);
            if (pinp && cp_cmp(&nid, pinp) > 0) break;
            if (!gq_bchk(rec + 24, qblm)) continue;
            if (!gq_ball(g, rec + 16, rec + 20, rchs, rlen)) continue;
            if (!first && gq_psht(resp_bb, 312) != 0) return -1;
            if (gq_psht(resp_bb, 617) != 0) return -1;
            if (dt_enc1(&nid, resp_bb) != 0) return -1;
            if (gq_nwst(g, rec + 16, rec + 20, resp_bb) != 0) return -1;
            if (gq_psht(resp_bb, 618) != 0) return -1;
            first = 0;
            found++;
        }
    } else if (!miss && limit > 0) {
        wn_u32i(one4, 1, 4);
        wn_u32i(f4, 4, 4);
        wn_zero(idx4, 4);
        if (aft_p) {
            wn_zero(lo4, 4);
            wn_copy(hi4, g->gp_cnt4, 4);
            while (wn_cmpu(lo4, hi4, 4) < 0) {
                wn_sub(d4, hi4, lo4, 4);
                wn_shru(d4, d4, 1, 4);
                wn_add(mid4, lo4, d4, 4);
                if (gp_rnod(g, mid4, rec) != 0) break;
                c_mcpy(nid.b, rec, 16);
                if (cp_cmp(&nid, aft_p) <= 0) wn_add(lo4, mid4, one4, 4);
                else wn_copy(hi4, mid4, 4);
            }
            wn_copy(idx4, lo4, 4);
        }
        while (wn_cmpu(idx4, g->gp_cnt4, 4) < 0 && found < limit) {
            if ((idx4[0] & 3) == 0 && rlen > 0) {
                wn_shru(lo4, idx4, 2, 4);
                wn_shl(hi4, lo4, 3, 4);
                if (vm_rd(&g->gp_bblk, hi4, bsum, 8) == 0 &&
                    !gq_bchk(bsum, qblm)) {
                    wn_add(idx4, idx4, f4, 4);
                    continue;
                }
            }
            if (gp_rnod(g, idx4, rec) != 0) break;
            c_mcpy(nid.b, rec, 16);
            if (pinp && cp_cmp(&nid, pinp) > 0) break;
            if ((rlen == 0 || gq_bchk(rec + 24, qblm)) &&
                gq_ball(g, rec + 16, rec + 20, rchs, rlen)) {
                if (!first && gq_psht(resp_bb, 312) != 0) return -1;
                if (gq_psht(resp_bb, 617) != 0) return -1;
                if (dt_enc1(&nid, resp_bb) != 0) return -1;
                if (gq_nwst(g, rec + 16, rec + 20, resp_bb) != 0) return -1;
                if (gq_psht(resp_bb, 618) != 0) return -1;
                first = 0;
                found++;
            }
            wn_add(idx4, idx4, one4, 4);
        }
    }
    return gq_psht(resp_bb, 311);
}

/*
 * grp_qbyt: evaluate a raw `Dc 1961` (with optional `Dc 1938` pin prefix)
 * capability request encoded as `DcTF` bytes `req_b[0..rlen-1]`, writing the
 * `DcTF` response (or structured `Dc 552..553` error record) into `resp_bb`.
 */
int grp_qbyt(g, req_b, rlen, resp_bb)
graph_t *g;
char *req_b;
int rlen;
bytebuf_t *resp_bb;
{
    cpbuf_t req;
    cpbuf_t rchs;
    char rec[32];
    cp_t pin;
    cp_t *pinp;
    cp_t nid;
    cp_t aft_id;
    cp_t atm;
    int p;
    int n;
    int n2;
    int has_pin;
    int bend;
    int has_aft;
    int limit;
    int rc;

    bb_clear(resp_bb);
    cb_init(&req);
    if (dt_deca(req_b, rlen, &req) != 0) {
        cb_free(&req);
        return dc_werr("Malformed DcTF in raw host capability request", resp_bb);
    }
    if (req.clen == 0) {
        cb_free(&req);
        return dc_werr("Empty raw host capability request", resp_bb);
    }

    p = 0;
    has_pin = 0;
    cp_zero(&pin);
    if (cp_is_short(&req.cdata[0], &n) && n == 1938) {
        p = 1;
        if (p >= req.clen) {
            cb_free(&req);
            return dc_werr("Missing pin_description in Dc 1938 request", resp_bb);
        }
        n2 = (cp_is_short(&req.cdata[p], &n) && n == 641) ? 1 : 0;
        if (dc_rpin(req.cdata, req.clen, &p, &pin, 1) != 0) {
            cb_free(&req);
            return dc_werr("Invalid pin_description in Dc 1938 request", resp_bb);
        }
        if (g->gp_hwm && cp_cmp(&pin, &g->gp_wm) > 0) {
            cb_free(&req);
            return dc_werr("Dc 1938 pin exceeds active System graph snapshot",
                           resp_bb);
        }
        if (n2 && !gq_p196(g, &pin)) {
            cb_free(&req);
            return dc_werr(
                "Expected Dc 1965..Dc 1966 pin_description in Dc 1938 request",
                resp_bb);
        }
        has_pin = 1;
    }
    pinp = has_pin ? &pin : C_NULL;

    if (p >= req.clen) {
        cb_free(&req);
        return dc_werr("Empty raw query after Dc 1938 pin", resp_bb);
    }
    if (!cp_is_short(&req.cdata[p], &n) || n != 1961) {
        cb_free(&req);
        return dc_werr(
            "Expected DirectRawQueryOfSystemBlockOfGlobalGraph capability verb",
            resp_bb);
    }
    p++;

    if (req.clen - p == 2 &&
        cp_is_short(&req.cdata[p], &n) && n == 641 &&
        cp_is_short(&req.cdata[p + 1], &n2) && n2 == 600) {
        cb_free(&req);
        if (!g->gp_hwm) return gq_psht(resp_bb, 316);
        if (gq_psht(resp_bb, 641) != 0) return -1;
        return dt_enc1(has_pin ? &pin : &g->gp_wm, resp_bb);
    }

    if (req.clen - p >= 3 &&
        cp_is_short(&req.cdata[p], &n) && n == 617 &&
        cp_is_short(&req.cdata[req.clen - 1], &n2) && n2 == 618) {
        p++;
        bend = req.clen - 1;
        if (cp_is_short(&req.cdata[p], &n) && n == 600) {
            if (bend - (p + 1) <= 0) {
                cb_free(&req);
                return dc_werr(
                    "Raw reverse node lookup requires >= 1 token inside 617 600 ... 618",
                    resp_bb);
            }
            rc = gq_rvlk(g, pinp, req.cdata + p + 1, bend - (p + 1), resp_bb);
            cb_free(&req);
            return rc;
        }
        if (gq_ratm(req.cdata, bend, &p, 0, &nid) != 0) {
            cb_free(&req);
            return dc_werr("Invalid node ID in raw node read", resp_bb);
        }
        if (p + 1 != bend || !cp_is_short(&req.cdata[p], &n) || n != 600) {
            cb_free(&req);
            return dc_werr(
                "Expected Dc 617 <node_id> Dc 600 Dc 618 or Dc 617 Dc 600 <tokens> Dc 618",
                resp_bb);
        }
        cb_free(&req);
        if (!grp_fnd4(g, &nid, pinp, C_NULL, rec)) {
            return gq_psht(resp_bb, 316);
        }
        return gq_nwst(g, rec + 16, rec + 20, resp_bb);
    }

    if (p >= req.clen) {
        cb_free(&req);
        return dc_werr("Empty raw System graph query", resp_bb);
    }
    if (cp_is_short(&req.cdata[p], &n) && n == 316) {
        has_aft = 0;
        p++;
    } else {
        if (gq_ratm(req.cdata, req.clen, &p, 0, &aft_id) != 0) {
            cb_free(&req);
            return dc_werr("Invalid after-ID cursor in raw posting query",
                           resp_bb);
        }
        has_aft = 1;
    }
    if (gq_plim(req.cdata, req.clen, &p, &limit) != 0) {
        cb_free(&req);
        return dc_werr("Invalid [number] page limit in raw posting query",
                       resp_bb);
    }
    if (p + 2 >= req.clen ||
        !cp_is_short(&req.cdata[p], &n) || n != 310 ||
        !cp_is_short(&req.cdata[p + 1], &n2) || n2 != 640 ||
        !cp_is_short(&req.cdata[req.clen - 1], &n) || n != 311) {
        cb_free(&req);
        return dc_werr(
            "Expected 310 640 ... 311 required-token list in raw posting query",
            resp_bb);
    }
    p = p + 2;
    bend = req.clen - 1;
    cb_init(&rchs);
    while (p < bend) {
        if (gq_ratm(req.cdata, bend, &p, 0, &atm) != 0) {
            cb_free(&rchs);
            cb_free(&req);
            return dc_werr("Invalid required token atom in raw posting query",
                           resp_bb);
        }
        if (cb_push(&rchs, &atm) != 0) {
            cb_free(&rchs);
            cb_free(&req);
            return -1;
        }
        if (p < bend) {
            if (!cp_is_short(&req.cdata[p], &n) || n != 312) {
                cb_free(&rchs);
                cb_free(&req);
                return dc_werr(
                    "Expected Dc 312 between required tokens in raw posting query",
                    resp_bb);
            }
            p++;
            if (p >= bend) {
                cb_free(&rchs);
                cb_free(&req);
                return dc_werr("Trailing Dc 312 in raw posting query", resp_bb);
            }
        }
    }
    cb_free(&req);
    rc = gq_pexc(g, pinp, has_aft ? &aft_id : C_NULL, limit,
                 rchs.cdata, rchs.clen, resp_bb);
    cb_free(&rchs);
    return rc;
}

/* grp_qry: `cpbuf_t` convenience wrapper around `grp_qbyt`. */
int grp_qry(g, req, req_len, resp)
graph_t *g;
cp_t *req;
int req_len;
cpbuf_t *resp;
{
    bytebuf_t rbb;
    bytebuf_t obb;
    int rc;

    bb_init(&rbb);
    bb_init(&obb);
    if (dt_enca(req, req_len, &rbb) != 0) {
        bb_free(&rbb);
        bb_free(&obb);
        return -1;
    }
    rc = grp_qbyt(g, rbb.data, rbb.len, &obb);
    if (rc == 0) {
        rc = dt_deca(obb.data, obb.len, resp);
    }
    bb_free(&rbb);
    bb_free(&obb);
    return rc;
}
