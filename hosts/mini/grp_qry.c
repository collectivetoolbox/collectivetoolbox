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
 * grp_qry.c -- Pin-aware decomposition resolver (`grp_rsrc`), interned string
 * resolver (`grp_gstr`), Dc-WASM macro/string expander (`grp_xwm` / `grp_xws`),
 * and exact `Dc 1961 "Direct raw query of System block of global graph"`
 * query processor (`grp_qry` / `grp_qbyt`).
 */

extern int gp_rnod();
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

/*
 * gq_f610: find the newest active `[Dc 610, *attr_id, val_id]` statement
 * `<= *lim` and follow any active `Dc 591` supersession on `val_id`.
 * Returns `0` on match (writing `*out_val`), `-1` if no active `Dc 610` exists.
 */
int gq_f610(g, attr_id, lim, out_val)
graph_t *g;
cp_t *attr_id;
cp_t *lim;
cp_t *out_val;
{
    occ_entry_t *grp_ofn();
    char *c_mcpy();
    char *c_mset();
    occ_entry_t *e;
    int k;
    int op;
    char idx4[4];
    char one4[4];
    char bidx[4];
    char boff[4];
    char rec[32];
    char qblm[8];
    char bsum[8];
    cp_t nid;
    cp_t c610;
    cp_t tk[3];

    if (g->gp_obks) {
        e = grp_ofn(g, attr_id);
        if (!e) return -1;
        for (k = e->oc_len - 1; k >= 0; k--) {
            wn_u32i(idx4, e->oc_nidx[k], 4);
            if (gp_rnod(g, idx4, rec) != 0) continue;
            c_mcpy(nid.b, rec, 16);
            if (lim && cp_cmp(&nid, lim) > 0) continue;
            if (!grp_n3tk(g, rec + 16, rec + 20, tk)) continue;
            if (!cp_is_short(&tk[0], &op) || op != 610) continue;
            if (!cp_eq(&tk[1], attr_id)) continue;
            if (!grp_isac(g, &nid, lim, 0)) continue;
            if (cp_isys(&tk[2])) {
                if (grp_rlat(g, &tk[2], lim, out_val) != 0) continue;
            } else {
                cp_copy(out_val, &tk[2]);
            }
            return 0;
        }
        return -1;
    }

    c_mset(qblm, 0, 8);
    cp_short(610, &c610);
    grp_bst(qblm, &c610);
    grp_bst(qblm, attr_id);
    wn_u32i(one4, 1, 4);
    wn_copy(idx4, g->gp_cnt4, 4);
    while (!wn_eqz(idx4, 4)) {
        wn_sub(idx4, idx4, one4, 4);
        if ((idx4[0] & 3) == 3) {
            wn_shru(bidx, idx4, 2, 4);
            wn_shl(boff, bidx, 3, 4);
            if (vm_rd(&g->gp_bblk, boff, bsum, 8) == 0 &&
                !gq_bchk(bsum, qblm)) {
                idx4[0] = (idx4[0] & 0374) & 0377;
                continue;
            }
        }
        if (gp_rnod(g, idx4, rec) != 0) continue;
        if (!gq_bchk(rec + 24, qblm)) continue;
        c_mcpy(nid.b, rec, 16);
        if (lim && cp_cmp(&nid, lim) > 0) continue;
        if (!grp_n3tk(g, rec + 16, rec + 20, tk)) continue;
        if (!cp_is_short(&tk[0], &op) || op != 610) continue;
        if (!cp_eq(&tk[1], attr_id)) continue;
        if (!grp_isac(g, &nid, lim, 0)) continue;
        if (cp_isys(&tk[2])) {
            if (grp_rlat(g, &tk[2], lim, out_val) != 0) continue;
        } else {
            cp_copy(out_val, &tk[2]);
        }
        return 0;
    }
    return -1;
}

/*
 * grp_rsrc: resolve the active decomposition value ID (`Dc 611`, `Dc 571`, or
 * `Dc 614`, skipping `Dc 646 "In context of"`-qualified and `Dc 591`/`Dc 592`
 * inactive statements) for `subj` at `pin` (`C_NULL` = active graph watermark).
 */
int grp_rsrc(g, subj, pin, out_val_id)
graph_t *g;
cp_t *subj;
cp_t *pin;
cp_t *out_val_id;
{
    occ_entry_t *grp_ofn();
    char *c_mcpy();
    char *c_mset();
    int props[3];
    int pi;
    int k;
    int op;
    occ_entry_t *e;
    cp_t lim;
    cp_t *limp;
    cp_t p_cp;
    cp_t c584;
    cp_t nid;
    cp_t tk[3];
    char idx4[4];
    char one4[4];
    char bidx[4];
    char boff[4];
    char rec[32];
    char qblm[8];
    char bsum[8];

    props[0] = 611;
    props[1] = 571;
    props[2] = 614;
    if (pin) {
        cp_copy(&lim, pin);
        limp = &lim;
    } else if (g->gp_hwm) {
        cp_copy(&lim, &g->gp_wm);
        limp = &lim;
    } else {
        limp = C_NULL;
    }
    cp_short(584, &c584);
    wn_u32i(one4, 1, 4);

    for (pi = 0; pi < 3; pi++) {
        cp_short(props[pi], &p_cp);
        if (g->gp_obks) {
            e = grp_ofn(g, subj);
            if (!e) continue;
            for (k = e->oc_len - 1; k >= 0; k--) {
                wn_u32i(idx4, e->oc_nidx[k], 4);
                if (gp_rnod(g, idx4, rec) != 0) continue;
                c_mcpy(nid.b, rec, 16);
                if (limp && cp_cmp(&nid, limp) > 0) continue;
                if (!grp_n3tk(g, rec + 16, rec + 20, tk)) continue;
                if (!cp_is_short(&tk[0], &op) || op != 584) continue;
                if (!cp_eq(&tk[1], subj) || !cp_eq(&tk[2], &p_cp)) continue;
                if (!grp_isac(g, &nid, limp, 0)) continue;
                if (grp_hctx(g, &nid, limp)) continue;
                if (gq_f610(g, &nid, limp, out_val_id) == 0) return 0;
            }
            continue;
        }

        c_mset(qblm, 0, 8);
        grp_bst(qblm, &c584);
        grp_bst(qblm, subj);
        grp_bst(qblm, &p_cp);
        wn_copy(idx4, g->gp_cnt4, 4);
        while (!wn_eqz(idx4, 4)) {
            wn_sub(idx4, idx4, one4, 4);
            if ((idx4[0] & 3) == 3) {
                wn_shru(bidx, idx4, 2, 4);
                wn_shl(boff, bidx, 3, 4);
                if (vm_rd(&g->gp_bblk, boff, bsum, 8) == 0 &&
                    !gq_bchk(bsum, qblm)) {
                    idx4[0] = (idx4[0] & 0374) & 0377;
                    continue;
                }
            }
            if (gp_rnod(g, idx4, rec) != 0) continue;
            if (!gq_bchk(rec + 24, qblm)) continue;
            c_mcpy(nid.b, rec, 16);
            if (limp && cp_cmp(&nid, limp) > 0) continue;
            if (!grp_n3tk(g, rec + 16, rec + 20, tk)) continue;
            if (!cp_is_short(&tk[0], &op) || op != 584) continue;
            if (!cp_eq(&tk[1], subj) || !cp_eq(&tk[2], &p_cp)) continue;
            if (!grp_isac(g, &nid, limp, 0)) continue;
            if (grp_hctx(g, &nid, limp)) continue;
            if (gq_f610(g, &nid, limp, out_val_id) == 0) return 0;
        }
    }
    return -1;
}

/* gq_isuc: return `1` if `c` is a Unicode scalar (`< 0x110000`), else `0`. */
int gq_isuc(c)
cp_t *c;
{
    int i;
    for (i = 3; i < 16; i++) {
        if (c->b[i] != 0) return 0;
    }
    if ((c->b[2] & 0377) > 020) return 0;
    return 1;
}

/*
 * grp_gstr: resolve System-block node `id` at `pin` as either a `[string]`
 * literal (`Dc 260 [264 | 262 264 263]? ... Dc 261`) or a bare Unicode run,
 * appending its unescaped `DcTF` payload bytes to `out_bb`.
 * Sets `*out_is_bare` (if non-NULL) to `1` for bare payload nodes, `0` for `260..261`.
 * Returns `0` on success, `-1` if `id` is not a string/character value node.
 */
int grp_gstr(g, id, pin, out_bb, out_is_bare)
graph_t *g;
cp_t *id;
cp_t *pin;
bytebuf_t *out_bb;
int *out_is_bare;
{
    cp_t rid;
    cp_t t0;
    cp_t t1;
    cp_t t2;
    cp_t t3;
    cp_t ch;
    char rec[32];
    gnit_t it;
    bytebuf_t tmp;
    int sn;
    int r;
    int has_p1;
    cp_t p1;

    if (!cp_isys(id)) return -1;
    if (grp_rlat(g, id, pin, &rid) != 0) return -1;
    if (!grp_fnd4(g, &rid, pin, C_NULL, rec)) return -1;
    grp_nini(&it, g, rec + 16, rec + 20);
    if (grp_nnxt(&it, &t0) != 1) return -1;

    bb_init(&tmp);
    if (cp_is_short(&t0, &sn) && sn == 260) {
        has_p1 = 0;
        r = grp_nnxt(&it, &t1);
        if (r != 1) {
            bb_free(&tmp);
            return -1;
        }
        if (cp_is_short(&t1, &sn) && sn == 264) {
            /* `[260 264 ... 261]` */
        } else if (cp_is_short(&t1, &sn) && sn == 262) {
            if (grp_nnxt(&it, &t2) != 1 || !cp_is_short(&t2, &sn) || sn != 264 ||
                grp_nnxt(&it, &t3) != 1 || !cp_is_short(&t3, &sn) || sn != 263) {
                bb_free(&tmp);
                return -1;
            }
        } else {
            has_p1 = 1;
            cp_copy(&p1, &t1);
        }
        for (;;) {
            if (has_p1) {
                cp_copy(&ch, &p1);
                has_p1 = 0;
                r = 1;
            } else {
                r = grp_nnxt(&it, &ch);
            }
            if (r != 1) {
                bb_free(&tmp);
                return -1;
            }
            if (cp_is_short(&ch, &sn) && sn == 261) {
                if (grp_nnxt(&it, &t2) != 0) {
                    bb_free(&tmp);
                    return -1;
                }
                if (out_is_bare) *out_is_bare = 0;
                r = bb_app(out_bb, tmp.data, tmp.len);
                bb_free(&tmp);
                return r;
            }
            if (cp_is_short(&ch, &sn) && sn == 255) {
                if (grp_nnxt(&it, &ch) != 1) {
                    bb_free(&tmp);
                    return -1;
                }
            }
            if (dt_enc1(&ch, &tmp) != 0) {
                bb_free(&tmp);
                return -1;
            }
        }
    }

    /* Bare character payload node (legacy interned Unicode chunk). */
    if (!gq_isuc(&t0) || dt_enc1(&t0, &tmp) != 0) {
        bb_free(&tmp);
        return -1;
    }
    for (;;) {
        r = grp_nnxt(&it, &ch);
        if (r < 0) {
            bb_free(&tmp);
            return -1;
        }
        if (r == 0) break;
        if (!gq_isuc(&ch) || dt_enc1(&ch, &tmp) != 0) {
            bb_free(&tmp);
            return -1;
        }
    }
    if (out_is_bare) *out_is_bare = 1;
    r = bb_app(out_bb, tmp.data, tmp.len);
    bb_free(&tmp);
    return r;
}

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
                /* `260 262 280 ...` is a `wasm_routine` literal, not data! */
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

/* gq_ratm: parse raw `[atom_dc]` (`Dc 255 <x>` allowed; `Dc 643` rejected). */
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
    if (cp_is_short(&cps[p], &n) && n == 643) return -1;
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

/*
 * grp_qbyt: evaluate a raw `Dc 1961` (with optional `Dc 1938` pin prefix)
 * capability request encoded as `DcTF` bytes `req_b[0..rlen-1]`, writing the
 * `DcTF` response (or structured `Dc 552..553` error record) into `resp_bb`.
 * Returns `0` on valid protocol response (including guest syntax errors), or
 * `-1` strictly on host out-of-memory failure.
 */
int grp_qbyt(g, req_b, rlen, resp_bb)
graph_t *g;
char *req_b;
int rlen;
bytebuf_t *resp_bb;
{
    occ_entry_t *grp_ofn();
    char *c_mcpy();
    char *c_mset();
    cpbuf_t req;
    cpbuf_t rchs;
    int p;
    int n;
    int n2;
    int has_pin;
    int is_leg;
    int bstart;
    int bend;
    int tlen;
    int first;
    int has_aft;
    int limit;
    int found;
    int r;
    int miss;
    char idx4[4];
    char lo4[4];
    char hi4[4];
    char mid4[4];
    char d4[4];
    char h4[4];
    char one4[4];
    char f4[4];
    char bidx[4];
    char boff[4];
    char rec[32];
    char qblm[8];
    char bsum[8];
    cp_t pin;
    cp_t *pinp;
    cp_t nid;
    cp_t aft_id;
    cp_t atm;
    occ_entry_t *best;
    occ_entry_t *e;
    int k;
    int lo;
    int hi;
    int mid;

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
        is_leg = (cp_is_short(&req.cdata[p], &n2) && n2 == 641) ? 1 : 0;
        if (dc_rpin(req.cdata, req.clen, &p, &pin, 1) != 0) {
            cb_free(&req);
            return dc_werr("Invalid pin_description in Dc 1938 request", resp_bb);
        }
        if (g->gp_hwm && cp_cmp(&pin, &g->gp_wm) > 0) {
            cb_free(&req);
            return dc_werr("Dc 1938 pin exceeds active System graph snapshot",
                           resp_bb);
        }
        if (is_leg && !gq_p196(g, &pin)) {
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

    /* 1. Raw watermark query: `Dc 641 Dc 600` (exact 2 tokens). */
    if (req.clen - p == 2 &&
        cp_is_short(&req.cdata[p], &n) && n == 641 &&
        cp_is_short(&req.cdata[p + 1], &n2) && n2 == 600) {
        cb_free(&req);
        if (!g->gp_hwm) return gq_psht(resp_bb, 316);
        if (gq_psht(resp_bb, 641) != 0) return -1;
        return dt_enc1(has_pin ? &pin : &g->gp_wm, resp_bb);
    }

    /* 2. Raw node verbatim read / reverse exact lookup: `Dc 617 ... Dc 618`. */
    if (req.clen - p >= 3 &&
        cp_is_short(&req.cdata[p], &n) && n == 617 &&
        cp_is_short(&req.cdata[req.clen - 1], &n2) && n2 == 618) {
        p++;
        bend = req.clen - 1;
        if (cp_is_short(&req.cdata[p], &n) && n == 600) {
            bstart = p + 1;
            tlen = bend - bstart;
            if (tlen <= 0) {
                cb_free(&req);
                return dc_werr(
                    "Raw reverse node lookup requires >= 1 token inside 617 600 ... 618",
                    resp_bb);
            }
            if (gq_psht(resp_bb, 310) != 0) {
                cb_free(&req);
                return -1;
            }
            c_mset(qblm, 0, 8);
            best = C_NULL;
            miss = 0;
            for (r = 0; r < tlen; r++) {
                grp_bst(qblm, &req.cdata[bstart + r]);
                if (g->gp_obks) {
                    e = grp_ofn(g, &req.cdata[bstart + r]);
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
                    if (has_pin && cp_cmp(&nid, &pin) > 0) break;
                    if (!gq_bchk(rec + 24, qblm)) continue;
                    if (gq_beq(g, rec + 16, rec + 20,
                               req.cdata + bstart, tlen)) {
                        if (!first && gq_psht(resp_bb, 312) != 0) {
                            cb_free(&req);
                            return -1;
                        }
                        if (dt_enc1(&nid, resp_bb) != 0) {
                            cb_free(&req);
                            return -1;
                        }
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
                    if (has_pin && cp_cmp(&nid, &pin) > 0) break;
                    if (gq_bchk(rec + 24, qblm) &&
                        gq_beq(g, rec + 16, rec + 20,
                               req.cdata + bstart, tlen)) {
                        if (!first && gq_psht(resp_bb, 312) != 0) {
                            cb_free(&req);
                            return -1;
                        }
                        if (dt_enc1(&nid, resp_bb) != 0) {
                            cb_free(&req);
                            return -1;
                        }
                        first = 0;
                    }
                    wn_add(idx4, idx4, one4, 4);
                }
            }
            cb_free(&req);
            return gq_psht(resp_bb, 311);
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

    /* 3. Cursor-paginated raw token-occurrence posting query:
     *    `(<atom:after> | 316) [number:limit] 310 640 [<atom> (312 <atom>)*]? 311`. */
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

    if (gq_psht(resp_bb, 310) != 0) {
        cb_free(&rchs);
        return -1;
    }

    c_mset(qblm, 0, 8);
    best = C_NULL;
    miss = 0;
    for (r = 0; r < rchs.clen; r++) {
        grp_bst(qblm, &rchs.cdata[r]);
        if (g->gp_obks) {
            e = grp_ofn(g, &rchs.cdata[r]);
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
        if (has_aft) {
            lo = 0;
            hi = best->oc_len;
            while (lo < hi) {
                mid = lo + (hi - lo) / 2;
                wn_u32i(idx4, best->oc_nidx[mid], 4);
                if (gp_rnod(g, idx4, rec) != 0) break;
                c_mcpy(nid.b, rec, 16);
                if (cp_cmp(&nid, &aft_id) <= 0) lo = mid + 1;
                else hi = mid;
            }
            k = lo;
        }
        for (; k < best->oc_len && found < limit; k++) {
            wn_u32i(idx4, best->oc_nidx[k], 4);
            if (gp_rnod(g, idx4, rec) != 0) break;
            c_mcpy(nid.b, rec, 16);
            if (has_pin && cp_cmp(&nid, &pin) > 0) break;
            if (!gq_bchk(rec + 24, qblm)) continue;
            if (!gq_ball(g, rec + 16, rec + 20, rchs.cdata, rchs.clen)) continue;
            if (!first && gq_psht(resp_bb, 312) != 0) {
                cb_free(&rchs);
                return -1;
            }
            if (gq_psht(resp_bb, 617) != 0 ||
                dt_enc1(&nid, resp_bb) != 0 ||
                gq_nwst(g, rec + 16, rec + 20, resp_bb) != 0 ||
                gq_psht(resp_bb, 618) != 0) {
                cb_free(&rchs);
                return -1;
            }
            first = 0;
            found++;
        }
    } else if (!miss && limit > 0) {
        wn_u32i(one4, 1, 4);
        wn_u32i(f4, 4, 4);
        wn_zero(idx4, 4);
        if (has_aft) {
            wn_zero(lo4, 4);
            wn_copy(hi4, g->gp_cnt4, 4);
            while (wn_cmpu(lo4, hi4, 4) < 0) {
                wn_sub(d4, hi4, lo4, 4);
                wn_shru(h4, d4, 1, 4);
                wn_add(mid4, lo4, h4, 4);
                if (gp_rnod(g, mid4, rec) != 0) break;
                c_mcpy(nid.b, rec, 16);
                if (cp_cmp(&nid, &aft_id) <= 0) wn_add(lo4, mid4, one4, 4);
                else wn_copy(hi4, mid4, 4);
            }
            wn_copy(idx4, lo4, 4);
        }
        while (wn_cmpu(idx4, g->gp_cnt4, 4) < 0 && found < limit) {
            if ((idx4[0] & 3) == 0 && rchs.clen > 0) {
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
            if (has_pin && cp_cmp(&nid, &pin) > 0) break;
            if ((rchs.clen == 0 || gq_bchk(rec + 24, qblm)) &&
                gq_ball(g, rec + 16, rec + 20, rchs.cdata, rchs.clen)) {
                if (!first && gq_psht(resp_bb, 312) != 0) {
                    cb_free(&rchs);
                    return -1;
                }
                if (gq_psht(resp_bb, 617) != 0 ||
                    dt_enc1(&nid, resp_bb) != 0 ||
                    gq_nwst(g, rec + 16, rec + 20, resp_bb) != 0 ||
                    gq_psht(resp_bb, 618) != 0) {
                    cb_free(&rchs);
                    return -1;
                }
                first = 0;
                found++;
            }
            wn_add(idx4, idx4, one4, 4);
        }
    }

    cb_free(&rchs);
    return gq_psht(resp_bb, 311);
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
