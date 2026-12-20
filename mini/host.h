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

#ifndef DC_HOST_H
#define DC_HOST_H

/* Dc document execution host built on vendored wasmrt. */

#include "dctf.h"
#include "graph.h"

typedef struct memo_entry {
    unsigned char kind; /* 1 = 1939-query, 2 = 1940-sub */
    unsigned long hash;
    unsigned char *a;
    size_t a_len;
    unsigned char *b;
    size_t b_len;
    unsigned char *val;
    size_t val_len;
    struct memo_entry *next;
} memo_entry_t;

typedef struct {
    const graph_t *graph;
    int verbose;          /* --trace / -v */
    int interactive;      /* --interactive: prompt user for host requests */
    int no_active_query;  /* disable bootstrapping 1939 active query */
    int max_depth;        /* max nested module execution depth */
    int max_steps;        /* safety cap on step() calls per module */

    /* Optional CLI answer to return for unknown/custom host requests */
    int has_default_answer;
    bytebuf_t default_answer;

    /* Optional path to dump assembled kernel Wasm binary */
    const char *dump_kernel_wasm;
    const char *dump_doc_wasm;

    /* Cached 1939 active query program Wasm binary and parsed module */
    bytebuf_t active_query_wasm;
    void *active_query_mod;
    int active_query_ready;
    int active_query_failed;
    int building_active_query;
    int depth;
    unsigned long total_steps;
    unsigned long total_yields;

    /* Memoization cache for immutable 1939-query and 1940-sub calls */
    memo_entry_t **memo_buckets;
    size_t memo_nbuckets;
    unsigned long memo_hits;
    unsigned long memo_misses;
} dc_host_t;

void host_init(dc_host_t *h, const graph_t *g);
void host_free(dc_host_t *h);

/* Assemble and execute a Dc Wasm source module with given input bytes. */
int host_run_wasm_source(dc_host_t *h,
                         const char *label,
                         const cp_t *src, size_t src_len,
                         const unsigned char *in_bytes, size_t in_len,
                         bytebuf_t *out_bytes);

/* Execute an already-assembled Wasm binary module with given input bytes. */
int host_run_wasm_binary(dc_host_t *h,
                         const char *label,
                         const unsigned char *wasm_bytes, size_t wasm_len,
                         unsigned long data_end,
                         const unsigned char *in_bytes, size_t in_len,
                         bytebuf_t *out_bytes);

/* Bootstrap the 1939 active query program from f1683, f1680, f1684, f1681. */
int host_ensure_active_query(dc_host_t *h);

/* Run kernel (1936) on a document (raw DcTF bytes), returning the greeting/output. */
int host_run_document(dc_host_t *h,
                      const unsigned char *doc_bytes, size_t doc_len,
                      const unsigned char *doc_input, size_t doc_input_len,
                      bytebuf_t *doc_output);

#endif
