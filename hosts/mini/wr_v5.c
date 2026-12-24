#include "compat.h"
#include "wr_be.h"
#define WV_MTYP 16
#define WV_MIMP 8
#define WV_MFNC 32
#define WV_MGLB 32
#define WV_MEXP 64
#define WV_MDAT 16
#define WV_MLOC 32
#define WV_MSTK 64
#define WV_MBLK 16
#define WV_MNAM 32
/* SPDX-License-Identifier: AGPL-3.0-or-later AND Apache-2.0 */
/* SPDX-License-Identifier for parts from wasm-rt: Apache-2.0 */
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
//  Copyright 2026 Abdi Moalim
//
//  Licensed under the Apache License, Version 2.0 (the "License");
//  you may not use this file except in compliance with the License.
//  You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
//  Unless required by applicable law or agreed to in writing, software
//  distributed under the License is distributed on an "AS IS" BASIS,
//  WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
//  See the License for the specific language governing permissions and
//  limitations under the License.
*/

/*
 * Minimal portable K&R C WebAssembly backend for wr_be.h.
 * Sized for 16-bit PDP-11 targets (UNIX V4/V5 /bin/cc); also compiles on GCC.
 *
 * External symbol naming (7-char PDP-11 /bin/ld uniqueness):
 *   wv_rdu8()  - read unsigned byte from buffer
 *   wv_rulb()  - read unsigned LEB128 integer
 *   wv_rslb()  - read signed LEB128 integer
 *   wv_rnam()  - read length-prefixed UTF-8 name
 *   wv_ri32()  - read 4-byte little-endian integer (16-bit safe)
 *   wv_skip()  - skip immediate operand(s) for opcode
 *   wv_send()  - scan forward to matching else/end
 *   wv_exec()  - minimal K&R Wasm bytecode interpreter
 *   wr_*       - wr_be.h backend entry points
 */

/* struct wv_typ: function signature arity (parameter & result counts). */
struct wv_typ {
    int wt_npar; /* parameter count */
    int wt_nres; /* result count */
};

/* struct wv_exp: parsed export entry mapping name -> (kind, index). */
struct wv_exp {
    char we_name[WV_MNAM]; /* NUL-terminated export name */
    int we_kind;           /* WR_KFUNC (0) or WR_KGLOB (3) */
    int we_idx;            /* function or global index */
};

/* struct wv_fnc: metadata for one defined Wasm function body. */
struct wv_fnc {
    int wf_tidx; /* index into wm_typ[] */
    int wf_nloc; /* total local count (params + declared locals) */
    int wf_bpos; /* byte offset of body start inside wm_buf */
    int wf_blen; /* byte length of body */
};

/* struct wv_dat: active data segment slice to copy into linear memory. */
struct wv_dat {
    int wd_off; /* destination offset in linear memory */
    int wd_pos; /* source byte offset inside wm_buf */
    int wd_len; /* byte length of segment data */
};

/* struct wv_mod: parsed Wasm module state stored behind wr_mod_t.wm_impl. */
struct wv_mod {
    char *wm_buf;                /* pointer to caller-provided Wasm binary */
    int wm_len;                  /* byte length of wm_buf */
    int wm_ntyp;                 /* number of parsed types */
    struct wv_typ wm_typ[WV_MTYP];
    int wm_nimpf;                /* number of imported functions */
    int wm_nfnc;                 /* total functions (imported + defined) */
    struct wv_fnc wm_fnc[WV_MFNC];
    int wm_nglb;                 /* number of parsed globals */
    int wm_ginit[WV_MGLB];       /* initial values of globals */
    int wm_nexp;                 /* number of parsed exports */
    struct wv_exp wm_exp[WV_MEXP];
    int wm_ndat;                 /* number of parsed data segments */
    struct wv_dat wm_dat[WV_MDAT];
    int wm_minp;                 /* minimum declared memory pages */
};

/* struct wv_ins: live Wasm instance state stored behind wr_inst_t.wi_impl. */
struct wv_ins {
    struct wv_mod *wv_mptr; /* owning parsed module */
    char *wv_mem;           /* heap-allocated linear memory buffer */
    int wv_msz;             /* current linear memory size in bytes */
    int wv_glb[WV_MGLB];    /* mutable global values */
    int (*wv_yld)();        /* host yield callback for import 0 */
    wr_inst_t *wv_pub;      /* back-pointer to public wr_inst_t handle */
};

/* wv_rdu8: read one unsigned byte from `buf[0..len-1]` at `*pos` into `*out`. */
int wv_rdu8(buf, len, pos, out)
char *buf;
int len;
int *pos;
int *out;
{
    if (*pos >= len) return -1;
    *out = buf[*pos] & 0377;
    *pos = *pos + 1;
    return 0;
}

int wv_rulb(buf, len, pos, out)
char *buf;
int len;
int *pos;
int *out;
{
    int res;
    int sh;
    int b;
    res = 0;
    sh = 0;
    for (;;) {
        if (wv_rdu8(buf, len, pos, &b) != 0) return -1;
        res = res | ((b & 0177) << sh);
        if ((b & 0200) == 0) break;
        sh = sh + 7;
        if (sh > 28) return -1;
    }
    *out = res;
    return 0;
}

int wv_rslb(buf, len, pos, out)
char *buf;
int len;
int *pos;
int *out;
{
    int res;
    int sh;
    int b;
    res = 0;
    sh = 0;
    for (;;) {
        if (wv_rdu8(buf, len, pos, &b) != 0) return -1;
        res = res | ((b & 0177) << sh);
        sh = sh + 7;
        if ((b & 0200) == 0) {
            if (sh < 16 && (b & 0100) != 0) {
                res = res | (~0 << sh);
            }
            break;
        }
        if (sh > 28) return -1;
    }
    *out = res;
    return 0;
}

int wv_rnam(buf, len, pos, out, maxn)
char *buf;
int len;
int *pos;
char *out;
int maxn;
{
    int n;
    int i;
    int b;
    if (wv_rulb(buf, len, pos, &n) != 0) return -1;
    for (i = 0; i < n; i++) {
        if (wv_rdu8(buf, len, pos, &b) != 0) return -1;
        if (i + 1 < maxn) out[i] = b;
    }
    out[(n < maxn) ? n : (maxn - 1)] = '\0';
    return 0;
}

int wv_ri32(buf, len, pos, out)
char *buf;
int len;
int *pos;
int *out;
{
    int op;
    int val;
    val = 0;
    for (;;) {
        if (wv_rdu8(buf, len, pos, &op) != 0) return -1;
        if (op == 013) break;
        if (op == 0101) {
            if (wv_rslb(buf, len, pos, &val) != 0) return -1;
        } else if (op == 0102) {
            if (wv_rslb(buf, len, pos, &val) != 0) return -1;
        } else {
            return -1;
        }
    }
    *out = val;
    return 0;
}

int wv_skip(buf, len, pos, op)
char *buf;
int len;
int *pos;
int op;
{
    int tmp;
    if (op == 002 || op == 003 || op == 004) return wv_rslb(buf, len, pos, &tmp);
    if (op == 014 || op == 015 || op == 020 ||
        op == 040 || op == 041 || op == 042 ||
        op == 043 || op == 044 || op == 077 || op == 0100) {
        return wv_rulb(buf, len, pos, &tmp);
    }
    if (op == 0101 || op == 0102) return wv_rslb(buf, len, pos, &tmp);
    if (op >= 050 && op <= 076) {
        if (wv_rulb(buf, len, pos, &tmp) != 0) return -1;
        return wv_rulb(buf, len, pos, &tmp);
    }
    return 0;
}

int wv_send(buf, end, pos, found_else)
char *buf;
int end;
int *pos;
int *found_else;
{
    int p;
    int depth;
    int op;
    p = *pos;
    depth = 1;
    if (found_else) *found_else = 0;
    while (p < end) {
        if (wv_rdu8(buf, end, &p, &op) != 0) return -1;
        if (op == 002 || op == 003 || op == 004) {
            depth++;
            if (wv_skip(buf, end, &p, op) != 0) return -1;
        } else if (op == 005 && depth == 1 && found_else) {
            *found_else = 1;
            *pos = p;
            return 0;
        } else if (op == 013) {
            depth--;
            if (depth == 0) {
                *pos = p;
                return 0;
            }
        } else {
            if (wv_skip(buf, end, &p, op) != 0) return -1;
        }
    }
    return -1;
}

wr_mod_t *wr_mnew()
{
    char *c_calloc();
    wr_mod_t *m;
    struct wv_mod *wm;
    m = c_calloc(1, sizeof *m);
    if (!m) return C_NULL;
    wm = c_calloc(1, sizeof *wm);
    if (!wm) {
        c_free(m);
        return C_NULL;
    }
    m->wm_impl = wm;
    return m;
}

int wr_mdel(m)
wr_mod_t *m;
{
    if (!m) return 0;
    if (m->wm_impl) c_free(m->wm_impl);
    c_free(m);
    return 0;
}

int wr_load(m, bytes, len)
wr_mod_t *m;
char *bytes;
int len;
{
    struct wv_mod *wm;
    int p;
    int sid;
    int ssz;
    int send;
    int cnt;
    int i;
    int j;
    int k;
    int t;
    int lcnt;
    int ltot;
    int lnum;
    int fsz;
    int fpos;
    int bt;
    int off;
    int dlen;
    char nbuf[WV_MNAM];
    char modn[WV_MNAM];

    if (!m || !m->wm_impl || len < 8) return -1;
    if ((bytes[0] & 0377) != 0 || (bytes[1] & 0377) != 0141 ||
        (bytes[2] & 0377) != 0163 || (bytes[3] & 0377) != 0155) {
        return -1;
    }
    wm = m->wm_impl;
    wm->wm_buf = bytes;
    wm->wm_len = len;
    wm->wm_ntyp = 0;
    wm->wm_nimpf = 0;
    wm->wm_nfnc = 0;
    wm->wm_nglb = 0;
    wm->wm_nexp = 0;
    wm->wm_ndat = 0;
    wm->wm_minp = 1;

    p = 8;
    while (p < len) {
        if (wv_rdu8(bytes, len, &p, &sid) != 0) return -1;
        if (wv_rulb(bytes, len, &p, &ssz) != 0) return -1;
        send = p + ssz;
        if (send > len) return -1;

        if (sid == 1) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt && i < WV_MTYP; i++) {
                if (wv_rdu8(bytes, send, &p, &t) != 0) return -1;
                if (wv_rulb(bytes, send, &p, &j) != 0) return -1;
                wm->wm_typ[i].wt_npar = j;
                for (k = 0; k < j; k++) wv_rdu8(bytes, send, &p, &t);
                if (wv_rulb(bytes, send, &p, &j) != 0) return -1;
                wm->wm_typ[i].wt_nres = j;
                for (k = 0; k < j; k++) wv_rdu8(bytes, send, &p, &t);
                wm->wm_ntyp++;
            }
        } else if (sid == 2) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt; i++) {
                if (wv_rnam(bytes, send, &p, modn, WV_MNAM) != 0) return -1;
                if (wv_rnam(bytes, send, &p, nbuf, WV_MNAM) != 0) return -1;
                if (wv_rdu8(bytes, send, &p, &k) != 0) return -1;
                if (k == 0) {
                    if (wv_rulb(bytes, send, &p, &t) != 0) return -1;
                    wm->wm_nimpf++;
                } else {
                    return -1;
                }
            }
        } else if (sid == 3) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt && i < WV_MFNC; i++) {
                if (wv_rulb(bytes, send, &p, &t) != 0) return -1;
                wm->wm_fnc[i].wf_tidx = t;
                wm->wm_nfnc++;
            }
        } else if (sid == 5) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt; i++) {
                if (wv_rdu8(bytes, send, &p, &k) != 0) return -1;
                if (wv_rulb(bytes, send, &p, &t) != 0) return -1;
                if (t > wm->wm_minp) wm->wm_minp = t;
                if (k & 1) wv_rulb(bytes, send, &p, &t);
            }
        } else if (sid == 6) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt && i < WV_MGLB; i++) {
                if (wv_rdu8(bytes, send, &p, &t) != 0) return -1;
                if (wv_rdu8(bytes, send, &p, &k) != 0) return -1;
                if (wv_ri32(bytes, send, &p, &wm->wm_ginit[i]) != 0) return -1;
                wm->wm_nglb++;
            }
        } else if (sid == 7) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt && i < WV_MEXP; i++) {
                if (wv_rnam(bytes, send, &p, wm->wm_exp[i].we_name, WV_MNAM) != 0) return -1;
                if (wv_rdu8(bytes, send, &p, &wm->wm_exp[i].we_kind) != 0) return -1;
                if (wv_rulb(bytes, send, &p, &wm->wm_exp[i].we_idx) != 0) return -1;
                wm->wm_nexp++;
            }
        } else if (sid == 10) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt && i < WV_MFNC; i++) {
                if (wv_rulb(bytes, send, &p, &fsz) != 0) return -1;
                fpos = p;
                if (wv_rulb(bytes, send, &p, &lcnt) != 0) return -1;
                ltot = 0;
                for (j = 0; j < lcnt; j++) {
                    if (wv_rulb(bytes, send, &p, &lnum) != 0) return -1;
                    if (wv_rdu8(bytes, send, &p, &bt) != 0) return -1;
                    ltot = ltot + lnum;
                }
                wm->wm_fnc[i].wf_nloc = ltot;
                wm->wm_fnc[i].wf_bpos = p;
                wm->wm_fnc[i].wf_blen = (fpos + fsz) - p;
                p = fpos + fsz;
            }
        } else if (sid == 11) {
            if (wv_rulb(bytes, send, &p, &cnt) != 0) return -1;
            for (i = 0; i < cnt && i < WV_MDAT; i++) {
                if (wv_rulb(bytes, send, &p, &k) != 0) return -1;
                if (k == 0) {
                    if (wv_ri32(bytes, send, &p, &off) != 0) return -1;
                    if (wv_rulb(bytes, send, &p, &dlen) != 0) return -1;
                    wm->wm_dat[i].wd_off = off;
                    wm->wm_dat[i].wd_pos = p;
                    wm->wm_dat[i].wd_len = dlen;
                    wm->wm_ndat++;
                    p = p + dlen;
                } else {
                    break;
                }
            }
        }
        p = send;
    }
    return 0;
}

wr_inst_t *wr_inew()
{
    char *c_calloc();
    wr_inst_t *in;
    struct wv_ins *wi;
    in = c_calloc(1, sizeof *in);
    if (!in) return C_NULL;
    wi = c_calloc(1, sizeof *wi);
    if (!wi) {
        c_free(in);
        return C_NULL;
    }
    wi->wv_pub = in;
    in->wi_impl = wi;
    return in;
}

int wr_idel(in)
wr_inst_t *in;
{
    if (!in) return 0;
    if (in->wi_impl) c_free(in->wi_impl);
    c_free(in);
    return 0;
}

int wr_ayld(in, fn)
wr_inst_t *in;
int (*fn)();
{
    struct wv_ins *wi;
    in->wi_yld = fn;
    wi = in->wi_impl;
    wi->wv_yld = fn;
    return 0;
}

int wr_init(in, m)
wr_inst_t *in;
wr_mod_t *m;
{
    char *c_calloc();
    char *c_mcpy();
    struct wv_ins *wi;
    struct wv_mod *wm;
    int i;
    int sz;
    wi = in->wi_impl;
    wm = m->wm_impl;
    in->wi_mod = m;
    wi->wv_mptr = wm;
    /* Conservative initial memory allocation (4 KB) for 16-bit PDP-11 targets. */
    sz = 4096;
    wi->wv_mem = c_calloc(1, sz);
    if (!wi->wv_mem) return -1;
    wi->wv_msz = sz;
    for (i = 0; i < wm->wm_nglb; i++) {
        wi->wv_glb[i] = wm->wm_ginit[i];
    }
    for (i = 0; i < wm->wm_ndat; i++) {
        if (wm->wm_dat[i].wd_off + wm->wm_dat[i].wd_len > wi->wv_msz) {
            if (wr_mgrow(in, wm->wm_dat[i].wd_off + wm->wm_dat[i].wd_len) != 0) {
                return -1;
            }
        }
        if (wm->wm_dat[i].wd_len > 0) {
            c_mcpy(wi->wv_mem + wm->wm_dat[i].wd_off,
                   wm->wm_buf + wm->wm_dat[i].wd_pos,
                   wm->wm_dat[i].wd_len);
        }
    }
    return 0;
}

int wr_ifree(in)
wr_inst_t *in;
{
    struct wv_ins *wi;
    wi = in->wi_impl;
    if (wi->wv_mem) c_free(wi->wv_mem);
    wi->wv_mem = C_NULL;
    wi->wv_msz = 0;
    return 0;
}

int wr_fexp(m, name, kind)
wr_mod_t *m;
char *name;
int kind;
{
    struct wv_mod *wm;
    int i;
    wm = m->wm_impl;
    for (i = 0; i < wm->wm_nexp; i++) {
        if (wm->wm_exp[i].we_kind == kind &&
            c_scmp(wm->wm_exp[i].we_name, name) == 0) {
            return wm->wm_exp[i].we_idx;
        }
    }
    return -1;
}

int wv_exec(wi, fidx, args, argc, out_val)
struct wv_ins *wi;
int fidx;
int *args;
int argc;
int *out_val;
{
    struct wv_mod *wm;
    struct wv_fnc *fn;
    int stk[WV_MSTK];
    int loc[WV_MLOC];
    int btyp[WV_MBLK];
    int bcnt[WV_MBLK];
    int bsp[WV_MBLK];
    int sp;
    int bp;
    int p;
    int end;
    int op;
    int i;
    int a;
    int b;
    int idx;
    int al;
    int off;
    int addr;
    int fe;
    int d;
    int target;
    int nres;
    int (*yfn)();
    int cargs[8];
    int cnpar;
    int cret;

    wm = wi->wv_mptr;
    if (fidx < wm->wm_nimpf) {
        if (wi->wv_yld) {
            yfn = wi->wv_yld;
            (*yfn)(wi->wv_pub);
        }
        if (out_val) *out_val = 0;
        return 0;
    }
    fidx = fidx - wm->wm_nimpf;
    if (fidx < 0 || fidx >= wm->wm_nfnc) return -1;
    fn = &wm->wm_fnc[fidx];

    for (i = 0; i < WV_MLOC; i++) loc[i] = 0;
    for (i = 0; i < argc && i < WV_MLOC; i++) loc[i] = args[i];

    sp = 0;
    bp = 0;
    p = fn->wf_bpos;
    end = fn->wf_bpos + fn->wf_blen;

    while (p < end) {
        if (wv_rdu8(wm->wm_buf, end, &p, &op) != 0) return -1;
        if (op == 000) return -1;              /* unreachable */
        else if (op == 001) continue;          /* nop */
        else if (op == 002 || op == 003) {     /* block / loop */
            if (wv_rslb(wm->wm_buf, end, &p, &a) != 0) return -1;
            if (bp >= WV_MBLK) return -1;
            btyp[bp] = op;
            bcnt[bp] = p;
            bsp[bp] = sp;
            bp++;
        } else if (op == 004) {                /* if */
            if (wv_rslb(wm->wm_buf, end, &p, &a) != 0) return -1;
            a = stk[--sp];
            if (a) {
                if (bp >= WV_MBLK) return -1;
                btyp[bp] = 004;
                bcnt[bp] = p;
                bsp[bp] = sp;
                bp++;
            } else {
                if (wv_send(wm->wm_buf, end, &p, &fe) != 0) return -1;
                if (fe) {
                    if (bp >= WV_MBLK) return -1;
                    btyp[bp] = 004;
                    bcnt[bp] = p;
                    bsp[bp] = sp;
                    bp++;
                }
            }
        } else if (op == 005) {                /* else */
            if (bp <= 0) return -1;
            bp--;
            if (wv_send(wm->wm_buf, end, &p, C_NULL) != 0) return -1;
        } else if (op == 013) {                /* end */
            if (bp <= 0) break;
            bp--;
        } else if (op == 014 || op == 015) {   /* br / br_if */
            if (wv_rulb(wm->wm_buf, end, &p, &d) != 0) return -1;
            if (op == 015) {
                if (!stk[--sp]) continue;
            }
            if (d >= bp) break;
            target = bp - 1 - d;
            if (btyp[target] == 003) {
                p = bcnt[target];
                sp = bsp[target];
                bp = target + 1;
            } else {
                p = bcnt[target];
                if (wv_send(wm->wm_buf, end, &p, C_NULL) != 0) return -1;
                bp = target;
            }
        } else if (op == 017) {                /* return */
            break;
        } else if (op == 020) {                /* call */
            if (wv_rulb(wm->wm_buf, end, &p, &idx) != 0) return -1;
            if (idx < wm->wm_nimpf) {
                if (wi->wv_yld) {
                    yfn = wi->wv_yld;
                    (*yfn)(wi->wv_pub);
                }
            } else {
                cnpar = wm->wm_typ[wm->wm_fnc[idx - wm->wm_nimpf].wf_tidx].wt_npar;
                nres = wm->wm_typ[wm->wm_fnc[idx - wm->wm_nimpf].wf_tidx].wt_nres;
                for (i = cnpar - 1; i >= 0; i--) {
                    if (i < 8) cargs[i] = stk[--sp];
                    else sp--;
                }
                if (wv_exec(wi, idx, cargs, cnpar, &cret) != 0) return -1;
                if (nres > 0) stk[sp++] = cret;
            }
        } else if (op == 032) {                /* drop */
            sp--;
        } else if (op == 033) {                /* select */
            a = stk[--sp];
            b = stk[--sp];
            idx = stk[--sp];
            stk[sp++] = a ? idx : b;
        } else if (op == 040) {                /* local.get */
            if (wv_rulb(wm->wm_buf, end, &p, &idx) != 0) return -1;
            stk[sp++] = loc[idx];
        } else if (op == 041) {                /* local.set */
            if (wv_rulb(wm->wm_buf, end, &p, &idx) != 0) return -1;
            loc[idx] = stk[--sp];
        } else if (op == 042) {                /* local.tee */
            if (wv_rulb(wm->wm_buf, end, &p, &idx) != 0) return -1;
            loc[idx] = stk[sp - 1];
        } else if (op == 043) {                /* global.get */
            if (wv_rulb(wm->wm_buf, end, &p, &idx) != 0) return -1;
            stk[sp++] = wi->wv_glb[idx];
        } else if (op == 044) {                /* global.set */
            if (wv_rulb(wm->wm_buf, end, &p, &idx) != 0) return -1;
            wi->wv_glb[idx] = stk[--sp];
        } else if (op == 050 || op == 055) {   /* i32.load / i32.load8_u */
            if (wv_rulb(wm->wm_buf, end, &p, &al) != 0) return -1;
            if (wv_rulb(wm->wm_buf, end, &p, &off) != 0) return -1;
            addr = stk[--sp] + off;
            if (op == 055) {
                if (addr < 0 || addr >= wi->wv_msz) return -1;
                stk[sp++] = wi->wv_mem[addr] & 0377;
            } else {
                if (addr < 0 || addr + 2 > wi->wv_msz) return -1;
                stk[sp++] = (wi->wv_mem[addr] & 0377) |
                            ((wi->wv_mem[addr + 1] & 0377) << 8);
            }
        } else if (op == 066 || op == 072) {   /* i32.store / i32.store8 */
            if (wv_rulb(wm->wm_buf, end, &p, &al) != 0) return -1;
            if (wv_rulb(wm->wm_buf, end, &p, &off) != 0) return -1;
            b = stk[--sp];
            addr = stk[--sp] + off;
            if (op == 072) {
                if (addr < 0 || addr >= wi->wv_msz) return -1;
                wi->wv_mem[addr] = b & 0377;
            } else {
                if (addr < 0 || addr + 2 > wi->wv_msz) return -1;
                wi->wv_mem[addr] = b & 0377;
                wi->wv_mem[addr + 1] = (b >> 8) & 0377;
            }
        } else if (op == 0101) {               /* i32.const */
            if (wv_rslb(wm->wm_buf, end, &p, &a) != 0) return -1;
            stk[sp++] = a;
        } else if (op == 0105) {               /* i32.eqz */
            stk[sp - 1] = (stk[sp - 1] == 0);
        } else if (op >= 0106 && op <= 0117) { /* i32 comparisons */
            b = stk[--sp];
            a = stk[--sp];
            if (op == 0106) stk[sp++] = (a == b);
            else if (op == 0107) stk[sp++] = (a != b);
            else if (op == 0110) stk[sp++] = (a < b);
            else if (op == 0112) stk[sp++] = (a > b);
            else if (op == 0114) stk[sp++] = (a <= b);
            else if (op == 0116) stk[sp++] = (a >= b);
            else stk[sp++] = (a < b);
        } else if (op >= 0152 && op <= 0166) { /* i32 arithmetic/bitwise */
            b = stk[--sp];
            a = stk[--sp];
            if (op == 0152) stk[sp++] = a + b;
            else if (op == 0153) stk[sp++] = a - b;
            else if (op == 0154) stk[sp++] = a * b;
            else if (op == 0155) stk[sp++] = b ? (a / b) : 0;
            else if (op == 0157) stk[sp++] = b ? (a % b) : 0;
            else if (op == 0161) stk[sp++] = a & b;
            else if (op == 0162) stk[sp++] = a | b;
            else if (op == 0163) stk[sp++] = a ^ b;
            else if (op == 0164) stk[sp++] = a << (b & 15);
            else if (op == 0165) stk[sp++] = a >> (b & 15);
            else if (op == 0166) stk[sp++] = (a >> (b & 15)) & ((1 << (16 - (b & 15))) - 1);
            else return -1;
        } else {
            return -1;
        }
    }

    if (out_val) {
        *out_val = (sp > 0) ? stk[sp - 1] : 0;
    }
    return 0;
}

int wr_call(in, fidx, out_val)
wr_inst_t *in;
int fidx;
int *out_val;
{
    int args[1];
    args[0] = 0;
    return wv_exec(in->wi_impl, fidx, args, 0, out_val);
}

int wr_msiz(in)
wr_inst_t *in;
{
    struct wv_ins *wi;
    wi = in->wi_impl;
    return wi->wv_msz;
}

char *wr_mptr(in)
wr_inst_t *in;
{
    struct wv_ins *wi;
    wi = in->wi_impl;
    return wi->wv_mem;
}

int wr_mgrow(in, need)
wr_inst_t *in;
int need;
{
    char *c_reallc();
    char *c_mset();
    struct wv_ins *wi;
    int nsz;
    char *nm;
    wi = in->wi_impl;
    if (need <= wi->wv_msz) return 0;
    nsz = wi->wv_msz ? wi->wv_msz : 1024;
    while (nsz < need) {
        if (nsz > 16384) return -1;
        nsz = nsz * 2;
    }
    nm = c_reallc(wi->wv_mem, wi->wv_msz, nsz);
    if (!nm) return -1;
    c_mset(nm + wi->wv_msz, 0, nsz - wi->wv_msz);
    wi->wv_mem = nm;
    wi->wv_msz = nsz;
    return 0;
}

int wr_gget(in, gidx)
wr_inst_t *in;
int gidx;
{
    struct wv_ins *wi;
    if (gidx < 0) return 0;
    wi = in->wi_impl;
    return wi->wv_glb[gidx];
}

int wr_gset(in, gidx, val)
wr_inst_t *in;
int gidx;
int val;
{
    struct wv_ins *wi;
    if (gidx < 0) return 0;
    wi = in->wi_impl;
    wi->wv_glb[gidx] = val;
    return 0;
}
