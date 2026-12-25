#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
#define pi_wbuf_t struct pi_wbuf
#define pi_fst_t struct pi_fst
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
 * p_idx.c -- `dc-idx`: 16-bit Research UNIX V4/V5 System-graph indexer,
 * `Dc 1961` query server, and streaming Dc-WASM node/file expander pass.
 *
 * Invoked by `dc-exec` (`p_sup.c`) via `c_run` (`fork` + `execv` + `wait`)
 * so graph indexing and querying live in their own `< 36 KiB` PDP-11 address
 * space, sharing the persistent disk-backed index `<wdir>/g.idx` + `v*_*`
 * shards in `O(1)` (`grp_save` / `grp_open`).
 */

extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_eqz();
extern int wn_add();
extern int wn_sub();

struct pi_wbuf {
    C_FILE *wb_fp;
    char wb_buf[256];
    int wb_len;
};

struct pi_fst {
    vmem_t fs_vm;
    gnit_t fs_it;
};

/* pi_atoi: parse non-negative decimal string `s` into native `int`. */
int pi_atoi(s)
char *s;
{
    int v;
    v = 0;
    while (*s >= '0' && *s <= '9') {
        v = v * 10 + (*s - '0');
        s++;
    }
    return v;
}

/* pi_pdec: parse optional `'l'` + decimal digits into 128-bit `cp_t` `val`. */
int pi_pdec(s, val)
char *s;
cp_t *val;
{
    int d;
    int carry;
    int i;
    int cur;
    cp_zero(val);
    if (*s == 'l' || *s == 'L') s++;
    if (*s < '0' || *s > '9') return -1;
    while (*s >= '0' && *s <= '9') {
        d = *s - '0';
        carry = d;
        for (i = 0; i < 16; i++) {
            cur = (val->b[i] & 0377) * 10 + carry;
            val->b[i] = cur & 0377;
            carry = cur >> 8;
        }
        s++;
    }
    return (*s == 0) ? 0 : -1;
}

/* pi_mkpt: build `<wdir>/<leaf>` into `out` (`<= 14`-char leaf for V4/V5). */
int pi_mkpt(wdir, leaf, out)
char *wdir;
char *leaf;
char *out;
{
    int p;
    int i;
    p = 0;
    if (wdir && wdir[0]) {
        for (i = 0; wdir[i] && p < 96; i++) out[p++] = wdir[i];
        if (p > 0 && out[p - 1] != '/') out[p++] = '/';
    }
    for (i = 0; leaf[i] && p < 120; i++) out[p++] = leaf[i];
    out[p] = 0;
    return 0;
}

/* pi_gdet: detach `g`'s 5 `vmem_t` arenas without deleting their disk shards. */
int pi_gdet(g)
graph_t *g;
{
    vm_det(&g->gp_nod);
    vm_det(&g->gp_bod);
    vm_det(&g->gp_bblk);
    vm_det(&g->gp_sup);
    vm_det(&g->gp_ctx);
    return 0;
}

/* pi_rpin: load optional 16-byte raw `cp_t` pin from `path` (`"-"` = none). */
int pi_rpin(path, out_pin, out_has)
char *path;
cp_t *out_pin;
int *out_has;
{
    C_FILE *c_open();
    C_FILE *fp;
    *out_has = 0;
    cp_zero(out_pin);
    if (!path || c_scmp(path, "-") == 0) return 0;
    fp = c_open(path, "rb");
    if (!fp) return -1;
    if (c_read(fp, out_pin->b, 16) != 16) {
        c_close(fp);
        return -1;
    }
    c_close(fp);
    *out_has = 1;
    return 0;
}

/* pi_wfls: flush buffered bytes in `wb` to `wb->wb_fp`. */
int pi_wfls(wb)
pi_wbuf_t *wb;
{
    int n;
    if (wb->wb_len <= 0) return 0;
    n = c_write(wb->wb_fp, wb->wb_buf, wb->wb_len);
    if (n != wb->wb_len) return -1;
    wb->wb_len = 0;
    return 0;
}

/* pi_wput: encode 1 `cp_t` `c` as `DcTF` into buffered writer `wb`. */
int pi_wput(wb, c)
pi_wbuf_t *wb;
cp_t *c;
{
    char *c_mcpy();
    bytebuf_t tmp;
    char sbuf[24];
    tmp.data = sbuf;
    tmp.len = 0;
    tmp.cap = 24;
    if (dt_enc1(c, &tmp) != 0) return -1;
    if (wb->wb_len + tmp.len > 256) {
        if (pi_wfls(wb) != 0) return -1;
    }
    c_mcpy(wb->wb_buf + wb->wb_len, sbuf, tmp.len);
    wb->wb_len = wb->wb_len + tmp.len;
    return 0;
}

/* pi_wspl: decode `DcTF` bytes in `bb` into `wb`, escaping `closer`/`255`/`2239`. */
int pi_wspl(wb, bb, closer)
pi_wbuf_t *wb;
bytebuf_t *bb;
int closer;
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
            (sn == closer || sn == 255 || sn == 2239)) {
            if (pi_wput(wb, &esc) != 0) return -1;
        }
        if (pi_wput(wb, &c) != 0) return -1;
    }
    return 0;
}

/*
 * pi_xit: stream-expand tokens from `gnit_t *it` into `wb` at `pin`, using a
 * 3-token lookahead window so `O(1)` heap/stack RAM handles >126k-token nodes!
 */
int pi_xit(g, it, pin, wb, stack, depth, top)
graph_t *g;
gnit_t *it;
cp_t *pin;
pi_wbuf_t *wb;
cp_t *stack;
int depth;
int top;
{
    int pi_xnod();
    cp_t q[4];
    int qn;
    int eof;
    int r;
    int n;
    int n2;
    int n3;
    int td;
    int cmt_cls;
    int blk_dep;
    int in_id;
    int in_lit;
    int lit_atm;
    int strip_end;
    int is_bare;
    cp_t cur;
    cp_t rid;
    bytebuf_t sbb;

    qn = 0;
    eof = 0;
    while (qn < 4 && !eof) {
        r = grp_nnxt(it, &q[qn]);
        if (r < 0) return -1;
        if (r == 0) eof = 1;
        else qn++;
    }

    strip_end = 0;
    if (!top && qn > 0 && cp_is_short(&q[0], &n) && n == 1927) {
        /* Shift off leading `Dc 1927` when splicing helper node; drop trailing `1928`. */
        for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
        qn--;
        if (!eof) {
            r = grp_nnxt(it, &q[qn]);
            if (r < 0) return -1;
            if (r == 0) eof = 1;
            else qn++;
        }
        strip_end = 1;
    }

    cmt_cls = 0;
    blk_dep = 0;
    in_id = 0;
    in_lit = 0;
    lit_atm = 0;

    while (qn > 0) {
        /* Refill 4-token lookahead window */
        while (qn < 4 && !eof) {
            r = grp_nnxt(it, &q[qn]);
            if (r < 0) return -1;
            if (r == 0) eof = 1;
            else qn++;
        }
        if (strip_end && qn == 1 && eof &&
            cp_is_short(&q[0], &n) && n == 1928) {
            break;
        }
        cp_copy(&cur, &q[0]);
        for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
        qn--;
        while (qn < 4 && !eof) {
            r = grp_nnxt(it, &q[qn]);
            if (r < 0) return -1;
            if (r == 0) eof = 1;
            else qn++;
        }

        if (cmt_cls != 0) {
            if (pi_wput(wb, &cur) != 0) return -1;
            if (cp_is_short(&cur, &n)) {
                if (n == 255 && qn > 0) {
                    if (pi_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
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
            if (cp_is_short(&cur, &n) && n == 271) {
                in_id = 0;
                if (pi_wput(wb, &cur) != 0) return -1;
            } else if (cp_is_short(&cur, &n) && (n == 255 || n == 2239)) {
                if (pi_wput(wb, &cur) != 0) return -1;
                if (qn > 0) {
                    if (pi_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                }
            } else if (cp_isys(&cur)) {
                bb_init(&sbb);
                if (grp_gstr(g, &cur, pin, &sbb, &is_bare) == 0) {
                    r = pi_wspl(wb, &sbb, 271);
                    bb_free(&sbb);
                    if (r != 0) return -1;
                } else {
                    bb_free(&sbb);
                    if (pi_wput(wb, &cur) != 0) return -1;
                }
            } else {
                if (pi_wput(wb, &cur) != 0) return -1;
            }
            continue;
        }

        if (in_lit) {
            if (cp_is_short(&cur, &n) && n == 261) {
                in_lit = 0;
                lit_atm = 0;
                if (pi_wput(wb, &cur) != 0) return -1;
            } else if (cp_is_short(&cur, &n) && (n == 255 || n == 2239)) {
                if (pi_wput(wb, &cur) != 0) return -1;
                if (qn > 0) {
                    if (pi_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                }
            } else if (!lit_atm && cp_isys(&cur)) {
                bb_init(&sbb);
                is_bare = 0;
                if (grp_gstr(g, &cur, pin, &sbb, &is_bare) == 0 && is_bare) {
                    r = pi_wspl(wb, &sbb, 261);
                    bb_free(&sbb);
                    if (r != 0) return -1;
                } else {
                    bb_free(&sbb);
                    if (pi_wput(wb, &cur) != 0) return -1;
                }
            } else {
                if (pi_wput(wb, &cur) != 0) return -1;
            }
            continue;
        }

        if (cp_is_short(&cur, &n)) {
            if (n == 2239 || n == 255) {
                if (pi_wput(wb, &cur) != 0) return -1;
                if (qn > 0) {
                    if (pi_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                }
                continue;
            }
            if (n == 246 || n == 247) {
                cmt_cls = 248;
                if (pi_wput(wb, &cur) != 0) return -1;
                continue;
            }
            if (n == 249 || n == 250) {
                cmt_cls = 251;
                blk_dep = 1;
                if (pi_wput(wb, &cur) != 0) return -1;
                continue;
            }
            if (n == 270) {
                if (pi_wput(wb, &cur) != 0) return -1;
                in_id = 1;
                if (qn > 0 && cp_is_fmt(&q[0], C_NULL)) {
                    if (pi_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                } else if (qn > 0 && cp_is_short(&q[0], &n2) && n2 == 262) {
                    td = 0;
                    while (qn > 0) {
                        cp_copy(&cur, &q[0]);
                        for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                        qn--;
                        while (qn < 4 && !eof) {
                            r = grp_nnxt(it, &q[qn]);
                            if (r < 0) return -1;
                            if (r == 0) eof = 1;
                            else qn++;
                        }
                        if (pi_wput(wb, &cur) != 0) return -1;
                        if (cp_is_short(&cur, &n3)) {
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
                if (pi_wput(wb, &cur) != 0) return -1;
                if (qn >= 2 && cp_is_short(&q[0], &n2) && n2 == 262 &&
                    cp_is_short(&q[1], &n3) && n3 == 280) {
                    continue;
                }
                in_lit = 1;
                lit_atm = 0;
                if (qn > 0 && cp_is_short(&q[0], &n2) && n2 == 640) {
                    lit_atm = 1;
                    if (pi_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                } else if (qn >= 2 && cp_is_short(&q[0], &n2) && n2 == 262) {
                    if (cp_is_short(&q[1], &n3) && n3 == 640) lit_atm = 1;
                    td = 0;
                    while (qn > 0) {
                        cp_copy(&cur, &q[0]);
                        for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                        qn--;
                        while (qn < 4 && !eof) {
                            r = grp_nnxt(it, &q[qn]);
                            if (r < 0) return -1;
                            if (r == 0) eof = 1;
                            else qn++;
                        }
                        if (pi_wput(wb, &cur) != 0) return -1;
                        if (cp_is_short(&cur, &n3)) {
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

        if (cp_isys(&cur) && grp_rlat(g, &cur, pin, &rid) == 0 &&
            grp_fnd4(g, &rid, pin, C_NULL, C_NULL)) {
            if (pi_xnod(g, &rid, pin, wb, stack, depth, 0) != 0) return -1;
        } else {
            if (pi_wput(wb, &cur) != 0) return -1;
        }
    }
    return 0;
}

/* pi_xnod: heap-allocate a `gnit_t` for `val_id` and stream-expand into `wb`. */
int pi_xnod(g, val_id, pin, wb, stack, depth, top)
graph_t *g;
cp_t *val_id;
cp_t *pin;
pi_wbuf_t *wb;
cp_t *stack;
int depth;
int top;
{
    char *c_calloc();
    int s;
    int rc;
    cp_t rid;
    char rec[32];
    gnit_t *it;

    if (depth > 32) return -1;
    if (grp_rlat(g, val_id, pin, &rid) != 0) return -1;
    for (s = 0; s < depth; s++) {
        if (cp_eq(&stack[s], &rid)) return -1;
    }
    if (!grp_fnd4(g, &rid, pin, C_NULL, rec)) return -1;
    it = c_calloc(1, sizeof *it);
    if (!it) return -1;
    grp_nini(it, g, rec + 16, rec + 20);
    cp_copy(&stack[depth], &rid);
    rc = pi_xit(g, it, pin, wb, stack, depth + 1, top);
    c_free(it);
    return rc;
}

/* pi_xfil: stream `DcMixed3` file `in_path` into a temp `vmem_t` & expand to `wb`. */
int pi_xfil(g, in_path, pin, wb)
graph_t *g;
char *in_path;
cp_t *pin;
pi_wbuf_t *wb;
{
    C_FILE *c_open();
    char *c_calloc();
    C_FILE *fp;
    pi_fst_t *fs;
    char buf[256];
    char off4[4];
    char n4[4];
    char end4[4];
    char z4[4];
    cp_t stack[34];
    int nr;
    int sk;
    int rc;

    fp = c_open(in_path, "rb");
    if (!fp) return -1;
    fs = c_calloc(1, sizeof *fs);
    if (!fs) {
        c_close(fp);
        return -1;
    }
    vm_init(&fs->fs_vm);
    wn_zero(off4, 4);
    sk = 1;
    while ((nr = c_read(fp, buf, 256)) > 0) {
        if (sk) {
            sk = 0;
            if (nr >= 21 && dm_skhd(buf, nr) == 21) {
                nr = nr - 21;
                if (nr > 0) {
                    wn_u32i(n4, nr, 4);
                    wn_add(end4, off4, n4, 4);
                    if (vm_grow(&fs->fs_vm, end4) != 0 ||
                        vm_wr(&fs->fs_vm, off4, buf + 21, nr) != 0) {
                        vm_free(&fs->fs_vm);
                        c_free(fs);
                        c_close(fp);
                        return -1;
                    }
                    wn_copy(off4, end4, 4);
                }
                continue;
            }
        }
        wn_u32i(n4, nr, 4);
        wn_add(end4, off4, n4, 4);
        if (vm_grow(&fs->fs_vm, end4) != 0 ||
            vm_wr(&fs->fs_vm, off4, buf, nr) != 0) {
            vm_free(&fs->fs_vm);
            c_free(fs);
            c_close(fp);
            return -1;
        }
        wn_copy(off4, end4, 4);
    }
    c_close(fp);

    wn_zero(z4, 4);
    fs->fs_it.ni_vm = &fs->fs_vm;
    wn_copy(fs->fs_it.ni_cur4, z4, 4);
    wn_copy(fs->fs_it.ni_end4, off4, 4);
    rc = pi_xit(g, &fs->fs_it, pin, wb, stack, 0, 1);
    vm_free(&fs->fs_vm);
    c_free(fs);
    return rc;
}

int main(argc, argv)
int argc;
char **argv;
{
    C_FILE *c_open();
    char *cmd;
    char *wdir;
    int ram_kb;
    int verb;
    int i;
    int rc;
    int has_pin;
    int chunk;
    char ipth[128];
    char rec[32];
    char cur4[4];
    char rem4[4];
    char c4[4];
    char buf[256];
    graph_t g;
    cp_t wm;
    cp_t nid;
    cp_t pin;
    cp_t *limp;
    cp_t subj;
    cp_t val_id;
    cp_t stack[34];
    C_FILE *fp;
    bytebuf_t rbb;
    bytebuf_t obb;
    pi_wbuf_t wb;

    if (argc < 4) {
        c_eputs("usage: dc-idx <init|wm|node|qry|rsrc|xws> <wdir> <ram_kb> ...\n");
        return 1;
    }
    cmd = argv[1];
    wdir = argv[2];
    ram_kb = pi_atoi(argv[3]);
    vm_cfg(wdir, ram_kb);
    pi_mkpt(wdir, "g.idx", ipth);

    if (c_scmp(cmd, "init") == 0) {
        if (argc < 6) return 1;
        verb = pi_atoi(argv[4]);
        grp_init(&g);
        for (i = 5; i < argc; i++) {
            if (c_scmp(argv[i], "-l") == 0 && i + 1 < argc) {
                if (grp_llst(&g, argv[++i], verb) != 0) {
                    grp_free(&g);
                    return 1;
                }
            } else {
                if (grp_load(&g, argv[i], verb) != 0) {
                    grp_free(&g);
                    return 1;
                }
            }
        }
        if (grp_done(&g) != 0 || grp_save(&g, ipth) != 0) {
            grp_free(&g);
            return 1;
        }
        return 0;
    }

    if (grp_open(&g, ipth) != 0) {
        c_eputs("dc-idx: cannot open graph index\n");
        return 1;
    }

    if (c_scmp(cmd, "free") == 0) {
        grp_free(&g);
        c_unl(ipth);
        return 0;
    }

    if (c_scmp(cmd, "wm") == 0) {
        if (argc < 5) { pi_gdet(&g); return 1; }
        grp_gwm(&g, &wm);
        fp = c_open(argv[4], "wb");
        if (!fp || c_write(fp, wm.b, 16) != 16) {
            if (fp) c_close(fp);
            pi_gdet(&g);
            return 1;
        }
        c_close(fp);
        pi_gdet(&g);
        return 0;
    }

    if (c_scmp(cmd, "node") == 0) {
        if (argc < 6 || pi_pdec(argv[4], &nid) != 0 ||
            !grp_fnd4(&g, &nid, C_NULL, C_NULL, rec)) {
            pi_gdet(&g);
            return 1;
        }
        fp = c_open(argv[5], "wb");
        if (!fp) { pi_gdet(&g); return 1; }
        wn_copy(cur4, rec + 16, 4);
        wn_copy(rem4, rec + 20, 4);
        while (!wn_eqz(rem4, 4)) {
            if (rem4[1] == 0 && rem4[2] == 0 && rem4[3] == 0) {
                chunk = rem4[0] & 0377;
            } else {
                chunk = 256;
            }
            if (vm_rd(&g.gp_bod, cur4, buf, chunk) != 0 ||
                c_write(fp, buf, chunk) != chunk) {
                c_close(fp);
                pi_gdet(&g);
                return 1;
            }
            wn_u32i(c4, chunk, 4);
            wn_add(cur4, cur4, c4, 4);
            wn_sub(rem4, rem4, c4, 4);
        }
        c_close(fp);
        pi_gdet(&g);
        return 0;
    }

    if (c_scmp(cmd, "qry") == 0) {
        if (argc < 6) { pi_gdet(&g); return 1; }
        fp = c_open(argv[4], "rb");
        if (!fp) { pi_gdet(&g); return 1; }
        bb_init(&rbb);
        bb_init(&obb);
        while ((chunk = c_read(fp, buf, 256)) > 0) {
            if (bb_app(&rbb, buf, chunk) != 0) {
                c_close(fp);
                bb_free(&rbb);
                pi_gdet(&g);
                return 1;
            }
        }
        c_close(fp);
        rc = grp_qbyt(&g, rbb.data, rbb.len, &obb);
        bb_free(&rbb);
        if (rc != 0) {
            bb_free(&obb);
            pi_gdet(&g);
            return 1;
        }
        fp = c_open(argv[5], "wb");
        if (!fp || (obb.len > 0 && c_write(fp, obb.data, obb.len) != obb.len)) {
            if (fp) c_close(fp);
            bb_free(&obb);
            pi_gdet(&g);
            return 1;
        }
        c_close(fp);
        bb_free(&obb);
        pi_gdet(&g);
        return 0;
    }

    if (c_scmp(cmd, "rsrc") == 0) {
        if (argc < 7 || pi_rpin(argv[5], &pin, &has_pin) != 0) {
            pi_gdet(&g);
            return 1;
        }
        if (argv[4][0] == 'f') cp_fmt(pi_atoi(argv[4] + 1), &subj);
        else if (argv[4][0] == 's') cp_short(pi_atoi(argv[4] + 1), &subj);
        else { pi_gdet(&g); return 1; }
        limp = has_pin ? &pin : (g.gp_hwm ? &g.gp_wm : C_NULL);
        if (grp_rsrc(&g, &subj, limp, &val_id) != 0) {
            pi_gdet(&g);
            return 1;
        }
        wb.wb_fp = c_open(argv[6], "wb");
        wb.wb_len = 0;
        if (!wb.wb_fp) { pi_gdet(&g); return 1; }
        rc = pi_xnod(&g, &val_id, limp, &wb, stack, 0, 1);
        if (rc == 0) rc = pi_wfls(&wb);
        c_close(wb.wb_fp);
        pi_gdet(&g);
        return (rc == 0) ? 0 : 1;
    }

    if (c_scmp(cmd, "xws") == 0) {
        if (argc < 7 || pi_rpin(argv[5], &pin, &has_pin) != 0) {
            pi_gdet(&g);
            return 1;
        }
        limp = has_pin ? &pin : (g.gp_hwm ? &g.gp_wm : C_NULL);
        wb.wb_fp = c_open(argv[6], "wb");
        wb.wb_len = 0;
        if (!wb.wb_fp) { pi_gdet(&g); return 1; }
        rc = pi_xfil(&g, argv[4], limp, &wb);
        if (rc == 0) rc = pi_wfls(&wb);
        c_close(wb.wb_fp);
        pi_gdet(&g);
        return (rc == 0) ? 0 : 1;
    }

    pi_gdet(&g);
    return 1;
}
