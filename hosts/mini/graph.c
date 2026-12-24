#include "compat.h"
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
 * Collective Toolbox (.ctbnbdl v3/v4) graph reader and raw query engine.
 * Pure pre-ANSI K&R C (compiles on modern GCC and UNIX V4/V5 /bin/cc).
 */

/* 29-byte CTBNBDL v4 (DcMixed3) and legacy v3 (DcMixed2) header magics.
 * Initialized at runtime because UNIX V5 /bin/cc rejects `= { ... }`. */
char ctb_mg4[29];
char ctb_mg3[29];
int ctb_mgok;

int grp_mgi()
{
    if (ctb_mgok) return 0;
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
    ctb_mgok = 1;
    return 0;
}

int grp_hash(c)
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

int grp_ohsh(c)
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

int grp_ofre(g)
graph_t *g;
{
    int i;
    occ_entry_t *e;
    occ_entry_t *nxt;
    if (!g->obucks) return 0;
    for (i = 0; i < g->onbucks; i++) {
        e = g->obucks[i];
        while (e) {
            nxt = e->onext;
            if (e->nidxs) c_free(e->nidxs);
            c_free(e);
            e = nxt;
        }
    }
    c_free(g->obucks);
    g->obucks = C_NULL;
    g->onbucks = 0;
    return 0;
}

occ_entry_t *grp_ofnd(g, c)
graph_t *g;
cp_t *c;
{
    int h;
    int idx;
    occ_entry_t *e;
    if (!g->obucks || g->onbucks == 0) return C_NULL;
    h = grp_hash(c);
    idx = h % g->onbucks;
    for (e = g->obucks[idx]; e; e = e->onext) {
        if (e->hlo == h && cp_eq(&e->ch, c)) return e;
    }
    return C_NULL;
}

int grp_oadd(g, c, node_idx)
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
    h = grp_hash(c);
    h2 = grp_ohsh(c);
    idx = h % g->onbucks;
    for (e = g->obucks[idx]; e; e = e->onext) {
        if (e->hlo == h && e->hhi == h2 && cp_eq(&e->ch, c)) {
            if (e->olen > 0 && e->nidxs[e->olen - 1] == node_idx) return 0;
            break;
        }
    }
    if (!e) {
        e = c_calloc(1, sizeof *e);
        if (!e) return 0;
        cp_copy(&e->ch, c);
        e->hlo = h;
        e->hhi = h2;
        e->onext = g->obucks[idx];
        g->obucks[idx] = e;
    }
    if (e->olen >= e->ocap) {
        ncap = e->ocap ? e->ocap * 2 : 4;
        nn = c_reallc(e->nidxs, e->ocap * sizeof node_idx, ncap * sizeof node_idx);
        if (!nn) return 0;
        e->nidxs = nn;
        e->ocap = ncap;
    }
    e->nidxs[e->olen++] = node_idx;
    return 0;
}

int grp_obld(g)
graph_t *g;
{
    char *c_calloc();
    int i;
    int j;
    graph_node_t *nd;
    grp_ofre(g);
    /* Keep bucket count within 15-bit signed int for 16-bit PDP-11 targets. */
    g->onbucks = 16381;
    g->obucks = c_calloc(g->onbucks, sizeof *g->obucks);
    if (!g->obucks) {
        g->onbucks = 0;
        return 0;
    }
    for (i = 0; i < g->count; i++) {
        nd = &g->nodes[i];
        for (j = 0; j < nd->blen; j++) {
            grp_oadd(g, &nd->body[j], i);
        }
    }
    return 0;
}

int grp_gwm(g, out)
graph_t *g;
cp_t *out;
{
    cp_copy(out, &g->wm);
    return 0;
}

int grp_init(g)
graph_t *g;
{
    g->nodes = C_NULL;
    g->count = 0;
    g->cap = 0;
    cp_zero(&g->wm);
    g->has_wm = 0;
    g->sorted = 0;
    g->obucks = C_NULL;
    g->onbucks = 0;
    return 0;
}

int grp_free(g)
graph_t *g;
{
    int i;
    grp_ofre(g);
    for (i = 0; i < g->count; i++) {
        if (g->nodes[i].body) c_free(g->nodes[i].body);
    }
    if (g->nodes) c_free(g->nodes);
    grp_init(g);
    return 0;
}

int grp_bset(bloom, c)
char bloom[8];
cp_t *c;
{
    int h1;
    int h2;
    h1 = grp_hash(c) & 63;
    h2 = grp_ohsh(c) & 63;
    bloom[h1 >> 3] = bloom[h1 >> 3] | (1 << (h1 & 7));
    bloom[h2 >> 3] = bloom[h2 >> 3] | (1 << (h2 & 7));
    return 0;
}

int grp_addn(g, id, body, blen)
graph_t *g;
cp_t *id;
cp_t *body;
int blen;
{
    char *c_reallc();
    char *c_alloc();
    char *c_mcpy();
    char *c_mset();
    cp_t *copy;
    graph_node_t *nn;
    int ncap;
    int i;
    if (g->count >= g->cap) {
        ncap = g->cap ? g->cap * 2 : 64;
        nn = c_reallc(g->nodes, g->cap * sizeof *g->nodes,
                      ncap * sizeof *g->nodes);
        if (!nn) return -1;
        g->nodes = nn;
        g->cap = ncap;
    }
    copy = C_NULL;
    if (blen > 0) {
        copy = c_alloc(blen * sizeof *copy);
        if (!copy) return -1;
        c_mcpy(copy, body, blen * sizeof *copy);
    }
    cp_copy(&g->nodes[g->count].id, id);
    g->nodes[g->count].body = copy;
    g->nodes[g->count].blen = blen;
    c_mset(g->nodes[g->count].bloom, 0, 8);
    for (i = 0; i < blen; i++) {
        grp_bset(g->nodes[g->count].bloom, &copy[i]);
    }
    g->nodes[g->count].inact = 0;
    g->count++;
    g->sorted = 0;
    return 0;
}

int grp_rbe1(p, ov)
char *p;
int *ov;
{
    int i;
    int v;
    *ov = 0;
    for (i = 0; i < 14; i++) {
        if (p[i] != 0) *ov = 1;
    }
    v = ((p[14] & 0377) << 8) | (p[15] & 0377);
    if (v < 0) *ov = 1;
    return v;
}

int grp_b64d(payload, plen, out)
char *payload;
int plen;
cpbuf_t *out;
{
    int i;
    int b0;
    int b1;
    int b2;
    cp_t tmp;
    for (i = 0; i < plen; i = i + 3) {
        b0 = payload[i] & 0377;
        b1 = (i + 1 < plen) ? (payload[i + 1] & 0377) : 0;
        b2 = (i + 2 < plen) ? (payload[i + 2] & 0377) : 0;
        cp_short(127 + ((b0 >> 2) & 63), &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        cp_short(127 + (((b0 & 3) << 4) | ((b1 >> 4) & 15)), &tmp);
        if (cb_push(out, &tmp) != 0) return -1;
        if (i + 1 < plen) {
            cp_short(127 + (((b1 & 15) << 2) | ((b2 >> 6) & 3)), &tmp);
        } else {
            cp_short(195, &tmp);
        }
        if (cb_push(out, &tmp) != 0) return -1;
        if (i + 2 < plen) {
            cp_short(127 + (b2 & 63), &tmp);
        } else {
            cp_short(195, &tmp);
        }
        if (cb_push(out, &tmp) != 0) return -1;
    }
    return 0;
}

int grp_ftyp(b, is_v4)
int b;
int is_v4;
{
    if (is_v4) return (b & 0300) == 0200;
    return (b & 0377) <= 4;
}

int grp_rbin(buf, len, pos, is_v4, keep_body, out)
char *buf;
int len;
int *pos;
int is_v4;
int keep_body;
cpbuf_t *out;
{
    int p;
    int btype;
    int plen;
    int mlen;
    int mend;
    int ov;
    cpbuf_t meta;
    cp_t c;
    cp_t tag;

    p = *pos;
    if (p + 17 > len) return -1;
    btype = buf[p++] & 0377;
    if (is_v4) btype = btype & 0177;
    plen = grp_rbe1(buf + p, &ov);
    p = p + 16;
    if (ov) return -1;

    cb_init(&meta);
    if (btype == 0 || btype == 1) {
        /* no metadata */
    } else if (btype == 2) {
        if (p + 16 > len) return -1;
        mlen = grp_rbe1(buf + p, &ov);
        p = p + 16;
        if (ov || p + mlen > len) return -1;
        mend = p + mlen;
        while (p < mend) {
            if (dt_dec1(buf, len, &p, &c) != 0) {
                cb_free(&meta);
                return -1;
            }
            if (keep_body) {
                if (cb_push(&meta, &c) != 0) {
                    cb_free(&meta);
                    return -1;
                }
            }
        }
    } else if (btype == 3 || btype == 4) {
        if (p + 32 > len) return -1;
        p = p + 32;
    } else {
        return -1;
    }

    if (p + plen > len) {
        cb_free(&meta);
        return -1;
    }
    if (keep_body) {
        cp_short(203, &tag);
        if (cb_push(out, &tag) != 0 ||
            cb_app(out, meta.cdata, meta.clen) != 0 ||
            dc_wint(plen, out) != 0 ||
            grp_b64d(buf + p, plen, out) != 0) {
            cb_free(&meta);
            return -1;
        }
        cp_short(204, &tag);
        if (cb_push(out, &tag) != 0) {
            cb_free(&meta);
            return -1;
        }
    }
    cb_free(&meta);
    p = p + plen;
    *pos = p;
    return 0;
}

int grp_skdg(buf, len, pos, is_v4)
char *buf;
int len;
int *pos;
int is_v4;
{
    cp_t c;
    int n;
    if (dt_dec1(buf, len, pos, &c) != 0) return -1;
    if (!cp_is_short(&c, &n) || n != 545) return -1;
    if (dt_dec1(buf, len, pos, &c) != 0) return -1;
    if (!cp_is_short(&c, &n) || n != 203) return -1;
    return grp_rbin(buf, len, pos, is_v4, 0, C_NULL);
}

int grp_psec(g, buf, len, pos, is_v4, scratch)
graph_t *g;
char *buf;
int len;
int *pos;
int is_v4;
cpbuf_t *scratch;
{
    cp_t c;
    cp_t nid;
    cp_t ch;
    cp_t nxt;
    cp_t t;
    int n;
    int sn;
    int tn;
    int p2;

    if (dt_dec1(buf, len, pos, &c) != 0) return -1;
    if (!cp_is_short(&c, &n) || n != 543) return -1;

    p2 = *pos;
    if (dt_dec1(buf, len, &p2, &c) != 0) return -1;
    if (cp_is_short(&c, &n) && n == 1964) {
        *pos = p2;
        if (dt_dec1(buf, len, pos, &c) != 0) return -1;
        if (!cp_is_short(&c, &n) || n != 203) return -1;
        if (grp_rbin(buf, len, pos, is_v4, 0, C_NULL) != 0) return -1;
        p2 = *pos;
        if (dt_dec1(buf, len, &p2, &c) != 0) return -1;
    }

    if (cp_is_short(&c, &n) && n == 617) {
        *pos = p2;
        if (dt_dec1(buf, len, pos, &nid) != 0) return -1;
        cb_clear(scratch);
        for (;;) {
            if (dt_dec1(buf, len, pos, &ch) != 0) return -1;
            if (cp_is_short(&ch, &sn) && sn == 255) {
                if (dt_dec1(buf, len, pos, &nxt) != 0) return -1;
                if (cb_push(scratch, &nxt) != 0) return -1;
            } else if (cp_is_short(&ch, &sn) && sn == 203 &&
                       *pos < len && grp_ftyp(buf[*pos], is_v4)) {
                if (grp_rbin(buf, len, pos, is_v4, 1, scratch) != 0) return -1;
            } else if (cp_is_short(&ch, &sn) && sn == 618) {
                break;
            } else {
                if (cb_push(scratch, &ch) != 0) return -1;
            }
        }
        if (grp_addn(g, &nid, scratch->cdata, scratch->clen) != 0) return -1;

        /* optional timestamp: 1941 390 f487 number 391 */
        p2 = *pos;
        if (dt_dec1(buf, len, &p2, &c) != 0) return -1;
        if (cp_is_short(&c, &n) && n == 1941) {
            *pos = p2;
            for (;;) {
                if (dt_dec1(buf, len, pos, &t) != 0) return -1;
                if (cp_is_short(&t, &tn) && tn == 391) break;
            }
        }
        if (dt_dec1(buf, len, pos, &c) != 0) return -1;
        if (!cp_is_short(&c, &n) || n != 544) return -1;
        return grp_skdg(buf, len, pos, is_v4);
    }

    /* Nested sections */
    for (;;) {
        p2 = *pos;
        if (dt_dec1(buf, len, &p2, &c) != 0) return -1;
        if (cp_fits_int(&c) && cp_to_int(&c) == 10) {
            *pos = p2;
            continue;
        }
        if (cp_is_short(&c, &n) && n == 544) {
            *pos = p2;
            return grp_skdg(buf, len, pos, is_v4);
        }
        if (grp_psec(g, buf, len, pos, is_v4, scratch) != 0) return -1;
    }
}

int grp_load(g, path, verbose)
graph_t *g;
char *path;
int verbose;
{
    C_FILE *c_open();
    char *c_alloc();
    C_FILE *fp;
    int fsz;
    char *buf;
    int len;
    int pos;
    int i;
    int found_magic;
    int is_v4;
    int p2;
    int n;
    cp_t c;
    cp_t wm;
    cpbuf_t scratch;

    fp = c_open(path, "rb");
    if (!fp) {
        c_eputs("error: cannot open bundle\n");
        return -1;
    }
    c_seek(fp, 0, C_SEND);
    fsz = c_tell(fp);
    c_seek(fp, 0, C_SSET);
    if (fsz < 0) {
        c_close(fp);
        return -1;
    }
    len = fsz;
    buf = c_alloc(len ? len : 1);
    if (!buf) {
        c_close(fp);
        return -1;
    }
    if (len > 0 && c_read(fp, buf, len) != len) {
        c_free(buf);
        c_close(fp);
        return -1;
    }
    c_close(fp);

    /* Find and skip 29-byte magic header (v4 or legacy v3) */
    grp_mgi();
    pos = 0;
    found_magic = 0;
    is_v4 = 0;
    if (len >= 29) {
        for (i = 0; i + 29 <= len; i++) {
            if (c_mcmp(buf + i, ctb_mg4, 29) == 0) {
                pos = i + 29;
                found_magic = 1;
                is_v4 = 1;
                break;
            }
            if (c_mcmp(buf + i, ctb_mg3, 29) == 0) {
                pos = i + 29;
                found_magic = 1;
                is_v4 = 0;
                break;
            }
        }
    }
    if (!found_magic) {
        c_eputs("error: CTBNBDL magic not found\n");
        c_free(buf);
        return -1;
    }

    /* Skip leading text before 641 (f4 90 8a 81) or 543 (f4 90 88 9f) */
    while (pos + 4 <= len) {
        if ((buf[pos] & 0377) == 0364 && (buf[pos + 1] & 0377) == 0220 &&
            (((buf[pos + 2] & 0377) == 0212 && (buf[pos + 3] & 0377) == 0201) ||
             ((buf[pos + 2] & 0377) == 0210 && (buf[pos + 3] & 0377) == 0237))) {
            break;
        }
        pos++;
    }

    if (pos < len) {
        p2 = pos;
        if (dt_dec1(buf, len, &p2, &c) == 0 && cp_is_short(&c, &n) && n == 641) {
            pos = p2;
            if (dt_dec1(buf, len, &pos, &wm) != 0) {
                c_free(buf);
                return -1;
            }
            if (!g->has_wm || cp_cmp(&wm, &g->wm) > 0) {
                cp_copy(&g->wm, &wm);
                g->has_wm = 1;
            }
        }
    }

    cb_init(&scratch);
    while (pos < len) {
        p2 = pos;
        if (dt_dec1(buf, len, &p2, &c) != 0) {
            c_eputs("error: decode failed in bundle\n");
            cb_free(&scratch);
            c_free(buf);
            return -1;
        }
        if (cp_fits_int(&c) && cp_to_int(&c) == 10) {
            pos = p2;
            continue;
        }
        if (cp_is_short(&c, &n) && n == 543) {
            if (grp_psec(g, buf, len, &pos, is_v4, &scratch) != 0) {
                c_eputs("error: section parse failed in bundle\n");
                cb_free(&scratch);
                c_free(buf);
                return -1;
            }
        } else {
            break;
        }
    }
    cb_free(&scratch);
    c_free(buf);

    if (verbose) {
        c_eputs("[graph] loaded bundle\n");
    }
    return 0;
}

int grp_cpnd(dst, src)
graph_node_t *dst;
graph_node_t *src;
{
    char *c_mcpy();
    cp_copy(&dst->id, &src->id);
    dst->body = src->body;
    dst->blen = src->blen;
    c_mcpy(dst->bloom, src->bloom, 8);
    dst->inact = src->inact;
    return 0;
}

int grp_fidx(g, id)
graph_t *g;
cp_t *id;
{
    int lo;
    int hi;
    int mid;
    int c;
    lo = 0;
    hi = g->count;
    while (lo < hi) {
        mid = lo + (hi - lo) / 2;
        c = cp_cmp(&g->nodes[mid].id, id);
        if (c == 0) return mid;
        if (c < 0) lo = mid + 1;
        else hi = mid;
    }
    return -1;
}

int grp_done(g)
graph_t *g;
{
    int i;
    int j;
    int gap;
    int out;
    int op;
    int old_idx;
    graph_node_t tmp;
    graph_node_t *nd;

    /* In-place shell sort (no qsort/function-pointer dependency for V4/V5). */
    for (gap = g->count / 2; gap > 0; gap = gap / 2) {
        for (i = gap; i < g->count; i++) {
            grp_cpnd(&tmp, &g->nodes[i]);
            j = i;
            while (j >= gap && cp_cmp(&g->nodes[j - gap].id, &tmp.id) > 0) {
                grp_cpnd(&g->nodes[j], &g->nodes[j - gap]);
                j = j - gap;
            }
            grp_cpnd(&g->nodes[j], &tmp);
        }
    }

    /* Deduplicate if same ID appeared twice: keep last */
    if (g->count > 1) {
        out = 0;
        for (i = 0; i < g->count; i++) {
            if (i + 1 < g->count && cp_eq(&g->nodes[i].id, &g->nodes[i + 1].id)) {
                if (g->nodes[i].body) c_free(g->nodes[i].body);
                continue;
            }
            if (out != i) grp_cpnd(&g->nodes[out], &g->nodes[i]);
            out++;
        }
        g->count = out;
    }
    g->sorted = 1;
    if (!g->has_wm && g->count > 0) {
        cp_copy(&g->wm, &g->nodes[g->count - 1].id);
        g->has_wm = 1;
    }
    /* Mark inactive nodes (591 replacement old, 592 subject old) scanning newest first */
    for (i = g->count; i > 0; i--) {
        nd = &g->nodes[i - 1];
        nd->inact = 0;
        if (nd->blen == 3 && cp_is_short(&nd->body[0], &op) &&
            (op == 591 || op == 592)) {
            old_idx = grp_fidx(g, &nd->body[2]);
            if (old_idx >= 0) {
                g->nodes[old_idx].inact = 1;
            }
        }
    }
    /* Build inverted occurrence index for fast 1961 queries */
    grp_obld(g);
    return 0;
}

graph_node_t *grp_find(g, id, pin)
graph_t *g;
cp_t *id;
cp_t *pin;
{
    int idx;
    if (pin && cp_cmp(id, pin) > 0) return C_NULL;
    idx = grp_fidx(g, id);
    if (idx < 0) return C_NULL;
    return &g->nodes[idx];
}

int grp_rsrc(g, subj, pin, out_val_id)
graph_t *g;
cp_t *subj;
cp_t *pin;
cp_t *out_val_id;
{
    int props[3];
    int pi;
    int i;
    int found_attr;
    int op;
    cp_t lim;
    cp_t attr_id;
    cp_t p_cp;
    graph_node_t *nd;

    props[0] = 611;
    props[1] = 571;
    props[2] = 614;
    if (pin) cp_copy(&lim, pin);
    else cp_copy(&lim, &g->wm);

    for (pi = 0; pi < 3; pi++) {
        found_attr = 0;
        cp_zero(&attr_id);
        cp_short(props[pi], &p_cp);

        for (i = g->count; i > 0; i--) {
            nd = &g->nodes[i - 1];
            if (cp_cmp(&nd->id, &lim) > 0) continue;
            if (nd->inact) continue;
            if (nd->blen == 3) {
                if (cp_is_short(&nd->body[0], &op) && op == 584 &&
                    cp_eq(&nd->body[1], subj) && cp_eq(&nd->body[2], &p_cp)) {
                    cp_copy(&attr_id, &nd->id);
                    found_attr = 1;
                    break;
                }
            }
        }
        if (found_attr) {
            for (i = g->count; i > 0; i--) {
                nd = &g->nodes[i - 1];
                if (cp_cmp(&nd->id, &lim) > 0) continue;
                if (nd->inact) continue;
                if (nd->blen == 3) {
                    if (cp_is_short(&nd->body[0], &op) && op == 610 &&
                        cp_eq(&nd->body[1], &attr_id)) {
                        cp_copy(out_val_id, &nd->body[2]);
                        return 0;
                    }
                }
            }
        }
    }
    return -1;
}

int grp_exsr(g, src, src_len, pin, out, stack, depth, top)
graph_t *g;
cp_t *src;
int src_len;
cp_t *pin;
cpbuf_t *out;
cp_t *stack;
int depth;
int top;
{
    int grp_xwr();
    int start;
    int end;
    int i;
    int a;
    int b;
    int n;
    cp_t *c;
    graph_node_t *nd;

    start = 0;
    end = src_len;
    if (!top && end >= 2) {
        if (cp_is_short(&src[0], &a) && a == 1927 &&
            cp_is_short(&src[end - 1], &b) && b == 1928) {
            start = 1;
            end = end - 1;
        }
    }

    for (i = start; i < end; i++) {
        c = &src[i];
        if (cp_is_short(c, &n) && n == 2239) {
            if (cb_push(out, c) != 0) return -1;
            if (i + 1 < end) {
                i++;
                if (cb_push(out, &src[i]) != 0) return -1;
            }
        } else if (cp_isys(c) && (nd = grp_find(g, c, pin)) != C_NULL) {
            if (grp_xwr(g, c, pin, out, stack, depth, 0) != 0) return -1;
        } else {
            if (cb_push(out, c) != 0) return -1;
        }
    }
    return 0;
}

int grp_xwr(g, val_id, pin, out, stack, depth, top)
graph_t *g;
cp_t *val_id;
cp_t *pin;
cpbuf_t *out;
cp_t *stack;
int depth;
int top;
{
    graph_node_t *nd;
    int s;

    if (depth > 64) return -1;
    for (s = 0; s < depth; s++) {
        if (cp_eq(&stack[s], val_id)) return -1; /* cycle */
    }
    nd = grp_find(g, val_id, pin);
    if (!nd) return -1;
    cp_copy(&stack[depth], val_id);
    return grp_exsr(g, nd->body, nd->blen, pin, out, stack, depth + 1, top);
}

int grp_xwm(g, val_id, pin, out)
graph_t *g;
cp_t *val_id;
cp_t *pin;
cpbuf_t *out;
{
    cp_t stack[65];
    return grp_xwr(g, val_id, pin, out, stack, 0, 1);
}

int grp_xws(g, src, src_len, pin, out)
graph_t *g;
cp_t *src;
int src_len;
cp_t *pin;
cpbuf_t *out;
{
    cp_t stack[65];
    return grp_exsr(g, src, src_len, pin, out, stack, 0, 1);
}

int grp_beq(nd, b, blen)
graph_node_t *nd;
cp_t *b;
int blen;
{
    int i;
    if (nd->blen != blen) return 0;
    for (i = 0; i < blen; i++) {
        if (!cp_eq(&nd->body[i], &b[i])) return 0;
    }
    return 1;
}

int grp_bcnt(nd, target)
graph_node_t *nd;
cp_t *target;
{
    int i;
    for (i = 0; i < nd->blen; i++) {
        if (cp_eq(&nd->body[i], target)) return 1;
    }
    return 0;
}

int grp_qry(g, req, req_len, resp)
graph_t *g;
cp_t *req;
int req_len;
cpbuf_t *resp;
{
    char *c_mset();
    int p;
    int n;
    int n2;
    int has_pin;
    int bstart;
    int bend;
    int i;
    int first;
    int has_after;
    int neg;
    int limit;
    int found;
    int lo;
    int hi;
    int mid;
    int r;
    int missing;
    int pos_idx;
    int total_cands;
    int ok;
    int bi;
    char qbloom[8];
    cp_t pin;
    cp_t *pin_ptr;
    cp_t tag;
    cp_t after_id;
    cp_t lim_cp;
    cpbuf_t req_chars;
    occ_entry_t *best;
    occ_entry_t *e;
    graph_node_t *nd;

    p = 0;
    has_pin = 0;
    cp_zero(&pin);

    /* Optional 1938 641 P prefix */
    if (p + 3 <= req_len && cp_is_short(&req[p], &n) && n == 1938) {
        if (!cp_is_short(&req[p + 1], &n2) || n2 != 641) return -1;
        cp_copy(&pin, &req[p + 2]);
        has_pin = 1;
        p = p + 3;
    }
    pin_ptr = has_pin ? &pin : C_NULL;

    if (p >= req_len || !cp_is_short(&req[p], &n) || n != 1961) {
        return -1;
    }
    p++;

    /* 1961 641 600 -> 641 HEAD */
    if (p + 2 <= req_len && cp_is_short(&req[p], &n) && n == 641) {
        if (!cp_is_short(&req[p + 1], &n2) || n2 != 600) return -1;
        cp_short(641, &tag);
        if (cb_push(resp, &tag) != 0) return -1;
        return cb_push(resp, has_pin ? &pin : &g->wm);
    }

    /* 1961 617 ... */
    if (p < req_len && cp_is_short(&req[p], &n) && n == 617) {
        p++;
        if (p < req_len && cp_is_short(&req[p], &n) && n == 600) {
            /* 1961 617 600 body 618 -> list of IDs with exact body */
            p++;
            bstart = p;
            bend = req_len;
            if (bend > bstart && cp_is_short(&req[bend - 1], &n) && n == 618) {
                bend--;
            }
            cp_short(310, &tag);
            if (cb_push(resp, &tag) != 0) return -1;
            first = 1;
            for (i = 0; i < g->count; i++) {
                nd = &g->nodes[i];
                if (has_pin && cp_cmp(&nd->id, &pin) > 0) break;
                if (grp_beq(nd, req + bstart, bend - bstart)) {
                    if (!first) {
                        cp_short(312, &tag);
                        if (cb_push(resp, &tag) != 0) return -1;
                    }
                    if (cb_push(resp, &nd->id) != 0) return -1;
                    first = 0;
                }
            }
            cp_short(311, &tag);
            return cb_push(resp, &tag);
        } else if (p + 2 <= req_len) {
            /* 1961 617 ID 600 618 -> string(body) or 316 */
            nd = grp_find(g, &req[p], pin_ptr);
            if (!nd) {
                cp_short(316, &tag);
                return cb_push(resp, &tag);
            }
            return dc_wstr(nd->body, nd->blen, resp);
        }
        return -1;
    }

    /* 1961 after number(limit) 310 640 required 311 */
    if (p < req_len) {
        has_after = 1;
        cp_copy(&after_id, &req[p]);
        if (cp_is_short(&after_id, &n) && n == 316) {
            has_after = 0;
        }
        p++;
        if (dc_rnum(req, req_len, &p, &neg, &lim_cp) != 0) return -1;
        limit = (neg || !cp_fits_int(&lim_cp)) ? 0 : cp_to_int(&lim_cp);
        if (limit > 4096) limit = 4096;

        if (p + 2 > req_len) return -1;
        if (!cp_is_short(&req[p], &n) || n != 310) return -1;
        p++;
        if (!cp_is_short(&req[p], &n) || n != 640) return -1;
        p++;

        cb_init(&req_chars);
        while (p < req_len) {
            if (cp_is_short(&req[p], &n) && n == 311) {
                p++;
                break;
            }
            if (cp_is_short(&req[p], &n) && n == 312) {
                p++;
                continue;
            }
            if (cp_is_short(&req[p], &n) && n == 255 && p + 1 < req_len) {
                p++;
                if (cb_push(&req_chars, &req[p]) != 0) {
                    cb_free(&req_chars);
                    return -1;
                }
                p++;
                continue;
            }
            if (cb_push(&req_chars, &req[p]) != 0) {
                cb_free(&req_chars);
                return -1;
            }
            p++;
        }

        cp_short(310, &tag);
        if (cb_push(resp, &tag) != 0) {
            cb_free(&req_chars);
            return -1;
        }
        found = 0;
        first = 1;
        i = 0;
        if (has_after) {
            lo = 0;
            hi = g->count;
            while (lo < hi) {
                mid = lo + (hi - lo) / 2;
                if (cp_cmp(&g->nodes[mid].id, &after_id) <= 0) lo = mid + 1;
                else hi = mid;
            }
            i = lo;
        }
        best = C_NULL;
        missing = 0;
        pos_idx = 0;
        total_cands = g->count;
        c_mset(qbloom, 0, 8);
        for (r = 0; r < req_chars.clen; r++) {
            grp_bset(qbloom, &req_chars.cdata[r]);
            if (g->obucks) {
                e = grp_ofnd(g, &req_chars.cdata[r]);
                if (!e) {
                    missing = 1;
                    break;
                }
                if (!best || e->olen < best->olen) {
                    best = e;
                }
            }
        }
        if (!missing) {
            if (best) {
                total_cands = best->olen;
                pos_idx = 0;
                if (has_after) {
                    lo = 0;
                    hi = best->olen;
                    while (lo < hi) {
                        mid = lo + (hi - lo) / 2;
                        if (cp_cmp(&g->nodes[best->nidxs[mid]].id, &after_id) <= 0) lo = mid + 1;
                        else hi = mid;
                    }
                    pos_idx = lo;
                }
            } else {
                pos_idx = i;
            }
            for (; pos_idx < total_cands && found < limit; pos_idx++) {
                nd = best ? &g->nodes[best->nidxs[pos_idx]] : &g->nodes[pos_idx];
                if (has_pin && cp_cmp(&nd->id, &pin) > 0) break;
                ok = 1;
                for (bi = 0; bi < 8; bi++) {
                    if ((nd->bloom[bi] & qbloom[bi]) != qbloom[bi]) {
                        ok = 0;
                        break;
                    }
                }
                if (!ok) continue;
                for (r = 0; r < req_chars.clen; r++) {
                    if (!grp_bcnt(nd, &req_chars.cdata[r])) {
                        ok = 0;
                        break;
                    }
                }
                if (ok) {
                    if (!first) {
                        cp_short(312, &tag);
                        if (cb_push(resp, &tag) != 0) {
                            cb_free(&req_chars);
                            return -1;
                        }
                    }
                    cp_short(617, &tag);
                    if (cb_push(resp, &tag) != 0 ||
                        cb_push(resp, &nd->id) != 0 ||
                        dc_wstr(nd->body, nd->blen, resp) != 0) {
                        cb_free(&req_chars);
                        return -1;
                    }
                    cp_short(618, &tag);
                    if (cb_push(resp, &tag) != 0) {
                        cb_free(&req_chars);
                        return -1;
                    }
                    first = 0;
                    found++;
                }
            }
        }
        cb_free(&req_chars);
        cp_short(311, &tag);
        return cb_push(resp, &tag);
    }
    return -1;
}
