#include "compat.h"
#include "dctf.h"
#include "wasm_asm.h"
#define WA_MSYM 64
#define WA_MPAR 64
#define WA_MRES 8
#define WA_MLOC 512
#define asm_par_t struct dc_apar
#define asm_typ_t struct dc_atyp
#define asm_glb_t struct dc_aglb
#define asm_dat_t struct dc_adat
#define asm_fnc_t struct dc_afnc
#define asm_mod_t struct dc_amod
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
 * Minimal Dc Wasm source -> WebAssembly binary assembler.
 * Pure pre-ANSI K&R C (compiles on modern GCC and UNIX V4/V5 /bin/cc).
 * Struct fields and public names are unique in their first 8 characters.
 */

struct dc_apar {
    char ap_name[WA_MSYM];
    char ap_type; /* 0 = none, 0177..0173 */
};

struct dc_atyp {
    char at_par[WA_MPAR];
    int at_npar;
    char at_res[WA_MRES];
    int at_nres;
};

struct dc_aglb {
    char ag_name[WA_MSYM];
    char ag_type;
    int ag_mut;
    int ag_isdo;
    int ag_u32;
    cp_t ag_mag;
    int ag_neg;
};

struct dc_adat {
    int ad_off;
    char *ad_byt;
    int ad_len;
};

struct dc_afnc {
    char af_name[WA_MSYM];
    char af_rt; /* 0 if none */
    asm_par_t *af_par;
    int af_npar;
    int af_cpar;
    char *af_loc;
    int af_nloc;
    int af_cloc;
    int af_tidx;
    int af_bs;
    int af_be;
    int af_yld;
};

struct dc_amod {
    asm_typ_t *am_typ;
    int am_ntyp;
    int am_ctyp;
    asm_glb_t *am_glb;
    int am_nglb;
    int am_cglb;
    asm_dat_t *am_dat;
    int am_ndat;
    int am_cdat;
    int am_dcur;
    asm_fnc_t *am_fnc;
    int am_nfnc;
    int am_cfnc;
    int am_yfnc; /* original def index, or -1 */
    int am_ytyp; /* type index of ()->(), or -1 */
};

int wa_minit(m)
asm_mod_t *m;
{
    char *c_mset();
    c_mset(m, 0, sizeof *m);
    m->am_dcur = 32;
    m->am_yfnc = -1;
    m->am_ytyp = -1;
    return 0;
}

int wa_mfree(m)
asm_mod_t *m;
{
    int i;
    for (i = 0; i < m->am_ndat; i++) {
        if (m->am_dat[i].ad_byt) c_free(m->am_dat[i].ad_byt);
    }
    for (i = 0; i < m->am_nfnc; i++) {
        if (m->am_fnc[i].af_par) c_free(m->am_fnc[i].af_par);
        if (m->am_fnc[i].af_loc) c_free(m->am_fnc[i].af_loc);
    }
    if (m->am_typ) c_free(m->am_typ);
    if (m->am_glb) c_free(m->am_glb);
    if (m->am_dat) c_free(m->am_dat);
    if (m->am_fnc) c_free(m->am_fnc);
    wa_minit(m);
    return 0;
}

int wa_pvtp(c, out)
cp_t *c;
char *out;
{
    int n;
    if (!cp_is_fmt(c, &n)) return -1;
    if (n == 208) { *out = 0177; return 0; } /* i32 */
    if (n == 210) { *out = 0176; return 0; } /* i64 */
    if (n == 216) { *out = 0175; return 0; } /* f32 */
    if (n == 217) { *out = 0174; return 0; } /* f64 */
    if (n == 212) { *out = 0173; return 0; } /* v128 */
    return -1;
}

int wa_issh(src, len, pos, expected)
cp_t *src;
int len;
int pos;
int expected;
{
    int n;
    if (pos >= len) return 0;
    return cp_is_short(&src[pos], &n) && n == expected;
}

int wa_rnam(src, len, pos, out_name, max_name, has_type, out_type)
cp_t *src;
int len;
int *pos;
char *out_name;
int max_name;
int *has_type;
char *out_type;
{
    int p;
    int ni;
    char vt;
    p = *pos;
    if (!wa_issh(src, len, p, 270)) return -1;
    p++;
    if (has_type) *has_type = 0;
    if (p < len && wa_pvtp(&src[p], &vt) == 0) {
        if (has_type) *has_type = 1;
        if (out_type) *out_type = vt;
        p++;
    }
    ni = 0;
    while (p < len && !wa_issh(src, len, p, 271)) {
        if (cp_fits_int(&src[p]) && ni + 1 < max_name) {
            out_name[ni++] = cp_to_int(&src[p]) & 0177;
        }
        p++;
    }
    if (!wa_issh(src, len, p, 271)) return -1;
    p++;
    out_name[ni] = '\0';
    *pos = p;
    return 0;
}

int wa_b64d(c)
cp_t *c;
{
    int n;
    if (!cp_is_short(c, &n)) return -1;
    if (n >= 127 && n <= 190) return n - 127;
    if (n == 195) return -2; /* padding */
    return -1;
}

int wa_rbin(src, len, pos, out_bytes, out_len)
cp_t *src;
int len;
int *pos;
char **out_bytes;
int *out_len;
{
    char *c_alloc();
    int p;
    int neg;
    cp_t plen_cp;
    int plen;
    char *bytes;
    int bi;
    int d0;
    int d1;
    int d2;
    int d3;

    p = *pos;
    if (!wa_issh(src, len, p, 203)) return -1;
    p++;
    while (p < len && !wa_issh(src, len, p, 6)) {
        if (wa_issh(src, len, p, 204)) return -1;
        p++;
    }
    if (dc_rnum(src, len, &p, &neg, &plen_cp) != 0) return -1;
    if (neg || !cp_fits_int(&plen_cp)) return -1;
    plen = cp_to_int(&plen_cp);

    bytes = c_alloc(plen ? plen : 1);
    if (!bytes) return -1;
    bi = 0;

    while (p < len && !wa_issh(src, len, p, 204)) {
        if (p + 3 >= len) break;
        d0 = wa_b64d(&src[p]);
        d1 = wa_b64d(&src[p + 1]);
        d2 = wa_b64d(&src[p + 2]);
        d3 = wa_b64d(&src[p + 3]);
        if (d0 < 0 || d1 < 0) {
            c_free(bytes);
            return -1;
        }
        if (bi < plen) bytes[bi++] = ((d0 << 2) | ((d1 >> 4) & 3)) & 0377;
        if (d2 >= 0 && bi < plen) bytes[bi++] = (((d1 & 15) << 4) | ((d2 >> 2) & 15)) & 0377;
        if (d3 >= 0 && bi < plen) bytes[bi++] = (((d2 & 3) << 6) | (d3 & 63)) & 0377;
        p = p + 4;
    }
    if (!wa_issh(src, len, p, 204)) {
        c_free(bytes);
        return -1;
    }
    p++;
    *out_bytes = bytes;
    *out_len = plen;
    *pos = p;
    return 0;
}

int wa_atyp(m, params, nparams, results, nresults)
asm_mod_t *m;
char *params;
int nparams;
char *results;
int nresults;
{
    char *c_reallc();
    char *c_mcpy();
    int i;
    int nc;
    asm_typ_t *t;
    asm_typ_t *nt;
    if (nparams > WA_MPAR || nresults > WA_MRES) return -1;
    for (i = 0; i < m->am_ntyp; i++) {
        t = &m->am_typ[i];
        if (t->at_npar == nparams && t->at_nres == nresults) {
            if ((nparams == 0 || c_mcmp(t->at_par, params, nparams) == 0) &&
                (nresults == 0 || c_mcmp(t->at_res, results, nresults) == 0)) {
                return i;
            }
        }
    }
    if (m->am_ntyp >= m->am_ctyp) {
        nc = m->am_ctyp ? m->am_ctyp * 2 : 16;
        nt = c_reallc(m->am_typ, m->am_ctyp * sizeof *nt, nc * sizeof *nt);
        if (!nt) return -1;
        m->am_typ = nt;
        m->am_ctyp = nc;
    }
    t = &m->am_typ[m->am_ntyp];
    t->at_npar = nparams;
    t->at_nres = nresults;
    if (nparams > 0) c_mcpy(t->at_par, params, nparams);
    if (nresults > 0) c_mcpy(t->at_res, results, nresults);
    return m->am_ntyp++;
}

int wa_aglb(m, g)
asm_mod_t *m;
asm_glb_t *g;
{
    char *c_reallc();
    char *c_mcpy();
    int nc;
    asm_glb_t *ng;
    asm_glb_t *dst;
    if (m->am_nglb >= m->am_cglb) {
        nc = m->am_cglb ? m->am_cglb * 2 : 16;
        ng = c_reallc(m->am_glb, m->am_cglb * sizeof *ng, nc * sizeof *ng);
        if (!ng) return -1;
        m->am_glb = ng;
        m->am_cglb = nc;
    }
    dst = &m->am_glb[m->am_nglb];
    c_mcpy(dst->ag_name, g->ag_name, WA_MSYM);
    dst->ag_type = g->ag_type;
    dst->ag_mut = g->ag_mut;
    dst->ag_isdo = g->ag_isdo;
    dst->ag_u32 = g->ag_u32;
    cp_copy(&dst->ag_mag, &g->ag_mag);
    dst->ag_neg = g->ag_neg;
    return m->am_nglb++;
}

int wa_adat(m, offset, bytes, len)
asm_mod_t *m;
int offset;
char *bytes;
int len;
{
    char *c_reallc();
    int nc;
    asm_dat_t *nd;
    if (m->am_ndat >= m->am_cdat) {
        nc = m->am_cdat ? m->am_cdat * 2 : 16;
        nd = c_reallc(m->am_dat, m->am_cdat * sizeof *nd, nc * sizeof *nd);
        if (!nd) return -1;
        m->am_dat = nd;
        m->am_cdat = nc;
    }
    m->am_dat[m->am_ndat].ad_off = offset;
    m->am_dat[m->am_ndat].ad_byt = bytes;
    m->am_dat[m->am_ndat].ad_len = len;
    return m->am_ndat++;
}

int wa_afnc(m, f)
asm_mod_t *m;
asm_fnc_t *f;
{
    char *c_reallc();
    char *c_mcpy();
    int nc;
    asm_fnc_t *nf;
    asm_fnc_t *dst;
    if (m->am_nfnc >= m->am_cfnc) {
        nc = m->am_cfnc ? m->am_cfnc * 2 : 16;
        nf = c_reallc(m->am_fnc, m->am_cfnc * sizeof *nf, nc * sizeof *nf);
        if (!nf) return -1;
        m->am_fnc = nf;
        m->am_cfnc = nc;
    }
    dst = &m->am_fnc[m->am_nfnc];
    c_mcpy(dst->af_name, f->af_name, WA_MSYM);
    dst->af_rt = f->af_rt;
    dst->af_par = f->af_par;
    dst->af_npar = f->af_npar;
    dst->af_cpar = f->af_cpar;
    dst->af_loc = f->af_loc;
    dst->af_nloc = f->af_nloc;
    dst->af_cloc = f->af_cloc;
    dst->af_tidx = f->af_tidx;
    dst->af_bs = f->af_bs;
    dst->af_be = f->af_be;
    dst->af_yld = f->af_yld;
    return m->am_nfnc++;
}

int wa_fglb(m, name)
asm_mod_t *m;
char *name;
{
    int i;
    for (i = 0; i < m->am_nglb; i++) {
        if (c_scmp(m->am_glb[i].ag_name, name) == 0) return i;
    }
    return -1;
}

int wa_ffnc(m, name)
asm_mod_t *m;
char *name;
{
    int i;
    int shift;
    shift = (m->am_yfnc >= 0) ? 1 : 0;
    if (m->am_yfnc >= 0 && c_scmp(name, "__ctb_capability_yield") == 0) {
        return 0;
    }
    for (i = 0; i < m->am_nfnc; i++) {
        if (c_scmp(m->am_fnc[i].af_name, name) == 0) {
            return i + shift;
        }
    }
    return -1;
}

int wa_mfid(m, orig_idx)
asm_mod_t *m;
int orig_idx;
{
    if (m->am_yfnc < 0) return orig_idx;
    if (orig_idx == m->am_yfnc) return 0;
    return orig_idx + 1;
}

int wa_fi32(neg, mag)
int neg;
cp_t *mag;
{
    int i;
    for (i = 4; i < 16; i++) {
        if (mag->b[i] != 0) return 0;
    }
    if (!neg) return (mag->b[3] & 0377) <= 0177;
    if ((mag->b[3] & 0377) < 0200) return 1;
    if ((mag->b[3] & 0377) == 0200 &&
        mag->b[0] == 0 && mag->b[1] == 0 && mag->b[2] == 0) return 1;
    return 0;
}

int wa_wsec(out, id, payload)
bytebuf_t *out;
int id;
bytebuf_t *payload;
{
    if (bb_push(out, id) != 0) return -1;
    if (bb_auleb(out, payload->len) != 0) return -1;
    return bb_app(out, payload->data, payload->len);
}

int wa_wnam(out, s)
bytebuf_t *out;
char *s;
{
    int l;
    l = c_slen(s);
    if (bb_auleb(out, l) != 0) return -1;
    return bb_app(out, s, l);
}

int wa_eulb(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    cp_t mag;
    if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    if (neg || !cp_fits_int(&mag)) return -1;
    return bb_auleb(out, cp_to_int(&mag));
}

int wa_eslb(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    cp_t mag;
    if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    return bb_ascp(out, neg, &mag);
}

int wa_emem(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    cp_t mem_idx;
    cp_t align_exp;
    cp_t offset;
    if (dc_rnum(src, len, pos, &neg, &mem_idx) != 0) return -1;
    if (dc_rnum(src, len, pos, &neg, &align_exp) != 0) return -1;
    if (dc_rnum(src, len, pos, &neg, &offset) != 0) return -1;
    if (!cp_is_zero(&mem_idx)) {
        if (bb_auleb(out, cp_to_int(&mem_idx)) != 0) return -1;
    }
    if (bb_auleb(out, cp_to_int(&align_exp)) != 0) return -1;
    return bb_auleb(out, cp_to_int(&offset));
}

int wa_ebdy(m, f, src, len, code)
asm_mod_t *m;
asm_fnc_t *f;
cp_t *src;
int len;
bytebuf_t *code;
{
    int p;
    int i;
    int n;
    int op;
    int sub;
    int neg;
    int idx;
    int li;
    char vt;
    char rt;
    char nm[WA_MSYM];
    cp_t mag;
    cpbuf_t labels;

    /* locals */
    if (bb_auleb(code, f->af_nloc) != 0) return -1;
    for (i = 0; i < f->af_nloc; i++) {
        if (bb_auleb(code, 1) != 0) return -1;
        if (bb_push(code, f->af_loc[i]) != 0) return -1;
    }

    /* instructions */
    p = f->af_bs;
    while (p < f->af_be) {
        if (!cp_is_short(&src[p], &n)) {
            c_eputs("asm error: expected opcode in ");
            c_eputs(f->af_name);
            c_eputs("\n");
            return -1;
        }
        p++;

        if (n >= 647 && n <= 902) {
            op = n - 647;
            if (bb_push(code, op) != 0) return -1;

            switch (op) {
            case 002: /* block */
            case 003: /* loop */
            case 004: /* if */
                if (wa_issh(src, len, p, 316)) {
                    p++;
                    if (bb_push(code, 0100) != 0) return -1;
                } else if (p < len && wa_pvtp(&src[p], &vt) == 0) {
                    p++;
                    if (bb_push(code, vt) != 0) return -1;
                } else if (wa_eslb(src, len, &p, code) != 0) {
                    return -1;
                }
                break;

            case 014: /* br */
            case 015: /* br_if */
            case 040: /* local.get */
            case 041: /* local.set */
            case 042: /* local.tee */
            case 045: /* table.get */
            case 046: /* table.set */
            case 077: /* memory.size */
            case 0100: /* memory.grow */
                if (wa_eulb(src, len, &p, code) != 0) return -1;
                break;

            case 016: /* br_table: 310 elemtype nums-sep-by-312 311 default */
                if (!wa_issh(src, len, p, 310)) return -1;
                p++;
                if (p < len) p++;
                cb_init(&labels);
                while (p < len && !wa_issh(src, len, p, 311)) {
                    if (wa_issh(src, len, p, 312)) {
                        p++;
                        continue;
                    }
                    if (dc_rnum(src, len, &p, &neg, &mag) != 0) {
                        cb_free(&labels);
                        return -1;
                    }
                    if (cb_push(&labels, &mag) != 0) {
                        cb_free(&labels);
                        return -1;
                    }
                }
                if (!wa_issh(src, len, p, 311)) {
                    cb_free(&labels);
                    return -1;
                }
                p++;
                if (bb_auleb(code, labels.clen) != 0) {
                    cb_free(&labels);
                    return -1;
                }
                for (li = 0; li < labels.clen; li++) {
                    if (bb_auleb(code, cp_to_int(&labels.cdata[li])) != 0) {
                        cb_free(&labels);
                        return -1;
                    }
                }
                cb_free(&labels);
                if (wa_eulb(src, len, &p, code) != 0) return -1;
                break;

            case 020: /* call */
            case 022: /* return_call */
            case 0322: /* ref.func */
                if (wa_issh(src, len, p, 270)) {
                    if (wa_rnam(src, len, &p, nm, WA_MSYM, C_NULL, C_NULL) != 0) return -1;
                    idx = wa_ffnc(m, nm);
                    if (idx < 0) {
                        c_eputs("asm error: unknown func ");
                        c_eputs(nm);
                        c_eputs("\n");
                        return -1;
                    }
                    if (bb_auleb(code, idx) != 0) return -1;
                } else {
                    if (dc_rnum(src, len, &p, &neg, &mag) != 0) return -1;
                    if (bb_auleb(code, wa_mfid(m, cp_to_int(&mag))) != 0) return -1;
                }
                break;

            case 021: /* call_indirect */
            case 023: /* return_call_indirect */
                if (wa_eulb(src, len, &p, code) != 0) return -1;
                if (wa_eulb(src, len, &p, code) != 0) return -1;
                break;

            case 043: /* global.get */
            case 044: /* global.set */
                if (wa_issh(src, len, p, 270)) {
                    if (wa_rnam(src, len, &p, nm, WA_MSYM, C_NULL, C_NULL) != 0) return -1;
                    idx = wa_fglb(m, nm);
                    if (idx < 0) {
                        c_eputs("asm error: unknown global ");
                        c_eputs(nm);
                        c_eputs("\n");
                        return -1;
                    }
                    if (bb_auleb(code, idx) != 0) return -1;
                } else {
                    if (wa_eulb(src, len, &p, code) != 0) return -1;
                }
                break;

            case 034: /* select t* */
                if (wa_eulb(src, len, &p, code) != 0) return -1;
                break;

            case 0101: /* i32.const */
            case 0102: /* i64.const */
                if (wa_eslb(src, len, &p, code) != 0) return -1;
                break;

            case 0103: /* f32.const */
                if (dc_rnum(src, len, &p, &neg, &mag) != 0) return -1;
                if (bb_app(code, mag.b, 4) != 0) return -1;
                break;

            case 0104: /* f64.const */
                if (dc_rnum(src, len, &p, &neg, &mag) != 0) return -1;
                if (bb_app(code, mag.b, 8) != 0) return -1;
                break;

            case 0320: /* ref.null */
                if (p < len && wa_pvtp(&src[p], &rt) == 0) {
                    p++;
                    if (bb_push(code, rt) != 0) return -1;
                } else if (wa_eulb(src, len, &p, code) != 0) {
                    return -1;
                }
                break;

            default:
                if (op >= 050 && op <= 076) {
                    if (wa_emem(src, len, &p, code) != 0) return -1;
                }
                break;
            }
        } else if (n >= 903 && n <= 1158) {
            sub = n - 903;
            if (bb_push(code, 0373) != 0 || bb_auleb(code, sub) != 0) return -1;
        } else if (n >= 1159 && n <= 1414) {
            sub = n - 1159;
            if (bb_push(code, 0374) != 0 || bb_auleb(code, sub) != 0) return -1;
            if (sub == 8) { /* memory.init */
                if (wa_eulb(src, len, &p, code) != 0) return -1;
                if (wa_eulb(src, len, &p, code) != 0) return -1;
            } else if (sub == 9) { /* data.drop */
                if (wa_eulb(src, len, &p, code) != 0) return -1;
            } else if (sub == 10) { /* memory.copy */
                if (wa_eulb(src, len, &p, code) != 0) return -1;
                if (wa_eulb(src, len, &p, code) != 0) return -1;
            } else if (sub == 11) { /* memory.fill */
                if (wa_eulb(src, len, &p, code) != 0) return -1;
            }
        } else if (n >= 1415 && n <= 1926) {
            sub = n - 1415;
            if (bb_push(code, 0375) != 0 || bb_auleb(code, sub) != 0) return -1;
            if (sub <= 11 || sub == 92 || sub == 93) {
                if (wa_emem(src, len, &p, code) != 0) return -1;
            } else if (sub == 12 || sub == 13) {
                if (dc_rnum(src, len, &p, &neg, &mag) != 0) return -1;
                if (bb_app(code, mag.b, 16) != 0) return -1;
            }
        } else {
            c_eputs("asm error: unexpected token in ");
            c_eputs(f->af_name);
            c_eputs("\n");
            return -1;
        }
    }

    return bb_push(code, 013);
}

int wa_asm(src, src_len, out, out_has_yield, out_data_end, verbose)
cp_t *src;
int src_len;
bytebuf_t *out;
int *out_has_yield;
int *out_data_end;
int verbose;
{
    char *c_mset();
    char *c_mcpy();
    char *c_reallc();
    asm_mod_t m;
    asm_glb_t g;
    asm_fnc_t f;
    asm_par_t *npar;
    asm_typ_t *t;
    asm_glb_t *gp;
    bytebuf_t sec;
    bytebuf_t body;
    char mname[WA_MSYM];
    char ptypes[WA_MPAR];
    char rtypes[1];
    char mtype;
    char vt;
    char pt;
    char lt;
    char *bytes;
    char *nloc;
    int blen;
    int off;
    int has_type;
    int ht;
    int nr;
    int depth;
    int p;
    int i;
    int nc;
    int idx;
    int shift;
    int pages;

    wa_minit(&m);
    p = 0;

    /* Expect: 1927 559 275 275 member* 560 1928 */
    if (!wa_issh(src, src_len, p, 1927)) {
        c_eputs("asm error: expected 1927 at start of module\n");
        return -1;
    }
    p++;
    if (!wa_issh(src, src_len, p, 559) ||
        !wa_issh(src, src_len, p + 1, 275) ||
        !wa_issh(src, src_len, p + 2, 275)) {
        c_eputs("asm error: expected 559 275 275 after 1927\n");
        return -1;
    }
    p = p + 3;

    /* Pass 1: parse all members */
    while (p < src_len && !wa_issh(src, src_len, p, 560)) {
        if (!wa_issh(src, src_len, p, 514)) {
            c_eputs("asm error: expected 514 member\n");
            wa_mfree(&m);
            return -1;
        }
        p++;
        mtype = 0177;
        if (wa_rnam(src, src_len, &p, mname, WA_MSYM, &has_type, &mtype) != 0) {
            c_eputs("asm error: bad member name\n");
            wa_mfree(&m);
            return -1;
        }
        if (!wa_issh(src, src_len, p, 312)) {
            c_eputs("asm error: expected 312 after member\n");
            wa_mfree(&m);
            return -1;
        }
        p++;

        if (wa_issh(src, src_len, p, 6)) {
            /* number global */
            c_mset(&g, 0, sizeof g);
            c_mcpy(g.ag_name, mname, WA_MSYM);
            if (dc_rnum(src, src_len, &p, &g.ag_neg, &g.ag_mag) != 0) {
                wa_mfree(&m);
                return -1;
            }
            g.ag_type = has_type ? mtype : (wa_fi32(g.ag_neg, &g.ag_mag) ? 0177 : 0176);
            g.ag_mut = 1;
            if (wa_aglb(&m, &g) < 0) {
                wa_mfree(&m);
                return -1;
            }
        } else if (wa_issh(src, src_len, p, 203)) {
            /* binary data segment + immutable i32 offset global */
            if (wa_rbin(src, src_len, &p, &bytes, &blen) != 0) {
                c_eputs("asm error: bad binary member\n");
                wa_mfree(&m);
                return -1;
            }
            off = m.am_dcur;
            if (wa_adat(&m, off, bytes, blen) < 0) {
                c_free(bytes);
                wa_mfree(&m);
                return -1;
            }
            m.am_dcur = m.am_dcur + blen;
            c_mset(&g, 0, sizeof g);
            c_mcpy(g.ag_name, mname, WA_MSYM);
            g.ag_type = 0177;
            g.ag_mut = 0;
            g.ag_isdo = 1;
            g.ag_u32 = off;
            if (wa_aglb(&m, &g) < 0) {
                wa_mfree(&m);
                return -1;
            }
        } else if (wa_issh(src, src_len, p, 260)) {
            /* function: 260 262 280 [type | 316] [params] 263 [locals] instructions 261 */
            c_mset(&f, 0, sizeof f);
            c_mcpy(f.af_name, mname, WA_MSYM);

            if (!wa_issh(src, src_len, p, 260) ||
                !wa_issh(src, src_len, p + 1, 262) ||
                !wa_issh(src, src_len, p + 2, 280)) {
                c_eputs("asm error: bad function header\n");
                wa_mfree(&m);
                return -1;
            }
            p = p + 3;

            nr = 0;
            if (wa_issh(src, src_len, p, 316)) {
                p++;
            } else if (p < src_len && wa_pvtp(&src[p], &vt) == 0) {
                f.af_rt = vt;
                rtypes[0] = vt;
                nr = 1;
                p++;
            }

            if (wa_issh(src, src_len, p, 310)) {
                p++;
                if (wa_issh(src, src_len, p, 275)) p++;
                while (p < src_len && !wa_issh(src, src_len, p, 311)) {
                    if (wa_issh(src, src_len, p, 312)) {
                        p++;
                        continue;
                    }
                    pt = 0177;
                    if (f.af_npar >= WA_MPAR) {
                        c_eputs("asm error: too many params\n");
                        if (f.af_par) c_free(f.af_par);
                        wa_mfree(&m);
                        return -1;
                    }
                    if (f.af_npar >= f.af_cpar) {
                        nc = f.af_cpar ? f.af_cpar * 2 : 8;
                        npar = c_reallc(f.af_par, f.af_cpar * sizeof *npar, nc * sizeof *npar);
                        if (!npar) {
                            if (f.af_par) c_free(f.af_par);
                            wa_mfree(&m);
                            return -1;
                        }
                        f.af_par = npar;
                        f.af_cpar = nc;
                    }
                    if (wa_rnam(src, src_len, &p, f.af_par[f.af_npar].ap_name,
                                WA_MSYM, &ht, &pt) != 0) {
                        c_eputs("asm error: bad param name\n");
                        if (f.af_par) c_free(f.af_par);
                        wa_mfree(&m);
                        return -1;
                    }
                    f.af_par[f.af_npar].ap_type = pt;
                    ptypes[f.af_npar] = pt;
                    f.af_npar++;
                }
                if (!wa_issh(src, src_len, p, 311)) {
                    c_eputs("asm error: unclosed params\n");
                    if (f.af_par) c_free(f.af_par);
                    wa_mfree(&m);
                    return -1;
                }
                p++;
            }

            if (!wa_issh(src, src_len, p, 263)) {
                c_eputs("asm error: expected 263 in func\n");
                if (f.af_par) c_free(f.af_par);
                wa_mfree(&m);
                return -1;
            }
            p++;

            /* optional locals: 310 565 type (312 type)* 311 */
            if (wa_issh(src, src_len, p, 310) && wa_issh(src, src_len, p + 1, 565)) {
                p = p + 2;
                while (p < src_len && !wa_issh(src, src_len, p, 311)) {
                    if (wa_issh(src, src_len, p, 312)) {
                        p++;
                        continue;
                    }
                    if (wa_pvtp(&src[p], &lt) != 0) {
                        c_eputs("asm error: bad local type\n");
                        if (f.af_par) c_free(f.af_par);
                        if (f.af_loc) c_free(f.af_loc);
                        wa_mfree(&m);
                        return -1;
                    }
                    if (f.af_nloc >= f.af_cloc) {
                        nc = f.af_cloc ? f.af_cloc * 2 : 16;
                        nloc = c_reallc(f.af_loc, f.af_cloc, nc);
                        if (!nloc) {
                            if (f.af_par) c_free(f.af_par);
                            if (f.af_loc) c_free(f.af_loc);
                            wa_mfree(&m);
                            return -1;
                        }
                        f.af_loc = nloc;
                        f.af_cloc = nc;
                    }
                    f.af_loc[f.af_nloc++] = lt;
                    p++;
                }
                if (!wa_issh(src, src_len, p, 311)) {
                    c_eputs("asm error: unclosed locals\n");
                    if (f.af_par) c_free(f.af_par);
                    if (f.af_loc) c_free(f.af_loc);
                    wa_mfree(&m);
                    return -1;
                }
                p++;
            }

            f.af_bs = p;
            depth = 1;
            while (p < src_len && depth > 0) {
                if (wa_issh(src, src_len, p, 260)) depth++;
                else if (wa_issh(src, src_len, p, 261)) {
                    depth--;
                    if (depth == 0) break;
                }
                p++;
            }
            if (depth != 0) {
                c_eputs("asm error: unclosed func\n");
                if (f.af_par) c_free(f.af_par);
                if (f.af_loc) c_free(f.af_loc);
                wa_mfree(&m);
                return -1;
            }
            f.af_be = p;
            p++; /* consume 261 */

            f.af_tidx = wa_atyp(&m, ptypes, f.af_npar, rtypes, nr);
            if (f.af_tidx < 0) {
                if (f.af_par) c_free(f.af_par);
                if (f.af_loc) c_free(f.af_loc);
                wa_mfree(&m);
                return -1;
            }
            if (c_scmp(f.af_name, "__ctb_capability_yield") == 0) {
                f.af_yld = 1;
                m.am_yfnc = m.am_nfnc;
                m.am_ytyp = f.af_tidx;
            }
            if (wa_afnc(&m, &f) < 0) {
                if (f.af_par) c_free(f.af_par);
                if (f.af_loc) c_free(f.af_loc);
                wa_mfree(&m);
                return -1;
            }
        } else {
            c_eputs("asm error: unknown member value for ");
            c_eputs(mname);
            c_eputs("\n");
            wa_mfree(&m);
            return -1;
        }

        if (!wa_issh(src, src_len, p, 515)) {
            c_eputs("asm error: expected 515 after member\n");
            wa_mfree(&m);
            return -1;
        }
        p++;
    }

    shift = (m.am_yfnc >= 0) ? 1 : 0;
    if (out_has_yield) *out_has_yield = (m.am_yfnc >= 0) ? 1 : 0;
    if (out_data_end) *out_data_end = m.am_dcur;

    /* Emit Wasm binary header */
    bb_clear(out);
    bb_push(out, 000); bb_push(out, 0141); bb_push(out, 0163); bb_push(out, 0155);
    bb_push(out, 001); bb_push(out, 000);  bb_push(out, 000);  bb_push(out, 000);

    bb_init(&sec);

    /* Section 1: Type */
    bb_clear(&sec);
    bb_auleb(&sec, m.am_ntyp);
    for (i = 0; i < m.am_ntyp; i++) {
        t = &m.am_typ[i];
        bb_push(&sec, 0140);
        bb_auleb(&sec, t->at_npar);
        if (t->at_npar > 0) bb_app(&sec, t->at_par, t->at_npar);
        bb_auleb(&sec, t->at_nres);
        if (t->at_nres > 0) bb_app(&sec, t->at_res, t->at_nres);
    }
    wa_wsec(out, 1, &sec);

    /* Section 2: Import (if __ctb_capability_yield present) */
    if (m.am_yfnc >= 0) {
        bb_clear(&sec);
        bb_auleb(&sec, 1);
        wa_wnam(&sec, "env");
        wa_wnam(&sec, "__ctb_capability_yield");
        bb_push(&sec, 000);
        bb_auleb(&sec, m.am_ytyp);
        wa_wsec(out, 2, &sec);
    }

    /* Section 3: Function */
    bb_clear(&sec);
    bb_auleb(&sec, m.am_nfnc);
    for (i = 0; i < m.am_nfnc; i++) {
        bb_auleb(&sec, m.am_fnc[i].af_tidx);
    }
    wa_wsec(out, 3, &sec);

    /* Section 5: Memory */
    pages = (m.am_dcur + 32767) / 32768;
    pages = (pages + 1) / 2;
    if (pages < 1) pages = 1;
    bb_clear(&sec);
    bb_auleb(&sec, 1);
    bb_push(&sec, 000);
    bb_auleb(&sec, pages);
    wa_wsec(out, 5, &sec);

    /* Section 6: Global */
    if (m.am_nglb > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m.am_nglb);
        for (i = 0; i < m.am_nglb; i++) {
            gp = &m.am_glb[i];
            bb_push(&sec, gp->ag_type);
            bb_push(&sec, gp->ag_mut ? 1 : 0);
            if (gp->ag_isdo) {
                bb_push(&sec, 0101);
                bb_asleb(&sec, gp->ag_u32);
            } else if ((gp->ag_type & 0377) == 0177) {
                bb_push(&sec, 0101);
                bb_ascp(&sec, gp->ag_neg, &gp->ag_mag);
            } else if ((gp->ag_type & 0377) == 0176) {
                bb_push(&sec, 0102);
                bb_ascp(&sec, gp->ag_neg, &gp->ag_mag);
            } else if ((gp->ag_type & 0377) == 0175) {
                bb_push(&sec, 0103);
                bb_app(&sec, gp->ag_mag.b, 4);
            } else if ((gp->ag_type & 0377) == 0174) {
                bb_push(&sec, 0104);
                bb_app(&sec, gp->ag_mag.b, 8);
            } else {
                bb_push(&sec, 0101);
                bb_push(&sec, 000);
            }
            bb_push(&sec, 013);
        }
        wa_wsec(out, 6, &sec);
    }

    /* Section 7: Export (memory + all globals + all funcs) */
    bb_clear(&sec);
    bb_auleb(&sec, 1 + m.am_nglb + m.am_nfnc);
    wa_wnam(&sec, "memory");
    bb_push(&sec, 002);
    bb_auleb(&sec, 0);
    for (i = 0; i < m.am_nglb; i++) {
        wa_wnam(&sec, m.am_glb[i].ag_name);
        bb_push(&sec, 003);
        bb_auleb(&sec, i);
    }
    for (i = 0; i < m.am_nfnc; i++) {
        idx = m.am_fnc[i].af_yld ? 0 : (i + shift);
        wa_wnam(&sec, m.am_fnc[i].af_name);
        bb_push(&sec, 000);
        bb_auleb(&sec, idx);
    }
    wa_wsec(out, 7, &sec);

    /* Section 10: Code */
    bb_clear(&sec);
    bb_auleb(&sec, m.am_nfnc);
    for (i = 0; i < m.am_nfnc; i++) {
        bb_init(&body);
        if (m.am_fnc[i].af_yld) {
            bb_push(&body, 000);
            bb_push(&body, 020);
            bb_auleb(&body, 0);
            bb_push(&body, 013);
        } else if (wa_ebdy(&m, &m.am_fnc[i], src, src_len, &body) != 0) {
            bb_free(&body);
            bb_free(&sec);
            wa_mfree(&m);
            return -1;
        }
        bb_auleb(&sec, body.len);
        bb_app(&sec, body.data, body.len);
        bb_free(&body);
    }
    wa_wsec(out, 10, &sec);

    /* Section 11: Data */
    if (m.am_ndat > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m.am_ndat);
        for (i = 0; i < m.am_ndat; i++) {
            bb_push(&sec, 000);
            bb_push(&sec, 0101);
            bb_asleb(&sec, m.am_dat[i].ad_off);
            bb_push(&sec, 013);
            bb_auleb(&sec, m.am_dat[i].ad_len);
            if (m.am_dat[i].ad_len > 0) {
                bb_app(&sec, m.am_dat[i].ad_byt, m.am_dat[i].ad_len);
            }
        }
        wa_wsec(out, 11, &sec);
    }

    bb_free(&sec);

    if (verbose) {
        c_eputs("[asm] assembled module\n");
    }

    wa_mfree(&m);
    return 0;
}
