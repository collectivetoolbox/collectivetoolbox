#include "compat.h"
#include "vmem.h"
#include "dctf.h"
#include "graph.h"
#define px_wbuf_t struct px_wbuf
#define px_fst_t struct px_fst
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
 * p_xwm.c -- `dc-xwm`: 16-bit Research UNIX V4/V5 streaming decomposition
 * resolver (`rsrc`) and `O(1)`-RAM Dc-WASM node/file expander pass (`xws`).
 */

extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_add();

struct px_wbuf {
    C_FILE *wb_fp;
    char wb_buf[256];
    int wb_len;
};

struct px_fst {
    vmem_t fs_vm;
    gnit_t fs_it;
};

int px_atoi(s)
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

int px_mkpt(wdir, leaf, out)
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

int px_gdet(g)
graph_t *g;
{
    vm_det(&g->gp_nod);
    vm_det(&g->gp_bod);
    vm_det(&g->gp_bblk);
    vm_det(&g->gp_sup);
    vm_det(&g->gp_ctx);
    return 0;
}

int px_rpin(path, out_pin, out_has)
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

int px_wfls(wb)
px_wbuf_t *wb;
{
    int n;
    if (wb->wb_len <= 0) return 0;
    n = c_write(wb->wb_fp, wb->wb_buf, wb->wb_len);
    if (n != wb->wb_len) return -1;
    wb->wb_len = 0;
    return 0;
}

int px_wput(wb, c)
px_wbuf_t *wb;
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
        if (px_wfls(wb) != 0) return -1;
    }
    c_mcpy(wb->wb_buf + wb->wb_len, sbuf, tmp.len);
    wb->wb_len = wb->wb_len + tmp.len;
    return 0;
}

int px_wspl(wb, bb, closer)
px_wbuf_t *wb;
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
            if (px_wput(wb, &esc) != 0) return -1;
        }
        if (px_wput(wb, &c) != 0) return -1;
    }
    return 0;
}

int px_xit(g, it, pin, wb, stack, depth, top)
graph_t *g;
gnit_t *it;
cp_t *pin;
px_wbuf_t *wb;
cp_t *stack;
int depth;
int top;
{
    int px_xnod();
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
            if (px_wput(wb, &cur) != 0) return -1;
            if (cp_is_short(&cur, &n)) {
                if (n == 255 && qn > 0) {
                    if (px_wput(wb, &q[0]) != 0) return -1;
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
                if (px_wput(wb, &cur) != 0) return -1;
            } else if (cp_is_short(&cur, &n) && (n == 255 || n == 2239)) {
                if (px_wput(wb, &cur) != 0) return -1;
                if (qn > 0) {
                    if (px_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                }
            } else if (cp_isys(&cur)) {
                bb_init(&sbb);
                if (grp_gstr(g, &cur, pin, &sbb, &is_bare) == 0) {
                    r = px_wspl(wb, &sbb, 271);
                    bb_free(&sbb);
                    if (r != 0) return -1;
                } else {
                    bb_free(&sbb);
                    if (px_wput(wb, &cur) != 0) return -1;
                }
            } else {
                if (px_wput(wb, &cur) != 0) return -1;
            }
            continue;
        }

        if (in_lit) {
            if (cp_is_short(&cur, &n) && n == 261) {
                in_lit = 0;
                lit_atm = 0;
                if (px_wput(wb, &cur) != 0) return -1;
            } else if (cp_is_short(&cur, &n) && (n == 255 || n == 2239)) {
                if (px_wput(wb, &cur) != 0) return -1;
                if (qn > 0) {
                    if (px_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                }
            } else if (!lit_atm && cp_isys(&cur)) {
                bb_init(&sbb);
                is_bare = 0;
                if (grp_gstr(g, &cur, pin, &sbb, &is_bare) == 0 && is_bare) {
                    r = px_wspl(wb, &sbb, 261);
                    bb_free(&sbb);
                    if (r != 0) return -1;
                } else {
                    bb_free(&sbb);
                    if (px_wput(wb, &cur) != 0) return -1;
                }
            } else {
                if (px_wput(wb, &cur) != 0) return -1;
            }
            continue;
        }

        if (cp_is_short(&cur, &n)) {
            if (n == 2239 || n == 255) {
                if (px_wput(wb, &cur) != 0) return -1;
                if (qn > 0) {
                    if (px_wput(wb, &q[0]) != 0) return -1;
                    for (r = 0; r + 1 < qn; r++) cp_copy(&q[r], &q[r + 1]);
                    qn--;
                }
                continue;
            }
            if (n == 246 || n == 247) {
                cmt_cls = 248;
                if (px_wput(wb, &cur) != 0) return -1;
                continue;
            }
            if (n == 249 || n == 250) {
                cmt_cls = 251;
                blk_dep = 1;
                if (px_wput(wb, &cur) != 0) return -1;
                continue;
            }
            if (n == 270) {
                if (px_wput(wb, &cur) != 0) return -1;
                in_id = 1;
                if (qn > 0 && cp_is_fmt(&q[0], C_NULL)) {
                    if (px_wput(wb, &q[0]) != 0) return -1;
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
                        if (px_wput(wb, &cur) != 0) return -1;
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
                if (px_wput(wb, &cur) != 0) return -1;
                if (qn >= 2 && cp_is_short(&q[0], &n2) && n2 == 262 &&
                    cp_is_short(&q[1], &n3) && n3 == 280) {
                    continue;
                }
                in_lit = 1;
                lit_atm = 0;
                if (qn > 0 && cp_is_short(&q[0], &n2) && n2 == 640) {
                    lit_atm = 1;
                    if (px_wput(wb, &q[0]) != 0) return -1;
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
                        if (px_wput(wb, &cur) != 0) return -1;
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
            if (px_xnod(g, &rid, pin, wb, stack, depth, 0) != 0) return -1;
        } else {
            if (px_wput(wb, &cur) != 0) return -1;
        }
    }
    return 0;
}

int px_xnod(g, val_id, pin, wb, stack, depth, top)
graph_t *g;
cp_t *val_id;
cp_t *pin;
px_wbuf_t *wb;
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
    rc = px_xit(g, it, pin, wb, stack, depth + 1, top);
    c_free(it);
    return rc;
}

int px_xfil(g, in_path, pin, wb)
graph_t *g;
char *in_path;
cp_t *pin;
px_wbuf_t *wb;
{
    C_FILE *c_open();
    char *c_calloc();
    C_FILE *fp;
    px_fst_t *fs;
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
    rc = px_xit(g, &fs->fs_it, pin, wb, stack, 0, 1);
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
    int rc;
    int has_pin;
    char ipth[128];
    graph_t g;
    cp_t pin;
    cp_t *limp;
    cp_t subj;
    cp_t val_id;
    cp_t stack[34];
    px_wbuf_t wb;

    if (argc < 7) {
        c_eputs("usage: dc-xwm <rsrc|xws> <wdir> <ram_kb> <src> <pin> <out>\n");
        return c_exit(1);
    }
    cmd = argv[1];
    wdir = argv[2];
    ram_kb = px_atoi(argv[3]);
    vm_cfg(wdir, ram_kb);
    px_mkpt(wdir, "g.idx", ipth);

    if (grp_open(&g, ipth) != 0) {
        c_eputs("dc-xwm: cannot open graph index\n");
        return c_exit(1);
    }

    if (c_scmp(cmd, "rsrc") == 0) {
        if (px_rpin(argv[5], &pin, &has_pin) != 0) {
            px_gdet(&g);
            return c_exit(1);
        }
        if (argv[4][0] == 'f') cp_fmt(px_atoi(argv[4] + 1), &subj);
        else if (argv[4][0] == 's') cp_short(px_atoi(argv[4] + 1), &subj);
        else { px_gdet(&g); return c_exit(1); }
        limp = has_pin ? &pin : (g.gp_hwm ? &g.gp_wm : C_NULL);
        if (grp_rsrc(&g, &subj, limp, &val_id) != 0) {
            px_gdet(&g);
            return c_exit(1);
        }
        wb.wb_fp = c_open(argv[6], "wb");
        wb.wb_len = 0;
        if (!wb.wb_fp) { px_gdet(&g); return c_exit(1); }
        rc = px_xnod(&g, &val_id, limp, &wb, stack, 0, 1);
        if (rc == 0) rc = px_wfls(&wb);
        c_close(wb.wb_fp);
        px_gdet(&g);
        return c_exit((rc == 0) ? 0 : 1);
    }

    if (c_scmp(cmd, "xws") == 0) {
        if (px_rpin(argv[5], &pin, &has_pin) != 0) {
            px_gdet(&g);
            return c_exit(1);
        }
        limp = has_pin ? &pin : (g.gp_hwm ? &g.gp_wm : C_NULL);
        wb.wb_fp = c_open(argv[6], "wb");
        wb.wb_len = 0;
        if (!wb.wb_fp) { px_gdet(&g); return c_exit(1); }
        rc = px_xfil(&g, argv[4], limp, &wb);
        if (rc == 0) rc = px_wfls(&wb);
        c_close(wb.wb_fp);
        px_gdet(&g);
        return c_exit((rc == 0) ? 0 : 1);
    }

    px_gdet(&g);
    return c_exit(1);
}
