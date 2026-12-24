#include "compat.h"
#include "dctf.h"
#include "wr_be.h"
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
 * host_rq.c -- Guest capability/service request dispatcher (split out from
 * host.c so each translation unit stays within UNIX V4/V5 /lib/c0's symbol
 * table capacity).
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   h_iserr  - host_is_error_frame()
 *   h_sreq   - host_service_request()
 *   h_rmod   - host_run_module()         (host.c)
 *   h_mlook  - host_memo_lookup()        (host_aq.c)
 *   h_mins   - host_memo_insert()        (host_aq.c)
 *   hst_eaq  - host_ensure_active_query()(host_aq.c)
 *   hst_rwb  - host_run_wasm_bytes()     (host.c)
 *   wa_asm   - wasm_assemble()           (wasm_asm.c)
 *   grp_qry  - graph_query()             (graph.c)
 *   grp_xws  - graph_expand_wasm_source()(graph.c)
 */
extern int h_rmod();
extern int h_mlook();
extern int h_mins();
extern int wa_asm();
extern int grp_qry();
extern int grp_xws();

/*
 * h_iserr (host_is_error_frame):
 * Returns 1 if the decoded codepoint sequence `cps[0..len-1]` is wrapped in
 * an error frame (Dc 552 "Begin error" .. Dc 553 "End error"), else 0.
 */
int h_iserr(cps, len)
cp_t *cps;
int len;
{
    int a; /* first codepoint's short Dc number */
    int b; /* last codepoint's short Dc number */
    if (len >= 2 && cp_is_short(&cps[0], &a) && a == 552 &&
        cp_is_short(&cps[len - 1], &b) && b == 553) {
        return 1;
    }
    return 0;
}

/*
 * h_sreq (host_service_request):
 * Decodes a DcTF-encoded capability request yielded by a guest Wasm module,
 * dispatches it to the appropriate host handler, and writes the DcTF-encoded
 * reply into `reply_bytes`.
 *
 * Supported request types (after stripping an optional 3-codepoint Dc 1938
 * quota/envelope prefix):
 *   - Dc 1961: direct graph query via grp_qry()
 *   - Dc 1940: nested sub-module execution (extracts Dc 1927..1928 Wasm
 *              source + input string, assembles via wa_asm(), checks memo
 *              cache kind=2, runs via hst_rwb(), and wraps output string)
 *   - Dc 1939: active query via bootstrapped active-query Wasm module
 *              (memo cache kind=1, executed via h_rmod())
 *   - fallback: returns `h->h_dans` if `--answer-hex` (`h->h_hasda`) was set.
 *
 * Returns 0 on success, -1 on decode/assembly/execution/unhandled error.
 */
int h_sreq(h, req_bytes, req_len, reply_bytes)
dc_host_t *h;
char *req_bytes;
int req_len;
bytebuf_t *reply_bytes;
{
    cpbuf_t req_cps;   /* decoded request codepoints */
    cpbuf_t resp_cps;  /* response codepoints to encode into reply_bytes */
    cpbuf_t sub_in;    /* Dc 1940 sub-module decoded input codepoints */
    bytebuf_t sib;     /* sub_in_bytes: DcTF-encoded input for 1940 sub-module */
    bytebuf_t sob;     /* sub_out_bytes: raw DcTF output from 1940 sub-module */
    cpbuf_t soc;       /* sub_out_cps: decoded output codepoints from 1940 sub */
    cpbuf_t sexp;      /* sub_expanded: macro-expanded Dc Wasm source for 1940 */
    bytebuf_t sub_wasm;/* assembled binary Wasm bytes for 1940 sub-module */
    int p;             /* current index into req_cps */
    int n;             /* temporary short Dc number */
    int rc;            /* return code (0 = ok, -1 = error) */
    int mp;            /* module_pos: cursor scanning Dc 1927..1928 bounds */
    int mod_end;       /* index just past closing Dc 1928 */
    int depth;         /* nesting depth of Dc 1927 / Dc 1928 delimiters */
    int shyld;         /* sub_has_yield: non-zero if 1940 sub imports yield */
    int sdend;         /* sub_data_end: initial linear-memory data end offset */
    int mrc;           /* memo_rc: 1 = cache hit, 0 = cache miss, <0 = error */

    cb_init(&req_cps);
    cb_init(&resp_cps);
    bb_clear(reply_bytes);

    if (dt_deca(req_bytes, req_len, &req_cps) != 0) {
        c_eputs("host error: failed to decode service request\n");
        cb_free(&req_cps);
        cb_free(&resp_cps);
        return -1;
    }

    if (h->h_verb) {
        c_eputs("[req]\n");
    }

    if (h_iserr(req_cps.cdata, req_cps.clen)) {
        c_eputs("host error: guest emitted error frame\n");
        cb_free(&req_cps);
        cb_free(&resp_cps);
        return -1;
    }

    p = 0;
    if (p + 3 <= req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1938) {
        p = p + 3;
    }

    rc = -1;
    if (p < req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1961) {
        rc = grp_qry(h->h_grp, req_cps.cdata, req_cps.clen, &resp_cps);
        if (rc == 0) {
            rc = dt_enca(resp_cps.cdata, resp_cps.clen, reply_bytes);
        }
    } else if (p < req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1940) {
        mp = p + 1;
        if (mp < req_cps.clen && cp_is_short(&req_cps.cdata[mp], &n) && n == 1927) {
            depth = 1;
            mp++;
            while (mp < req_cps.clen && depth > 0) {
                if (cp_is_short(&req_cps.cdata[mp], &n) && n == 1927) depth++;
                else if (cp_is_short(&req_cps.cdata[mp], &n) && n == 1928) depth--;
                mp++;
            }
        }
        mod_end = mp;
        cb_init(&sub_in);
        bb_init(&sib);
        bb_init(&sob);
        cb_init(&soc);

        if (dc_rstr(req_cps.cdata, req_cps.clen, &mp, &sub_in) == 0 &&
            dt_enca(sub_in.cdata, sub_in.clen, &sib) == 0) {
            shyld = 0;
            sdend = 32;
            cb_init(&sexp);
            bb_init(&sub_wasm);
            if (grp_xws(h->h_grp, req_cps.cdata + p + 1,
                         mod_end - (p + 1), C_NULL, &sexp) == 0 &&
                wa_asm(sexp.cdata, sexp.clen,
                       &sub_wasm, &shyld, &sdend,
                       h->h_verb) == 0) {
                mrc = 0;
                if (!h->h_inter) {
                    mrc = h_mlook(h, 2, sub_wasm.data, sub_wasm.len,
                                  sib.data, sib.len,
                                  &sob);
                }
                if (mrc == 1) {
                    if (dt_deca(sob.data, sob.len, &soc) == 0 &&
                        dc_wstr(soc.cdata, soc.clen, &resp_cps) == 0 &&
                        dt_enca(resp_cps.cdata, resp_cps.clen, reply_bytes) == 0) {
                        rc = 0;
                    }
                } else if (mrc == 0 &&
                           hst_rwb(h, "1940-sub",
                                   sub_wasm.data, sub_wasm.len,
                                   sdend,
                                   sib.data, sib.len,
                                   &sob) == 0) {
                    if (!h->h_inter) {
                        h_mins(h, 2, sub_wasm.data, sub_wasm.len,
                               sib.data, sib.len,
                               sob.data, sob.len);
                    }
                    if (dt_deca(sob.data, sob.len, &soc) == 0 &&
                        dc_wstr(soc.cdata, soc.clen, &resp_cps) == 0 &&
                        dt_enca(resp_cps.cdata, resp_cps.clen, reply_bytes) == 0) {
                        rc = 0;
                    }
                }
            } else {
                c_eputs("host error: failed to assemble 1940-sub\n");
            }
            cb_free(&sexp);
            bb_free(&sub_wasm);
        }
        cb_free(&sub_in);
        bb_free(&sib);
        bb_free(&sob);
        cb_free(&soc);
    } else if (p < req_cps.clen && cp_is_short(&req_cps.cdata[p], &n) && n == 1939) {
        if (h->h_noaq) {
            c_eputs("host error: 1939 requested but --no-active-query set\n");
        } else if (hst_eaq(h) == 0) {
            mrc = 0;
            if (!h->h_inter) {
                mrc = h_mlook(h, 1, req_bytes, req_len, C_NULL, 0, reply_bytes);
            }
            if (mrc == 1) {
                rc = 0;
            } else if (mrc == 0) {
                rc = h_rmod(h, "1939-query", h->h_aqmod, 256,
                            req_bytes, req_len, reply_bytes);
                if (rc == 0 && !h->h_inter) {
                    h_mins(h, 1, req_bytes, req_len, C_NULL, 0,
                           reply_bytes->data, reply_bytes->len);
                }
            }
        }
    } else if (h->h_hasda) {
        rc = bb_app(reply_bytes, h->h_dans.data, h->h_dans.len);
    } else {
        c_eputs("host error: unhandled service request\n");
        rc = -1;
    }

    cb_free(&req_cps);
    cb_free(&resp_cps);
    return rc;
}

