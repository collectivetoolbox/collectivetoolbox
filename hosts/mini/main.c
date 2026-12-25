#include "compat.h"
#include "vmem.h"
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
 * main.c -- Single-binary CLI entry point for `dc-exec` (32-bit / 64-bit hosts).
 *
 * Supports progressive memory/storage degradation (full in-RAM fast tier by
 * default, or `--ram-kb <N> --work-dir <dir>` sharded disk paging + byte-sliced
 * `--bundle-part` / `--part-list` bundle loading) from pure pre-ANSI K&R C.
 */

extern int wn_zero();
extern int wn_u32i();
extern int wn_mul();
extern int wn_add();

/* m_usage: print CLI synopsis and flag reference to stderr. */
int m_usage(prog)
char *prog;
{
    c_eputs("Usage: ");
    c_eputs(prog);
    c_eputs(" --bundle <file.ctbnbdl> [options]\n");
    c_eputs("\nBundle & memory options:\n");
    c_eputs("  --bundle <path>      Load full .ctbnbdl bundle (repeatable)\n");
    c_eputs("  --bundle-part <path> Load byte-sliced bundle shard (in order)\n");
    c_eputs("  --part-list <path>   Read newline-separated shard paths from file\n");
    c_eputs("  --work-dir <dir>     Scratch directory for paged vmem shards\n");
    c_eputs("  --ram-kb <N>         Cap vmem RAM at N KiB (spill to disk shards)\n");
    c_eputs("\nDocument sources (pick one):\n");
    c_eputs("  --doc-hex <hex>      DcMixed3 / DcTF document bytes as hex\n");
    c_eputs("  --doc-file <path>    Read DcMixed3 / DcTF / .dcmm document file\n");
    c_eputs("  --doc-node <id>      Use body of graph node <id> (or l<id>)\n");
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

/* m_phex: decode ASCII hex string `s` (ignoring whitespace) into `out`. */
int m_phex(s, out)
char *s;
bytebuf_t *out;
{
    int hi;
    int d;
    int c;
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

/* m_rdall: read entire binary file `path` into `out`. */
int m_rdall(path, out)
char *path;
bytebuf_t *out;
{
    C_FILE *c_open();
    C_FILE *fp;
    char tmp[512];
    int n;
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

/* m_pdec: parse optional `'l'` + decimal digits into 128-bit `cp_t` `val`. */
int m_pdec(s, val)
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

/* m_pu32: parse decimal string `s` into 4-byte little-endian `out4`. */
int m_pu32(s, out4)
char *s;
char *out4;
{
    char ten4[4];
    char d4[4];
    char prod[4];
    wn_zero(out4, 4);
    wn_u32i(ten4, 10, 4);
    if (*s < '0' || *s > '9') return -1;
    while (*s >= '0' && *s <= '9') {
        wn_mul(prod, out4, ten4, 4);
        wn_u32i(d4, *s - '0', 4);
        wn_add(out4, prod, d4, 4);
        s++;
    }
    return (*s == 0) ? 0 : -1;
}

/* m_atoi: parse non-negative decimal integer into native `int`. */
int m_atoi(s)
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

/* m_hxout: write `buf[0..len-1]` as lowercase hex + newline to stdout. */
int m_hxout(buf, len)
char *buf;
int len;
{
    char *hd;
    int k;
    int b;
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
    char *bundles[64];
    int nbundles;
    char *bparts[256];
    int nbparts;
    char *plists[16];
    int nplists;
    char *work_dir;
    int ram_kb;
    char *doc_hex;
    char *doc_file;
    char *doc_nstr;
    char *in_text;
    char *in_hex;
    char *ans_hex;
    char *mstp_str;
    int verbose;
    int inter;
    int no_aq;
    int hex_out;
    char *dkern;
    char *ddoc;
    int i;
    int k;

    graph_t graph;
    dc_host_t host;
    bytebuf_t doc_bytes;
    bytebuf_t in_bytes;
    bytebuf_t out_bytes;
    cp_t nid;
    int rc;

    nbundles = 0;
    nbparts = 0;
    nplists = 0;
    work_dir = C_NULL;
    ram_kb = 0;
    doc_hex = C_NULL;
    doc_file = C_NULL;
    doc_nstr = C_NULL;
    in_text = C_NULL;
    in_hex = C_NULL;
    ans_hex = C_NULL;
    mstp_str = C_NULL;
    verbose = 0;
    inter = 0;
    no_aq = 0;
    hex_out = 0;
    dkern = C_NULL;
    ddoc = C_NULL;

    for (i = 1; i < argc; i++) {
        if (c_scmp(argv[i], "--bundle") == 0 && i + 1 < argc) {
            if (nbundles < 64) bundles[nbundles++] = argv[++i];
        } else if (c_scmp(argv[i], "--bundle-part") == 0 && i + 1 < argc) {
            if (nbparts < 256) bparts[nbparts++] = argv[++i];
        } else if (c_scmp(argv[i], "--part-list") == 0 && i + 1 < argc) {
            if (nplists < 16) plists[nplists++] = argv[++i];
        } else if (c_scmp(argv[i], "--work-dir") == 0 && i + 1 < argc) {
            work_dir = argv[++i];
        } else if (c_scmp(argv[i], "--ram-kb") == 0 && i + 1 < argc) {
            ram_kb = m_atoi(argv[++i]);
        } else if (c_scmp(argv[i], "--doc-hex") == 0 && i + 1 < argc) {
            doc_hex = argv[++i];
        } else if (c_scmp(argv[i], "--doc-file") == 0 && i + 1 < argc) {
            doc_file = argv[++i];
        } else if (c_scmp(argv[i], "--doc-node") == 0 && i + 1 < argc) {
            doc_nstr = argv[++i];
        } else if (c_scmp(argv[i], "--input") == 0 && i + 1 < argc) {
            in_text = argv[++i];
        } else if (c_scmp(argv[i], "--input-hex") == 0 && i + 1 < argc) {
            in_hex = argv[++i];
        } else if (c_scmp(argv[i], "--answer-hex") == 0 && i + 1 < argc) {
            ans_hex = argv[++i];
        } else if (c_scmp(argv[i], "--interactive") == 0) {
            inter = 1;
        } else if (c_scmp(argv[i], "--no-active-query") == 0) {
            no_aq = 1;
        } else if (c_scmp(argv[i], "--max-steps") == 0 && i + 1 < argc) {
            mstp_str = argv[++i];
        } else if (c_scmp(argv[i], "-v") == 0 ||
                   c_scmp(argv[i], "--trace") == 0) {
            verbose = 1;
        } else if (c_scmp(argv[i], "--hex") == 0) {
            hex_out = 1;
        } else if (c_scmp(argv[i], "--dump-kernel") == 0 && i + 1 < argc) {
            dkern = argv[++i];
        } else if (c_scmp(argv[i], "--dump-doc") == 0 && i + 1 < argc) {
            ddoc = argv[++i];
        } else if (c_scmp(argv[i], "-h") == 0 ||
                   c_scmp(argv[i], "--help") == 0) {
            m_usage(argv[0]);
            return c_exit(0);
        } else {
            c_eputs("error: unknown argument ");
            c_eputs(argv[i]);
            c_eputs("\n");
            m_usage(argv[0]);
            return c_exit(1);
        }
    }

    if ((nbundles == 0 && nbparts == 0 && nplists == 0) ||
        (!doc_hex && !doc_file && !doc_nstr)) {
        m_usage(argv[0]);
        return c_exit(1);
    }

    vm_cfg(work_dir, ram_kb);

    grp_init(&graph);
    for (i = 0; i < nbundles; i++) {
        if (grp_load(&graph, bundles[i], verbose) != 0) {
            grp_free(&graph);
            return c_exit(1);
        }
    }
    if (nbparts > 0) {
        if (grp_ldps(&graph, bparts, nbparts, verbose) != 0) {
            grp_free(&graph);
            return c_exit(1);
        }
    }
    for (i = 0; i < nplists; i++) {
        if (grp_llst(&graph, plists[i], verbose) != 0) {
            grp_free(&graph);
            return c_exit(1);
        }
    }
    if (grp_done(&graph) != 0) {
        c_eputs("error: failed to index graph\n");
        grp_free(&graph);
        return c_exit(1);
    }
    if (verbose) c_eputs("[graph] finalized\n");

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
        if (m_pdec(doc_nstr, &nid) != 0 ||
            grp_nbts(&graph, &nid, C_NULL, &doc_bytes) != 0) {
            c_eputs("error: node not found in graph\n");
            rc = 1;
            goto cleanup;
        }
    }

    if (in_text) {
        if (bb_app(&in_bytes, in_text, c_slen(in_text)) != 0) {
            rc = 1;
            goto cleanup;
        }
    } else if (in_hex) {
        if (m_phex(in_hex, &in_bytes) != 0) {
            c_eputs("error: invalid --input-hex\n");
            rc = 1;
            goto cleanup;
        }
    }

    hst_init(&host, &graph);
    host.h_verb = verbose;
    host.h_inter = inter;
    host.h_noaq = no_aq;
    host.h_dkern = dkern;
    host.h_ddoc = ddoc;
    if (mstp_str && m_pu32(mstp_str, host.h_mstp4) != 0) {
        c_eputs("error: invalid --max-steps\n");
        rc = 1;
        goto cleanup_host;
    }

    if (ans_hex) {
        if (m_phex(ans_hex, &host.h_dans) != 0) {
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
            m_hxout(out_bytes.data, out_bytes.len);
        } else {
            for (k = 0; k < out_bytes.len; k++) {
                c_putch(out_bytes.data[k] & 0377);
            }
        }
        if (verbose) c_eputs("[done]\n");
    }

cleanup_host:
    hst_free(&host);
cleanup:
    bb_free(&out_bytes);
    bb_free(&in_bytes);
    bb_free(&doc_bytes);
    grp_free(&graph);
    return c_exit((rc == 0) ? 0 : 1);
}
