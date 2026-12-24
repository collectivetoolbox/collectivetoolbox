#define DC_HOST_H 1
#define memo_entry_t struct dc_memo
#define dc_host_t struct dc_host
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
 * Dc document execution host built on vendored wasmrt.
 * Pure pre-ANSI K&R C header (requires compat.h, dctf.h, graph.h, wasm_asm.h).
 */

struct dc_memo {
    char mk_kind; /* 1 = 1939-query, 2 = 1940-sub */
    int mk_hash;
    char *mk_a;
    int mk_alen;
    char *mk_b;
    int mk_blen;
    char *mk_val;
    int mk_vlen;
    struct dc_memo *mk_next;
};

struct dc_host {
    graph_t *h_grp;
    int h_verb;           /* --trace / -v */
    int h_inter;          /* --interactive: prompt user for host requests */
    int h_noaq;           /* disable bootstrapping 1939 active query */
    int h_mdep;           /* max nested module execution depth */
    int h_mstp;           /* safety cap on step() calls per module */

    int h_hasda;
    bytebuf_t h_dans;

    char *h_dkern;
    char *h_ddoc;

    bytebuf_t h_aqwasm;
    char *h_aqmod;
    int h_aqok;
    int h_aqfail;
    int h_aqbld;
    int h_depth;
    int h_tstep;
    int h_tyld;

    memo_entry_t **h_mbuck;
    int h_mnbuck;
    int h_mhit;
    int h_mmiss;
};

extern int hst_init();
extern int hst_free();
extern int hst_rws();
extern int hst_rwb();
extern int hst_eaq();
extern int hst_rdoc();
extern int h_rmod();
extern int h_mfree();
extern int h_mlook();
extern int h_mins();
extern int wa_asm();
