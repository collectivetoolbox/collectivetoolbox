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
 * grp_rsr.c -- Pin-aware decomposition resolver (`grp_rsrc` over `Dc 611`,
 * `Dc 571`, `Dc 614`) and interned string / bare-Unicode resolver (`grp_gstr`).
 */

extern int gp_rnod();
extern int gq_bchk();
extern int wn_copy();
extern int wn_u32i();
extern int wn_eqz();
extern int wn_sub();
extern int wn_shl();
extern int wn_shru();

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
