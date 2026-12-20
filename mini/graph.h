#ifndef DC_GRAPH_H
#define DC_GRAPH_H

/* Collective Toolbox (.ctbnbdl v3) graph reader and raw query engine. */

#include "dctf.h"

typedef struct {
    cp_t id;
    cp_t *body;
    size_t body_len;
    unsigned char bloom[8]; /* 64-bit occurrence filter for fast 1961 search */
    int inactive;
} graph_node_t;

typedef struct {
    graph_node_t *nodes;
    size_t count;
    size_t cap;
    cp_t watermark;
    int has_watermark;
    int sorted;
} graph_t;

void graph_init(graph_t *g);
void graph_free(graph_t *g);
int graph_load_file(graph_t *g, const char *path, int verbose);
void graph_finalize(graph_t *g); /* sort by ID and compute inactive set */

/* Look up node by exact ID (returns NULL if missing or after pin). */
const graph_node_t *graph_find(const graph_t *g, cp_t id, const cp_t *pin);

/* Resolve source value node for subject S (trying properties 611, 571, 614). */
int graph_resolve_source(const graph_t *g, cp_t subj, const cp_t *pin, cp_t *out_val_id);

/* Expand Wasm source node recursively (splicing System IDs, rejecting cycles). */
int graph_expand_wasm(const graph_t *g, cp_t val_id, const cp_t *pin, cpbuf_t *out);

/* Handle raw graph request starting with 1961 (with optional 1938 641 P prefix).
 * Returns 0 on success with response written to `resp`, -1 if not handled/error.
 */
int graph_handle_raw_query(const graph_t *g, const cp_t *req, size_t req_len, cpbuf_t *resp);

#endif
