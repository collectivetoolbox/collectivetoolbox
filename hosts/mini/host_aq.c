#include "compat.h"
#include "dctf.h"
#include "graph.h"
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
        if (!e->mk_val) { c_free(e->mk_a); c_free(e->mk_b); c_free(e); return 0; }
        c_mcpy(e->mk_val, val, val_len);
    }
    e->mk_next = h->h_mbuck[idx];
    h->h_mbuck[idx] = e;
    return 0;
}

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
    return grp_exwm(h->h_grp, &val_id, C_NULL, out);
}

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

int hst_eaq(h)
dc_host_t *h;
{
    wr_mod_t *wr_mnew();
    cpbuf_t bundler_src;
    cpbuf_t compiler_src;
    bytebuf_t bundler_wasm;
    bytebuf_t compiler_wasm;
    bytebuf_t stage_in[2];
    bytebuf_t cur;
    bytebuf_t next;
    cpbuf_t qsrc;
    cpbuf_t wrap_cps;
    bytebuf_t wrap_bytes;
    bytebuf_t bundled;
    bytebuf_t compiled_bytes;
    cpbuf_t compiled_cps;
    cpbuf_t seed;
    cp_t rcp;
    cp_t t;
    wr_mod_t *aq_mod;
    int b_end;
    int c_end;
    int stage_end;
    int r_fmts[2];
    int ri;
    int has_yield;
    int rc;

    if (h->h_aqok) return 0;
    if (h->h_aqfail) return -1;
    if (h->h_aqbld) {
        c_eputs("host error: recursive active query bootstrap\n");
        return -1;
    }
    h->h_aqbld = 1;

    cb_init(&bundler_src);
    cb_init(&compiler_src);
    bb_init(&bundler_wasm);
    bb_init(&compiler_wasm);
    bb_init(&stage_in[0]);
    bb_init(&stage_in[1]);
    bb_init(&cur);
    bb_init(&next);
    cb_init(&qsrc);

    rc = -1;
    if (h_rfmt(h, 1683, &bundler_src) != 0) goto done;
    if (h_rfmt(h, 1680, &compiler_src) != 0) goto done;
    if (wa_asm(bundler_src.cdata, bundler_src.clen, &bundler_wasm,
               &has_yield, &b_end, h->h_verb) != 0) goto done;
    if (wa_asm(compiler_src.cdata, compiler_src.clen, &compiler_wasm,
               &has_yield, &c_end, h->h_verb) != 0) goto done;

    r_fmts[0] = 1684;
    r_fmts[1] = 1681;
    for (ri = 0; ri < 2; ri++) {
        cb_init(&wrap_cps);
        bb_init(&wrap_bytes);
        bb_init(&bundled);
        bb_init(&compiled_bytes);
        cb_init(&compiled_cps);

        cp_fmt(r_fmts[ri], &rcp);
        h_bwrap(&rcp, &wrap_cps);
        dt_enca(wrap_cps.cdata, wrap_cps.clen, &wrap_bytes);

        if (hst_rwb(h, "boot-bundler", bundler_wasm.data, bundler_wasm.len,
                    b_end, wrap_bytes.data, wrap_bytes.len, &bundled) == 0) {
            if (!h->h_inter) {
                h_mins(h, 2, bundler_wasm.data, bundler_wasm.len,
                       wrap_bytes.data, wrap_bytes.len,
                       bundled.data, bundled.len);
            }
            if (hst_rwb(h, "boot-compiler", compiler_wasm.data, compiler_wasm.len,
                        c_end, bundled.data, bundled.len, &compiled_bytes) == 0) {
                if (!h->h_inter) {
                    h_mins(h, 2, compiler_wasm.data, compiler_wasm.len,
                           bundled.data, bundled.len,
                           compiled_bytes.data, compiled_bytes.len);
                }
                if (dt_deca(compiled_bytes.data, compiled_bytes.len, &compiled_cps) == 0) {
                    stage_end = 32;
                    wa_asm(compiled_cps.cdata, compiled_cps.clen, &stage_in[ri],
                           &has_yield, &stage_end, h->h_verb);
                }
            }
        }

        cb_free(&wrap_cps);
        bb_free(&wrap_bytes);
        bb_free(&bundled);
        bb_free(&compiled_bytes);
        cb_free(&compiled_cps);
    }

    if (stage_in[0].len == 0 || stage_in[1].len == 0) goto done;

    cb_init(&seed);
    cp_short(264, &t);  cb_push(&seed, &t);
    cp_short(1939, &t); cb_push(&seed, &t);
    dt_enca(seed.cdata, seed.clen, &cur);
    cb_free(&seed);

    if (hst_rwb(h, "q-1684", stage_in[0].data, stage_in[0].len,
                256, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1681", stage_in[1].data, stage_in[1].len,
                256, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1683", bundler_wasm.data, bundler_wasm.len,
                b_end, cur.data, cur.len, &next) != 0) goto done;
    bb_clear(&cur); bb_app(&cur, next.data, next.len); bb_clear(&next);
    if (hst_rwb(h, "q-1680", compiler_wasm.data, compiler_wasm.len,
                c_end, cur.data, cur.len, &next) != 0) goto done;

    if (dt_deca(next.data, next.len, &qsrc) != 0) goto done;
    if (wa_asm(qsrc.cdata, qsrc.clen, &h->h_aqwasm,
               &has_yield, &b_end, h->h_verb) != 0) goto done;

    aq_mod = wr_mnew();
    if (!aq_mod) goto done;
    if (wr_load(aq_mod, h->h_aqwasm.data, h->h_aqwasm.len) != 0) {
        wr_mdel(aq_mod);
        goto done;
    }
    if (h->h_aqmod) wr_mdel(h->h_aqmod);
    h->h_aqmod = aq_mod;

    h->h_aqok = 1;
    rc = 0;

done:
    cb_free(&bundler_src);
    cb_free(&compiler_src);
    bb_free(&bundler_wasm);
    bb_free(&compiler_wasm);
    bb_free(&stage_in[0]);
    bb_free(&stage_in[1]);
    bb_free(&cur);
    bb_free(&next);
    cb_free(&qsrc);
    h->h_aqbld = 0;
    if (rc != 0) h->h_aqfail = 1;
    return rc;
}

