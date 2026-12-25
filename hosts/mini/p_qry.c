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
 * p_qry.c -- `dc-qry`: 16-bit Research UNIX V4/V5 `Dc 1961` direct raw
 * System-graph query pass (`< 41 KiB`).
 */

int pq_atoi(s)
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

int pq_mkpt(wdir, leaf, out)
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

int pq_gdet(g)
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
    char *wdir;
    int ram_kb;
    int rc;
    int chunk;
    char ipth[128];
    char buf[256];
    graph_t g;
    C_FILE *fp;
    bytebuf_t rbb;
    bytebuf_t obb;

    if (argc < 6 || c_scmp(argv[1], "qry") != 0) {
        c_eputs("usage: dc-qry qry <wdir> <ram_kb> <req_f> <rep_f>\n");
        return c_exit(1);
    }
    wdir = argv[2];
    ram_kb = pq_atoi(argv[3]);
    vm_cfg(wdir, ram_kb);
    pq_mkpt(wdir, "g.idx", ipth);

    if (grp_open(&g, ipth) != 0) {
        c_eputs("dc-qry: cannot open graph index\n");
        return c_exit(1);
    }
    fp = c_open(argv[4], "rb");
    if (!fp) { pq_gdet(&g); return c_exit(1); }
    bb_init(&rbb);
    bb_init(&obb);
    while ((chunk = c_read(fp, buf, 256)) > 0) {
        if (bb_app(&rbb, buf, chunk) != 0) {
            c_close(fp);
            bb_free(&rbb);
            pq_gdet(&g);
            return c_exit(1);
        }
    }
    c_close(fp);
    rc = grp_qbyt(&g, rbb.data, rbb.len, &obb);
    bb_free(&rbb);
    if (rc != 0) {
        bb_free(&obb);
        pq_gdet(&g);
        return c_exit(1);
    }
    fp = c_open(argv[5], "wb");
    if (!fp || (obb.len > 0 && c_write(fp, obb.data, obb.len) != obb.len)) {
        if (fp) c_close(fp);
        bb_free(&obb);
        pq_gdet(&g);
        return c_exit(1);
    }
    c_close(fp);
    bb_free(&obb);
    pq_gdet(&g);
    return c_exit(0);
}
