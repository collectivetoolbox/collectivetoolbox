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
 * wasm_asm.c -- Deterministic Dc-WASM intermediate tables, frozen
 * `BootstrapKernelVersion::V1` token allowlist, LEB128 immediate encoders,
 * and structured instruction-sequence assembler (`wa_ebdy`).
 *
 * Companion module `wasm_as2.c` holds top-level Dc-WASM parsing (typed keys,
 * routine headers, binary data segments, and Section 1..12 emission).
 */

extern int wn_zero();
extern int wn_copy();
extern int wn_u32i();
extern int wn_eqz();
extern int wn_cmpu();
extern int wn_add();
extern int wn_shru();

/* wa_mini: initialize empty `asm_mod_t` (starting active data at offset 32). */
int wa_mini(m)
asm_mod_t *m;
{
    char *c_mset();
    c_mset(m, 0, sizeof *m);
    wn_u32i(m->am_dcur, 32, 4);
    m->am_yfnc = -1;
    m->am_ytyp = -1;
    return 0;
}

/* wa_mfre: release all heap arrays owned by `asm_mod_t`. */
int wa_mfre(m)
asm_mod_t *m;
{
    int i;
    for (i = 0; i < m->am_ndat; i++) {
        if (m->am_dat[i].ad_byt) c_free(m->am_dat[i].ad_byt);
    }
    for (i = 0; i < m->am_nfnc; i++) {
        if (m->am_fnc[i].af_loc) c_free(m->am_fnc[i].af_loc);
    }
    if (m->am_typ) c_free(m->am_typ);
    if (m->am_glb) c_free(m->am_glb);
    if (m->am_dat) c_free(m->am_dat);
    if (m->am_fnc) c_free(m->am_fnc);
    wa_mini(m);
    return 0;
}

/* wa_issh: return `1` if `src[pos]` is `Short Dc expected`, else `0`. */
int wa_issh(src, len, pos, expected)
cp_t *src;
int len;
int pos;
int expected;
{
    cp_t *cp_at();
    int n;
    if (pos < 0 || pos >= len) return 0;
    return cp_is_short(cp_at(src, pos), &n) && n == expected;
}

/*
 * wa_skcm: advance `*pos` past any single-line (`Dc 246`/`247`..`Dc 248`) or
 * nested block (`Dc 249`/`250`..`Dc 251`) comment frames, respecting `Dc 255`.
 * Returns `0` on success, `-1` on unclosed comment.
 */
int wa_skcm(src, len, pos)
cp_t *src;
int len;
int *pos;
{
    cp_t *cp_at();
    int p;
    int n;
    int dep;
    int closed;

    p = *pos;
    while (p < len && cp_is_short(cp_at(src, p), &n)) {
        if (n == 246 || n == 247) {
            p++;
            closed = 0;
            while (p < len) {
                if (wa_issh(src, len, p, 255)) {
                    p = p + 2;
                    continue;
                }
                if (wa_issh(src, len, p, 248)) {
                    p++;
                    closed = 1;
                    break;
                }
                p++;
            }
            if (!closed) return -1;
        } else if (n == 249 || n == 250) {
            p++;
            dep = 1;
            while (p < len && dep > 0) {
                if (wa_issh(src, len, p, 255)) {
                    p = p + 2;
                    continue;
                }
                if (cp_is_short(cp_at(src, p), &n)) {
                    if (n == 249 || n == 250) dep++;
                    else if (n == 251) dep--;
                }
                p++;
            }
            if (dep != 0) return -1;
        } else {
            break;
        }
    }
    *pos = p;
    return 0;
}

/* wa_sktp: skip one `<type>` token (either single token or balanced `262..263`). */
int wa_sktp(src, len, pos)
cp_t *src;
int len;
int *pos;
{
    cp_t *cp_at();
    int p;
    int dep;
    int n;
    if (wa_skcm(src, len, pos) != 0) return -1;
    p = *pos;
    if (p >= len) return -1;
    if (!wa_issh(src, len, p, 262)) {
        *pos = p + 1;
        return 0;
    }
    p++;
    dep = 1;
    while (p < len && dep > 0) {
        if (wa_issh(src, len, p, 255)) {
            p = p + 2;
            continue;
        }
        if (cp_is_short(cp_at(src, p), &n)) {
            if (n == 262) dep++;
            else if (n == 263) dep--;
        }
        p++;
    }
    if (dep != 0) return -1;
    *pos = p;
    return 0;
}

/*
 * wa_skls: consume `Dc 310 [number:len]? <elem_type>` opening header of a
 * typed Dc list (`[list:T]`). Leaves `*pos` at the first element (or `Dc 311`).
 */
int wa_skls(src, len, pos)
cp_t *src;
int len;
int *pos;
{
    int neg;
    cp_t mag;
    if (wa_skcm(src, len, pos) != 0) return -1;
    if (!wa_issh(src, len, *pos, 310)) return -1;
    (*pos)++;
    if (wa_skcm(src, len, pos) != 0) return -1;
    if (wa_issh(src, len, *pos, 6)) {
        if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    }
    return wa_sktp(src, len, pos);
}

/*
 * wa_pvtp: map a single deterministic Format Dc (`f199..f212`, `f351`, `f1424`)
 * to its Wasm binary value type (`0177`=i32, `0176`=i64, `0173`=v128).
 * Rejects float (`f32`/`f64`) and non-deterministic formats fail-closed (`-1`).
 */
int wa_pvtp(c, out)
cp_t *c;
char *out;
{
    int n;
    if (!cp_is_fmt(c, &n)) return -1;
    if ((n >= 199 && n <= 208) || n == 351 || n == 1424) {
        *out = 0177;
        return 0;
    }
    if (n == 209 || n == 210) {
        *out = 0176;
        return 0;
    }
    if (n == 211 || n == 212) {
        *out = 0173;
        return 0;
    }
    return -1;
}

/*
 * wa_rvtp: read a Wasm value type at `src[*pos]`:
 *   - bare deterministic Format Dc (`f208` -> `i32`, etc.)
 *   - `Dc 262 Dc 280 ... Dc 263` -> `0160` (`funcref`)
 *   - `Dc 262 <FormatDc> Dc 263` -> mapped value type
 */
int wa_rvtp(src, len, pos, out)
cp_t *src;
int len;
int *pos;
char *out;
{
    cp_t *cp_at();
    int p;
    int dep;
    int n;
    if (wa_skcm(src, len, pos) != 0) return -1;
    p = *pos;
    if (p >= len) return -1;
    if (wa_issh(src, len, p, 262)) {
        p++;
        if (wa_skcm(src, len, &p) != 0 || p >= len) return -1;
        if (wa_issh(src, len, p, 280)) {
            p++;
            dep = 1;
            while (p < len && dep > 0) {
                if (cp_is_short(cp_at(src, p), &n)) {
                    if (n == 262) dep++;
                    else if (n == 263) dep--;
                }
                p++;
            }
            if (dep != 0) return -1;
            *out = 0160;
            *pos = p;
            return 0;
        }
        if (wa_pvtp(cp_at(src, p), out) != 0) return -1;
        p++;
        if (wa_skcm(src, len, &p) != 0 || !wa_issh(src, len, p, 263)) return -1;
        *pos = p + 1;
        return 0;
    }
    if (wa_pvtp(cp_at(src, p), out) != 0) return -1;
    *pos = p + 1;
    return 0;
}

/*
 * wa_detk: return `1` iff Short Dc `n` is in the frozen
 * `BootstrapKernelVersion::V1` deterministic WebAssembly instruction allowlist.
 */
int wa_detk(n)
int n;
{
    if (n >= 647 && n <= 652) return 1;
    if (n >= 658 && n <= 668) return 1;
    if (n >= 673 && n <= 675) return 1;
    if (n >= 679 && n <= 685) return 1;
    if (n == 687 || n == 688) return 1;
    if (n >= 691 && n <= 702) return 1;
    if (n >= 705 && n <= 713) return 1;
    if (n >= 716 && n <= 737) return 1;
    if (n >= 750 && n <= 785) return 1;
    if (n == 814 || n == 819 || n == 820) return 1;
    if (n >= 839 && n <= 843) return 1;
    if (n >= 855 && n <= 861) return 1;
    if (n >= 1167 && n <= 1176) return 1;
    if (n >= 1415 && n <= 1433) return 1;
    if (n >= 1436 && n <= 1445) return 1;
    if (n >= 1450 && n <= 1479) return 1;
    if (n >= 1492 && n <= 1508) return 1;
    if (n >= 1511 && n <= 1517) return 1;
    if (n >= 1522 && n <= 1530) return 1;
    if (n >= 1533 && n <= 1536) return 1;
    if (n >= 1538 && n <= 1562) return 1;
    if (n >= 1564 && n <= 1568) return 1;
    if (n >= 1570 && n <= 1576) return 1;
    if (n == 1578 || n == 1579) return 1;
    if (n >= 1582 && n <= 1589) return 1;
    if (n == 1592) return 1;
    if (n >= 1596 && n <= 1601) return 1;
    if (n >= 1603 && n <= 1608) return 1;
    if (n == 1610 || n == 1611) return 1;
    if (n >= 1614 && n <= 1621) return 1;
    if (n == 1624) return 1;
    if (n >= 1628 && n <= 1638) return 1;
    return 0;
}

/* wa_atyp: intern `(params, results)` in `m->am_typ` and return type index. */
int wa_atyp(m, sig)
asm_mod_t *m;
asm_sig_t *sig;
{
    char *c_reallc();
    char *c_mcpy();
    int i;
    int nc;
    asm_sig_t *t;
    asm_sig_t *nt;
    if (sig->as_npar > WA_MPAR || sig->as_nres > WA_MRES) return -1;
    for (i = 0; i < m->am_ntyp; i++) {
        t = &m->am_typ[i];
        if (t->as_npar == sig->as_npar && t->as_nres == sig->as_nres) {
            if ((sig->as_npar == 0 ||
                 c_mcmp(t->as_par, sig->as_par, sig->as_npar) == 0) &&
                (sig->as_nres == 0 ||
                 c_mcmp(t->as_res, sig->as_res, sig->as_nres) == 0)) {
                return i;
            }
        }
    }
    if (m->am_ntyp >= m->am_ctyp) {
        nc = m->am_ctyp ? (((sizeof nc) < 4) ? (m->am_ctyp + 4) : (m->am_ctyp * 2)) : 4;
        nt = c_reallc(m->am_typ, m->am_ctyp * sizeof *nt, nc * sizeof *nt);
        if (!nt) return -1;
        m->am_typ = nt;
        m->am_ctyp = nc;
    }
    t = &m->am_typ[m->am_ntyp];
    t->as_npar = sig->as_npar;
    t->as_nres = sig->as_nres;
    if (sig->as_npar > 0) c_mcpy(t->as_par, sig->as_par, sig->as_npar);
    if (sig->as_nres > 0) c_mcpy(t->as_res, sig->as_res, sig->as_nres);
    return m->am_ntyp++;
}

/* wa_aglb: append global `g` (rejecting duplicate symbol names). */
int wa_aglb(m, g)
asm_mod_t *m;
asm_glb_t *g;
{
    char *c_reallc();
    char *c_mcpy();
    int nc;
    asm_glb_t *ng;
    asm_glb_t *dst;
    if (wa_fglb(m, g->ag_name) >= 0) return -1;
    if (m->am_nglb >= m->am_cglb) {
        nc = m->am_cglb ? (((sizeof nc) < 4) ? (m->am_cglb + 4) : (m->am_cglb * 2)) : 4;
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
    c_mcpy(dst->ag_off4, g->ag_off4, 4);
    cp_copy(&dst->ag_mag, &g->ag_mag);
    dst->ag_neg = g->ag_neg;
    return m->am_nglb++;
}

/* wa_adat: append active data segment `(off4, bytes, len)` to `m->am_dat`. */
int wa_adat(m, off4, bytes, len)
asm_mod_t *m;
char *off4;
char *bytes;
int len;
{
    char *c_reallc();
    char *c_mcpy();
    int nc;
    asm_dat_t *nd;
    if (m->am_ndat >= m->am_cdat) {
        nc = m->am_cdat ? (((sizeof nc) < 4) ? (m->am_cdat + 4) : (m->am_cdat * 2)) : 4;
        nd = c_reallc(m->am_dat, m->am_cdat * sizeof *nd, nc * sizeof *nd);
        if (!nd) return -1;
        m->am_dat = nd;
        m->am_cdat = nc;
    }
    c_mcpy(m->am_dat[m->am_ndat].ad_off4, off4, 4);
    m->am_dat[m->am_ndat].ad_byt = bytes;
    m->am_dat[m->am_ndat].ad_len = len;
    return m->am_ndat++;
}

/* wa_afnc: append routine `f` to `m->am_fnc` (rejecting duplicate symbol names). */
int wa_afnc(m, f)
asm_mod_t *m;
asm_fnc_t *f;
{
    char *c_reallc();
    char *c_mcpy();
    int i;
    int nc;
    asm_fnc_t *nf;
    asm_fnc_t *dst;
    for (i = 0; i < m->am_nfnc; i++) {
        if (c_scmp(m->am_fnc[i].af_name, f->af_name) == 0) return -1;
    }
    if (m->am_nfnc >= m->am_cfnc) {
        nc = m->am_cfnc ? (((sizeof nc) < 4) ? (m->am_cfnc + 4) : (m->am_cfnc * 2)) : 4;
        nf = c_reallc(m->am_fnc, m->am_cfnc * sizeof *nf, nc * sizeof *nf);
        if (!nf) return -1;
        m->am_fnc = nf;
        m->am_cfnc = nc;
    }
    dst = &m->am_fnc[m->am_nfnc];
    c_mcpy(dst, f, sizeof *dst);
    return m->am_nfnc++;
}

/* wa_fglb: resolve global symbol `name` to global index (`-1` if absent). */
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

/* wa_ffnc: resolve function symbol `name` to Wasm func index (`-1` if absent). */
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
        if (c_scmp(m->am_fnc[i].af_name, name) == 0) return i + shift;
    }
    return -1;
}

/* wa_mfid: remap pre-import local function index `orig_idx` when yield is imported. */
int wa_mfid(m, orig_idx)
asm_mod_t *m;
int orig_idx;
{
    if (m->am_yfnc < 0) return orig_idx;
    if (orig_idx == m->am_yfnc) return 0;
    return orig_idx + 1;
}

/*
 * wa_snlb: encode `(neg, mag)` as an `nbytes`-wide (`4` for i32, `8` for i64)
 * signed two's-complement LEB128, accepting both signed (`-2^(8n-1)..2^(8n-1)-1`)
 * and unsigned bit-pattern (`0..2^(8n)-1`) literals identically to `wasm.rs`.
 */
int wa_snlb(neg, mag, nbytes, out)
int neg;
cp_t *mag;
int nbytes;
bytebuf_t *out;
{
    char val[8];
    int i;
    int carry;
    int s;
    int allz;
    int more;
    int byte;
    int sfill;
    int same;
    int exp;

    for (i = nbytes; i < 16; i++) {
        if (mag->b[i] != 0) return -1;
    }
    if (neg && !cp_is_zero(mag)) {
        if ((mag->b[nbytes - 1] & 0200) != 0) {
            allz = 1;
            for (i = 0; i < nbytes - 1; i++) {
                if (mag->b[i] != 0) allz = 0;
            }
            if (!allz || (mag->b[nbytes - 1] & 0377) != 0200) return -1;
        }
        carry = 1;
        for (i = 0; i < nbytes; i++) {
            s = ((~mag->b[i]) & 0377) + carry;
            val[i] = s & 0377;
            carry = (s >> 8) & 1;
        }
    } else {
        for (i = 0; i < nbytes; i++) val[i] = mag->b[i];
    }

    more = 1;
    while (more) {
        byte = val[0] & 0177;
        sfill = (val[nbytes - 1] & 0200) ? 0376 : 0;
        for (i = 0; i < nbytes - 1; i++) {
            val[i] = (((val[i] & 0377) >> 7) |
                      ((val[i + 1] & 0177) << 1)) & 0377;
        }
        val[nbytes - 1] = (((val[nbytes - 1] & 0377) >> 7) | sfill) & 0377;
        same = 1;
        exp = (byte & 0100) ? 0377 : 0;
        for (i = 0; i < nbytes; i++) {
            if ((val[i] & 0377) != exp) {
                same = 0;
                break;
            }
        }
        if (same) more = 0;
        else byte = byte | 0200;
        if (bb_push(out, byte) != 0) return -1;
    }
    return 0;
}

/* wa_s32c: read `[number]` and emit 32-bit two's-complement `i32.const` SLEB128. */
int wa_s32c(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    cp_t mag;
    if (wa_skcm(src, len, pos) != 0) return -1;
    if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    return wa_snlb(neg, &mag, 4, out);
}

/* wa_s64c: read `[number]` and emit 64-bit two's-complement `i64.const` SLEB128. */
int wa_s64c(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    cp_t mag;
    if (wa_skcm(src, len, pos) != 0) return -1;
    if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    return wa_snlb(neg, &mag, 8, out);
}

/* wa_v128: read `[number]` and emit 16 little-endian bytes for `v128.const`. */
int wa_v128(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    int i;
    int carry;
    int s;
    int allz;
    cp_t mag;
    char raw[16];

    if (wa_skcm(src, len, pos) != 0) return -1;
    if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    if (neg && !cp_is_zero(&mag)) {
        if ((mag.b[15] & 0200) != 0) {
            allz = 1;
            for (i = 0; i < 15; i++) {
                if (mag.b[i] != 0) allz = 0;
            }
            if (!allz || (mag.b[15] & 0377) != 0200) return -1;
        }
        carry = 1;
        for (i = 0; i < 16; i++) {
            s = ((~mag.b[i]) & 0377) + carry;
            raw[i] = s & 0377;
            carry = (s >> 8) & 1;
        }
        return bb_app(out, raw, 16);
    }
    return bb_app(out, mag.b, 16);
}

/* wa_eulb: read non-negative `u32` `[number]` and emit unsigned LEB128. */
int wa_eulb(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    cp_t mag;
    char u4[4];
    if (wa_skcm(src, len, pos) != 0) return -1;
    if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    if (neg || !cp_u32(&mag, u4)) return -1;
    return bb_aucp(out, &mag);
}

/* wa_elan: read `[number]` lane index `0..255` and emit 1 raw byte. */
int wa_elan(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    int i;
    cp_t mag;
    if (wa_skcm(src, len, pos) != 0) return -1;
    if (dc_rnum(src, len, pos, &neg, &mag) != 0) return -1;
    if (neg) return -1;
    for (i = 1; i < 16; i++) {
        if (mag.b[i] != 0) return -1;
    }
    return bb_push(out, mag.b[0] & 0377);
}

/*
 * wa_emem: read 3-number Wasm `memarg` (`memidx`, `align_exp`, `offset`) and
 * emit standard multi-memory binary `memarg` (`align[|0x40] [memidx] offset`).
 */
int wa_emem(src, len, pos, out)
cp_t *src;
int len;
int *pos;
bytebuf_t *out;
{
    int neg;
    int i;
    int aln;
    char u4[4];
    cp_t mem_idx;
    cp_t align_cp;
    cp_t offset;

    if (wa_skcm(src, len, pos) != 0 ||
        dc_rnum(src, len, pos, &neg, &mem_idx) != 0 ||
        neg || !cp_u32(&mem_idx, u4)) return -1;
    if (wa_skcm(src, len, pos) != 0 ||
        dc_rnum(src, len, pos, &neg, &align_cp) != 0 || neg) return -1;
    for (i = 1; i < 16; i++) {
        if (align_cp.b[i] != 0) return -1;
    }
    aln = align_cp.b[0] & 0377;
    if (aln >= 64) return -1;
    if (wa_skcm(src, len, pos) != 0 ||
        dc_rnum(src, len, pos, &neg, &offset) != 0 || neg) return -1;
    for (i = 8; i < 16; i++) {
        if (offset.b[i] != 0) return -1;
    }

    if (cp_is_zero(&mem_idx)) {
        if (bb_auleb(out, aln) != 0) return -1;
    } else {
        if (bb_auleb(out, aln | 0100) != 0) return -1;
        if (bb_aucp(out, &mem_idx) != 0) return -1;
    }
    return bb_aucp(out, &offset);
}

/*
 * wa_eise: assemble Dc-WASM instructions from `src[*pos .. end_pos)` until
 * either `end_pos` (when `until_end == 0`) or matching `Dc 658` (`WASM end`,
 * when `until_end != 0`), enforcing balanced structured control flow and the
 * frozen `BootstrapKernelVersion::V1` deterministic opcode allowlist.
 */
int wa_eise(m, g, pin, src, end_pos, pos, until_end, allow_els, code)
asm_mod_t *m;
char *g;
cp_t *pin;
cp_t *src;
int end_pos;
int *pos;
int until_end;
int allow_els;
bytebuf_t *code;
{
    extern int wa_ridt();
    cp_t *cp_at();
    int p;
    int n;
    int op;
    int sub;
    int neg;
    int idx;
    int li;
    int seen_els;
    int kkind;
    int nlane;
    char vt;
    char nm[WA_MSYM];
    char u4[4];
    char y4[4];
    char one4[4];
    char lanes[16];
    asm_sig_t dsig;
    cp_t mag;
    cpbuf_t lbls;

    seen_els = 0;
    p = *pos;
    for (;;) {
        if (wa_skcm(src, end_pos, &p) != 0) return -1;
        if (!until_end && p >= end_pos) {
            *pos = p;
            return 0;
        }
        if (p >= end_pos) return -1;
        if (!cp_is_short(cp_at(src, p), &n)) return -1;
        if (n == 658) {
            if (!until_end) return -1;
            *pos = p + 1;
            return 0;
        }
        if (n == 652) {
            if (!allow_els || seen_els) return -1;
            seen_els = 1;
            p++;
            if (bb_push(code, 005) != 0) return -1;
            continue;
        }
        if (!wa_detk(n)) return -1;
        p++;

        if (n >= 647 && n <= 902) {
            op = n - 647;
            if (bb_push(code, op) != 0) return -1;

            if (op == 002 || op == 003 || op == 004) {
                if (wa_skcm(src, end_pos, &p) != 0 || p >= end_pos) return -1;
                if (wa_issh(src, end_pos, p, 316)) {
                    p++;
                    if (bb_push(code, 0100) != 0) return -1;
                } else if (wa_issh(src, end_pos, p, 6)) {
                    if (dc_rnum(src, end_pos, &p, &neg, &mag) != 0 ||
                        neg || !cp_u32(&mag, u4) ||
                        wa_snlb(0, &mag, 8, code) != 0) return -1;
                } else {
                    if (wa_rvtp(src, end_pos, &p, &vt) != 0 ||
                        bb_push(code, vt) != 0) return -1;
                }
                if (wa_eise(m, g, pin, src, end_pos, &p, 1,
                            (op == 004) ? 1 : 0, code) != 0) return -1;
                if (bb_push(code, 013) != 0) return -1;
            } else if ((op >= 040 && op <= 042) || op == 045 || op == 046 ||
                       op == 014 || op == 015 || op == 024 || op == 025) {
                if (wa_eulb(src, end_pos, &p, code) != 0) return -1;
            } else if (op == 077 || op == 0100 || op == 0325 || op == 0326) {
                if (wa_eulb(src, end_pos, &p, code) != 0) return -1;
            } else if (op == 016) {
                /* br_table: `[list:number] [number:default]` */
                if (wa_skls(src, end_pos, &p) != 0) return -1;
                cb_init(&lbls);
                for (;;) {
                    if (wa_skcm(src, end_pos, &p) != 0 || p >= end_pos) {
                        cb_free(&lbls);
                        return -1;
                    }
                    if (wa_issh(src, end_pos, p, 311)) {
                        p++;
                        break;
                    }
                    if (wa_issh(src, end_pos, p, 312)) {
                        p++;
                        continue;
                    }
                    if (dc_rnum(src, end_pos, &p, &neg, &mag) != 0 ||
                        neg || !cp_u32(&mag, u4) ||
                        cb_push(&lbls, &mag) != 0) {
                        cb_free(&lbls);
                        return -1;
                    }
                }
                if (bb_auleb(code, lbls.clen) != 0) {
                    cb_free(&lbls);
                    return -1;
                }
                for (li = 0; li < lbls.clen; li++) {
                    if (bb_aucp(code, &lbls.cdata[li]) != 0) {
                        cb_free(&lbls);
                        return -1;
                    }
                }
                cb_free(&lbls);
                if (wa_eulb(src, end_pos, &p, code) != 0) return -1;
            } else if (op == 020 || op == 022 || op == 0322) {
                /* call / return_call / ref.func */
                if (wa_skcm(src, end_pos, &p) != 0 || p >= end_pos) return -1;
                if (wa_issh(src, end_pos, p, 270)) {
                    if (wa_ridt(g, pin, src, end_pos, &p, nm, WA_MSYM,
                                &kkind, &vt, &dsig) != 0 || kkind != 0) {
                        return -1;
                    }
                    idx = wa_ffnc(m, nm);
                    if (idx < 0 || bb_auleb(code, idx) != 0) return -1;
                } else {
                    if (dc_rnum(src, end_pos, &p, &neg, &mag) != 0 ||
                        neg || !cp_u32(&mag, u4)) return -1;
                    if (m->am_yfnc >= 0) {
                        wn_u32i(y4, m->am_yfnc, 4);
                        if (wn_cmpu(u4, y4, 4) == 0) {
                            wn_zero(u4, 4);
                        } else {
                            wn_u32i(one4, 1, 4);
                            wn_add(u4, u4, one4, 4);
                        }
                        cp_f32(u4, &mag);
                    }
                    if (bb_aucp(code, &mag) != 0) return -1;
                }
            } else if (op == 021 || op == 023) {
                /* call_indirect / return_call_indirect */
                if (wa_eulb(src, end_pos, &p, code) != 0 ||
                    wa_eulb(src, end_pos, &p, code) != 0) return -1;
            } else if (op == 034) {
                /* select t: `0x01 <valtype>` */
                if (wa_rvtp(src, end_pos, &p, &vt) != 0 ||
                    bb_push(code, 001) != 0 ||
                    bb_push(code, vt) != 0) return -1;
            } else if (op == 043 || op == 044) {
                /* global.get / global.set */
                if (wa_skcm(src, end_pos, &p) != 0 || p >= end_pos) return -1;
                if (wa_issh(src, end_pos, p, 270)) {
                    if (wa_ridt(g, pin, src, end_pos, &p, nm, WA_MSYM,
                                &kkind, &vt, &dsig) != 0 || kkind != 0) {
                        return -1;
                    }
                    idx = wa_fglb(m, nm);
                    if (idx < 0 || bb_auleb(code, idx) != 0) return -1;
                } else {
                    if (wa_eulb(src, end_pos, &p, code) != 0) return -1;
                }
            } else if (op == 0101) {
                if (wa_s32c(src, end_pos, &p, code) != 0) return -1;
            } else if (op == 0102) {
                if (wa_s64c(src, end_pos, &p, code) != 0) return -1;
            } else if (op == 0320) {
                /* ref.null <heaptype/valtype> */
                if (wa_skcm(src, end_pos, &p) != 0 || p >= end_pos) return -1;
                if (wa_issh(src, end_pos, p, 6)) {
                    if (wa_eulb(src, end_pos, &p, code) != 0) return -1;
                } else {
                    if (wa_rvtp(src, end_pos, &p, &vt) != 0 ||
                        bb_push(code, vt) != 0) return -1;
                }
            } else if (op >= 050 && op <= 076) {
                if (wa_emem(src, end_pos, &p, code) != 0) return -1;
            }
        } else if (n >= 1167 && n <= 1176) {
            /* 0xFC bulk memory & table instructions (`sub = 8..17`) */
            sub = n - 1159;
            if (bb_push(code, 0374) != 0 || bb_auleb(code, sub) != 0) return -1;
            if (sub == 8 || sub == 10 || sub == 12 || sub == 14) {
                if (wa_eulb(src, end_pos, &p, code) != 0 ||
                    wa_eulb(src, end_pos, &p, code) != 0) return -1;
            } else {
                if (wa_eulb(src, end_pos, &p, code) != 0) return -1;
            }
        } else if (n >= 1415 && n <= 1638) {
            /* 0xFD deterministic integer SIMD instructions */
            sub = n - 1415;
            if (bb_push(code, 0375) != 0 || bb_auleb(code, sub) != 0) return -1;
            if (sub <= 11 || sub == 92 || sub == 93) {
                if (wa_emem(src, end_pos, &p, code) != 0) return -1;
            } else if (sub == 12) {
                if (wa_v128(src, end_pos, &p, code) != 0) return -1;
            } else if (sub == 13) {
                /* i8x16.shuffle: `[list:number]` of exact length 16 */
                if (wa_skls(src, end_pos, &p) != 0) return -1;
                nlane = 0;
                for (;;) {
                    if (wa_skcm(src, end_pos, &p) != 0 || p >= end_pos) return -1;
                    if (wa_issh(src, end_pos, p, 311)) {
                        p++;
                        break;
                    }
                    if (wa_issh(src, end_pos, p, 312)) {
                        p++;
                        continue;
                    }
                    if (nlane >= 16) return -1;
                    if (dc_rnum(src, end_pos, &p, &neg, &mag) != 0 || neg) {
                        return -1;
                    }
                    for (li = 1; li < 16; li++) {
                        if (mag.b[li] != 0) return -1;
                    }
                    lanes[nlane++] = mag.b[0];
                }
                if (nlane != 16 || bb_app(code, lanes, 16) != 0) return -1;
            } else if (sub >= 21 && sub <= 30) {
                if (wa_elan(src, end_pos, &p, code) != 0) return -1;
            } else if (sub >= 84 && sub <= 91) {
                if (wa_emem(src, end_pos, &p, code) != 0 ||
                    wa_elan(src, end_pos, &p, code) != 0) return -1;
            }
        } else {
            return -1;
        }
    }
}

/* wa_ebdy: RLE-encode `f`'s locals and assemble its instruction body + `0x0B`. */
int wa_ebdy(m, g, pin, f, src, code)
asm_mod_t *m;
char *g;
cp_t *pin;
asm_fnc_t *f;
cp_t *src;
bytebuf_t *code;
{
    int nruns;
    int i;
    int run_len;
    int p;

    nruns = 0;
    for (i = 0; i < f->af_nloc; i++) {
        if (i == 0 || f->af_loc[i] != f->af_loc[i - 1]) nruns++;
    }
    if (bb_auleb(code, nruns) != 0) return -1;
    i = 0;
    while (i < f->af_nloc) {
        run_len = 1;
        while (i + run_len < f->af_nloc &&
               f->af_loc[i + run_len] == f->af_loc[i]) {
            run_len++;
        }
        if (bb_auleb(code, run_len) != 0) return -1;
        if (bb_push(code, f->af_loc[i]) != 0) return -1;
        i = i + run_len;
    }

    p = f->af_bs;
    if (wa_eise(m, g, pin, src, f->af_be, &p, 0, 0, code) != 0) return -1;
    if (p != f->af_be) return -1;
    return bb_push(code, 013);
}
