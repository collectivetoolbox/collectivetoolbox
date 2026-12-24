#define DC_GRAPH_H 1
#define graph_node_t struct dc_gnod
#define occ_entry_t struct dc_occ
#define graph_t struct dc_grp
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
 * Pure pre-ANSI K&R C (requires compat.h and dctf.h included before this file).
 * Public names are unique in their first 8 characters.
 */

struct dc_gnod {
    cp_t id;
    cp_t *body;
    int blen;
    char bloom[8]; /* 64-bit occurrence filter for fast 1961 search */
    int inact;
};

struct dc_occ {
    cp_t ch;
    int hhi;
    int hlo;
    int *nidxs;
    int olen;
    int ocap;
    struct dc_occ *onext;
};

struct dc_grp {
    graph_node_t *nodes;
    int count;
    int cap;
    cp_t wm;
    int has_wm;
    int sorted;
    occ_entry_t **obucks;
    int onbucks;
};

extern int grp_init();
extern int grp_free();
extern int grp_load();
extern int grp_fin();   /* sort by ID and compute inactive set */

/* Look up node by exact ID (pointer-returning: declare at function scope for V4).
 *   graph_node_t *grp_find();
 */

/* Resolve source value node for subject S (trying properties 611, 571, 614). */
extern int grp_rsrc();

/* Expand Wasm source node recursively (splicing System IDs, rejecting cycles). */
extern int grp_exwm();

/* Expand an inline Wasm source sequence recursively (splicing System IDs). */
extern int grp_exws();

/* Handle raw graph request starting with 1961 (with optional 1938 641 P prefix).
 * Returns 0 on success with response written to `resp`, -1 if not handled/error.
 */
extern int grp_qry();
