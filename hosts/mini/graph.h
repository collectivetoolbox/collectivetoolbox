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

/*
 * struct dc_gnod (graph_node_t):
 * Single node loaded from a `.ctbnbdl` graph bundle.
 *   id    - 128-bit Dc node identifier
 *   body  - heap-allocated array of body codepoints
 *   blen  - number of codepoints in body
 *   bloom - 64-bit occurrence Bloom filter for fast Dc 1961 queries
 *   inact - non-zero if superseded or retracted (Dc 591 / Dc 592)
 */
struct dc_gnod {
    cp_t id;
    cp_t *body;
    int blen;
    char bloom[8];
    int inact;
};

/*
 * struct dc_occ (occ_entry_t):
 * Inverted-index bucket entry mapping one codepoint `ch` to the node indices
 * containing it.
 *   ch    - indexed 128-bit codepoint
 *   hhi   - high half of hash (16-bit safe on PDP-11)
 *   hlo   - low half of hash (16-bit safe on PDP-11)
 *   nidxs - dynamic array of graph node indices containing `ch`
 *   olen  - number of entries in nidxs
 *   ocap  - allocated capacity of nidxs
 *   onext - next entry in hash bucket chain
 */
struct dc_occ {
    cp_t ch;
    int hhi;
    int hlo;
    int *nidxs;
    int olen;
    int ocap;
    struct dc_occ *onext;
};

/*
 * struct dc_grp (graph_t):
 * In-memory graph loaded from one or more `.ctbnbdl` v3/v4 bundles.
 *   nodes   - dynamic array of loaded nodes
 *   count   - number of nodes currently loaded
 *   cap     - allocated capacity of nodes
 *   wm      - watermark codepoint (highest node ID / pin)
 *   has_wm  - non-zero when wm is valid
 *   sorted  - non-zero after grp_done() sorts nodes by ID
 *   obucks  - hash bucket array for occurrence index
 *   onbucks - number of buckets in obucks
 */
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

/*
 * Graph lifecycle and query API (7-char PDP-11 /bin/ld unique names):
 *   grp_init() - initialize empty graph_t
 *   grp_free() - free nodes and occurrence index
 *   grp_load() - append nodes from a `.ctbnbdl` bundle file
 *   grp_done() - sort nodes by ID, compute inactive set, build occ index
 *   grp_find() - binary-search node by ID (pointer-returning; declare locally on V4)
 *   grp_rsrc() - resolve source value node for subject S (props 611, 571, 614)
 *   grp_xwm()  - recursively expand Wasm source node (splicing System IDs)
 *   grp_xws()  - recursively expand inline Wasm source codepoint sequence
 *   grp_qry()  - handle raw graph query starting with Dc 1961
 *   grp_gwm()  - copy graph watermark codepoint to out cp_t
 */
extern int grp_init();
extern int grp_free();
extern int grp_load();
extern int grp_done();
extern int grp_rsrc();
extern int grp_xwm();
extern int grp_xws();
extern int grp_qry();
