#include <stdio.h>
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

#include <stdlib.h>
#include <string.h>
#include "graph.h"

/* 29-byte CTBNBDL v4 (DcMixed3) header magic */
static unsigned char CTB_MAGIC_V4[29] = {
    0x43, 0x54, 0x42, 0x4e, 0x42, 0x44, 0x4c, 0x04,
    0x44, 0x63, 0x4d, 0x4d, 0x00, 0xd7, 0xe4, 0xf8,
    0x3d, 0xff, 0x7d, 0x40, 0x41, 0x82, 0xce, 0x1a,
    0x1a, 0xb2, 0x2a, 0xf3, 0xba
};

/* Legacy 29-byte CTBNBDL v3 (DcMixed2) header magic */
static unsigned char CTB_MAGIC_V3[29] = {
    0x43, 0x54, 0x42, 0x4e, 0x42, 0x44, 0x4c, 0x03,
    0x44, 0x63, 0x4d, 0x4d, 0x00, 0xb0, 0x32, 0x7a,
    0x84, 0xb7, 0x45, 0x49, 0x2c, 0xb3, 0x9d, 0x77,
    0xc2, 0x82, 0x7e, 0x3a, 0x6f
};

static unsigned long cp_hash(c)
cp_t c;
{
    unsigned long h;
    int i;
    h = 2166136261UL;
    for (i = 0; i < 16; i++) {
        h ^= (unsigned long)c.b[i];
        h *= 16777619UL;
    }
    return h;
}

static int occ_free(g)
graph_t * g;
{
    size_t i;
    if (!g->occ_buckets) return 0;
    for (i = 0; i < g->occ_nbuckets; i++) {
        occ_entry_t *e = g->occ_buckets[i];
        while (e) {
            occ_entry_t *next = e->next;
            free(e->node_idxs);
            free(e);
            e = next;
        }
    }
    free(g->occ_buckets);
    g->occ_buckets = NULL;
    g->occ_nbuckets = 0;
}

static occ_entry_t *occ_find(g, c)
graph_t * g;
cp_t c;
{
    unsigned long h;
    size_t idx;
    occ_entry_t *e;
    if (!g->occ_buckets || g->occ_nbuckets == 0) return NULL;
    h = cp_hash(c);
    idx = (size_t)(h % g->occ_nbuckets);
    for (e = g->occ_buckets[idx]; e; e = e->next) {
        if (e->hash == h && cp_eq(e->ch, c)) return e;
    }
    return NULL;
}

static int occ_add(g, c, node_idx)
graph_t * g;
cp_t c;
size_t node_idx;
{
    unsigned long h;
    size_t idx;
    occ_entry_t *e;
    h = cp_hash(c);
    idx = (size_t)(h % g->occ_nbuckets);
    for (e = g->occ_buckets[idx]; e; e = e->next) {
        if (e->hash == h && cp_eq(e->ch, c)) {
            if (e->len > 0 && e->node_idxs[e->len - 1] == node_idx) return 0;
            break;
        }
    }
    if (!e) {
        e = (occ_entry_t *)calloc(1, sizeof(occ_entry_t));
        if (!e) return 0;
        e->ch = c;
        e->hash = h;
        e->next = g->occ_buckets[idx];
        g->occ_buckets[idx] = e;
    }
    if (e->len >= e->cap) {
        size_t ncap = e->cap ? e->cap * 2 : 4;
        size_t *nn = (size_t *)realloc(e->node_idxs, ncap * sizeof(size_t));
        if (!nn) return 0;
        e->node_idxs = nn;
        e->cap = ncap;
    }
    e->node_idxs[e->len++] = node_idx;
}

static int occ_build(g)
graph_t * g;
{
    size_t i, j;
    occ_free(g);
    g->occ_nbuckets = 262144;
    g->occ_buckets = (occ_entry_t **)calloc(g->occ_nbuckets, sizeof(occ_entry_t *));
    if (!g->occ_buckets) {
        g->occ_nbuckets = 0;
        return 0;
    }
    for (i = 0; i < g->count; i++) {
        graph_node_t *nd = &g->nodes[i];
        for (j = 0; j < nd->body_len; j++) {
            occ_add(g, nd->body[j], i);
        }
    }
}

int graph_init(g)
graph_t * g;
{
    g->nodes = NULL;
    g->count = 0;
    g->cap = 0;
    g->watermark = cp_zero();
    g->has_watermark = 0;
    g->sorted = 0;
    g->occ_buckets = NULL;
    g->occ_nbuckets = 0;
}

int graph_free(g)
graph_t * g;
{
    size_t i;
    occ_free(g);
    for (i = 0; i < g->count; i++) {
        free(g->nodes[i].body);
    }
    free(g->nodes);
    graph_init(g);
}

static int bloom_set(bloom, c)
unsigned char bloom[8];
cp_t c;
{
    unsigned long h1;
    unsigned long h2;
    int i;
    h1 = 2166136261UL;
    h2 = 5381UL;
    for (i = 0; i < 16; i++) {
        h1 ^= (unsigned long)c.b[i];
        h1 *= 16777619UL;
        h2 = ((h2 << 5) + h2) ^ (unsigned long)c.b[i];
    }
    h1 &= 63UL;
    h2 &= 63UL;
    bloom[h1 >> 3] |= (unsigned char)(1U << (h1 & 7UL));
    bloom[h2 >> 3] |= (unsigned char)(1U << (h2 & 7UL));
}

static int graph_add_node(g, id, body, body_len)
graph_t * g;
cp_t id;
cp_t * body;
size_t body_len;
{
    cp_t *copy;
    size_t i;
    if (g->count >= g->cap) {
        size_t ncap;
        graph_node_t *nn;
        ncap = g->cap ? g->cap * 2 : 1024;
        nn = (graph_node_t *)realloc(g->nodes, ncap * sizeof(graph_node_t));
        if (!nn) return -1;
        g->nodes = nn;
        g->cap = ncap;
    }
    copy = NULL;
    if (body_len > 0) {
        copy = (cp_t *)malloc(body_len * sizeof(cp_t));
        if (!copy) return -1;
        memcpy(copy, body, body_len * sizeof(cp_t));
    }
    g->nodes[g->count].id = id;
    g->nodes[g->count].body = copy;
    g->nodes[g->count].body_len = body_len;
    memset(g->nodes[g->count].bloom, 0, 8);
    for (i = 0; i < body_len; i++) {
        bloom_set(g->nodes[g->count].bloom, copy[i]);
    }
    g->nodes[g->count].inactive = 0;
    g->count++;
    g->sorted = 0;
    return 0;
}

static unsigned long read_be_u128_low(p, overflow)
unsigned char * p;
int * overflow;
{
    int i;
    unsigned long v;
    *overflow = 0;
    for (i = 0; i < 12; i++) {
        if (p[i] != 0) *overflow = 1;
    }
    v = ((unsigned long)p[12] << 24) |
        ((unsigned long)p[13] << 16) |
        ((unsigned long)p[14] << 8) |
        ((unsigned long)p[15]);
    return v;
}

static int encode_b64_dc(payload, plen, out)
unsigned char * payload;
size_t plen;
cpbuf_t * out;
{
    size_t i;
    for (i = 0; i < plen; i += 3) {
        unsigned long b0;
        unsigned long b1;
        unsigned long b2;
        unsigned long v;
        b0 = (unsigned long)payload[i];
        b1 = (i + 1 < plen) ? (unsigned long)payload[i + 1] : 0UL;
        b2 = (i + 2 < plen) ? (unsigned long)payload[i + 2] : 0UL;
        v = (b0 << 16) | (b1 << 8) | b2;
        if (cb_push(out, cp_short(127UL + ((v >> 18) & 63UL))) != 0) return -1;
        if (cb_push(out, cp_short(127UL + ((v >> 12) & 63UL))) != 0) return -1;
        if (i + 1 < plen) {
            if (cb_push(out, cp_short(127UL + ((v >> 6) & 63UL))) != 0) return -1;
        } else {
            if (cb_push(out, cp_short(195UL)) != 0) return -1;
        }
        if (i + 2 < plen) {
            if (cb_push(out, cp_short(127UL + (v & 63UL))) != 0) return -1;
        } else {
            if (cb_push(out, cp_short(195UL)) != 0) return -1;
        }
    }
    return 0;
}

static int is_frame_type_byte(b, is_v4)
unsigned char b;
int is_v4;
{
    if (is_v4) return (b & 0xC0) == 0x80;
    return b <= 4;
}

static int read_bin_frame(buf, len, pos, is_v4, keep_body, out)
unsigned char * buf;
size_t len;
size_t * pos;
int is_v4;
int keep_body;
cpbuf_t * out;
{
    size_t p;
    unsigned char btype;
    unsigned long plen;
    int ov;
    cpbuf_t meta;

    p = *pos;
    if (p + 17 > len) return -1;
    btype = buf[p++];
    if (is_v4) btype = (unsigned char)(btype & 0x7F);
    plen = read_be_u128_low(buf + p, &ov);
    p += 16;
    if (ov) return -1;

    cb_init(&meta);
    if (btype == 0 || btype == 1) {
        /* no metadata */
    } else if (btype == 2) {
        unsigned long mlen;
        size_t mend;
        if (p + 16 > len) return -1;
        mlen = read_be_u128_low(buf + p, &ov);
        p += 16;
        if (ov || p + (size_t)mlen > len) return -1;
        mend = p + (size_t)mlen;
        while (p < mend) {
            cp_t c;
            if (dctf_decode_one(buf, len, &p, &c) != 0) {
                cb_free(&meta);
                return -1;
            }
            if (keep_body) {
                if (cb_push(&meta, c) != 0) {
                    cb_free(&meta);
                    return -1;
                }
            }
        }
    } else if (btype == 3 || btype == 4) {
        if (p + 32 > len) return -1;
        p += 32;
    } else {
        return -1;
    }

    if (p + (size_t)plen > len) {
        cb_free(&meta);
        return -1;
    }
    if (keep_body) {
        if (cb_push(out, cp_short(203UL)) != 0 ||
            cb_append(out, meta.data, meta.len) != 0 ||
            dc_write_ulong(plen, out) != 0 ||
            encode_b64_dc(buf + p, (size_t)plen, out) != 0 ||
            cb_push(out, cp_short(204UL)) != 0) {
            cb_free(&meta);
            return -1;
        }
    }
    cb_free(&meta);
    p += (size_t)plen;
    *pos = p;
    return 0;
}

static int skip_digest(buf, len, pos, is_v4)
unsigned char * buf;
size_t len;
size_t * pos;
int is_v4;
{
    cp_t c;
    unsigned long n;
    if (dctf_decode_one(buf, len, pos, &c) != 0) return -1;
    if (!cp_is_short(c, &n) || n != 545UL) return -1;
    if (dctf_decode_one(buf, len, pos, &c) != 0) return -1;
    if (!cp_is_short(c, &n) || n != 203UL) return -1;
    return read_bin_frame(buf, len, pos, is_v4, 0, NULL);
}

static int parse_section(g, buf, len, pos, is_v4, scratch)
graph_t * g;
unsigned char * buf;
size_t len;
size_t * pos;
int is_v4;
cpbuf_t * scratch;
{
    cp_t c;
    unsigned long n;
    size_t p2;

    if (dctf_decode_one(buf, len, pos, &c) != 0) return -1;
    if (!cp_is_short(c, &n) || n != 543UL) return -1;

    p2 = *pos;
    if (dctf_decode_one(buf, len, &p2, &c) != 0) return -1;
    if (cp_is_short(c, &n) && n == 1964UL) {
        *pos = p2;
        if (dctf_decode_one(buf, len, pos, &c) != 0) return -1;
        if (!cp_is_short(c, &n) || n != 203UL) return -1;
        if (read_bin_frame(buf, len, pos, is_v4, 0, NULL) != 0) return -1;
        p2 = *pos;
        if (dctf_decode_one(buf, len, &p2, &c) != 0) return -1;
    }

    if (cp_is_short(c, &n) && n == 617UL) {
        cp_t nid;
        *pos = p2;
        if (dctf_decode_one(buf, len, pos, &nid) != 0) return -1;
        cb_clear(scratch);
        for (;;) {
            cp_t ch;
            unsigned long sn;
            if (dctf_decode_one(buf, len, pos, &ch) != 0) return -1;
            if (cp_is_short(ch, &sn) && sn == 255UL) {
                cp_t nxt;
                if (dctf_decode_one(buf, len, pos, &nxt) != 0) return -1;
                if (cb_push(scratch, nxt) != 0) return -1;
            } else if (cp_is_short(ch, &sn) && sn == 203UL &&
                       *pos < len && is_frame_type_byte(buf[*pos], is_v4)) {
                if (read_bin_frame(buf, len, pos, is_v4, 1, scratch) != 0) return -1;
            } else if (cp_is_short(ch, &sn) && sn == 618UL) {
                break;
            } else {
                if (cb_push(scratch, ch) != 0) return -1;
            }
        }
        if (graph_add_node(g, nid, scratch->data, scratch->len) != 0) return -1;

        /* optional timestamp: 1941 390 f487 number 391 */
        p2 = *pos;
        if (dctf_decode_one(buf, len, &p2, &c) != 0) return -1;
        if (cp_is_short(c, &n) && n == 1941UL) {
            *pos = p2;
            for (;;) {
                cp_t t;
                unsigned long tn;
                if (dctf_decode_one(buf, len, pos, &t) != 0) return -1;
                if (cp_is_short(t, &tn) && tn == 391UL) break;
            }
        }
        if (dctf_decode_one(buf, len, pos, &c) != 0) return -1;
        if (!cp_is_short(c, &n) || n != 544UL) return -1;
        return skip_digest(buf, len, pos, is_v4);
    }

    /* Nested sections */
    for (;;) {
        p2 = *pos;
        if (dctf_decode_one(buf, len, &p2, &c) != 0) return -1;
        if (cp_fits_ulong(c) && cp_to_ulong(c) == 10UL) {
            *pos = p2;
            continue;
        }
        if (cp_is_short(c, &n) && n == 544UL) {
            *pos = p2;
            return skip_digest(buf, len, pos, is_v4);
        }
        if (parse_section(g, buf, len, pos, is_v4, scratch) != 0) return -1;
    }
}

int graph_load_file(g, path, verbose)
graph_t * g;
char * path;
int verbose;
{
    FILE *fp;
    long fsz;
    unsigned char *buf;
    size_t len;
    size_t pos;
    size_t i;
    int found_magic;
    int is_v4;
    size_t before;
    cpbuf_t scratch;

    fp = fopen(path, "rb");
    if (!fp) {
        fprintf(stderr, "error: cannot open bundle '%s'\n", path);
        return -1;
    }
    fseek(fp, 0, SEEK_END);
    fsz = ftell(fp);
    fseek(fp, 0, SEEK_SET);
    if (fsz < 0) {
        fclose(fp);
        return -1;
    }
    len = (size_t)fsz;
    buf = (unsigned char *)malloc(len ? len : 1);
    if (!buf) {
        fclose(fp);
        return -1;
    }
    if (len > 0 && fread(buf, 1, len, fp) != len) {
        free(buf);
        fclose(fp);
        return -1;
    }
    fclose(fp);

    /* Find and skip 29-byte magic header (v4 or legacy v3) */
    pos = 0;
    found_magic = 0;
    is_v4 = 0;
    if (len >= 29) {
        for (i = 0; i + 29 <= len; i++) {
            if (memcmp(buf + i, CTB_MAGIC_V4, 29) == 0) {
                pos = i + 29;
                found_magic = 1;
                is_v4 = 1;
                break;
            }
            if (memcmp(buf + i, CTB_MAGIC_V3, 29) == 0) {
                pos = i + 29;
                found_magic = 1;
                is_v4 = 0;
                break;
            }
        }
    }
    if (!found_magic) {
        fprintf(stderr, "error: CTBNBDL v3 magic not found in '%s'\n", path);
        free(buf);
        return -1;
    }

    /* Skip leading text before 641 (f4 90 8a 81) or 543 (f4 90 88 9f) */
    while (pos + 4 <= len) {
        if (buf[pos] == 0xf4 && buf[pos + 1] == 0x90 &&
            ((buf[pos + 2] == 0x8a && buf[pos + 3] == 0x81) ||
             (buf[pos + 2] == 0x88 && buf[pos + 3] == 0x9f))) {
            break;
        }
        pos++;
    }

    before = g->count;
    if (pos < len) {
        cp_t c;
        unsigned long n;
        size_t p2;
        p2 = pos;
        if (dctf_decode_one(buf, len, &p2, &c) == 0 && cp_is_short(c, &n) && n == 641UL) {
            cp_t wm;
            pos = p2;
            if (dctf_decode_one(buf, len, &pos, &wm) != 0) {
                free(buf);
                return -1;
            }
            if (!g->has_watermark || cp_cmp(wm, g->watermark) > 0) {
                g->watermark = wm;
                g->has_watermark = 1;
            }
        }
    }

    cb_init(&scratch);
    while (pos < len) {
        cp_t c;
        unsigned long n;
        size_t p2;
        p2 = pos;
        if (dctf_decode_one(buf, len, &p2, &c) != 0) {
            fprintf(stderr, "error: decode failed at offset %lu in '%s'\n",
                    (unsigned long)pos, path);
            cb_free(&scratch);
            free(buf);
            return -1;
        }
        if (cp_fits_ulong(c) && cp_to_ulong(c) == 10UL) {
            pos = p2;
            continue;
        }
        if (cp_is_short(c, &n) && n == 543UL) {
            if (parse_section(g, buf, len, &pos, is_v4, &scratch) != 0) {
                fprintf(stderr, "error: section parse failed at offset %lu in '%s'\n",
                        (unsigned long)pos, path);
                cb_free(&scratch);
                free(buf);
                return -1;
            }
        } else {
            break;
        }
    }
    cb_free(&scratch);
    free(buf);

    if (verbose) {
        fprintf(stderr, "[graph] loaded %s: %lu nodes (total %lu)\n",
                path, (unsigned long)(g->count - before), (unsigned long)g->count);
    }
    return 0;
}

static int node_cmp(a, b)
void * a;
void * b;
{
    graph_node_t *na;
    graph_node_t *nb;
    na = (graph_node_t *)a;
    nb = (graph_node_t *)b;
    return cp_cmp(na->id, nb->id);
}

static long graph_find_idx(g, id)
graph_t * g;
cp_t id;
{
    size_t lo;
    size_t hi;
    lo = 0;
    hi = g->count;
    while (lo < hi) {
        size_t mid;
        int c;
        mid = lo + (hi - lo) / 2;
        c = cp_cmp(g->nodes[mid].id, id);
        if (c == 0) return (long)mid;
        if (c < 0) lo = mid + 1;
        else hi = mid;
    }
    return -1;
}

int graph_finalize(g)
graph_t * g;
{
    size_t i;
    if (g->count > 1) {
        qsort(g->nodes, g->count, sizeof(graph_node_t), node_cmp);
    }
    /* Deduplicate if same ID appeared twice: keep last */
    if (g->count > 1) {
        size_t out;
        out = 0;
        for (i = 0; i < g->count; i++) {
            if (i + 1 < g->count && cp_eq(g->nodes[i].id, g->nodes[i + 1].id)) {
                free(g->nodes[i].body);
                continue;
            }
            g->nodes[out++] = g->nodes[i];
        }
        g->count = out;
    }
    g->sorted = 1;
    if (!g->has_watermark && g->count > 0) {
        g->watermark = g->nodes[g->count - 1].id;
        g->has_watermark = 1;
    }
    /* Mark inactive nodes (591 replacement old, 592 subject old) scanning newest first */
    for (i = g->count; i > 0; i--) {
        graph_node_t *nd;
        unsigned long op;
        nd = &g->nodes[i - 1];
        nd->inactive = 0;
        if (nd->body_len == 3 && cp_is_short(nd->body[0], &op) &&
            (op == 591UL || op == 592UL)) {
            long old_idx;
            old_idx = graph_find_idx(g, nd->body[2]);
            if (old_idx >= 0) {
                g->nodes[old_idx].inactive = 1;
            }
        }
    }
    /* Build inverted occurrence index for fast 1961 queries */
    occ_build(g);
}

graph_node_t *graph_find(g, id, pin)
graph_t * g;
cp_t id;
cp_t * pin;
{
    long idx;
    if (pin && cp_cmp(id, *pin) > 0) return NULL;
    idx = graph_find_idx(g, id);
    if (idx < 0) return NULL;
    return &g->nodes[idx];
}

int graph_resolve_source(g, subj, pin, out_val_id)
graph_t * g;
cp_t subj;
cp_t * pin;
cp_t * out_val_id;
{
    unsigned long props[3];
    int pi;
    cp_t lim;
    props[0] = 611UL;
    props[1] = 571UL;
    props[2] = 614UL;
    lim = pin ? *pin : g->watermark;

    for (pi = 0; pi < 3; pi++) {
        size_t i;
        int found_attr;
        cp_t attr_id;
        cp_t p_cp;
        found_attr = 0;
        attr_id = cp_zero();
        p_cp = cp_short(props[pi]);

        for (i = g->count; i > 0; i--) {
            graph_node_t *nd;
            nd = &g->nodes[i - 1];
            if (cp_cmp(nd->id, lim) > 0) continue;
            if (nd->inactive) continue;
            if (nd->body_len == 3) {
                unsigned long op;
                if (cp_is_short(nd->body[0], &op) && op == 584UL &&
                    cp_eq(nd->body[1], subj) && cp_eq(nd->body[2], p_cp)) {
                    attr_id = nd->id;
                    found_attr = 1;
                    break;
                }
            }
        }
        if (found_attr) {
            for (i = g->count; i > 0; i--) {
                graph_node_t *nd;
                nd = &g->nodes[i - 1];
                if (cp_cmp(nd->id, lim) > 0) continue;
                if (nd->inactive) continue;
                if (nd->body_len == 3) {
                    unsigned long op;
                    if (cp_is_short(nd->body[0], &op) && op == 610UL &&
                        cp_eq(nd->body[1], attr_id)) {
                        *out_val_id = nd->body[2];
                        return 0;
                    }
                }
            }
        }
    }
    return -1;
}

static int expand_wasm_seq_rec(graph_t *g, cp_t *src, size_t src_len,
                               cp_t *pin, cpbuf_t *out, cp_t *stack,
                               int depth, int top);

static int expand_wasm_rec(g, val_id, pin, out, stack, depth, top)
graph_t * g;
cp_t val_id;
cp_t * pin;
cpbuf_t * out;
cp_t * stack;
int depth;
int top;
{
    graph_node_t *nd;
    int s;

    if (depth > 64) return -1;
    for (s = 0; s < depth; s++) {
        if (cp_eq(stack[s], val_id)) return -1; /* cycle */
    }
    nd = graph_find(g, val_id, pin);
    if (!nd) return -1;
    stack[depth] = val_id;
    return expand_wasm_seq_rec(g, nd->body, nd->body_len, pin, out, stack,
                               depth + 1, top);
}

static int expand_wasm_seq_rec(g, src, src_len, pin, out, stack, depth, top)
graph_t * g;
cp_t * src;
size_t src_len;
cp_t * pin;
cpbuf_t * out;
cp_t * stack;
int depth;
int top;
{
    size_t start;
    size_t end;
    size_t i;

    start = 0;
    end = src_len;
    if (!top && end >= 2) {
        unsigned long a, b;
        if (cp_is_short(src[0], &a) && a == 1927UL &&
            cp_is_short(src[end - 1], &b) && b == 1928UL) {
            start = 1;
            end = end - 1;
        }
    }

    for (i = start; i < end; i++) {
        cp_t c;
        unsigned long n;
        c = src[i];
        if (cp_is_short(c, &n) && n == 2239UL) {
            if (cb_push(out, c) != 0) return -1;
            if (i + 1 < end) {
                i++;
                if (cb_push(out, src[i]) != 0) return -1;
            }
        } else if (cp_is_sys(c) && graph_find(g, c, pin) != NULL) {
            if (expand_wasm_rec(g, c, pin, out, stack, depth, 0) != 0) return -1;
        } else {
            if (cb_push(out, c) != 0) return -1;
        }
    }
    return 0;
}

int graph_expand_wasm(g, val_id, pin, out)
graph_t * g;
cp_t val_id;
cp_t * pin;
cpbuf_t * out;
{
    cp_t stack[65];
    return expand_wasm_rec(g, val_id, pin, out, stack, 0, 1);
}

int graph_expand_wasm_seq(g, src, src_len, pin, out)
graph_t * g;
cp_t * src;
size_t src_len;
cp_t * pin;
cpbuf_t * out;
{
    cp_t stack[65];
    return expand_wasm_seq_rec(g, src, src_len, pin, out, stack, 0, 1);
}

static int body_eq(nd, b, blen)
graph_node_t * nd;
cp_t * b;
size_t blen;
{
    size_t i;
    if (nd->body_len != blen) return 0;
    for (i = 0; i < blen; i++) {
        if (!cp_eq(nd->body[i], b[i])) return 0;
    }
    return 1;
}

static int body_contains(nd, target)
graph_node_t * nd;
cp_t target;
{
    size_t i;
    for (i = 0; i < nd->body_len; i++) {
        if (cp_eq(nd->body[i], target)) return 1;
    }
    return 0;
}

int graph_handle_raw_query(g, req, req_len, resp)
graph_t * g;
cp_t * req;
size_t req_len;
cpbuf_t * resp;
{
    size_t p;
    unsigned long n;
    int has_pin;
    cp_t pin;
    cp_t *pin_ptr;

    p = 0;
    has_pin = 0;
    pin = cp_zero();

    /* Optional 1938 641 P prefix */
    if (p + 3 <= req_len && cp_is_short(req[p], &n) && n == 1938UL) {
        unsigned long n2;
        if (!cp_is_short(req[p + 1], &n2) || n2 != 641UL) return -1;
        pin = req[p + 2];
        has_pin = 1;
        p += 3;
    }
    pin_ptr = has_pin ? &pin : NULL;

    if (p >= req_len || !cp_is_short(req[p], &n) || n != 1961UL) {
        return -1;
    }
    p++;

    /* 1961 641 600 -> 641 HEAD */
    if (p + 2 <= req_len && cp_is_short(req[p], &n) && n == 641UL) {
        unsigned long n2;
        if (!cp_is_short(req[p + 1], &n2) || n2 != 600UL) return -1;
        if (cb_push(resp, cp_short(641UL)) != 0) return -1;
        return cb_push(resp, has_pin ? pin : g->watermark);
    }

    /* 1961 617 ... */
    if (p < req_len && cp_is_short(req[p], &n) && n == 617UL) {
        p++;
        if (p < req_len && cp_is_short(req[p], &n) && n == 600UL) {
            /* 1961 617 600 body 618 -> list of IDs with exact body */
            size_t bstart;
            size_t bend;
            size_t i;
            int first;
            p++;
            bstart = p;
            bend = req_len;
            if (bend > bstart && cp_is_short(req[bend - 1], &n) && n == 618UL) {
                bend--;
            }
            if (cb_push(resp, cp_short(310UL)) != 0) return -1;
            first = 1;
            for (i = 0; i < g->count; i++) {
                graph_node_t *nd;
                nd = &g->nodes[i];
                if (has_pin && cp_cmp(nd->id, pin) > 0) break;
                if (body_eq(nd, req + bstart, bend - bstart)) {
                    if (!first && cb_push(resp, cp_short(312UL)) != 0) return -1;
                    if (cb_push(resp, nd->id) != 0) return -1;
                    first = 0;
                }
            }
            return cb_push(resp, cp_short(311UL));
        } else if (p + 2 <= req_len) {
            /* 1961 617 ID 600 618 -> string(body) or 316 */
            cp_t id;
            graph_node_t *nd;
            id = req[p];
            nd = graph_find(g, id, pin_ptr);
            if (!nd) return cb_push(resp, cp_short(316UL));
            return dc_write_string(nd->body, nd->body_len, resp);
        }
        return -1;
    }

    /* 1961 after number(limit) 310 640 required 311 */
    if (p < req_len) {
        int has_after;
        cp_t after_id;
        int neg;
        cp_t lim_cp;
        unsigned long limit;
        cpbuf_t req_chars;
        size_t i;
        size_t found;
        int first;

        has_after = 1;
        after_id = req[p];
        if (cp_is_short(after_id, &n) && n == 316UL) {
            has_after = 0;
        }
        p++;
        if (dc_read_number(req, req_len, &p, &neg, &lim_cp) != 0) return -1;
        limit = (neg || !cp_fits_ulong(lim_cp)) ? 0UL : cp_to_ulong(lim_cp);
        if (limit > 4096UL) limit = 4096UL;

        if (p + 2 > req_len) return -1;
        if (!cp_is_short(req[p], &n) || n != 310UL) return -1;
        p++;
        if (!cp_is_short(req[p], &n) || n != 640UL) return -1;
        p++;

        cb_init(&req_chars);
        while (p < req_len) {
            if (cp_is_short(req[p], &n) && n == 311UL) {
                p++;
                break;
            }
            if (cp_is_short(req[p], &n) && n == 312UL) {
                p++;
                continue;
            }
            if (cp_is_short(req[p], &n) && n == 255UL && p + 1 < req_len) {
                p++;
                if (cb_push(&req_chars, req[p]) != 0) {
                    cb_free(&req_chars);
                    return -1;
                }
                p++;
                continue;
            }
            if (cb_push(&req_chars, req[p]) != 0) {
                cb_free(&req_chars);
                return -1;
            }
            p++;
        }

        if (cb_push(resp, cp_short(310UL)) != 0) {
            cb_free(&req_chars);
            return -1;
        }
        found = 0;
        first = 1;
        /* Binary search start index */
        i = 0;
        if (has_after) {
            size_t lo, hi;
            lo = 0;
            hi = g->count;
            while (lo < hi) {
                size_t mid;
                mid = lo + (hi - lo) / 2;
                if (cp_cmp(g->nodes[mid].id, after_id) <= 0) lo = mid + 1;
                else hi = mid;
            }
            i = lo;
        }
        /* Choose shortest posting list from the inverted index if available */
        {
            unsigned char qbloom[8];
            size_t r;
            occ_entry_t *best = NULL;
            int missing = 0;
            size_t pos_idx = 0;
            size_t total_cands = g->count;
            memset(qbloom, 0, 8);
            for (r = 0; r < req_chars.len; r++) {
                bloom_set(qbloom, req_chars.data[r]);
                if (g->occ_buckets) {
                    occ_entry_t *e = occ_find(g, req_chars.data[r]);
                    if (!e) {
                        missing = 1;
                        break;
                    }
                    if (!best || e->len < best->len) {
                        best = e;
                    }
                }
            }
            if (!missing) {
                if (best) {
                    total_cands = best->len;
                    pos_idx = 0;
                    if (has_after) {
                        size_t lo = 0, hi = best->len;
                        while (lo < hi) {
                            size_t mid = lo + (hi - lo) / 2;
                            if (cp_cmp(g->nodes[best->node_idxs[mid]].id, after_id) <= 0) lo = mid + 1;
                            else hi = mid;
                        }
                        pos_idx = lo;
                    }
                } else {
                    pos_idx = i;
                }
                for (; pos_idx < total_cands && found < limit; pos_idx++) {
                    graph_node_t *nd;
                    int ok;
                    int bi;
                    nd = best ? &g->nodes[best->node_idxs[pos_idx]] : &g->nodes[pos_idx];
                    if (has_pin && cp_cmp(nd->id, pin) > 0) break;
                    ok = 1;
                    for (bi = 0; bi < 8; bi++) {
                        if ((nd->bloom[bi] & qbloom[bi]) != qbloom[bi]) {
                            ok = 0;
                            break;
                        }
                    }
                    if (!ok) continue;
                    for (r = 0; r < req_chars.len; r++) {
                        if (!body_contains(nd, req_chars.data[r])) {
                            ok = 0;
                            break;
                        }
                    }
                    if (ok) {
                        if (!first && cb_push(resp, cp_short(312UL)) != 0) {
                            cb_free(&req_chars);
                            return -1;
                        }
                        if (cb_push(resp, cp_short(617UL)) != 0 ||
                            cb_push(resp, nd->id) != 0 ||
                            dc_write_string(nd->body, nd->body_len, resp) != 0 ||
                            cb_push(resp, cp_short(618UL)) != 0) {
                            cb_free(&req_chars);
                            return -1;
                        }
                        first = 0;
                        found++;
                    }
                }
            }
        }
        cb_free(&req_chars);
        return cb_push(resp, cp_short(311UL));
    }
    return -1;
}
