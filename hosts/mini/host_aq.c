#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
#include "wasm_asm.h"
#include "wr_be.h"
#include "host.h"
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
 * host_aq.c -- Pure capability memoization table and lazy cold-boot
 * compilation of `Dc 1939 "Minimal query of system graph"` via StageL
 * bootstrap bundler (`f1683`), StageL compiler (`f1680`), StageR 3 bundler
 * (`f1684`), and StageR 3 compiler (`f1681`).
 */

extern int wn_u32i();
extern int wn_copy();

/* h_mhash: 15-bit non-negative DJB2 hash over `(kind, a, b)` (16-bit safe). */
int h_mhash(kind, a, a_len, b, b_len)
int kind;
char *a;
int a_len;
char *b;
int b_len;
{
    int h;
    int i;
    h = 5381;
    h = ((h << 5) + h) ^ (kind & 0377);
    for (i = 0; i < a_len; i++) {
        h = ((h << 5) + h) ^ (a[i] & 0377);
    }
    h = ((h << 5) + h) ^ 0377;
    for (i = 0; i < b_len; i++) {
        h = ((h << 5) + h) ^ (b[i] & 0377);
    }
    return h & 077777;
}

/* h_mfree: release all memoization buckets and cached payloads on `h`. */
int h_mfree(h)
dc_host_t *h;
{
    int i;
    memo_entry_t *e;
    memo_entry_t *nxt;
    if (!h->h_mbuck) return 0;
    for (i = 0; i < h->h_mnbuck; i++) {
        e = h->h_mbuck[i];
        while (e) {
            nxt = e->mk_next;
            if (e->mk_a) c_free(e->mk_a);
            if (e->mk_b) c_free(e->mk_b);
            if (e->mk_val) c_free(e->mk_val);
            c_free(e);
            e = nxt;
        }
    }
    c_free(h->h_mbuck);
    h->h_mbuck = C_NULL;
    h->h_mnbuck = 0;
    return 0;
}

/* h_mlook: look up `(kind, a, b)` -> `1` on hit (filling `out`), `0` on miss. */
int h_mlook(h, kind, a, a_len, b, b_len, out)
dc_host_t *h;
int kind;
char *a;
int a_len;
char *b;
int b_len;
bytebuf_t *out;
{
    int hash;
    int idx;
    memo_entry_t *e;
    if (!h->h_mbuck || h->h_mnbuck == 0) return 0;
    hash = h_mhash(kind, a, a_len, b, b_len);
    idx = hash % h->h_mnbuck;
    for (e = h->h_mbuck[idx]; e; e = e->mk_next) {
        if ((e->mk_kind & 0377) == kind && e->mk_hash == hash &&
            e->mk_alen == a_len && e->mk_blen == b_len &&
            (a_len == 0 || c_mcmp(e->mk_a, a, a_len) == 0) &&
            (b_len == 0 || c_mcmp(e->mk_b, b, b_len) == 0)) {
            bb_clear(out);
            if (e->mk_vlen > 0 && bb_app(out, e->mk_val, e->mk_vlen) != 0) {
                return -1;
            }
            h->h_mhit++;
            return 1;
        }
    }
    h->h_mmiss++;
    return 0;
}

/* h_mins: insert `(kind, a, b) -> val` into `h`'s 256-bucket memo table. */
int h_mins(h, kind, a, a_len, b, b_len, val, val_len)
dc_host_t *h;
int kind;
char *a;
int a_len;
char *b;
int b_len;
char *val;
int val_len;
{
    char *c_calloc();
    char *c_alloc();
    char *c_mcpy();
    int hash;
    int idx;
    memo_entry_t *e;
    if (!h->h_mbuck) {
        h->h_mnbuck = 256;
        h->h_mbuck = c_calloc(h->h_mnbuck, sizeof *h->h_mbuck);
        if (!h->h_mbuck) {
            h->h_mnbuck = 0;
            return 0;
        }
    }
    hash = h_mhash(kind, a, a_len, b, b_len);
    idx = hash % h->h_mnbuck;
    for (e = h->h_mbuck[idx]; e; e = e->mk_next) {
        if ((e->mk_kind & 0377) == kind && e->mk_hash == hash &&
            e->mk_alen == a_len && e->mk_blen == b_len &&
            (a_len == 0 || c_mcmp(e->mk_a, a, a_len) == 0) &&
            (b_len == 0 || c_mcmp(e->mk_b, b, b_len) == 0)) {
            return 0;
        }
    }
    e = c_calloc(1, sizeof *e);
    if (!e) return 0;
    e->mk_kind = kind;
    e->mk_hash = hash;
    e->mk_alen = a_len;
    e->mk_blen = b_len;
    e->mk_vlen = val_len;
    if (a_len > 0) {
        e->mk_a = c_alloc(a_len);
        if (!e->mk_a) { c_free(e); return 0; }
        c_mcpy(e->mk_a, a, a_len);
    }
    if (b_len > 0) {
        e->mk_b = c_alloc(b_len);
        if (!e->mk_b) { c_free(e->mk_a); c_free(e); return 0; }
        c_mcpy(e->mk_b, b, b_len);
    }
    if (val_len > 0) {
        e->mk_val = c_alloc(val_len);
        if (!e->mk_val) {
            c_free(e->mk_a);
            c_free(e->mk_b);
            c_free(e);
            return 0;
        }
        c_mcpy(e->mk_val, val, val_len);
    }
    e->mk_next = h->h_mbuck[idx];
    h->h_mbuck[idx] = e;
    return 0;
}

/* h_rfmt: resolve Format Dc `fmt_num` at HEAD and expand its Dc-WASM tokens. */
int h_rfmt(h, fmt_num, out)
dc_host_t *h;
int fmt_num;
cpbuf_t *out;
{
    cp_t val_id;
    cp_t fmt_cp;
    cp_fmt(fmt_num, &fmt_cp);
    if (grp_rsrc(h->h_grp, &fmt_cp, C_NULL, &val_id) != 0) {
        c_eputs("host error: cannot resolve format\n");
        return -1;
    }
    return grp_xwm(h->h_grp, &val_id, C_NULL, out);
}

/* h_bwrap: emit minimal StageL entry wrapper `step(input) -> r_cp(input)`. */
int h_bwrap(r_cp, out)
cp_t *r_cp;
cpbuf_t *out;
{
    char *s_step;
    char *s_input;
    int i;
    cp_t t;
    s_step = "step";
    s_input = "input";
    cp_short(2192, &t); cb_push(out, &t); cp_short(316, &t);  cb_push(out, &t);
    cp_short(2203, &t); cb_push(out, &t); cp_short(518, &t);  cb_push(out, &t);
    cp_short(316, &t);  cb_push(out, &t); cp_short(2576, &t); cb_push(out, &t);
    cp_fmt(203, &t);    cb_push(out, &t); cp_short(270, &t);  cb_push(out, &t);
    for (i = 0; s_step[i]; i++) { cp_from_int(s_step[i] & 0377, &t); cb_push(out, &t); }
    cp_short(271, &t);  cb_push(out, &t); cp_short(2205, &t); cb_push(out, &t);
    cp_short(2576, &t); cb_push(out, &t); cp_fmt(203, &t);    cb_push(out, &t);
    cp_short(270, &t);  cb_push(out, &t);
    for (i = 0; s_input[i]; i++) { cp_from_int(s_input[i] & 0377, &t); cb_push(out, &t); }
    cp_short(271, &t);  cb_push(out, &t); cp_short(2211, &t); cb_push(out, &t);
    cb_push(out, r_cp);
    cp_short(2202, &t); cb_push(out, &t); cp_short(316, &t);  cb_push(out, &t);
    cp_short(270, &t);  cb_push(out, &t);
    for (i = 0; s_input[i]; i++) { cp_from_int(s_input[i] & 0377, &t); cb_push(out, &t); }
    cp_short(271, &t);  cb_push(out, &t); cp_short(2212, &t); cb_push(out, &t);
    cp_short(2204, &t); cb_push(out, &t); cp_short(2193, &t); cb_push(out, &t);
    return 0;
}

/* hst_eaq: lazily bootstrap `Dc 1939` active-query Wasm module from source. */
int hst_eaq(h)
dc_host_t *h;
{
    wr_mod_t *wr_mnew();
    cpbuf_t bsrc;
    cpbuf_t csrc;
    bytebuf_t bwasm;
    bytebuf_t cwasm;
    bytebuf_t stgin[2];
    char sdn4[2][4];
    char bend4[4];
    char cend4[4];
    bytebuf_t cur;
    bytebuf_t next;
    cpbuf_t qsrc;
    cpbuf_t wcps;
    bytebuf_t wbyt;
    bytebuf_t bnd;
    bytebuf_t cmpb;
    cpbuf_t cmpc;
    cpbuf_t seed;
    cp_t rcp;
    cp_t t;
    cp_t saved_pin;
    int saved_hp;
    wr_mod_t *aqmod;
    int rfmts[2];
    int ri;
    int hyld;
    int rc;

    if (h->h_aqok) return 0;
    if (h->h_aqfail) return -1;
    if (h->h_aqbld) {
        c_eputs("host error: recursive active query bootstrap\n");
        return -1;
    }
    h->h_aqbld = 1;
    saved_hp = h->h_hpin;
    cp_copy(&saved_pin, &h->h_pin);
    h->h_hpin = 0;

    cb_init(&bsrc);
    cb_init(&csrc);
    bb_init(&bwasm);
    bb_init(&cwasm);
    bb_init(&stgin[0]);
    bb_init(&stgin[1]);
    bb_init(&cur);
    bb_init(&next);
    cb_init(&qsrc);

    rc = -1;
    if (h_rfmt(h, 1683, &bsrc) != 0) goto done;
    if (h_rfmt(h, 1680, &csrc) != 0) goto done;
    if (wa_asmg(h->h_grp, C_NULL, bsrc.cdata, bsrc.clen,
                &bwasm, &hyld, bend4, h->h_verb) != 0) goto done;
    if (wa_asmg(h->h_grp, C_NULL, csrc.cdata, csrc.clen,
                &cwasm, &hyld, cend4, h->h_verb) != 0) goto done;

    rfmts[0] = 1684;
    rfmts[1] = 1681;
    for (ri = 0; ri < 2; ri++) {
        cb_init(&wcps);
        bb_init(&wbyt);
        bb_init(&bnd);
        bb_init(&cmpb);
        cb_init(&cmpc);
        wn_u32i(sdn4[ri], 256, 4);

        cp_fmt(rfmts[ri], &rcp);
        h_bwrap(&rcp, &wcps);
        dt_enca(wcps.cdata, wcps.clen, &wbyt);

        if ((!h->h_inter &&
             h_mlook(h, 2, bwasm.data, bwasm.len,
                     wbyt.data, wbyt.len, &bnd) == 1) ||
            hst_rwb(h, "boot-bundler", bwasm.data, bwasm.len,
                    bend4, wbyt.data, wbyt.len, &bnd) == 0) {
            if (!h->h_inter) {
                h_mins(h, 2, bwasm.data, bwasm.len,
                       wbyt.data, wbyt.len, bnd.data, bnd.len);
            }
            if ((!h->h_inter &&
                 h_mlook(h, 2, cwasm.data, cwasm.len,
                         bnd.data, bnd.len, &cmpb) == 1) ||
                hst_rwb(h, "boot-compiler", cwasm.data, cwasm.len,
                        cend4, bnd.data, bnd.len, &cmpb) == 0) {
                if (!h->h_inter) {
                    h_mins(h, 2, cwasm.data, cwasm.len,
                           bnd.data, bnd.len, cmpb.data, cmpb.len);
                }
                if (dm_deca(cmpb.data, cmpb.len, &cmpc) == 0) {
                    wa_asmg(h->h_grp, C_NULL, cmpc.cdata, cmpc.clen,
                            &stgin[ri], &hyld, sdn4[ri], h->h_verb);
                }
            }
        }

        cb_free(&wcps);
        bb_free(&wbyt);
        bb_free(&bnd);
        bb_free(&cmpb);
        cb_free(&cmpc);
    }

    if (stgin[0].len == 0 || stgin[1].len == 0) goto done;

    cb_init(&seed);
    cp_short(264, &t);  cb_push(&seed, &t);
    cp_short(1939, &t); cb_push(&seed, &t);
    dt_enca(seed.cdata, seed.clen, &cur);
    cb_free(&seed);

    if (hst_rwb(h, "q-1684", stgin[0].data, stgin[0].len,
                sdn4[0], cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1681", stgin[1].data, stgin[1].len,
                sdn4[1], cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1683", bwasm.data, bwasm.len,
                bend4, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1680", cwasm.data, cwasm.len,
                cend4, cur.data, cur.len, &next) != 0) goto done;

    if (dm_deca(next.data, next.len, &qsrc) != 0) goto done;
    if (wa_asmg(h->h_grp, C_NULL, qsrc.cdata, qsrc.clen,
                &h->h_aqwasm, &hyld, h->h_aqdn4, h->h_verb) != 0) goto done;

    aqmod = wr_mnew();
    if (!aqmod) goto done;
    if (wr_load(aqmod, h->h_aqwasm.data, h->h_aqwasm.len) != 0) {
        wr_mdel(aqmod);
        goto done;
    }
    if (h->h_aqmod) wr_mdel(h->h_aqmod);
    h->h_aqmod = aqmod;
    h->h_aqok = 1;
    rc = 0;

done:
    cb_free(&bsrc);
    cb_free(&csrc);
    bb_free(&bwasm);
    bb_free(&cwasm);
    bb_free(&stgin[0]);
    bb_free(&stgin[1]);
    bb_free(&cur);
    bb_free(&next);
    cb_free(&qsrc);
    h->h_hpin = saved_hp;
    cp_copy(&h->h_pin, &saved_pin);
    h->h_aqbld = 0;
    if (rc != 0) h->h_aqfail = 1;
    return rc;
}
