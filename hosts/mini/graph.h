#ifndef DC_GRAPH_H
#define DC_GRAPH_H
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


/* Collective Toolbox (.ctbnbdl v3) graph reader and raw query engine. */

#include "dctf.h"

typedef struct {
    cp_t id;
    cp_t *body;
    size_t body_len;
    unsigned char bloom[8]; /* 64-bit occurrence filter for fast 1961 search */
    int inactive;
} graph_node_t;

typedef struct occ_entry {
    cp_t ch;
    unsigned long hash;
    size_t *node_idxs;
    size_t len;
    size_t cap;
    struct occ_entry *next;
} occ_entry_t;

typedef struct {
    graph_node_t *nodes;
    size_t count;
    size_t cap;
    cp_t watermark;
    int has_watermark;
    int sorted;
    occ_entry_t **occ_buckets;
    size_t occ_nbuckets;
} graph_t;

int graph_init();
int graph_free();
int graph_load_file();
int graph_finalize(); /* sort by ID and compute inactive set */

/* Look up node by exact ID (returns NULL if missing or after pin). */
graph_node_t *graph_find();

/* Resolve source value node for subject S (trying properties 611, 571, 614). */
int graph_resolve_source();

/* Expand Wasm source node recursively (splicing System IDs, rejecting cycles). */
int graph_expand_wasm();

/* Expand an inline Wasm source sequence recursively (splicing System IDs, rejecting cycles). */
int graph_expand_wasm_seq();

/* Handle raw graph request starting with 1961 (with optional 1938 641 P prefix).
 * Returns 0 on success with response written to `resp`, -1 if not handled/error.
 */
int graph_handle_raw_query();

#endif
