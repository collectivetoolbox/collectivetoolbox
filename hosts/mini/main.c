#include "compat.h"
#include "dctf.h"
#include "graph.h"
#include "host.h"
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
 * Minimal CLI driver for dc-exec.
 * Pure pre-ANSI K&R C (compiles on modern GCC and UNIX V4/V5 /bin/cc).
 */

/*
 * m_usage (main_usage): print CLI usage and flag reference to stderr.
 */
int m_usage(prog)
char *prog;
{
    c_eputs("Usage: ");
    c_eputs(prog);
    c_eputs(" --bundle <file.ctbnbdl> [options]\n");
    c_eputs("\nDocument sources (pick one):\n");
    c_eputs("  --doc-hex <hex>      DcTF document bytes as hex\n");
    c_eputs("  --doc-file <path>    Read DcTF document bytes from file\n");
    c_eputs("  --doc-node <id>      Use body of graph node <id> (decimal)\n");
    c_eputs("\nExecution & host options:\n");
    c_eputs("  --input <text>       Input bytes for compiled document\n");
    c_eputs("  --input-hex <hex>    Input bytes (hex) for compiled document\n");
    c_eputs("  --answer-hex <hex>   Default reply bytes for custom host requests\n");
    c_eputs("  --interactive        Prompt on stdin for every host request\n");
    c_eputs("  --no-active-query    Disable bootstrapping 1939 active query\n");
    c_eputs("  --max-steps <N>      Max step() calls per module (default 100000)\n");
    c_eputs("\nDebugging options:\n");
    c_eputs("  -v, --trace          Log assembly, steps, yields, and requests\n");
    c_eputs("  --hex                Print output as hex bytes\n");
    c_eputs("  --dump-kernel <path> Write assembled 1936 kernel .wasm file\n");
    c_eputs("  --dump-doc <path>    Write assembled document .wasm file\n");
    return 0;
}

/*
 * m_phex (main_parse_hex): parse ASCII hex string `s` (ignoring whitespace)
 * and append decoded bytes to `out`. Returns 0 on success, -1 on odd nibble
 * count or invalid character.
 */
int m_phex(s, out)
char *s;
bytebuf_t *out;
{
    int hi; /* buffered high nibble (-1 when expecting first nibble) */
    int d;  /* decoded hex digit value 0..15 */
    int c;  /* current unsigned ASCII character */
    hi = -1;
    while (*s) {
        c = *s++ & 0377;
        if (c == ' ' || c == '\t' || c == '\r' || c == '\n') continue;
        if (c >= '0' && c <= '9') d = c - '0';
        else if (c >= 'a' && c <= 'f') d = 10 + (c - 'a');
        else if (c >= 'A' && c <= 'F') d = 10 + (c - 'A');
        else return -1;
        if (hi < 0) hi = d;
        else {
            if (bb_push(out, ((hi << 4) | d) & 0377) != 0) return -1;
            hi = -1;
        }
    }
    return (hi < 0) ? 0 : -1;
}

/*
 * m_rdall (main_read_all): read entire binary file at `path` into `out`.
 * Returns 0 on success, -1 on open or buffer-append error.
 */
int m_rdall(path, out)
char *path;
bytebuf_t *out;
{
    C_FILE *c_open();
    C_FILE *fp;    /* open file handle */
    char tmp[512]; /* fixed-size read chunk buffer */
    int n;         /* bytes returned by last c_read() */
    fp = c_open(path, "rb");
    if (!fp) return -1;
    while ((n = c_read(fp, tmp, 512)) > 0) {
        if (bb_app(out, tmp, n) != 0) {
            c_close(fp);
            return -1;
        }
    }
    c_close(fp);
    return 0;
}

/*
 * m_pdec (main_parse_decimal_cp): parse an arbitrary-width non-negative
 * decimal integer string `s` into 128-bit little-endian codepoint `val`.
 */
int m_pdec(s, val)
char *s;
cp_t *val;
{
    int d;     /* current decimal digit 0..9 */
    int carry; /* byte-wise carry when multiplying val by 10 */
    int i;     /* byte index 0..15 into val->b */
    int cur;   /* intermediate byte value before masking to 8 bits */
    cp_zero(val);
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
    return 0;
}

/*
 * m_atoi (main_atoi): parse non-negative decimal ASCII integer string `s`.
 */
int m_atoi(s)
char *s;
{
    int v; /* accumulated integer value */
    v = 0;
    while (*s >= '0' && *s <= '9') {
        v = v * 10 + (*s - '0');
        s++;
    }
    return v;
}

/*
 * m_phex_out (main_print_hex_output): write `buf[0..len-1]` as lowercase hex
 * followed by a newline to stdout.
 */
int m_phex_out(buf, len)
char *buf;
int len;
{
    char *hd; /* hex digit lookup table "0123456789abcdef" */
    int k;    /* byte loop index */
    int b;    /* current unsigned byte 0..255 */
    hd = "0123456789abcdef";
    for (k = 0; k < len; k++) {
        b = buf[k] & 0377;
        c_putch(hd[(b >> 4) & 15]);
        c_putch(hd[b & 15]);
    }
    c_putch('\n');
    return 0;
}

int main(argc, argv)
int argc;
char **argv;
{
    graph_node_t *grp_find();
    char *bundles[64];
    int nbundles;
    char *doc_hex;
    char *doc_file;
    char *doc_node_str;
    char *input_text;
    char *input_hex;
    char *answer_hex;
    int verbose;
    int interactive;
    int no_active_query;
    int hex_out;
    int max_steps;
    char *dump_kernel;
    char *dump_doc;
    int i;
    int k;

    graph_t graph;
    dc_host_t host;
    bytebuf_t doc_bytes;
    bytebuf_t in_bytes;
    bytebuf_t out_bytes;
    cp_t nid;
    graph_node_t *nd;
    int rc;

    nbundles = 0;
    doc_hex = C_NULL;
    doc_file = C_NULL;
    doc_node_str = C_NULL;
    input_text = C_NULL;
    input_hex = C_NULL;
    answer_hex = C_NULL;
    verbose = 0;
    interactive = 0;
    no_active_query = 0;
    hex_out = 0;
    max_steps = 100000;
    dump_kernel = C_NULL;
    dump_doc = C_NULL;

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
            max_steps = m_atoi(argv[++i]);
        } else if (strcmp(argv[i], "-v") == 0 || strcmp(argv[i], "--trace") == 0) {
            verbose = 1;
        } else if (strcmp(argv[i], "--hex") == 0) {
            hex_out = 1;
        } else if (strcmp(argv[i], "--dump-kernel") == 0 && i + 1 < argc) {
            dump_kernel = argv[++i];
        } else if (strcmp(argv[i], "--dump-doc") == 0 && i + 1 < argc) {
            dump_doc = argv[++i];
        } else if (strcmp(argv[i], "-h") == 0 || strcmp(argv[i], "--help") == 0) {
            m_usage(argv[0]);
            return 0;
        } else {
            c_eputs("error: unknown argument ");
            c_eputs(argv[i]);
            c_eputs("\n");
            m_usage(argv[0]);
            return 1;
        }
    }

    if (nbundles == 0 || (!doc_hex && !doc_file && !doc_node_str)) {
        m_usage(argv[0]);
        return 1;
    }

    grp_init(&graph);
    for (i = 0; i < nbundles; i++) {
        if (grp_load(&graph, bundles[i], verbose) != 0) {
            grp_free(&graph);
            return 1;
        }
    }
    grp_done(&graph);

    if (verbose) {
        c_eputs("[graph] finalized\n");
    }

    bb_init(&doc_bytes);
    bb_init(&in_bytes);
    bb_init(&out_bytes);

    if (doc_hex) {
        if (m_phex(doc_hex, &doc_bytes) != 0) {
            c_eputs("error: invalid --doc-hex\n");
            rc = 1;
            goto cleanup;
        }
    } else if (doc_file) {
        if (m_rdall(doc_file, &doc_bytes) != 0) {
            c_eputs("error: cannot read --doc-file\n");
            rc = 1;
            goto cleanup;
        }
    } else {
        m_pdec(doc_node_str, &nid);
        nd = grp_find(&graph, &nid, C_NULL);
        if (!nd) {
            c_eputs("error: node not found in graph\n");
            rc = 1;
            goto cleanup;
        }
        if (dt_enca(nd->body, nd->blen, &doc_bytes) != 0) {
            c_eputs("error: failed to encode node\n");
            rc = 1;
            goto cleanup;
        }
    }

    if (input_text) {
        bb_app(&in_bytes, input_text, strlen(input_text));
    } else if (input_hex) {
        if (m_phex(input_hex, &in_bytes) != 0) {
            c_eputs("error: invalid --input-hex\n");
            rc = 1;
            goto cleanup;
        }
    }

    hst_init(&host, &graph);
    host.h_verb = verbose;
    host.h_inter = interactive;
    host.h_noaq = no_active_query;
    host.h_mstp = max_steps;
    host.h_dkern = dump_kernel;
    host.h_ddoc = dump_doc;

    if (answer_hex) {
        if (m_phex(answer_hex, &host.h_dans) != 0) {
            c_eputs("error: invalid --answer-hex\n");
            rc = 1;
            goto cleanup_host;
        }
        host.h_hasda = 1;
    }

    rc = hst_rdoc(&host, doc_bytes.data, doc_bytes.len,
                  in_bytes.data, in_bytes.len, &out_bytes);
    if (rc == 0) {
        if (hex_out) {
            m_phex_out(out_bytes.data, out_bytes.len);
        } else {
            for (k = 0; k < out_bytes.len; k++) {
                c_putch(out_bytes.data[k] & 0377);
            }
        }
        if (verbose) {
            c_eputs("[done]\n");
        }
    }

cleanup_host:
    hst_free(&host);
cleanup:
    bb_free(&out_bytes);
    bb_free(&in_bytes);
    bb_free(&doc_bytes);
    grp_free(&graph);
    return (rc == 0) ? 0 : 1;
}
