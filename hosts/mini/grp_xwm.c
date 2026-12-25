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
 * grp_xwm.c -- In-RAM Dc-WASM macro & interned-string expander (`grp_xwm` /
 * `grp_xws`), used by the 32/64-bit single-binary host (`host.c`).
 */

extern int gp_rnod();

/* gq_pspl: decode `DcTF` bytes in `bb` into `out`, escaping `closer`/`255`/`2239`. */
int gq_pspl(bb, closer_dc, out)
bytebuf_t *bb;
int closer_dc;
cpbuf_t *out;
{
    int p;
    int sn;
    cp_t c;
    cp_t esc;
    cp_short(255, &esc);
    p = 0;
    while (p < bb->len) {
        if (dt_dec1(bb->data, bb->len, &p, &c) != 0) return -1;
        if (cp_is_short(&c, &sn) &&
            (sn == closer_dc || sn == 255 || sn == 2239)) {
            if (cb_push(out, &esc) != 0) return -1;
        }
        if (cb_push(out, &c) != 0) return -1;
    }
    return 0;
}

/*
 * gq_exsr: recursively expand Dc-WASM tokens `src[0..src_len-1]` at `pin`,
 * splicing System-block helper nodes while preserving `[atom_dc]` literals,
 * comments, `Dc 255` / `Dc 2239` quotes, and identifier/string frame escapes.
 */
int gq_exsr(g, src, src_len, pin, out, stack, depth, top)
graph_t *g;
cp_t *src;
int src_len;
cp_t *pin;
cpbuf_t *out;
cp_t *stack;
int depth;
int top;
{
    int gq_xwr();
    int start;
    int end;
    int i;
    int a;
    int b;
    int n;
    int n2;
    int n3;
    int td;
    int cmt_cls;
    int blk_dep;
    int in_id;
    int in_lit;
    int lit_atm;
    int is_bare;
    cp_t *c;
    cp_t rid;
    bytebuf_t sbb;

    start = 0;
    end = src_len;
    if (!top && end >= 2 &&
        cp_is_short(&src[0], &a) && a == 1927 &&
        cp_is_short(&src[end - 1], &b) && b == 1928) {
        start = 1;
        end = end - 1;
    }

    cmt_cls = 0;
    blk_dep = 0;
    in_id = 0;
    in_lit = 0;
    lit_atm = 0;

    for (i = start; i < end; i++) {
        c = &src[i];
        if (cmt_cls != 0) {
            if (cb_push(out, c) != 0) return -1;
            if (cp_is_short(c, &n)) {
                if (n == 255 && i + 1 < end) {
                    i++;
                    if (cb_push(out, &src[i]) != 0) return -1;
                } else if (cmt_cls == 251 && (n == 249 || n == 250)) {
                    blk_dep++;
                } else if (n == cmt_cls) {
                    if (cmt_cls == 251) {
                        blk_dep--;
                        if (blk_dep <= 0) cmt_cls = 0;
                    } else {
                        cmt_cls = 0;
                    }
                }
            }
            continue;
        }
        if (in_id) {
            if (cp_is_short(c, &n) && n == 271) {
                in_id = 0;
                if (cb_push(out, c) != 0) return -1;
            } else if (cp_is_short(c, &n) && (n == 255 || n == 2239)) {
                if (cb_push(out, c) != 0) return -1;
                if (i + 1 < end) {
                    i++;
                    if (cb_push(out, &src[i]) != 0) return -1;
                }
            } else if (cp_isys(c)) {
                bb_init(&sbb);
                if (grp_gstr(g, c, pin, &sbb, &is_bare) == 0) {
                    if (gq_pspl(&sbb, 271, out) != 0) {
                        bb_free(&sbb);
                        return -1;
                    }
                    bb_free(&sbb);
                } else {
                    bb_free(&sbb);
                    if (cb_push(out, c) != 0) return -1;
                }
            } else {
                if (cb_push(out, c) != 0) return -1;
            }
            continue;
        }
        if (in_lit) {
            if (cp_is_short(c, &n) && n == 261) {
                in_lit = 0;
                lit_atm = 0;
                if (cb_push(out, c) != 0) return -1;
            } else if (cp_is_short(c, &n) && (n == 255 || n == 2239)) {
                if (cb_push(out, c) != 0) return -1;
                if (i + 1 < end) {
                    i++;
                    if (cb_push(out, &src[i]) != 0) return -1;
                }
            } else if (!lit_atm && cp_isys(c)) {
                bb_init(&sbb);
                is_bare = 0;
                if (grp_gstr(g, c, pin, &sbb, &is_bare) == 0 && is_bare) {
                    if (gq_pspl(&sbb, 261, out) != 0) {
                        bb_free(&sbb);
                        return -1;
                    }
                    bb_free(&sbb);
                } else {
                    bb_free(&sbb);
                    if (cb_push(out, c) != 0) return -1;
                }
            } else {
                if (cb_push(out, c) != 0) return -1;
            }
            continue;
        }

        if (cp_is_short(c, &n)) {
            if (n == 2239 || n == 255) {
                if (cb_push(out, c) != 0) return -1;
                if (i + 1 < end) {
                    i++;
                    if (cb_push(out, &src[i]) != 0) return -1;
                }
                continue;
            }
            if (n == 246 || n == 247) {
                cmt_cls = 248;
                if (cb_push(out, c) != 0) return -1;
                continue;
            }
            if (n == 249 || n == 250) {
                cmt_cls = 251;
                blk_dep = 1;
                if (cb_push(out, c) != 0) return -1;
                continue;
            }
            if (n == 270) {
                if (cb_push(out, c) != 0) return -1;
                in_id = 1;
                if (i + 1 < end && cp_is_fmt(&src[i + 1], C_NULL)) {
                    i++;
                    if (cb_push(out, &src[i]) != 0) return -1;
                } else if (i + 1 < end && cp_is_short(&src[i + 1], &n2) &&
                           n2 == 262) {
                    td = 0;
                    while (i + 1 < end) {
                        i++;
                        if (cb_push(out, &src[i]) != 0) return -1;
                        if (cp_is_short(&src[i], &n3)) {
                            if (n3 == 262) td++;
                            else if (n3 == 263) {
                                td--;
                                if (td <= 0) break;
                            }
                        }
                    }
                }
                continue;
            }
            if (n == 260) {
                if (cb_push(out, c) != 0) return -1;
                if (i + 2 < end && cp_is_short(&src[i + 1], &n2) && n2 == 262 &&
                    cp_is_short(&src[i + 2], &n3) && n3 == 280) {
                    continue;
                }
                in_lit = 1;
                lit_atm = 0;
                if (i + 1 < end && cp_is_short(&src[i + 1], &n2) && n2 == 640) {
                    lit_atm = 1;
                    i++;
                    if (cb_push(out, &src[i]) != 0) return -1;
                } else if (i + 3 < end && cp_is_short(&src[i + 1], &n2) &&
                           n2 == 262) {
                    if (cp_is_short(&src[i + 2], &n3) && n3 == 640) lit_atm = 1;
                    td = 0;
                    while (i + 1 < end) {
                        i++;
                        if (cb_push(out, &src[i]) != 0) return -1;
                        if (cp_is_short(&src[i], &n3)) {
                            if (n3 == 262) td++;
                            else if (n3 == 263) {
                                td--;
                                if (td <= 0) break;
                            }
                        }
                    }
                }
                continue;
            }
        }

        if (cp_isys(c) && grp_rlat(g, c, pin, &rid) == 0 &&
            grp_fnd4(g, &rid, pin, C_NULL, C_NULL)) {
            if (gq_xwr(g, &rid, pin, out, stack, depth, 0) != 0) return -1;
        } else {
            if (cb_push(out, c) != 0) return -1;
        }
    }
    return 0;
}

/* gq_xwr: load node `val_id` from `g` and expand its Dc-WASM body tokens. */
int gq_xwr(g, val_id, pin, out, stack, depth, top)
graph_t *g;
cp_t *val_id;
cp_t *pin;
cpbuf_t *out;
cp_t *stack;
int depth;
int top;
{
    int s;
    int r;
    cp_t rid;
    char rec[32];
    gnit_t it;
    cpbuf_t body;
    cp_t tok;

    if (depth > 64) return -1;
    if (grp_rlat(g, val_id, pin, &rid) != 0) return -1;
    for (s = 0; s < depth; s++) {
        if (cp_eq(&stack[s], &rid)) return -1;
    }
    if (!grp_fnd4(g, &rid, pin, C_NULL, rec)) return -1;
    cb_init(&body);
    grp_nini(&it, g, rec + 16, rec + 20);
    for (;;) {
        r = grp_nnxt(&it, &tok);
        if (r < 0) {
            cb_free(&body);
            return -1;
        }
        if (r == 0) break;
        if (cb_push(&body, &tok) != 0) {
            cb_free(&body);
            return -1;
        }
    }
    cp_copy(&stack[depth], &rid);
    r = gq_exsr(g, body.cdata, body.clen, pin, out, stack, depth + 1, top);
    cb_free(&body);
    return r;
}

/* grp_xwm: recursively expand top-level Dc-WASM node `val_id` at `pin`. */
int grp_xwm(g, val_id, pin, out)
graph_t *g;
cp_t *val_id;
cp_t *pin;
cpbuf_t *out;
{
    cp_t stack[65];
    cp_t lim;
    cp_t *limp;
    if (pin) {
        cp_copy(&lim, pin);
        limp = &lim;
    } else if (g->gp_hwm) {
        cp_copy(&lim, &g->gp_wm);
        limp = &lim;
    } else {
        limp = C_NULL;
    }
    return gq_xwr(g, val_id, limp, out, stack, 0, 1);
}

/* grp_xws: recursively expand inline Dc-WASM tokens `src[0..src_len-1]` at `pin`. */
int grp_xws(g, src, src_len, pin, out)
graph_t *g;
cp_t *src;
int src_len;
cp_t *pin;
cpbuf_t *out;
{
    cp_t stack[65];
    cp_t lim;
    cp_t *limp;
    if (pin) {
        cp_copy(&lim, pin);
        limp = &lim;
    } else if (g->gp_hwm) {
        cp_copy(&lim, &g->gp_wm);
        limp = &lim;
    } else {
        limp = C_NULL;
    }
    return gq_exsr(g, src, src_len, limp, out, stack, 0, 1);
}
