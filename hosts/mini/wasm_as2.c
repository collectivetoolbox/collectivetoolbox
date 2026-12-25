#include "compat.h"
#include "dctf.h"
#include "wasm_asm.h"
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
 * wasm_as2.c -- Top-level Dc-WASM document parser (leading `dc_rpin` header,
 * typed `Dc 270..271` identifiers, routine headers, Base64 data segments, all
 * 3 Dc-WASM module shapes) and WebAssembly binary Section 1..12 emitter.
 */

extern int wa_mini();
extern int wa_mfre();
extern int wa_issh();
extern int wa_skcm();
extern int wa_sktp();
extern int wa_skls();
extern int wa_pvtp();
extern int wa_rvtp();
extern int wa_atyp();
extern int wa_aglb();
extern int wa_adat();
extern int wa_afnc();
extern int wa_snlb();
extern int wa_eise();
extern int wa_ebdy();
extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_eqz();
extern int wn_cmpu();
extern int wn_add();
extern int wn_shru();

/*
 * wa_rsig: parse optional `[ret_type | Dc 316] [params_list]? Dc 263` right
 * after `Dc 262 Dc 280`. Sets `*out_has = 0` on bare `Dc 262 Dc 280 Dc 263`,
 * or `*out_has = 1` with `out_sig` populated.
 */
int wa_rsig(src, len, pos, out_has, out_sig)
cp_t *src;
int len;
int *pos;
int *out_has;
asm_sig_t *out_sig;
{
    cp_t *cp_at();
    int p;
    int n;
    char vt;

    out_sig->as_npar = 0;
    out_sig->as_nres = 0;
    *out_has = 0;
    p = *pos;
    if (wa_skcm(src, len, &p) != 0 || p >= len) return -1;
    if (wa_issh(src, len, p, 263)) {
        *pos = p + 1;
        return 0;
    }

    if (wa_issh(src, len, p, 316)) {
        p++;
    } else {
        if (wa_rvtp(src, len, &p, &vt) != 0) return -1;
        out_sig->as_res[0] = vt;
        out_sig->as_nres = 1;
    }

    if (wa_skcm(src, len, &p) != 0) return -1;
    if (wa_issh(src, len, p, 310)) {
        if (wa_skls(src, len, &p) != 0) return -1;
        for (;;) {
            if (wa_skcm(src, len, &p) != 0 || p >= len) return -1;
            if (wa_issh(src, len, p, 311)) {
                p++;
                break;
            }
            if (wa_issh(src, len, p, 312)) {
                p++;
                continue;
            }
            if (!wa_issh(src, len, p, 270)) return -1;
            p++;
            if (out_sig->as_npar >= WA_MPAR) return -1;
            if (wa_rvtp(src, len, &p, &vt) != 0) return -1;
            out_sig->as_par[out_sig->as_npar++] = vt;
            /* Skip parameter identifier name up to unescaped `Dc 271`. */
            for (;;) {
                if (p >= len) return -1;
                if (wa_issh(src, len, p, 271)) {
                    p++;
                    break;
                }
                if (cp_is_short(cp_at(src, p), &n) && (n == 255 || n == 2239)) {
                    p++;
                    if (p >= len) return -1;
                }
                p++;
            }
        }
    }

    if (wa_skcm(src, len, &p) != 0 || !wa_issh(src, len, p, 263)) return -1;
    *out_has = 1;
    *pos = p + 1;
    return 0;
}

/* wa_apch: append UTF-8 bytes of Unicode scalar `c` (`<= 0x10FFFF`) to `nb`. */
int wa_apch(c, nb)
cp_t *c;
bytebuf_t *nb;
{
    int i;
    for (i = 3; i < 16; i++) {
        if (c->b[i] != 0) return -1;
    }
    if ((c->b[2] & 0377) > 020) return -1;
    return dt_enc1(c, nb);
}

/*
 * wa_ridt: parse `Dc 270 [type_hdr]? <name> Dc 271`, handling:
 *   - `*out_kk = 0` : untyped (or bare `262 280 263`)
 *   - `*out_kk = 1` : value type `*out_vt` (`<FormatDc>` or `262 <vt> 263`)
 *   - `*out_kk = 2` : routine external signature `*out_sig` (`262 280 ... 263`)
 *   - `Dc 255` / `Dc 2239` escapes, spliced `260..261` string literals, and
 *     optional `g` System-block `l<id>` string expansion!
 */
int wa_ridt(g, pin, src, len, pos, out_name, max_name, out_kk, out_vt, out_sig)
char *g;
cp_t *pin;
cp_t *src;
int len;
int *pos;
char *out_name;
int max_name;
int *out_kk;
char *out_vt;
asm_sig_t *out_sig;
{
    char *c_mcpy();
    cp_t *cp_at();
    int p;
    int n;
    int hsig;
    int sup;
    int i;
    char vt;
    cp_t ch;
    cpbuf_t scb;
    bytebuf_t nbb;
    bytebuf_t gbb;

    if (wa_skcm(src, len, pos) != 0) return -1;
    p = *pos;
    if (!wa_issh(src, len, p, 270)) return -1;
    p++;
    *out_kk = 0;

    if (p < len && wa_issh(src, len, p, 262)) {
        if (p + 1 < len && wa_issh(src, len, p + 1, 280)) {
            p = p + 2;
            if (wa_rsig(src, len, &p, &hsig, out_sig) != 0) return -1;
            if (hsig) *out_kk = 2;
        } else {
            if (wa_rvtp(src, len, &p, &vt) != 0) return -1;
            *out_kk = 1;
            *out_vt = vt;
        }
    } else if (p < len && cp_is_fmt(cp_at(src, p), C_NULL)) {
        if (wa_pvtp(cp_at(src, p), &vt) != 0) return -1;
        p++;
        *out_kk = 1;
        *out_vt = vt;
    }

    bb_init(&nbb);
    for (;;) {
        if (p >= len) {
            bb_free(&nbb);
            return -1;
        }
        if (wa_issh(src, len, p, 271)) {
            p++;
            break;
        }
        sup = 0;
        cp_copy(&ch, cp_at(src, p));
        p++;
        if (cp_is_short(&ch, &n) && n == 2239) {
            if (p >= len) {
                bb_free(&nbb);
                return -1;
            }
            sup = 1;
            cp_copy(&ch, cp_at(src, p));
            p++;
            if (cp_is_short(&ch, &n) && n == 255) {
                if (p >= len) {
                    bb_free(&nbb);
                    return -1;
                }
                cp_copy(&ch, cp_at(src, p));
                p++;
            }
        } else if (cp_is_short(&ch, &n) && n == 255) {
            if (p >= len) {
                bb_free(&nbb);
                return -1;
            }
            sup = 1;
            cp_copy(&ch, cp_at(src, p));
            p++;
        }

        if (!sup && cp_is_short(&ch, &n) && n == 260) {
            p--;
            cb_init(&scb);
            if (dc_rstr(src, len, &p, &scb) != 0) {
                cb_free(&scb);
                bb_free(&nbb);
                return -1;
            }
            for (i = 0; i < scb.clen; i++) {
                if (wa_apch(&scb.cdata[i], &nbb) != 0) {
                    cb_free(&scb);
                    bb_free(&nbb);
                    return -1;
                }
            }
            cb_free(&scb);
            continue;
        }
        if (!sup && g && cp_isys(&ch)) {
            bb_init(&gbb);
            if (grp_gstr(g, &ch, pin, &gbb, C_NULL) == 0) {
                if (bb_app(&nbb, gbb.data, gbb.len) != 0) {
                    bb_free(&gbb);
                    bb_free(&nbb);
                    return -1;
                }
                bb_free(&gbb);
                continue;
            }
            bb_free(&gbb);
        }
        if (wa_apch(&ch, &nbb) != 0) {
            bb_free(&nbb);
            return -1;
        }
    }

    if (nbb.len + 1 > max_name) {
        bb_free(&nbb);
        return -1;
    }
    if (nbb.len > 0) c_mcpy(out_name, nbb.data, nbb.len);
    out_name[nbb.len] = '\0';
    bb_free(&nbb);
    *pos = p;
    return 0;
}

/* wa_b64d: map Base64 Dc (`127..190`) to `0..63`, `195` to `-2`, else `-1`. */
int wa_b64d(c)
cp_t *c;
{
    int n;
    if (!cp_is_short(c, &n)) return -1;
    if (n >= 127 && n <= 190) return n - 127;
    if (n == 195) return -2;
    return -1;
}

/* wa_rbin: decode `Dc 203 [meta]? [number:plen] <base64 Dcs> Dc 204`. */
int wa_rbin(src, len, pos, out_bytes, out_len)
cp_t *src;
int len;
int *pos;
char **out_bytes;
int *out_len;
{
    char *c_alloc();
    cp_t *cp_at();
    int p;
    int neg;
    int plen;
    int bi;
    int d0;
    int d1;
    int d2;
    int d3;
    cp_t plen_cp;
    char *bytes;

    if (wa_skcm(src, len, pos) != 0) return -1;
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
        if (p + 3 >= len) {
            c_free(bytes);
            return -1;
        }
        d0 = wa_b64d(cp_at(src, p));
        d1 = wa_b64d(cp_at(src, p + 1));
        d2 = wa_b64d(cp_at(src, p + 2));
        d3 = wa_b64d(cp_at(src, p + 3));
        if (d0 < 0 || d1 < 0 || d2 == -1 || d3 == -1 ||
            (d2 == -2 && d3 != -2)) {
            c_free(bytes);
            return -1;
        }
        if (bi >= plen) {
            c_free(bytes);
            return -1;
        }
        bytes[bi++] = ((d0 << 2) | ((d1 >> 4) & 3)) & 0377;
        if (d2 >= 0) {
            if (bi >= plen) {
                c_free(bytes);
                return -1;
            }
            bytes[bi++] = (((d1 & 15) << 4) | ((d2 >> 2) & 15)) & 0377;
        }
        if (d3 >= 0) {
            if (bi >= plen) {
                c_free(bytes);
                return -1;
            }
            bytes[bi++] = (((d2 & 3) << 6) | (d3 & 63)) & 0377;
        }
        p = p + 4;
    }
    if (bi != plen || !wa_issh(src, len, p, 204)) {
        c_free(bytes);
        return -1;
    }
    *out_bytes = bytes;
    *out_len = plen;
    *pos = p + 1;
    return 0;
}

/*
 * wa_pfnc: parse `Dc 260 Dc 262 Dc 280 [sig]? Dc 263 [locals_list]? <instrs> Dc 261`,
 * reconcile `ext_has`/`ext_sig` with inline signature, intern function type,
 * and register the routine in `m`.
 */
int wa_pfnc(m, src, len, pos, name, ext_has, ext_sig)
asm_mod_t *m;
cp_t *src;
int len;
int *pos;
char *name;
int ext_has;
asm_sig_t *ext_sig;
{
    char *c_mset();
    char *c_mcpy();
    char *c_reallc();
    cp_t *cp_at();
    asm_fnc_t f;
    asm_sig_t inl_sig;
    asm_sig_t *use_sig;
    int inl_has;
    int p;
    int n;
    int nc;
    int dep;
    char lt;
    char *nloc;

    if (wa_skcm(src, len, pos) != 0) return -1;
    p = *pos;
    if (!wa_issh(src, len, p, 260) ||
        !wa_issh(src, len, p + 1, 262) ||
        !wa_issh(src, len, p + 2, 280)) {
        return -1;
    }
    p = p + 3;

    c_mset(&f, 0, sizeof f);
    c_mcpy(f.af_name, name, WA_MSYM);
    if (wa_rsig(src, len, &p, &inl_has, &inl_sig) != 0) return -1;

    if (ext_has && inl_has) {
        if (ext_sig->as_npar != inl_sig.as_npar ||
            ext_sig->as_nres != inl_sig.as_nres) return -1;
        if (ext_sig->as_npar > 0 &&
            c_mcmp(ext_sig->as_par, inl_sig.as_par, ext_sig->as_npar) != 0) {
            return -1;
        }
        if (ext_sig->as_nres > 0 &&
            c_mcmp(ext_sig->as_res, inl_sig.as_res, ext_sig->as_nres) != 0) {
            return -1;
        }
        use_sig = ext_sig;
    } else if (ext_has) {
        use_sig = ext_sig;
    } else {
        use_sig = &inl_sig;
    }

    if (wa_skcm(src, len, &p) != 0) return -1;
    if (wa_issh(src, len, p, 310)) {
        if (wa_skls(src, len, &p) != 0) return -1;
        for (;;) {
            if (wa_skcm(src, len, &p) != 0 || p >= len) {
                if (f.af_loc) c_free(f.af_loc);
                return -1;
            }
            if (wa_issh(src, len, p, 311)) {
                p++;
                break;
            }
            if (wa_issh(src, len, p, 312)) {
                p++;
                continue;
            }
            if (wa_rvtp(src, len, &p, &lt) != 0) {
                if (f.af_loc) c_free(f.af_loc);
                return -1;
            }
            if (f.af_nloc >= f.af_cloc) {
                nc = f.af_cloc ? (f.af_cloc * 2) : 16;
                nloc = c_reallc(f.af_loc, f.af_cloc, nc);
                if (!nloc) {
                    if (f.af_loc) c_free(f.af_loc);
                    return -1;
                }
                f.af_loc = nloc;
                f.af_cloc = nc;
            }
            f.af_loc[f.af_nloc++] = lt;
        }
    }

    f.af_bs = p;
    dep = 1;
    while (p < len && dep > 0) {
        if (wa_skcm(src, len, &p) != 0) {
            if (f.af_loc) c_free(f.af_loc);
            return -1;
        }
        if (p >= len) break;
        if (cp_is_short(cp_at(src, p), &n)) {
            if (n == 255 || n == 2239) {
                p = p + 2;
                continue;
            }
            if (n == 260) dep++;
            else if (n == 261) {
                dep--;
                if (dep == 0) break;
            }
        }
        p++;
    }
    if (dep != 0) {
        if (f.af_loc) c_free(f.af_loc);
        return -1;
    }
    f.af_be = p;
    p++;

    f.af_tidx = wa_atyp(m, use_sig);
    if (f.af_tidx < 0) {
        if (f.af_loc) c_free(f.af_loc);
        return -1;
    }
    if (c_scmp(f.af_name, "__ctb_capability_yield") == 0) {
        f.af_yld = 1;
        m->am_yfnc = m->am_nfnc;
        m->am_ytyp = f.af_tidx;
    }
    if (wa_afnc(m, &f) < 0) {
        if (f.af_loc) c_free(f.af_loc);
        return -1;
    }
    *pos = p;
    return 0;
}

/* wa_fi32: return `1` if signed `(neg, mag)` fits in two's-complement `i32`. */
int wa_fi32(neg, mag)
int neg;
cp_t *mag;
{
    int i;
    for (i = 4; i < 16; i++) {
        if (mag->b[i] != 0) return 0;
    }
    if (!neg || cp_is_zero(mag)) return (mag->b[3] & 0377) <= 0177;
    if ((mag->b[3] & 0377) < 0200) return 1;
    if ((mag->b[3] & 0377) == 0200 &&
        mag->b[0] == 0 && mag->b[1] == 0 && mag->b[2] == 0) return 1;
    return 0;
}

/* wa_fi64: return `1` if signed `(neg, mag)` fits in two's-complement `i64`. */
int wa_fi64(neg, mag)
int neg;
cp_t *mag;
{
    int i;
    for (i = 8; i < 16; i++) {
        if (mag->b[i] != 0) return 0;
    }
    if (!neg || cp_is_zero(mag)) return (mag->b[7] & 0377) <= 0177;
    if ((mag->b[7] & 0377) < 0200) return 1;
    if ((mag->b[7] & 0377) == 0200 &&
        mag->b[0] == 0 && mag->b[1] == 0 && mag->b[2] == 0 &&
        mag->b[3] == 0 && mag->b[4] == 0 && mag->b[5] == 0 &&
        mag->b[6] == 0) return 1;
    return 0;
}

/* wa_wsec: append Wasm binary section `(id, uleb_len, payload)` to `out`. */
int wa_wsec(out, id, payload)
bytebuf_t *out;
int id;
bytebuf_t *payload;
{
    if (bb_push(out, id) != 0) return -1;
    if (bb_auleb(out, payload->len) != 0) return -1;
    return bb_app(out, payload->data, payload->len);
}

/* wa_wnam: append length-prefixed UTF-8 export/import name `s` to `out`. */
int wa_wnam(out, s)
bytebuf_t *out;
char *s;
{
    int l;
    l = c_slen(s);
    if (bb_auleb(out, l) != 0) return -1;
    return bb_app(out, s, l);
}

/* wa_emit: encode Pass-2 instruction bodies and emit Wasm Sections 1..12. */
int wa_emit(m, g, pin, src, out)
asm_mod_t *m;
char *g;
cp_t *pin;
cp_t *src;
bytebuf_t *out;
{
    bytebuf_t sec;
    bytebuf_t body;
    asm_sig_t *t;
    asm_glb_t *gp;
    int i;
    int idx;
    int shift;
    char pad4[4];
    char sum4[4];
    char pgs4[4];
    cp_t ocp;

    shift = (m->am_yfnc >= 0) ? 1 : 0;
    bb_clear(out);
    bb_push(out, 000); bb_push(out, 0141); bb_push(out, 0163); bb_push(out, 0155);
    bb_push(out, 001); bb_push(out, 000);  bb_push(out, 000);  bb_push(out, 000);

    bb_init(&sec);

    /* Section 1: Type */
    if (m->am_ntyp > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m->am_ntyp);
        for (i = 0; i < m->am_ntyp; i++) {
            t = &m->am_typ[i];
            bb_push(&sec, 0140);
            bb_auleb(&sec, t->as_npar);
            if (t->as_npar > 0) bb_app(&sec, t->as_par, t->as_npar);
            bb_auleb(&sec, t->as_nres);
            if (t->as_nres > 0) bb_app(&sec, t->as_res, t->as_nres);
        }
        if (wa_wsec(out, 1, &sec) != 0) { bb_free(&sec); return -1; }
    }

    /* Section 2: Import (`env.__ctb_capability_yield` if intercepted) */
    if (m->am_yfnc >= 0) {
        bb_clear(&sec);
        bb_auleb(&sec, 1);
        wa_wnam(&sec, "env");
        wa_wnam(&sec, "__ctb_capability_yield");
        bb_push(&sec, 000);
        bb_auleb(&sec, m->am_ytyp);
        if (wa_wsec(out, 2, &sec) != 0) { bb_free(&sec); return -1; }
    }

    /* Section 3: Function */
    if (m->am_nfnc > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m->am_nfnc);
        for (i = 0; i < m->am_nfnc; i++) {
            bb_auleb(&sec, m->am_fnc[i].af_tidx);
        }
        if (wa_wsec(out, 3, &sec) != 0) { bb_free(&sec); return -1; }
    }

    /* Section 5: Memory (1 linear memory, `pages = max(1, ceil(am_dcur / 65536))`) */
    pad4[0] = 0377; pad4[1] = 0377; pad4[2] = 0; pad4[3] = 0;
    if (m->am_ndat > 0) {
        wn_add(sum4, m->am_dcur, pad4, 4);
        wn_shru(pgs4, sum4, 16, 4);
    } else {
        wn_zero(pgs4, 4);
    }
    if (wn_eqz(pgs4, 4)) pgs4[0] = 1;
    cp_f32(pgs4, &ocp);
    bb_clear(&sec);
    bb_auleb(&sec, 1);
    bb_push(&sec, 000);
    bb_aucp(&sec, &ocp);
    if (wa_wsec(out, 5, &sec) != 0) { bb_free(&sec); return -1; }

    /* Section 6: Global */
    if (m->am_nglb > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m->am_nglb);
        for (i = 0; i < m->am_nglb; i++) {
            gp = &m->am_glb[i];
            bb_push(&sec, gp->ag_type);
            bb_push(&sec, gp->ag_mut ? 1 : 0);
            if (gp->ag_isdo) {
                cp_f32(gp->ag_off4, &ocp);
                bb_push(&sec, 0101);
                if (wa_snlb(0, &ocp, 4, &sec) != 0) {
                    bb_free(&sec);
                    return -1;
                }
            } else if ((gp->ag_type & 0377) == 0176) {
                bb_push(&sec, 0102);
                if (wa_snlb(gp->ag_neg, &gp->ag_mag, 8, &sec) != 0) {
                    bb_free(&sec);
                    return -1;
                }
            } else {
                if (!wa_fi32(gp->ag_neg, &gp->ag_mag)) {
                    bb_free(&sec);
                    return -1;
                }
                bb_push(&sec, 0101);
                if (wa_snlb(gp->ag_neg, &gp->ag_mag, 4, &sec) != 0) {
                    bb_free(&sec);
                    return -1;
                }
            }
            bb_push(&sec, 013);
        }
        if (wa_wsec(out, 6, &sec) != 0) { bb_free(&sec); return -1; }
    }

    /* Section 7: Export ("memory" + all functions + all globals) */
    bb_clear(&sec);
    bb_auleb(&sec, 1 + m->am_nfnc + m->am_nglb);
    wa_wnam(&sec, "memory");
    bb_push(&sec, 002);
    bb_auleb(&sec, 0);
    for (i = 0; i < m->am_nfnc; i++) {
        idx = m->am_fnc[i].af_yld ? 0 : (i + shift);
        wa_wnam(&sec, m->am_fnc[i].af_name);
        bb_push(&sec, 000);
        bb_auleb(&sec, idx);
    }
    for (i = 0; i < m->am_nglb; i++) {
        wa_wnam(&sec, m->am_glb[i].ag_name);
        bb_push(&sec, 003);
        bb_auleb(&sec, i);
    }
    if (wa_wsec(out, 7, &sec) != 0) { bb_free(&sec); return -1; }

    /* Section 12: DataCount (emitted whenever active data segments exist) */
    if (m->am_ndat > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m->am_ndat);
        if (wa_wsec(out, 12, &sec) != 0) { bb_free(&sec); return -1; }
    }

    /* Section 10: Code */
    if (m->am_nfnc > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m->am_nfnc);
        for (i = 0; i < m->am_nfnc; i++) {
            bb_init(&body);
            if (m->am_fnc[i].af_yld) {
                bb_push(&body, 000);
                bb_push(&body, 020);
                bb_auleb(&body, 0);
                bb_push(&body, 013);
            } else if (wa_ebdy(m, g, pin, &m->am_fnc[i], src, &body) != 0) {
                bb_free(&body);
                bb_free(&sec);
                return -1;
            }
            bb_auleb(&sec, body.len);
            bb_app(&sec, body.data, body.len);
            bb_free(&body);
        }
        if (wa_wsec(out, 10, &sec) != 0) { bb_free(&sec); return -1; }
    }

    /* Section 11: Data */
    if (m->am_ndat > 0) {
        bb_clear(&sec);
        bb_auleb(&sec, m->am_ndat);
        for (i = 0; i < m->am_ndat; i++) {
            cp_f32(m->am_dat[i].ad_off4, &ocp);
            bb_push(&sec, 000);
            bb_push(&sec, 0101);
            if (wa_snlb(0, &ocp, 4, &sec) != 0) {
                bb_free(&sec);
                return -1;
            }
            bb_push(&sec, 013);
            bb_auleb(&sec, m->am_dat[i].ad_len);
            if (m->am_dat[i].ad_len > 0) {
                bb_app(&sec, m->am_dat[i].ad_byt, m->am_dat[i].ad_len);
            }
        }
        if (wa_wsec(out, 11, &sec) != 0) { bb_free(&sec); return -1; }
    }

    bb_free(&sec);
    return 0;
}

/*
 * wa_asmg: assemble Dc-WASM tokens `in_src[0..in_len-1]` against optional
 * `graph_t *g` and optional `cp_t *in_pin` into binary Wasm in `out`.
 * Writes `*out_hyld = 1` if `__ctb_capability_yield` was intercepted, and
 * `out_dend4[0..3]` (if non-NULL) with the 32-bit end offset of active data.
 */
int wa_asmg(g, in_pin, in_src, in_len, out, out_hyld, out_dend4, verbose)
char *g;
cp_t *in_pin;
cp_t *in_src;
int in_len;
bytebuf_t *out;
int *out_hyld;
char *out_dend4;
int verbose;
{
    char *c_mset();
    char *c_mcpy();
    asm_mod_t m;
    asm_glb_t glb;
    asm_fnc_t dfn;
    asm_sig_t ksig;
    cp_t dpin;
    cp_t *pin;
    cpbuf_t exp;
    cp_t *src;
    int slen;
    int p;
    int neg;
    int kkind;
    int blen;
    int rc;
    char kvt;
    char mname[WA_MSYM];
    char *bytes;
    char blen4[4];
    char ndcur[4];
    cp_t mag;

    p = 0;
    pin = in_pin;
    if (p < in_len &&
        (wa_issh(in_src, in_len, 0, 1965) || wa_issh(in_src, in_len, 0, 641))) {
        if (dc_rpin(in_src, in_len, &p, &dpin, 1) != 0) return -1;
        if (pin && cp_cmp(pin, &dpin) < 0) cp_copy(&dpin, pin);
        pin = &dpin;
    }

    cb_init(&exp);
    if (g) {
        if (grp_xws(g, in_src + p, in_len - p, pin, &exp) != 0) {
            cb_free(&exp);
            return -1;
        }
        src = exp.cdata;
        slen = exp.clen;
        p = 0;
    } else {
        src = in_src;
        slen = in_len;
    }

    wa_mini(&m);
    if (wa_skcm(src, slen, &p) != 0 || p >= slen) {
        wa_mfre(&m);
        cb_free(&exp);
        return -1;
    }

    /* Shape B1: standalone `wasm_routine` (`260 262 280 ... 261`) */
    if (wa_issh(src, slen, p, 260)) {
        if (wa_pfnc(&m, src, slen, &p, "main", 0, C_NULL) != 0 ||
            wa_skcm(src, slen, &p) != 0 || p != slen) {
            wa_mfre(&m);
            cb_free(&exp);
            return -1;
        }
    } else {
        if (!wa_issh(src, slen, p, 1927)) {
            wa_mfre(&m);
            cb_free(&exp);
            return -1;
        }
        p++;
        if (wa_skcm(src, slen, &p) != 0 || p >= slen) {
            wa_mfre(&m);
            cb_free(&exp);
            return -1;
        }

        if (wa_issh(src, slen, p, 559)) {
            /* Shape A: `1927 559 [number:len]? <ktype> <vtype> member* 560 1928` */
            p++;
            if (wa_skcm(src, slen, &p) != 0) {
                wa_mfre(&m);
                cb_free(&exp);
                return -1;
            }
            if (wa_issh(src, slen, p, 6)) {
                if (dc_rnum(src, slen, &p, &neg, &mag) != 0) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }
            }
            if (wa_sktp(src, slen, &p) != 0 ||
                wa_sktp(src, slen, &p) != 0) {
                wa_mfre(&m);
                cb_free(&exp);
                return -1;
            }

            for (;;) {
                if (wa_skcm(src, slen, &p) != 0 || p >= slen) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }
                if (wa_issh(src, slen, p, 560)) {
                    p++;
                    break;
                }
                if (!wa_issh(src, slen, p, 514)) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }
                p++;
                if (wa_ridt(g, pin, src, slen, &p, mname, WA_MSYM,
                            &kkind, &kvt, &ksig) != 0) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }
                if (wa_skcm(src, slen, &p) != 0 ||
                    !wa_issh(src, slen, p, 312)) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }
                p++;
                if (wa_skcm(src, slen, &p) != 0 || p >= slen) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }

                if (wa_issh(src, slen, p, 6)) {
                    if (kkind == 2) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                    c_mset(&glb, 0, sizeof glb);
                    c_mcpy(glb.ag_name, mname, WA_MSYM);
                    if (dc_rnum(src, slen, &p, &glb.ag_neg, &glb.ag_mag) != 0 ||
                        !wa_fi64(glb.ag_neg, &glb.ag_mag)) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                    if (kkind == 1) {
                        if ((kvt & 0377) != 0177 && (kvt & 0377) != 0176) {
                            wa_mfre(&m);
                            cb_free(&exp);
                            return -1;
                        }
                        glb.ag_type = kvt;
                    } else {
                        glb.ag_type = wa_fi32(glb.ag_neg, &glb.ag_mag) ? 0177 : 0176;
                    }
                    glb.ag_mut = 1;
                    if (wa_aglb(&m, &glb) < 0) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                } else if (wa_issh(src, slen, p, 203)) {
                    if (kkind != 0 && (kkind != 1 || (kvt & 0377) != 0177)) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                    if (wa_rbin(src, slen, &p, &bytes, &blen) != 0) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                    wn_u32i(blen4, blen, 4);
                    wn_add(ndcur, m.am_dcur, blen4, 4);
                    if (wn_cmpu(ndcur, m.am_dcur, 4) < 0 ||
                        (ndcur[3] & 0200) != 0) {
                        c_free(bytes);
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                    if (wa_adat(&m, m.am_dcur, bytes, blen) < 0) {
                        c_free(bytes);
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                    c_mset(&glb, 0, sizeof glb);
                    c_mcpy(glb.ag_name, mname, WA_MSYM);
                    glb.ag_type = 0177;
                    glb.ag_mut = 0;
                    glb.ag_isdo = 1;
                    wn_copy(glb.ag_off4, m.am_dcur, 4);
                    wn_copy(m.am_dcur, ndcur, 4);
                    if (wa_aglb(&m, &glb) < 0) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                } else if (wa_issh(src, slen, p, 260)) {
                    if (kkind == 1) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                    if (wa_pfnc(&m, src, slen, &p, mname,
                                (kkind == 2) ? 1 : 0, &ksig) != 0) {
                        wa_mfre(&m);
                        cb_free(&exp);
                        return -1;
                    }
                } else {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }

                if (wa_skcm(src, slen, &p) != 0 ||
                    !wa_issh(src, slen, p, 515)) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }
                p++;
            }

            if (wa_skcm(src, slen, &p) != 0 ||
                !wa_issh(src, slen, p, 1928)) {
                wa_mfre(&m);
                cb_free(&exp);
                return -1;
            }
            p++;
        } else if (wa_issh(src, slen, p, 260)) {
            /* Shape B2: `1927 260 262 280 ... 261 1928` */
            if (wa_pfnc(&m, src, slen, &p, "main", 0, C_NULL) != 0 ||
                wa_skcm(src, slen, &p) != 0 ||
                !wa_issh(src, slen, p, 1928)) {
                wa_mfre(&m);
                cb_free(&exp);
                return -1;
            }
            p++;
        } else {
            /* Shape C: `1927 <wasm_instr>* 1928` exported as `"main"` `() -> ()` */
            c_mset(&dfn, 0, sizeof dfn);
            c_mcpy(dfn.af_name, "main", 5);
            ksig.as_npar = 0;
            ksig.as_nres = 0;
            dfn.af_tidx = wa_atyp(&m, &ksig);
            dfn.af_bs = p;
            while (p < slen) {
                if (wa_skcm(src, slen, &p) != 0) {
                    wa_mfre(&m);
                    cb_free(&exp);
                    return -1;
                }
                if (p < slen && wa_issh(src, slen, p, 1928)) break;
                p++;
            }
            if (!wa_issh(src, slen, p, 1928)) {
                wa_mfre(&m);
                cb_free(&exp);
                return -1;
            }
            dfn.af_be = p;
            p++;
            if (dfn.af_tidx < 0 || wa_afnc(&m, &dfn) < 0) {
                wa_mfre(&m);
                cb_free(&exp);
                return -1;
            }
        }

        if (wa_skcm(src, slen, &p) != 0 || p != slen) {
            wa_mfre(&m);
            cb_free(&exp);
            return -1;
        }
    }

    if (out_hyld) *out_hyld = (m.am_yfnc >= 0) ? 1 : 0;
    if (out_dend4) wn_copy(out_dend4, m.am_dcur, 4);

    rc = wa_emit(&m, g, pin, src, out);
    if (rc == 0 && verbose) c_eputs("[asm] assembled module\n");
    wa_mfre(&m);
    cb_free(&exp);
    return rc;
}

/* wa_asm: graph-free convenience wrapper around `wa_asmg`. */
int wa_asm(src, src_len, out, out_hyld, out_dend4, verbose)
cp_t *src;
int src_len;
bytebuf_t *out;
int *out_hyld;
char *out_dend4;
int verbose;
{
    return wa_asmg(C_NULL, C_NULL, src, src_len, out, out_hyld, out_dend4, verbose);
}
