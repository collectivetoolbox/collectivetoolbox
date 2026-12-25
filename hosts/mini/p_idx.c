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
 * p_idx.c -- `dc-idx`: 16-bit Research UNIX V4/V5 System-graph indexer,
 * watermark reader, raw node extractor, and destructor pass (`< 40 KiB`).
 */

extern int wn_copy();
extern int wn_u32i();
extern int wn_eqz();
extern int wn_add();
extern int wn_sub();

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
    C_FILE *fp;

    if (argc < 4) {
        c_eputs("usage: dc-idx <init|free|wm|node> <wdir> <ram_kb> ...\n");
        return c_exit(1);
    }
    cmd = argv[1];
    wdir = argv[2];
    ram_kb = pi_atoi(argv[3]);
    vm_cfg(wdir, ram_kb);
    pi_mkpt(wdir, "g.idx", ipth);

    if (c_scmp(cmd, "init") == 0) {
        if (argc < 6) return c_exit(1);
        verb = pi_atoi(argv[4]);
        grp_init(&g);
        for (i = 5; i < argc; i++) {
            if (c_scmp(argv[i], "-l") == 0 && i + 1 < argc) {
                if (grp_llst(&g, argv[++i], verb) != 0) {
                    grp_free(&g);
                    return c_exit(1);
                }
            } else {
                if (grp_load(&g, argv[i], verb) != 0) {
                    grp_free(&g);
                    return c_exit(1);
                }
            }
        }
        if (grp_done(&g) != 0 || grp_save(&g, ipth) != 0) {
            grp_free(&g);
            return c_exit(1);
        }
        return c_exit(0);
    }

    if (grp_open(&g, ipth) != 0) {
        c_eputs("dc-idx: cannot open graph index\n");
        return c_exit(1);
    }

    if (c_scmp(cmd, "free") == 0) {
        grp_free(&g);
        c_unl(ipth);
        return c_exit(0);
    }

    if (c_scmp(cmd, "wm") == 0) {
        if (argc < 5) { pi_gdet(&g); return c_exit(1); }
        grp_gwm(&g, &wm);
        fp = c_open(argv[4], "wb");
        if (!fp || c_write(fp, wm.b, 16) != 16) {
            if (fp) c_close(fp);
            pi_gdet(&g);
            return c_exit(1);
        }
        c_close(fp);
        pi_gdet(&g);
        return c_exit(0);
    }

    if (c_scmp(cmd, "node") == 0) {
        if (argc < 6 || pi_pdec(argv[4], &nid) != 0 ||
            !grp_fnd4(&g, &nid, C_NULL, C_NULL, rec)) {
            pi_gdet(&g);
            return c_exit(1);
        }
        fp = c_open(argv[5], "wb");
        if (!fp) { pi_gdet(&g); return c_exit(1); }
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
                return c_exit(1);
            }
            wn_u32i(c4, chunk, 4);
            wn_add(cur4, cur4, c4, 4);
            wn_sub(rem4, rem4, c4, 4);
        }
        c_close(fp);
        pi_gdet(&g);
        return c_exit(0);
    }

    pi_gdet(&g);
    return c_exit(1);
}
