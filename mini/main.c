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

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "dctf.h"
#include "graph.h"
#include "host.h"

static void usage(const char *prog) {
    fprintf(stderr,
        "Usage: %s --bundle <file.ctbnbdl> [options]\n"
        "\n"
        "Document sources (pick one):\n"
        "  --doc-hex <hex>      DcTF document bytes as hex\n"
        "  --doc-file <path>    Read DcTF document bytes from file\n"
        "  --doc-node <id>      Use body of graph node <id> (decimal)\n"
        "\n"
        "Execution & host options:\n"
        "  --input <text>       Input bytes for compiled document\n"
        "  --input-hex <hex>    Input bytes (hex) for compiled document\n"
        "  --answer-hex <hex>   Default reply bytes for custom host requests\n"
        "  --interactive        Prompt on stdin for every host request\n"
        "  --no-active-query    Disable bootstrapping 1939 active query\n"
        "  --max-steps <N>      Max step() calls per module (default 100000)\n"
        "\n"
        "Debugging options:\n"
        "  -v, --trace          Log assembly, steps, yields, and requests\n"
        "  --hex                Print output as hex bytes\n"
        "  --dump-kernel <path> Write assembled 1936 kernel .wasm file\n"
        "  --dump-doc <path>    Write assembled document .wasm file\n",
        prog);
}

static int parse_hex(const char *s, bytebuf_t *out) {
    int hi;
    hi = -1;
    while (*s) {
        int d;
        char c;
        c = *s++;
        if (c == ' ' || c == '\t' || c == '\r' || c == '\n') continue;
        if (c >= '0' && c <= '9') d = c - '0';
        else if (c >= 'a' && c <= 'f') d = 10 + (c - 'a');
        else if (c >= 'A' && c <= 'F') d = 10 + (c - 'A');
        else return -1;
        if (hi < 0) hi = d;
        else {
            if (bb_push(out, (unsigned char)((hi << 4) | d)) != 0) return -1;
            hi = -1;
        }
    }
    return (hi < 0) ? 0 : -1;
}

static int read_file_all(const char *path, bytebuf_t *out) {
    FILE *fp;
    unsigned char tmp[4096];
    size_t n;
    fp = fopen(path, "rb");
    if (!fp) return -1;
    while ((n = fread(tmp, 1, sizeof(tmp), fp)) > 0) {
        if (bb_append(out, tmp, n) != 0) {
            fclose(fp);
            return -1;
        }
    }
    fclose(fp);
    return 0;
}

static cp_t parse_dec_u128(const char *s) {
    cp_t val;
    val = cp_zero();
    while (*s >= '0' && *s <= '9') {
        unsigned int d;
        unsigned int carry;
        int i;
        d = (unsigned int)(*s - '0');
        carry = d;
        for (i = 0; i < 16; i++) {
            unsigned int cur;
            cur = (unsigned int)val.b[i] * 10U + carry;
            val.b[i] = (unsigned char)(cur & 0xffU);
            carry = cur >> 8;
        }
        s++;
    }
    return val;
}

int main(int argc, char **argv) {
    const char *bundles[64];
    int nbundles;
    const char *doc_hex;
    const char *doc_file;
    const char *doc_node_str;
    const char *input_text;
    const char *input_hex;
    const char *answer_hex;
    int verbose;
    int interactive;
    int no_active_query;
    int hex_out;
    int max_steps;
    const char *dump_kernel;
    const char *dump_doc;
    int i;

    graph_t graph;
    dc_host_t host;
    bytebuf_t doc_bytes;
    bytebuf_t in_bytes;
    bytebuf_t out_bytes;
    int rc;

    nbundles = 0;
    doc_hex = NULL;
    doc_file = NULL;
    doc_node_str = NULL;
    input_text = NULL;
    input_hex = NULL;
    answer_hex = NULL;
    verbose = 0;
    interactive = 0;
    no_active_query = 0;
    hex_out = 0;
    max_steps = 100000;
    dump_kernel = NULL;
    dump_doc = NULL;

    for (i = 1; i < argc; i++) {
        if (strcmp(argv[i], "--bundle") == 0 && i + 1 < argc) {
            if (nbundles < 64) bundles[nbundles++] = argv[++i];
        } else if (strcmp(argv[i], "--doc-hex") == 0 && i + 1 < argc) {
            doc_hex = argv[++i];
        } else if (strcmp(argv[i], "--doc-file") == 0 && i + 1 < argc) {
            doc_file = argv[++i];
        } else if (strcmp(argv[i], "--doc-node") == 0 && i + 1 < argc) {
            doc_node_str = argv[++i];
        } else if (strcmp(argv[i], "--input") == 0 && i + 1 < argc) {
            input_text = argv[++i];
        } else if (strcmp(argv[i], "--input-hex") == 0 && i + 1 < argc) {
            input_hex = argv[++i];
        } else if (strcmp(argv[i], "--answer-hex") == 0 && i + 1 < argc) {
            answer_hex = argv[++i];
        } else if (strcmp(argv[i], "--interactive") == 0) {
            interactive = 1;
        } else if (strcmp(argv[i], "--no-active-query") == 0) {
            no_active_query = 1;
        } else if (strcmp(argv[i], "--max-steps") == 0 && i + 1 < argc) {
            max_steps = atoi(argv[++i]);
        } else if (strcmp(argv[i], "-v") == 0 || strcmp(argv[i], "--trace") == 0) {
            verbose = 1;
        } else if (strcmp(argv[i], "--hex") == 0) {
            hex_out = 1;
        } else if (strcmp(argv[i], "--dump-kernel") == 0 && i + 1 < argc) {
            dump_kernel = argv[++i];
        } else if (strcmp(argv[i], "--dump-doc") == 0 && i + 1 < argc) {
            dump_doc = argv[++i];
        } else if (strcmp(argv[i], "-h") == 0 || strcmp(argv[i], "--help") == 0) {
            usage(argv[0]);
            return 0;
        } else {
            fprintf(stderr, "error: unknown argument '%s'\n", argv[i]);
            usage(argv[0]);
            return 1;
        }
    }

    if (nbundles == 0 || (!doc_hex && !doc_file && !doc_node_str)) {
        usage(argv[0]);
        return 1;
    }

    graph_init(&graph);
    for (i = 0; i < nbundles; i++) {
        if (graph_load_file(&graph, bundles[i], verbose) != 0) {
            graph_free(&graph);
            return 1;
        }
    }
    graph_finalize(&graph);

    if (verbose) {
        fprintf(stderr, "[graph] finalized: %lu unique nodes, HEAD=",
                (unsigned long)graph.count);
        cp_print(graph.watermark, stderr);
        fprintf(stderr, "\n");
    }

    bb_init(&doc_bytes);
    bb_init(&in_bytes);
    bb_init(&out_bytes);

    if (doc_hex) {
        if (parse_hex(doc_hex, &doc_bytes) != 0) {
            fprintf(stderr, "error: invalid --doc-hex\n");
            rc = 1;
            goto cleanup;
        }
    } else if (doc_file) {
        if (read_file_all(doc_file, &doc_bytes) != 0) {
            fprintf(stderr, "error: cannot read --doc-file '%s'\n", doc_file);
            rc = 1;
            goto cleanup;
        }
    } else {
        cp_t nid;
        const graph_node_t *nd;
        nid = parse_dec_u128(doc_node_str);
        nd = graph_find(&graph, nid, NULL);
        if (!nd) {
            fprintf(stderr, "error: node %s not found in graph\n", doc_node_str);
            rc = 1;
            goto cleanup;
        }
        if (dctf_encode_all(nd->body, nd->body_len, &doc_bytes) != 0) {
            fprintf(stderr, "error: failed to encode node %s\n", doc_node_str);
            rc = 1;
            goto cleanup;
        }
        if (verbose) {
            fprintf(stderr, "[doc] loaded node %s (%lu cps, %lu bytes)\n",
                    doc_node_str, (unsigned long)nd->body_len,
                    (unsigned long)doc_bytes.len);
        }
    }

    if (input_text) {
        bb_append(&in_bytes, (const unsigned char *)input_text, strlen(input_text));
    } else if (input_hex) {
        if (parse_hex(input_hex, &in_bytes) != 0) {
            fprintf(stderr, "error: invalid --input-hex\n");
            rc = 1;
            goto cleanup;
        }
    }

    host_init(&host, &graph);
    host.verbose = verbose;
    host.interactive = interactive;
    host.no_active_query = no_active_query;
    host.max_steps = max_steps;
    host.dump_kernel_wasm = dump_kernel;
    host.dump_doc_wasm = dump_doc;

    if (answer_hex) {
        if (parse_hex(answer_hex, &host.default_answer) != 0) {
            fprintf(stderr, "error: invalid --answer-hex\n");
            rc = 1;
            goto cleanup_host;
        }
        host.has_default_answer = 1;
    }

    rc = host_run_document(&host, doc_bytes.data, doc_bytes.len,
                           in_bytes.data, in_bytes.len, &out_bytes);
    if (rc == 0) {
        if (hex_out) {
            size_t k;
            for (k = 0; k < out_bytes.len; k++) {
                printf("%02x", out_bytes.data[k]);
            }
            putchar('\n');
        } else if (out_bytes.len > 0) {
            fwrite(out_bytes.data, 1, out_bytes.len, stdout);
            fflush(stdout);
        }
        if (verbose) {
            fprintf(stderr, "[done] output=%lu bytes, total_steps=%lu, total_yields=%lu\n",
                    (unsigned long)out_bytes.len, host.total_steps, host.total_yields);
        }
    }

cleanup_host:
    host_free(&host);
cleanup:
    bb_free(&out_bytes);
    bb_free(&in_bytes);
    bb_free(&doc_bytes);
    graph_free(&graph);
    return (rc == 0) ? 0 : 1;
}
