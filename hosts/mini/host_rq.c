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

extern int h_rmod();
extern int h_mlook();
extern int h_mins();
extern int wa_asm();
extern int grp_qry();
extern int grp_xws();

int h_iserr(cps, len)
cp_t *cps;
int len;
{
    int a;
    int b;
    if (len >= 2 && cp_is_short(&cps[0], &a) && a == 552 &&
        cp_is_short(&cps[len - 1], &b) && b == 553) {
        return 1;
    }
    return 0;
}

int h_sreq(h, req_bytes, req_len, reply_bytes)
dc_host_t *h;
char *req_bytes;
int req_len;
bytebuf_t *reply_bytes;
{
    cpbuf_t req_cps;
    cpbuf_t resp_cps;
    cpbuf_t sub_in;
    bytebuf_t sib;
    bytebuf_t sob;
    cpbuf_t soc;
    cpbuf_t sexp;
    bytebuf_t sub_wasm;
    int p;
    int n;
    int rc;
    int mp;
    int mod_end;
    int depth;
    int shyld;
    int sdend;
    int mrc;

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

